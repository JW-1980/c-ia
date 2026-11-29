# Benchmark Behavioral Equivalence & Fairness Standard

To ensure the CIA vs. Rust vs. Python tokenizer audit produces **scientifically honest, non-rigged data**, every task in `benchmarks/01..05` follows strict parity rules:

## 1. Apples-to-Apples Rules
1. **Identical functional requirements:** All three languages (`task.cia`, `task.rs`, `task.py`) implement the exact same data structures, error paths, edge-case checks, security checks, and unit/acceptance test assertions specified in that folder's `spec.md`.
2. **No artificial padding in Rust or Python:**
   - Rust code uses clean, idiomatic modern Rust (`serde`, `reqwest::blocking` / `tokio`, `rusqlite`, `?` operator, `Result<T, String>`) with minimal imports and concise structs—no redundant docstrings or bloated trait hierarchies.
   - Python code uses clean, idiomatic typed Python 3.12+ (`dataclasses`, `httpx`, `sqlite3`, explicit `Result`/exceptions)—no verbose docstrings or enterprise wrappers.
3. **No artificial shortcuts in CIA:**
   - CIA code preserves **full descriptive semantic names** (e.g., `poll_store_prices`, `create_verified_invoice`, `authorize_invoice_read`), explicit type annotations on every register, explicit `#cap` headers, explicit `#why` intent lines, `decreases` loop bounds, and `T`-block tests.
   - CIA code does NOT omit `try` / `need` error branches or validation steps.
4. **Fair test inclusion:** Every file includes one equivalent verification test at the bottom covering both the primary happy path and a critical negative/security/error path.
5. **Known asymmetry noted transparently:**
   - Rust and Python files rely on external crates/packages (`serde`, `reqwest`, `rusqlite`, `httpx`) whose dependency manifests (`Cargo.toml` / `pyproject.toml`) are **excluded** from the token count—giving Rust and Python a slight *favorable* handicap.
   - CIA carries its `#cap` capability manifest, `#ext` bindings, and `#authority` declarations *inline* inside the file—meaning CIA pays those tokens inside the measured file while Rust/Python do not enforce them at all.

## 2. Task Portfolio Overview

| ID | Task | Domain Pattern Tested | Key CIA Features Exercised |
| :--- | :--- | :--- | :--- |
| `01` | `price_drop_poller` | Concurrent I/O + SQLite state + threshold alert + partial failure | `spawn`/`join`, `net.get`, `net.post`, `db.query`, `db.exec`, `json.parse`, `emit`, `gate` |
| `02` | `sqlite_invoice_crud` | Input sanitization + parameterized SQL CRUD + state transitions | `tainted<T>`, `validate`, `db.query`, `db.exec`, `res<T,E>`, `opt<T>` (`need`) |
| `03` | `rbac_auth_guard` | Multi-tenant IDOR/BOLA prevention + secret leak prevention | `#authority`, `auth<Role>`, `secret<str>`, compile-time access proof |
| `04` | `http_retry_backoff` | Bounded retry loop + exponential backoff + 4xx vs 5xx/429 handling | `decreases` termination bound, block-parameter loops (`@retry`), `net.get`, `sys.sleep` |
| `05` | `json_filter_aggregate` | Parsing + filtering + external Wasm library call + checked math | `#ext wasm`, `ext.call`, `arr.get`, `field`, pure loop aggregation |
