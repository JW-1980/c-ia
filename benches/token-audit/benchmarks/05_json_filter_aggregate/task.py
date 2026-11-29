from dataclasses import dataclass
import json
from typing import Callable


@dataclass(frozen=True)
class OrderLine:
    amount_cents: int
    currency: str
    country: str


def aggregate_taxed_orders(
    raw_json: str,
    target_currency: str,
    min_cents: int,
    calc_vat_inclusive: Callable[[int, str], int],
) -> int:
    raw = json.loads(raw_json)
    lines = [
        OrderLine(
            amount_cents=int(x["amount_cents"]),
            currency=str(x["currency"]),
            country=str(x["country"]),
        )
        for x in raw
    ]
    total = 0
    for line in lines:
        if line.amount_cents < 0:
            raise ValueError("negative_amount")
        if line.currency == target_currency and line.amount_cents >= min_cents:
            total += calc_vat_inclusive(line.amount_cents, line.country)
    return total


def test_verify_order_aggregation_and_negative_guard() -> None:
    mock_vat = lambda amt, _country: amt + (amt * 21) // 100
    payload = '[{"amount_cents":1000,"currency":"EUR","country":"NL"},{"amount_cents":200,"currency":"EUR","country":"NL"},{"amount_cents":1500,"currency":"USD","country":"US"}]'
    assert aggregate_taxed_orders(payload, "EUR", 500, mock_vat) == 1210

    neg = '[{"amount_cents":-5,"currency":"EUR","country":"NL"}]'
    try:
        aggregate_taxed_orders(neg, "EUR", 500, mock_vat)
        assert False, "expected ValueError"
    except ValueError as exc:
        assert str(exc) == "negative_amount"
