# Task 06 — Cost Ledger
*Author: CIA design agent (this assistant). The only task in the corpus whose subject is the benchmark's own metric.*

## Requirements

* Given a batch of usage rows and a price table, compute **USD per verified passing task** per model.
* A usage row: `model:str`, `input:i64`, `cache_write:i64`, `cache_read:i64`, `output:i64`, `verified:bool`.
* A price row: `model:str`, `input:i64`, `cache_write:i64`, `cache_read:i64`, `output:i64`, in **micro-USD per million tokens** (so `$2.00/Mtok` is `2000000`). Money is integer arithmetic only — no `f64`.
* `cost_usage(usage, price) -> res<i64,str>`: rejects a usage row whose buckets are negative or whose `cache_read + cache_write` exceeds `input`; otherwise returns micro-USD, truncated.
* `cost_batch(usages, prices) -> res<arr<i64>,str>`: one cost per usage row, **in input order**. A usage row with no matching price row is an error, never a zero — an unpriced model must not silently look free.
* `cost_per_pass(usages, prices) -> res<i64,str>`: total micro-USD over the batch divided by the count of rows with `verified == true`. Zero passing rows is an error, not a division by zero trap.
* Acceptance test: two rows at `1000` input / `0` cache / `500` output with `$2/Mtok` and `$10/Mtok` prices cost `7000` micro-USD each ($0.007); one verified row out of two ⇒ `14000` micro-USD ($0.014) per pass.

## Why this task is in a cost benchmark

It prices the other tasks. It also exercises the pattern every measurement pipeline needs — join by key, integer money, explicit failure for an unpriceable input — in a language with `res<T,E>`, `opt<T>` and no exceptions, which is exactly where Rust and Python implementations diverge most in verbosity.
