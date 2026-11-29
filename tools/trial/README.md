# Running the cost trial on Claude (subscription, no API key)

The harness never calls an API and never reads a key. It runs a **command-line agent** you already have logged in, parses the JSON that command prints, and prices the token counts in it.

## 1. One-time check

```sh
claude --version
claude -p "say ok" --output-format json
```

That second command must print one JSON object containing `"usage"`. If your build does not support `--output-format json`, use `--output-format stream-json` and pipe through `jq -s '.[-1]'`; the harness only needs one final object.

Sanity-check the harness itself:

```sh
python3 tools/trial/run.py selftest      # arithmetic, shapes, aggregation
```

## 1a. Or with an Anthropic API key

The key never enters the chat and never enters the repository. Put it in a file
and lock it down:

```sh
umask 077 && printf '%s' 'sk-ant-...' > ~/.anthropic_key
chmod 600 ~/.anthropic_key
```

The harness reads, in order: `--key-file <path>`, then `ANTHROPIC_API_KEY` in
the environment, then `~/.anthropic_key`. A file is the reliable route here,
because each harness command runs in a fresh process and does not inherit an
`export` from an earlier one.

Check the request without spending anything:

```sh
python3 tools/trial/run.py run --task 06 --lang rust \
  --model claude-sonnet-5.5 --api-model claude-sonnet-4-5 --runner anthropic --dry-run
```

Then run the real trial, with a spend cap:

```sh
python3 tools/trial/run.py run --task 06 --lang rust \
  --model claude-sonnet-5.5 --api-model claude-sonnet-4-5 \
  --runner anthropic --turns 3 --max-usd 2.00
```

Notes that matter for the numbers:

* `--model` is the **pricing** row; `--api-model` is the **API id**. They differ
  because vendors rename models faster than they change prices.
* The stable part of the prompt (spec + language instruction) is sent with
  `cache_control: ephemeral`, so turn 2 of the same task reports
  `cache_read_input_tokens` rather than fresh input. Without that, the API would
  bill every turn at full input rate and every comparison would be wrong.
* `--max-usd` stops the session once that much has been spent, even if the task
  has not passed. The row is still recorded, so a budget stop shows up as a
  failed run rather than a silent gap.

## 2. Run a task

```sh
python3 tools/trial/run.py run --task 06 --lang rust   --model claude-sonnet-5.5
python3 tools/trial/run.py run --task 06 --lang python --model claude-sonnet-5.5
python3 tools/trial/run.py run --task 06 --lang cia    --model claude-sonnet-5.5
```

What happens:

1. The prompt is the task's `spec.md` plus a one-paragraph language instruction.
2. The agent runs once. Its JSON is parsed into four buckets: `input`, `cache_write`, `cache_read`, `output`.
3. The answer's first fenced block is written to `.trial/<task>/<lang>/`.
4. **Verification executes the result**: `rustc task.rs && ./prog`, `python3 task.py`, or `cia check task.cia` for CIA.
5. A row is appended to `.trial/ledger.jsonl` with the buckets, whether it verified, and the cost.

The agent command is configurable when you want a different client or model flag:

```sh
TRIAL_AGENT_CMD='claude -p "$(cat PROMPT_FILE)" --output-format json --model sonnet' \
  python3 tools/trial/run.py run --task 07 --lang rust --model claude-sonnet-5.5
```

## 3. Price a run you already have

If you ran the agent yourself and saved its JSON, skip the call entirely:

```sh
python3 tools/trial/run.py run --task 08 --lang rust --model claude-opus-5.5 --usage-json saved.json
```

This is also how the repo's own smoke test works: `.trial/tmp/*.json` holds recorded shapes, so the pipeline is testable without spending a token.

## 4. Report

```sh
python3 tools/trial/run.py report
```

Prints USD per verified passing task per (task, language, model), writes `results/cost_report.md`, and shows the only comparison that matters: same task, same model, different languages.

## Rules the harness enforces

* **Unpriced model ⇒ refusal.** No default rate, no interpolation. Add a row to [`pricing.json`](pricing.json) with `as_of` and `source` first. The shipped rows are marked `"verify": true` because vendor prices move.
* **Impossible buckets ⇒ rejection.** `cache_read + cache_write > input` is an error, not a silently cheaper run.
* **Failed verification is recorded, not hidden.** A failed attempt still bills, and it counts against the pass rate in the denominator.
* **CIA is never claimed as verified.** There is no interpreter yet, so a CIA run that passes `cia check` is recorded as `verified=false, note="check_only"`. It is a useful token measurement; it is not a passing task.

## What three runs look like

One pilot run, then two warm-prefix runs, per cell — `COST_PROTOCOL.md` §4. Variance between runs of the same cell is usually larger than the difference between two competent implementations, so a single run is an anecdote.

## Honest limits

* A subscription client may not report cache buckets exactly like the API. If `cache_read` is absent, the run is priced with `cache_read = 0`, which **overstates** cost. Check one run by hand against the provider's own dashboard before trusting the table.
* This measures one agent loop with one prompt. It does not measure retries across turns, which is lever 2 in FDD §34 and the larger half of the bill.
