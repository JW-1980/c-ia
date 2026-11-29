# Task 05 — JSON Order Filtering & External VAT Aggregation

## Requirements
1. Parse an untrusted JSON string into a list of `OrderLine(amount_cents: i64, currency: str, country: str)`.
2. Reject any line with `amount_cents < 0` with `"negative_amount"`.
3. Filter to lines matching `target_currency` where `amount_cents >= min_cents`.
4. For each matching line, invoke an external VAT helper `calc_vat_inclusive(amount_cents, country) -> i64` and accumulate the sum safely (returning `"overflow"` on integer overflow in Rust/CIA).
5. Include a test with mixed currencies and amounts verifying exact filtered VAT-inclusive total and rejection of negative amounts.
