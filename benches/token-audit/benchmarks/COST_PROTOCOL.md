# Benchmark Cost Protocol (frontier-model, USD per passing task)

> **Purpose.** The static token audit (§31.4 of `docs/FDD.md`) measures one ingredient: output-token floor and prefix size. It cannot price a task. This protocol defines what a *cost* benchmark must record so the number that actually matters — **USD per verified passing task** — is comparable across languages, models and providers.

## 1. The bill

Deployments bill four input buckets separately, and one output bucket:

| Bucket | What it is | Relative price (typical late-2026) |
| :--- | :--- | :--- |
| `fresh_input` | uncached prompt tokens | 1× |
| `cache_write` | tokens written into the prefix cache | 1.25× (some providers 2×) |
| `cache_read` | tokens served from the cache | 0.05–0.15× |
| `output` | emitted tokens | 5× (dominated by hidden reasoning on reasoning models) |
| `reasoning` | where reported separately | 5×, sometimes more |

A task is priced as `sum(tokens_bucket × rate_bucket)` per model, divided by the number of **verified passing** tasks. A failed attempt is billed like any other run, so pass rate is part of the metric, not a filter applied after.

## 2. What must be logged per turn

```json
{"task":"07","lang":"cia","model":"<provider>/<model-id>","turn":3,
 "input":41200,"cache_write":1800,"cache_read":39400,
 "output":640,"reasoning":2210,"tool_calls":2,"verified":false}
```

Rules:

* `input` is the *total* prompt tokens the provider billed, before cache discount.
* `cache_write` and `cache_read` are subsets of `input`, reported separately. If a provider reports only `input` and `cache_read`, record `fresh_input = input − cache_read − cache_write`.
* `verified` is true only on a turn that ends with the oracle passing — not the agent's own claim.
* Never infer these numbers. If the provider does not return them, the run is `UNMEASURED`, not estimated.

## 3. Providers

| Provider | Where the numbers come from | Caveat |
| :--- | :--- | :--- |
| Anthropic | `usage` in `/v1/messages` response (`input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`, `output_tokens`); `/v1/messages/count_tokens` for pre-flight | cache minimum ~1024 tokens on some models |
| OpenAI | `usage.prompt_tokens_details.cached_tokens`, `completion_tokens_details.reasoning_tokens` | reasoning tokens bill as output |
| Google | `usageMetadata` (`promptTokenCount`, `cachedContentTokenCount`, `candidatesTokenCount`, `thoughtsTokenCount`); `countTokens` for pre-flight | thinking tokens reported separately |

Prices are **data, not constants**: they change monthly. Keep them in a dated table (`pricing.json`) with a `source` and `as_of` field per row, and refuse to price a model that has no row (no defaults, no interpolation).

## 3a. Collecting the numbers without an API key

A subscription client is enough. Claude Code reports the same four buckets in its
headless output:

```sh
claude -p "$(cat prompt.txt)" --output-format json
```

That JSON carries `usage.input_tokens`, `usage.cache_creation_input_tokens`,
`usage.cache_read_input_tokens`, `usage.output_tokens` and often
`total_cost_usd`. `tools/trial/run.py` normalizes that shape (or the API's, or
the ledger's own), prices it, runs the produced code, and appends a ledger row:

```sh
python3 tools/trial/run.py run --task 06 --lang rust --model claude-sonnet-5.5
python3 tools/trial/run.py report
```

If a client omits `cache_read_input_tokens`, record it as zero **and say so** in
the row's note: that overstates cost, and a table built on it is an upper bound.

## 4. Three runs per cell, minimum

Per (task × language × model): one pilot run with no cache warm, then two runs from a warm prefix, and report the *median* cost with all three logged. The variance between runs of the same cell is usually larger than the difference between two competent implementations, so a single run is not a result.

## 5. What a CIA win has to look like

Given the measured +38% static tokens (FDD §31.4), CIA cannot win on the first turn's output. It can only win on:

1. **turns_to_verified_pass** — the dominant term. Halving turns roughly halves total cost at fixed context size.
2. **cache_write avoidance** — a language whose patches are append-only never re-writes the prefix.
3. **model tier** — a budget model that passes in CIA where a frontier model was needed elsewhere is a 10–50× swing on the same task.
4. **retry count** — each failed attempt is billed in full.

A result of "+38% per file, 3 turns instead of 6, same pass rate" is a CIA win. A result of "+38% per file, same turns, same pass rate" is a CIA loss. Report the four numbers, not the file size.

## 6. Scope note

The corpus in `benchmarks/01..05` is measured for tokens only. `benchmarks/draft/06..08` define cost-sensitive tasks that are **not yet in the measured set**: they have `spec.md` and `task.cia` and still need faithful Rust and Python ports before a token or cost comparison is fair (`SPEC_EQUIVALENCE.md` applies unchanged).
