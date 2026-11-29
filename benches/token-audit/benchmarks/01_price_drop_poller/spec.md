# Task 01 — PriceDrop Poller

## Requirements
1. Fetch JSON price feeds concurrently from two store endpoints (`store-a.example` and `store-b.example`).
2. If one store fails or times out, do NOT abort the entire run: emit a structured warning and continue processing the healthy store. If *both* fail, return an error.
3. For each item `(sku: str, price_cents: i64)`:
   - Query the last recorded `price_cents` from local SQLite (`prices.sqlite`).
   - Upsert the new `price_cents` into `prices`.
   - If a previous price exists, `previous_price > 0`, and the new price is at least 15% lower (`new_price * 100 <= previous_price * 85`) AND differs from the last alerted price (deduplication), POST a JSON alert to `hooks.example/alerts` and record `last_alerted_cents`.
4. Return the count of alerts successfully dispatched.
5. Include a test verifying >=15% drop triggers 1 alert and a <15% drop triggers 0 alerts.
