# CIA Step 1 — Empirical Tokenizer & Syntax Audit Suite

> **Project:** CIA (*Code d'Intelligence Artificielle* / *Código de Inteligencia Artificial*)  
> **Phase:** Step 1 of 4 — Pre-Compiler Empirical Falsification & BPE Audit  
> **Status:** `READY_TO_RUN` (Benchmark corpus & Rust audit harness complete; live BPE execution `NOT_YET_EXECUTED` until `cargo run --release` is run locally)

---

## 1. Purpose of Step 1

Before writing a single line of the `ciac` parser or verifier, **Step 1 tests CIA's core token-economics hypotheses against real production BPE tokenizers**.

Previous design reviews rightly flagged that claiming *"opcode X is 1 token"* or *"CIA saves Y% tokens vs. Rust"* without measuring real vocabularies is unverified speculation. This workspace provides a **100% offline, deterministic, reproducible Rust benchmark harness** that answers four concrete engineering questions:

1. **Atomic BPE Split Audit:** Which CIA v0.1 opcodes, dotted stdlib names (`net.get`, `arr.push`), type constructors (`res<i64,str>`), headers (`#cap`, `#schema`), register handles (`r0`, `r14`, `r201`), and diagnostic tuples actually tokenize as **1 token** vs. unexpectedly splitting into **2–6 tokens** across frontier model vocabularies?
2. **A/B Syntax Alternatives:** How many tokens are saved (or lost) by concrete syntax alternatives (e.g., `res<i64,str>` vs. `res(i64,str)`, `r0:i64 = ` vs. `r0:i64=`, `net.get` vs. `http_get`)?
3. **5-Task Cross-Language Comparison (CIA vs. Rust vs. Python):** On five realistic, behaviorally equivalent software engineering tasks—with full error handling, validation, and security checks preserved in all three languages—how does CIA v0.1 compare in exact BPE token count across 8 major tokenizers?
4. **Semantic Density & Prompt-Cache Model:** What fraction of CIA tokens carry domain semantics (descriptive function/schema/field names) vs. structural syntax? And when plugged into a parameterized 10-turn iterative session model, how do append-only CIA patches compare against full-file Rust rewrites?

---

## 2. Quick Start

### Prerequisites
- Rust toolchain (`rustc` / `cargo`, MSRV `1.94+` for `tiktoken` v5).
- Internet access **once** for `cargo fetch` to download the `tiktoken = "5"` crate (all 20 vocabularies are embedded inside the crate; execution is 100% offline thereafter).

### Run the Audit
```bash
cargo run --release
```

### Generated Outputs
Running `cargo run --release` prints a concise executive summary to stdout and writes two persistent artifacts inside `results/`:
- `results/audit_report.md` — Complete Markdown report with tables, split-token diagnostics, A/B syntax deltas, and cache-economics projections (ready to share with human reviewers or other LLMs).
- `results/audit_results.json` — Strictly structured machine-readable JSON so downstream AI coding agents can parse exact token counts and split breakdowns programmatically.

---

## 3. Vocabularies Audited & Honest Scope Boundaries

This tool uses the Rust `tiktoken` v5 crate to test **8 representative modern BPE vocabularies**:
- `o200k_base` (OpenAI GPT-4o / GPT-5–5.6 / o-series)
- `cl100k_base` (OpenAI GPT-4 legacy baseline)
- `deepseek_v4` (DeepSeek V4 Pro / Flash)
- `kimi_k3` (Moonshot Kimi K3)
- `glm5` (Zhipu GLM-5 / 5.2)
- `qwen3_5` (Alibaba Qwen 3.5–3.8)
- `llama4` (Meta Llama 4 Scout / Maverick)
- `mistral_v15` (Mistral Tekken v15 / Large 4)

### Important Methodological Caveat
**Anthropic (Claude) and Google (Gemini) do not publish `tiktoken`-compatible offline vocabularies.** Any numbers from `o200k_base` are an *approximation*, not an exact measurement for Claude or Gemini. If exact Claude/Gemini counts are required before freezing v0.1, run a follow-up script against Anthropic's `/v1/messages/count_tokens` and Google's `countTokens` APIs using the exact same `benchmarks/*` files.

---

## 4. Repository Layout

```text
cia-step1-tokenizer-audit/
├── Cargo.toml                         # Single dependency: tiktoken = "5"
├── README.md                          # Master overview (this file)
├── AGENT_HANDOFF.md                   # Structured directive & state ledger for AI coding agents
├── src/
│   └── main.rs                        # Offline 4-part tokenizer & cache-economics audit CLI
├── benchmarks/
│   ├── SPEC_EQUIVALENCE.md            # Apples-to-apples parity rules across CIA / Rust / Python
│   ├── 01_price_drop_poller/          # Concurrent HTTP + SQLite upsert + >=15% drop + webhook
│   │   ├── spec.md
│   │   ├── task.cia
│   │   ├── task.rs
│   │   └── task.py
│   ├── 02_sqlite_invoice_crud/        # Input validation (tainted<T>) + parameterized SQLite CRUD
│   │   ├── spec.md
│   │   ├── task.cia
│   │   ├── task.rs
│   │   └── task.py
│   ├── 03_rbac_auth_guard/            # Cross-tenant IDOR prevention (auth<Role>) + secret<T> safety
│   │   ├── spec.md
│   │   ├── task.cia
│   │   ├── task.rs
│   │   └── task.py
│   ├── 04_http_retry_backoff/         # Bounded retry loop (decreases) + exponential backoff
│   │   ├── spec.md
│   │   ├── task.cia
│   │   ├── task.rs
│   │   └── task.py
│   └── 05_json_filter_aggregate/      # JSON parse + filter + #ext wasm VAT call + safe aggregation
│       ├── spec.md
│       ├── task.cia
│       ├── task.rs
│       └── task.py
└── results/
    └── .gitkeep                       # Populated by `cargo run --release`
```

---

## 5. Step 1 Decision Gate (Pass / Tune / Rethink)

After running `cargo run --release`, evaluate the real data against these explicit gates before proceeding to Step 2/3:

| Outcome | Trigger Condition | Required Action |
| :--- | :--- | :--- |
| **PASS** | CIA uses fewer tokens than Rust on $\ge 4/5$ tasks (and is competitive with Python despite carrying explicit types, `#cap`, and full error handling), AND core opcodes average $\le 1.3$ tokens. | Freeze v0.1 syntax, rename only the worst outlier opcodes, proceed to Step 2 (2k-token Agent Reference) and Step 3 (`v0.1` Rust MVP). |
| **TUNE** | CIA loses to Rust or bloats $>15\%$ purely due to high-frequency syntactic overhead (e.g., `res<T,str>` splitting into 6 tokens or `r0:i64 = ` spacing). | Apply the winning syntax variants from Audit 1B (A/B candidates), update the 5 `.cia` files, and re-run `cargo run --release` to verify improvement. |
| **RETHINK** | Flat explicit-type SSA consistently uses significantly *more* tokens than idiomatic Rust across all 5 tasks even after syntax tuning. | Re-evaluate whether CIA's net win must come primarily from **fewer agent retry turns + zero-token local compute + cache hit rate** (tested in Step 4 Thesis Trial) rather than raw per-file token compactness. |
