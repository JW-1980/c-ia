"""Task 06 — Cost Ledger. Ported from task.cia.

Money is integer micro-USD; tokens are int. No float anywhere: a measurement
pipeline has to be exactly reproducible.

Run as the acceptance check:  python3 task.py
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Usage:
    model: str
    input: int
    cache_write: int
    cache_read: int
    output: int
    verified: bool


@dataclass(frozen=True)
class Price:
    model: str
    input: int
    cache_write: int
    cache_read: int
    output: int


class LedgerError(Exception):
    """The three ways pricing can fail; the CIA version returns res<T,str>."""


def cost_usage(usage: Usage, price: Price) -> int:
    """Price one usage row in micro-USD, rejecting impossible token buckets."""
    if usage.cache_write + usage.cache_read > usage.input:
        raise LedgerError("bad_usage")
    if min(usage.input, usage.output, usage.cache_write, usage.cache_read) < 0:
        raise LedgerError("bad_usage")
    micros = (
        usage.input * price.input
        + usage.cache_write * price.cache_write
        + usage.cache_read * price.cache_read
        + usage.output * price.output
    )
    return micros // 1_000_000


def find_price(prices: list[Price], model: str) -> Price | None:
    """A missing price row is unpriceable, never free."""
    return next((p for p in prices if p.model == model), None)


def cost_batch(usages: list[Usage], prices: list[Price]) -> list[int]:
    out = []
    for u in usages:
        p = find_price(prices, u.model)
        if p is None:
            raise LedgerError("unpriced_model")
        out.append(cost_usage(u, p))
    return out


def cost_per_pass(usages: list[Usage], prices: list[Price]) -> int:
    """Total micro-USD divided by verified passes; no passes is an error."""
    total = sum(cost_batch(usages, prices))
    passes = sum(1 for u in usages if u.verified)
    if passes == 0:
        raise LedgerError("no_passing_tasks")
    return total // passes


PRICE_M = Price("m", 2_000_000, 2_500_000, 100_000, 10_000_000)


def _self_check() -> None:
    row = Usage("m", 1000, 0, 0, 500, True)
    assert cost_usage(row, PRICE_M) == 7000
    assert cost_per_pass([row, Usage("m", 1000, 0, 0, 500, False)], [PRICE_M]) == 14_000
    try:
        cost_usage(Usage("m", 1000, 0, 4000, 500, True), PRICE_M)
        raise AssertionError("expected bad_usage")
    except LedgerError as e:
        assert str(e) == "bad_usage"
    try:
        cost_batch([Usage("other", 1, 0, 0, 1, True)], [PRICE_M])
        raise AssertionError("expected unpriced_model")
    except LedgerError as e:
        assert str(e) == "unpriced_model"
    try:
        cost_per_pass([Usage("m", 1, 0, 0, 1, False)], [PRICE_M])
        raise AssertionError("expected no_passing_tasks")
    except LedgerError as e:
        assert str(e) == "no_passing_tasks"
    print("ok cost_usage=7000 cost_per_pass=14000")


if __name__ == "__main__":
    _self_check()
