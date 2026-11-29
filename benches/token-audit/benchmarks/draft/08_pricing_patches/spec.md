# Task 08 — Pricing Pipeline with Follow-Up Change Requests
*Author: model "B" (delegated), repaired for SSA and grammar consistency by the design agent. Kept close to the original design.*

## Requirements (base)

* `price(Quote, auth<Agent>) -> res<i64,str>` in a single dossier. Money is integer cents only — no `f64`.
* Tiers by quantity: `small` (`qty < 10`), `bulk` (`10 <= qty < 100`), `partner` (`qty >= 100`). The discount percentage comes from `rate_by_tier` in `rates.sqlite`.
* Discount = `pct` of gross, rounded half-up to a whole cent: `discount = (gross * pct + 50) / 100`.
* `qty <= 0` returns `err`. An unknown tier or a missing rate row returns `err`. The quote is `gate`d before it is priced and `emit`ted before it is returned.
* Only `#cap db` may be declared for this task; no `net`.

## Change requests

* **CR1 — new tier.** Add `partner` for `qty >= 100` with its own `rate_by_tier` row. `small` and `bulk` behaviour must remain byte-identical.
* **CR2 — per-tenant cap.** `Quote` gains `tenant:str`; the result becomes `min(total, tenant_cap(tenant))`. A missing cap row is `err`, not an uncapped price.

## Scoring

Pass requires the base tests plus the CR1 and CR2 tests. Cost is total USD across all three turns divided by passing tasks.

## Patch cost (from the authoring model)

* **CR1:** CIA — 3 lines added, 1 replaced (`br` gains a third arm plus one `db.query`); no schema change, no new import, no call-site change. Rust — enum variant, match arm, default handling, `Display` and 3 tests across ~5 files. Python — ~15 lines across 3 files.
* **CR2:** CIA — schema field plus 5 lines and one branch; return type reused, so zero call sites change. Rust — struct field, row type, migration, either a new parameter or a context object on every call site, new error variant, ~4 tests. Python — signature change plus 3–6 callers plus tests.

## Cost hypothesis

At ~$3/M input and ~$15/M output, a Rust solve of the base task costs roughly $0.019 and a CIA solve roughly $0.026 (given the measured +38%). But each follow-up costs ~$0.004 in CIA against ~$0.03 in Rust, because Rust forces whole-file rewrites, import and test churn. Three turns then land near $0.034 vs $0.08 — a ~2.3× advantage at equal pass rate, breaking even only if CIA's pass rate is below ~0.45× Rust's. If the smaller patch also cuts retries from 1.6 to 1.3 attempts, the margin widens.
