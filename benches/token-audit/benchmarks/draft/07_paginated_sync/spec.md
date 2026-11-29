# Task 07 — Resumable Paginated Sync
*Author: model "A" (delegated), repaired for grammar/SSA consistency by the design agent. Kept close to the original design.*

## Requirements

* Page contract: `{items:[{id,name}], next:<url or empty string>}`. An empty `next` ends the run.
* Read the stored cursor for sync name `r0`; if there is none, start from the seed URL `r1`.
* Upsert each page by primary key (`INSERT OR IGNORE`) so a resumed run inserts zero duplicates.
* Duplicates for a page = `len(items)` − rows written; emit that count.
* Persist the new cursor **before** fetching the next page, so a crash re-fetches at most one page.
* A `net.get` failure sleeps 300 ms and retries the same URL once. A second failure records `last_error`, leaves the cursor untouched, and returns `err` — no partial page is ever written.
* Return the total number of newly inserted rows. Clear the cursor when the run completes.
* Schema exists before the run: `items(id PK, name)`, `sync_state(name PK, cursor, last_error)`.
* Acceptance test: an empty final page inserts nothing and returns `Ok(0)`, and re-running with the cursor cleared is also `Ok(0)` — the loop and cursor path, not the row-count path. *(Reason: record-carrying fixtures need arrays of schemas, which the draft `#mock` grammar cannot express yet. `inserted = len(items) - rows_written` is exercised by the Rust and Python ports, which use real in-memory stores.)*

## Retry traps (from the authoring model)

1. `try` vs `need` arity — `try r1 @retry` requires a one-`str` target while `need r3 @fresh` requires a zero-param target. Mixing them costs a full regeneration.
2. Register scope across blocks — `@page`'s block params do not exist in `@broken`, so progress cannot be read on the error path. The fix (re-read state from the DB) is a structural decision an agent usually discovers on its second attempt.
3. Loop-carried state must be a block parameter, and the cursor update must happen before the `jmp`, not after the page loop.

## Cost hypothesis

Loads *retries* and *turns*, not file size: a single arity or SSA mistake re-emits most of the file, and each re-emit is a fresh output block plus a cache write. In USD terms a CIA win here looks like **3 turns instead of 5 with the same pass rate**, not like fewer tokens per file.
