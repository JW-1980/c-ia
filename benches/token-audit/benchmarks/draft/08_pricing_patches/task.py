"""Task 08 — Pricing Pipeline. Ported from task.cia.

Base tiering plus the two change requests the benchmark scores: CR1 adds the
`partner` tier, CR2 adds the per-tenant cap.

Acceptance run:  python3 task.py
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True)
class Quote:
    sku: str
    qty: int
    unit: int
    tenant: str


class Rates(Protocol):
    def pct(self, tier: str) -> int | None: ...
    def cap(self, tenant: str) -> int | None: ...


class PricingError(Exception):
    pass


def tier(qty: int) -> str:
    if qty < 10:
        return "small"
    if qty < 100:
        return "bulk"
    return "partner"


def price(q: Quote, rates: Rates) -> int:
    """unit*qty less the tier discount, rounded half-up, capped per tenant.

    Integer arithmetic only: money never sees a float.
    """
    if q.qty <= 0:
        raise PricingError("bad_qty")
    pct = rates.pct(tier(q.qty))
    if pct is None:
        raise PricingError("unknown_tier")
    gross = q.unit * q.qty
    discount = (gross * pct + 50) // 100
    net = gross - discount
    cap = rates.cap(q.tenant)
    if cap is None:
        raise PricingError("missing_tenant_cap")
    return min(net, cap)


@dataclass
class Table:
    pct_by_tier: dict[str, int]
    cap_by_tenant: dict[str, int]

    def pct(self, tier_name: str) -> int | None:
        return self.pct_by_tier.get(tier_name)

    def cap(self, tenant: str) -> int | None:
        return self.cap_by_tenant.get(tenant)


def _table() -> Table:
    return Table(
        pct_by_tier={"small": 0, "bulk": 5, "partner": 10},
        cap_by_tenant={"t1": 100_000},
    )


def _q(qty: int) -> Quote:
    return Quote("S", qty, 100, "t1")


def _self_check() -> None:
    t = _table()
    assert price(_q(100), t) == 9000, "CR1: partner tier 10% off"
    assert price(_q(10), t) == 950, "bulk unchanged"
    assert price(_q(9), t) == 900, "small unchanged"

    capped = Table(dict(t.pct_by_tier), {"t1": 5000})
    assert price(_q(100), capped) == 5000, "CR2: tenant cap"

    for bad, want in [
        (lambda: price(_q(0), t), "bad_qty"),
        (lambda: price(_q(10), Table(dict(t.pct_by_tier), {})), "missing_tenant_cap"),
        (lambda: price(_q(10), Table({}, dict(t.cap_by_tenant))), "unknown_tier"),
    ]:
        try:
            bad()
            raise AssertionError(f"expected {want}")
        except PricingError as e:
            assert str(e) == want, (str(e), want)

    # round half up: 30 cents with 5% is 1.5 -> 2, so 28 remains.
    assert price(Quote("S", 10, 3, "t1"), t) == 28
    print("ok partner=9000 capped=5000")


if __name__ == "__main__":
    _self_check()
