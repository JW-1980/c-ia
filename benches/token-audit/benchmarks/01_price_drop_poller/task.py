from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
import json
import logging
import sqlite3
from typing import Callable
import httpx

logger = logging.getLogger(__name__)


@dataclass(frozen=True)
class PriceItem:
    sku: str
    price_cents: int


def fetch_store_feed(url: str) -> list[PriceItem]:
    resp = httpx.get(url, timeout=10.0)
    resp.raise_for_status()
    raw = resp.json()
    return [PriceItem(sku=str(x["sku"]), price_cents=int(x["price_cents"])) for x in raw]


def process_price_item(
    conn: sqlite3.Connection,
    item: PriceItem,
    webhook_url: str,
    post_alert: Callable[[str, str], None],
) -> int:
    row = conn.execute(
        "SELECT price_cents, last_alerted_cents FROM prices WHERE sku = ?",
        (item.sku,),
    ).fetchone()

    if row is None:
        conn.execute(
            "INSERT INTO prices(sku, price_cents, last_alerted_cents) VALUES(?, ?, -1)",
            (item.sku, item.price_cents),
        )
        conn.commit()
        return 0

    prev_price, last_alerted = int(row[0]), int(row[1])
    dropped = (
        prev_price > 0
        and item.price_cents * 100 <= prev_price * 85
        and item.price_cents != last_alerted
    )
    if dropped:
        payload = json.dumps(
            {"sku": item.sku, "old_cents": prev_price, "new_cents": item.price_cents}
        )
        post_alert(webhook_url, payload)
        conn.execute(
            "UPDATE prices SET price_cents = ?, last_alerted_cents = ? WHERE sku = ?",
            (item.price_cents, item.price_cents, item.sku),
        )
        conn.commit()
        return 1

    conn.execute(
        "UPDATE prices SET price_cents = ? WHERE sku = ?",
        (item.price_cents, item.sku),
    )
    conn.commit()
    return 0


def poll_price_drops(
    conn: sqlite3.Connection, store_a: str, store_b: str, webhook_url: str
) -> int:
    def post(url: str, body: str) -> None:
        r = httpx.post(url, content=body, timeout=10.0)
        r.raise_for_status()

    with ThreadPoolExecutor(max_workers=2) as pool:
        fut_a = pool.submit(fetch_store_feed, store_a)
        fut_b = pool.submit(fetch_store_feed, store_b)

        alerts = 0
        ok_stores = 0
        for name, fut in (("store_a", fut_a), ("store_b", fut_b)):
            try:
                items = fut.result()
                ok_stores += 1
                for item in items:
                    alerts += process_price_item(conn, item, webhook_url, post)
            except Exception as exc:
                logger.warning("%s failed: %s", name, exc)

    if ok_stores == 0:
        raise RuntimeError("all_store_feeds_failed")
    return alerts


def test_verify_price_drop_threshold() -> None:
    conn = sqlite3.connect(":memory:")
    conn.execute(
        "CREATE TABLE prices(sku TEXT PRIMARY KEY, price_cents INTEGER, last_alerted_cents INTEGER)"
    )
    conn.execute("INSERT INTO prices VALUES('SKU1', 1000, -1), ('SKU2', 1000, -1)")
    assert process_price_item(conn, PriceItem("SKU1", 850), "https://hooks.example/alerts", lambda u, b: None) == 1
    assert process_price_item(conn, PriceItem("SKU2", 900), "https://hooks.example/alerts", lambda u, b: None) == 0
