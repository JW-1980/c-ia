# Task 03 — Multi-Tenant RBAC Auth Guard (IDOR/BOLA & Secret Hygiene)

## Requirements
1. Authenticate a bearer token against the runtime signing secret (`AUTH_HMAC_KEY`), never logging or returning the secret.
2. Parse verified session claims `(user_id: str, tenant_id: str, role: str)` and mint an authorization proof for `"USER"` or `"ADMIN"`.
3. Authorize reading an invoice `(invoice_id: i64)`:
   - Fetch the invoice including its `tenant_id`.
   - Allow access ONLY if `session.role == "ADMIN"` OR `session.tenant_id == invoice.tenant_id`.
   - Otherwise return `"forbidden"` (blocking cross-tenant IDOR/BOLA).
4. Include a security test confirming a `"USER"` from `tenant_a` is denied access to `tenant_b`'s invoice, while `"ADMIN"` or same-tenant `"USER"` succeeds.
