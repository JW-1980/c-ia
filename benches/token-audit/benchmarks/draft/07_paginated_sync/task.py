"""Task 07 — Resumable Paginated Sync. Ported from task.cia.

Transport and store are protocols so the task stays dependency-free while keeping
the same contract: cursor persisted before the next page, dedupe by id, one
retry, and no partial write on a second failure.

Acceptance run:  python3 task.py
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Protocol


@dataclass(frozen=True)
class Item:
    id: int
    name: str


@dataclass(frozen=True)
class Page:
    items: list[Item]
    next: str = ""  # empty = last page


class Fetcher(Protocol):
    def get(self, url: str) -> Page: ...


class Store(Protocol):
    def cursor(self, name: str) -> str | None: ...
    def insert_missing(self, items: list[Item]) -> int: ...
    def set_cursor(self, name: str, cursor: str) -> None: ...
    def set_error(self, name: str, err: str) -> None: ...


class FetchError(Exception):
    pass


def fetch_page(fetcher: Fetcher, url: str) -> Page:
    """One retry, then the error propagates."""
    try:
        return fetcher.get(url)
    except FetchError:
        return fetcher.get(url)


def sync(store: Store, fetcher: Fetcher, name: str, seed: str) -> int:
    """Number of newly inserted rows; the cursor moves before the next fetch."""
    cursor = store.cursor(name) or seed
    inserted = 0
    while True:
        try:
            page = fetch_page(fetcher, cursor)
        except FetchError as e:
            store.set_error(name, str(e))
            raise
        inserted += store.insert_missing(page.items)
        if not page.next:
            store.set_cursor(name, "")
            return inserted
        store.set_cursor(name, page.next)
        cursor = page.next


@dataclass
class MemoryStore:
    rows: dict[int, str] = field(default_factory=dict)
    cursors: dict[str, str] = field(default_factory=dict)
    errors: dict[str, str] = field(default_factory=dict)

    def cursor(self, name: str) -> str | None:
        c = self.cursors.get(name)
        return c or None

    def insert_missing(self, items: list[Item]) -> int:
        n = 0
        for it in items:
            if it.id not in self.rows:
                self.rows[it.id] = it.name
                n += 1
        return n

    def set_cursor(self, name: str, cursor: str) -> None:
        self.cursors[name] = cursor

    def set_error(self, name: str, err: str) -> None:
        self.errors[name] = err


@dataclass
class FakeFetcher:
    pages: dict[str, Page]
    fail_once: str | None = None
    calls: int = 0

    def get(self, url: str) -> Page:
        self.calls += 1
        if self.fail_once == url:
            self.fail_once = None
            raise FetchError("timeout")
        if url not in self.pages:
            raise FetchError("404")
        return self.pages[url]


def _self_check() -> None:
    store = MemoryStore()
    fetcher = FakeFetcher({"p1": Page([Item(1, "a"), Item(2, "b"), Item(3, "c")])})
    assert sync(store, fetcher, "main", "p1") == 3
    assert sync(store, fetcher, "main", "p1") == 0, "resume must not duplicate"

    st2 = MemoryStore(rows={1: "a", 2: "b"})
    st2.set_cursor("main", "p2")
    f2 = FakeFetcher({"p2": Page([Item(1, "a"), Item(2, "b"), Item(3, "c")])})
    assert sync(st2, f2, "main", "p1") == 1

    st3 = MemoryStore()
    f3 = FakeFetcher({"p1": Page([Item(1, "a")])}, fail_once="p1")
    assert sync(st3, f3, "main", "p1") == 1
    assert f3.calls == 2, "one failure is retried exactly once"

    st4 = MemoryStore()
    st4.set_cursor("main", "p1")

    class Dead:
        def get(self, url: str) -> Page:
            raise FetchError("down")

    try:
        sync(st4, Dead(), "main", "p0")
        raise AssertionError("expected down")
    except FetchError as e:
        assert str(e) == "down"
    assert st4.cursors["main"] == "p1", "a failed page must not move the cursor"
    print("ok inserted=3 resume=0 retried=1")


if __name__ == "__main__":
    _self_check()
