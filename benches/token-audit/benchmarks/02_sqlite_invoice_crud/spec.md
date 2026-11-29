# Task 02 — SQLite Invoice CRUD with Input Validation

## Requirements
1. Create an invoice from untrusted external inputs `(raw_customer_id: str, amount_cents: i64, raw_currency: str)`:
   - Validate `customer_id` matches `^[A-Z0-9_-]{3,32}$`.
   - Validate `currency` is strictly `"EUR"` or `"USD"`.
   - Validate `amount_cents > 0`.
   - Insert into `invoices(customer_id, amount_cents, currency, status)` with status `"OPEN"` using parameterized SQL and return the new `Invoice`.
2. Mark an existing invoice as `"PAID"` by `invoice_id`:
   - Fetch the invoice; return `"not_found"` if absent.
   - Return `"already_paid"` if status is already `"PAID"`.
   - Update status to `"PAID"` and return the updated `Invoice`.
3. Include a test verifying invalid currency fails validation and valid create -> mark_paid succeeds.
