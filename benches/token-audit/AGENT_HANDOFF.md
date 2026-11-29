# AGENT_HANDOFF.md — Autonomous AI Coding Agent Context & Operating Contract

> **Audience:** Autonomous AI coding agents (Claude Code, Jules, DeepSeek, Kimi, GLM, etc.) picking up this repository.  
> **Read this file completely before modifying any code, benchmark, or specification.**

---

## 1. What CIA Is (Concise Architectural Context)

**CIA** (*Code d'Intelligence Artificielle*) is an experimental, **agent-native, AOT-compiled programming language** designed to optimize for:
1. **LLM reasoning reliability and token economics** (including model-tier equalization so weaker/cheaper models code nearly as reliably as frontier models).
2. **High prompt-cache hit rates** via canonical header ordering, immutable non-sequential SSA register handles (`r0`, `r14`, `r201` — gaps allowed, never renumbered), and append-only patching.
3. **Zero-token local verification** (`cia check`, `cia test`, `cia fuzz`, `cia sim`) pushing mechanical checks out of the LLM context window into sub-millisecond local CPU execution.
4. **Enforced capability & information-flow security** (`#cap`, `tainted<T>`, `secret<T>`, `auth<Role>`) backed by an **out-of-band OS/WASI trust boundary** (never trusting agent-side CLI flags or plaintext receipts).

### Core Syntax Principles Locked for Step 1 Audit
- **Flat CFG SSA with Block Parameters:** No OOP, no classes, no exceptions (`try`/`catch`), no `null`, no type inference, no `for`/`while` loops, no infix operator precedence.
- **Explicit Types Everywhere:** Every register assignment has the exact shape `Target:Type = OpExpr` (or `_:unit = OpExpr` for pure side effects).
- **Semantic Density Rule (Critical — Based on `arXiv:2604.07502`):**
  - Compress **structural syntax and opcodes** ruthlessly (`add`, `br`, `jmp`, `ret`, `try`, `need`, `len`).
  - **NEVER abbreviate semantic domain identifiers** (`F` function names, `#schema` names, field names, or diagnostic error codes like `TYPE_MISMATCH`). Keep optional single-line `#why "..."` directives on `F`-blocks.
- **Canonical Top-to-Bottom Section Order (Cache Alignment):**
  `#cap` -> `#authority` (optional) -> `#ext` -> `#schema` -> `F` -> `M` -> `T`
- **No Naive GCD in v0.1:** Grammar-Constrained Decoding is deferred until a sound and complete type-aware constrainer exists (`arXiv:2606.21619`, `arXiv:2606.11817`).

---

## 2. Explicit Roadmap & Current Status Ledger

| Step | Scope | Status | Artifact / Location |
| :--- | :--- | :--- | :--- |
| **Step 0** | Architecture Specs, Compiler Research (`ciac`), Multi-Model Adversarial Review & Frontier Research Addendum | `COMPLETED` (external docs awaiting final v6 merge) | Master Spec v5, Compiler Engineering Report, Frontier Research Addendum |
| **Step 1A** | Build 5-task cross-language benchmark corpus (`CIA` / `Rust` / `Python`) + Rust `tiktoken` v5 audit harness | `COMPLETED` | This repository (`src/main.rs`, `benchmarks/01..05`) |
| **Step 1B** | Execute `cargo run --release` on local host & generate real BPE token measurements | `NOT_YET_EXECUTED` | Will populate `results/audit_report.md` and `results/audit_results.json` |
| **Step 1C** | Analyze split-token outliers & A/B candidates; propose data-backed v0.1 syntax refinements (if warranted) | `BLOCKED_ON_1B` | Requires real data from `results/audit_results.json` |
| **Step 2** | Split merged v6 spec into: (a) ~2,000-token **v0.1 Agent Reference** (for cached prompt prefix) and (b) **Architecture & Post-MVP Roadmap** | `PENDING` | Awaits Step 1C + review panel's merged spec |
| **Step 3** | Build razor-thin `v0.1` Rust MVP (`cia-ir`, `cia-syntax`, `cia-verify`, minimal `cia-exec` test runner, 20 valid + 20 broken golden fixtures) | `PENDING` | Strictly NO Cranelift, Wasmtime, SSP UI, mutation engine, or GCD yet |
| **Step 4** | Head-to-head **Thesis Trial** (frontier model + weak/budget model coding the 5–10 tasks in CIA vs. Rust, measuring total tokens-to-green & retries) | `PENDING` | Final go/no-go gate before building v0.2 Wasmtime + off-host DSSE trust boundary |

---

## 3. Strict Engineering & Anti-Cheating Rules for Agents Working Here

1. **NEVER fabricate or estimate BPE token counts.** If you have not executed `cargo run --release` in the current session and read stdout/`results/audit_results.json`, report BPE metrics as `NOT_YET_EXECUTED` / `UNKNOWN`.
2. **NEVER rig the benchmarks.** All three implementations (`task.cia`, `task.rs`, `task.py`) in every task folder MUST satisfy every requirement in that task's `spec.md` and `benchmarks/SPEC_EQUIVALENCE.md`:
   - Do **not** pad Rust or Python with unnecessary comments, unused imports, or artificial enterprise boilerplate.
   - Do **not** strip error handling, input validation, authorization checks, or bounded loop logic out of CIA to make CIA artificially shorter.
   - All `.cia` files are currently hand-authored against the **draft v0.1 grammar** (no `ciac` parser exists yet). Do NOT claim they have been compiled or type-checked by `ciac`.
3. **Preserve scope discipline.** Do NOT start building `cia-syntax` or `cia-verify` inside this benchmark crate. Keep `cia-token-audit` strictly a measurement tool.
4. **Clearly separate measured data from modeled projections.** Audit 1, 2, and 3 produce **exact measured facts**. Audit 4 (10-turn cache economics) is a **parameterized analytical model**—always keep its assumptions explicitly labeled.

---

## 4. Actionable Instructions for the Next Agent Session

When you open this repository on a machine with Rust installed:

1. **Verify toolchain & build:**
   ```bash
   rustc --version
   cargo run --release
   ```
   *(If `tiktoken` API changes in a future minor release, check `docs.rs/tiktoken` and fix cleanly without removing any of the 4 audits.)*
2. **Inspect `results/audit_report.md` and `results/audit_results.json`:**
   - List every CIA core opcode or type constructor that splits into `>= 2` tokens across `>= 4` of the 8 encodings.
   - Compare every A/B syntax pair in Audit 1B (e.g., `res<T,E>` vs. `res(T,E)` vs. `T!E`; `net.get` vs. `http_get`; `r0:i64 = ` vs. `r0:i64=`).
   - Compare total token counts for CIA vs. Rust vs. Python across all 5 tasks and note whether CIA meets the Step 1 Decision Gate in `README.md`.
3. **Produce a concrete Syntax Tuning Proposal (`results/SYNTAX_PROPOSAL.md`)** citing exact token deltas from `results/audit_results.json`. Do NOT edit the `.cia` syntax silently without human approval—present the measured trade-offs (token savings vs. LLM pre-training familiarity and semantic density).
4. **Optional Enhancement (if API keys are available):** Add a standalone script `scripts/count_claude_gemini.py` (never modifying `src/main.rs`) to also collect exact official token counts for Anthropic Claude and Google Gemini using the exact same `benchmarks/` files.
