# Research Input Log — November 2026

> **What this file is.** A disposition record for two external research inputs merged into the FDD in November 2026. It exists so that a reviewer can see what was adopted, where it landed, and what was rejected — without reading a diff.
>
> **What it is not.** A source of truth. The FDD is. Claims here are recorded *as reported by the input*, not as verified facts; the verification status of each is in FDD §33.

**Inputs**

1. *CIA Frontier Research Addendum (For Review Panel)* — seven 2025–2026 research tracks, two course corrections, five architectural upgrades.
2. *CIA Compiler Engineering Research Report* — compiler architecture practice from V8, Carbon, Zig, GHC, Mesa, Wasmtime, Cranelift, LLVM, QBE, mold.
3. *CIA Design Adjustments, Preserved Strengths & Prompt-Caching Rules* — the designer's reconciliation note: what changes, what stays, and how the cache is protected.
4. *cia-step1-tokenizer-audit* — a standalone Rust harness (one dependency, `tiktoken = "5"`) with a five-task CIA/Rust/Python corpus and four audits: opcode atoms, cross-language totals, A/B syntax variants, and a cache-economics projection.

All three were supplied as prose with citations, and none was reproduced. Spot-checks against arXiv listings and public repositories are recorded in FDD §33.

## Second pass — the design adjustment note

| Item | Disposition |
| :--- | :--- |
| Keep terse opcodes, stop abbreviating domain names | **Already merged** in the first pass (§13.3), and confirmed by the third input. Its concrete figures (−17% input tokens, +67% session cost) were verified against the paper abstract and added to §13.3 |
| Diagnostic codes stay words (`TYPE_MISMATCH`, not `TM`/`E42`) | **Adopted**, §9 preamble |
| "Program skeleton" as a native property of the dossier | **Adopted**, §3.1 — the canonical section order and `#registry` *are* the skeleton |
| Prompt-cache segment ordering (five segments, breakpoint discipline) | **Adopted**, §13.1 |
| Freeze tool schema and sampling settings mid-session | **Adopted**, §13.1 |
| TTL as a deadline the fast local loop must beat | **Adopted**, §13.1 |
| Cache economics as the decisive argument for descriptive names | **Adopted**, §13.3 |
| The six "concrete mechanisms" in §2 of the note | **Already present** in the FDD: registers §3.2/§21, `#why` §3.3, GCD §30.1, trust boundary §7.3/§8.5.1, gates §21 Fix E1–E3, and termination/batching/`cia sim`/`DISPUTE` §30.6, §11, §30.9, §10.2 |
| "3-character opcodes" | **Not adopted as stated.** CIA's opcodes are words (`add`, `net.get`, `json.parse`); the settled rule is *keep the existing spellings*, which §31.3 measured against abbreviating to 2–3 characters |
| Vendor cache constants (minimum prefix 512/1,024 tokens by model name; 10–15% cached reads; TTL by model) | **Not adopted as numbers.** They name specific model versions and change faster than the document does. §13.1 records the *rule* (minimums are per-model facts; measure per deployment) and keeps the placeholder as a placeholder |

## Adopted into the FDD

| Input item | Landed in | What changed |
| :--- | :--- | :--- |
| Semantic density vs. blind abbreviation | §13.3, §13.2 correction, §21 row | The FDD previously said "the design avoids long identifiers". Reversed: structural syntax and opcodes stay terse, names of `F` blocks, `#schema` types and fields are descriptive with no length cap |
| Naming question is genuinely open (Vera is the opposite extreme) | §2.3, §22.6, §32.4 | Turned an assertion into an experiment — the naming ablation — rather than picking a side |
| Termination discipline (`decreases` / `#diverge`) | §30.6, §18.3, §22.7 | New parked language delta with a mandatory opt-out and a retry-cost measurement before it ships by default |
| Contract-lowering audit (no silently dropped checks) | §30.8, §32.7 | New check: every guard/contract is discharged, emitted, or exempted — set comparison, no solver |
| Optional SMT contracts + specification-strength certification | §30.7 | Narrowed to business-consequence blocks in a decidable fragment; non-vacuity, strength-by-mutation and weakness certificates required |
| Static `gate` batching from the call graph | §11 | New `[POLICY, v0.2]` proposal with four constraints (tier purity, capability-upgrade exclusion, per-row denial, conservative failure) |
| DSSE/in-toto envelopes + deterministic Verdict Records | §8.5.1, §21 row | The `RECEIPT` line is reclassified as a display format; the authority moves to a signed envelope; draft status stated explicitly |
| Embedded deterministic simulation (`cia sim --seed`) | §30.9, §14, §20 | New zero-token tool, with the honest limit stated: no races exist to find, because there is no shared mutable state |
| Peer designs (Vera, Quasar, Grenat, Promise, `wys`) | §2.3 | New subsection: what to copy, what to reject, per project |
| Flat CFG SSA over Sea of Nodes | §32.1 | Confirms §3.2; adds an explicit never-Sea-of-Nodes rule for effectful code |
| Checked `u32` handles, hot/cold split, iterative passes, IR lint, dense bitsets, determinism, no subprocess, one IR, rule checking, no query engine | §32.2 | Ten rules, each tied to the production bug that motivates it |
| Backend matrix and "one optimising backend" | §32.3, §4.1 revision, §21 rows | Dev path moves from TinyCC to in-process Cranelift/Winch; release moves from LLVM-first to Cranelift + `mold`/`wild`; LLVM deferred with a stated trigger |
| Streaming checkpoints (Trellis) | §32.5, §14, §20 | `cia check --stream`; benefit framed as cheap-to-build rather than as the cited +13%/+11% |
| Model/compiler division of labour (ACCLAIM) | §32.6 | Bound to the existing acceptance rule in §14.1 — a hot-block rewrite must pass test+mutate+fuzz and beat the benchmark |
| Verify the compiler as the TCB | §32.7 | SMT-checked rewrite rules, three-way differential testing, tied to the §30.8 audit |
| Canonical NaN bit pattern | §28.1 | New semantic row: x86-64, AArch64 and Wasm must agree bit-for-bit, because receipts and `hash` diffs depend on it |

## Rejected, with reasons

| Input item | Why not adopted |
| :--- | :--- |
| vLLM lossless suffix speculative decoding; composable non-prefix KV-cache reuse | Properties of the serving stack, not of the language. "Canonical idioms raise acceptance rates" is unmeasurable today and would hold for any low-entropy format. Recorded in §33 as deferred with a stated trigger: measure acceptance rate on CIA vs. Python dossiers if self-hosting becomes primary |
| Mandatory `requires`/`ensures` on every function (Vera's model) | Correct in principle, unaffordable before the verifier exists; it multiplies the Assembler's failure surface on blocks that need no contract |
| Name-free typed De Bruijn slots (Vera's model) | Directly contradicts §13.3; the two are tested against each other in §22.6 rather than resolved by argument |
| Grammar-constrained decoding as a v0.1 feature | Already parked (§30.1); the input added the *reason* — partial or misaligned constraining measurably degrades output — plus four preconditions now written into §30.1 |
| Quasar's runtime/approval percentages | The only transferable mechanism was approval batching; the numbers come from tool-calling agents, not compiled programs |
| Two-backend architecture (Cranelift for dev, LLVM for release) | Doubles the miscompilation surface and test matrix for an unmeasured quality delta (§32.3) |
| Copy-and-patch and QBE as `ciac` backends | Per-target stencil maintenance; and an external process in the inner loop conflicts with §32.2 rule 7 |
| Salsa-style incremental query engine | No interactive editor exists; per-function content hashing covers the same need without lock contention (§32.2 rule 10) |
| AoS→SoA and field packing as unconditional rewrites | Kept as optimisations, but must be switchable (`--no-layout-opt`) and must not move trap sites or change float bits (§32.4 caveats) |

## Claims whose numbers are the authors'

Recorded here because the FDD does not adopt them: Vera's VeraBench `pass@1` results; Quasar's −16%/−42% runtime and −22%/−52% approval figures; Trellis's +13%/+11%; the compiler-feedback ablation's −75%/−87%; ACCLAIM's 1.25× over `-O3`; mold's 2.4–16.1× over `lld`; the Grenat token comparison (−25% average, +18% on a short task); Arrival's 2.6× specification reduction. Each is cited in the FDD as *reported*, next to the decision it informs.

## Third pass — the tokenizer audit, executed

The harness built by the upstream agent was marked `NOT_YET_EXECUTED`. It was built and run here (`cargo build --release`, then `./target/release/cia-token-audit`), producing `results/audit_report.md` and `results/audit_results.json`. Measured facts, adopted in FDD §31.4 and cited from §13.2, §13.3, §18.2, §22.5 and §1:

| Finding | Value | Where it landed |
| :--- | :--- | :--- |
| Cross-language totals (`o200k_base`) | CIA 5236, Rust 3793, Python 2699 | §31.4, §18.2, §22.5 |
| CIA delta vs Rust / Python | +38.0% / +94.0% (eight-vocab means: +37.1% vs Rust) | §31.4 |
| Tasks won against Rust | 0 of 5 | §31.4, §1 |
| Tokens per non-empty line | CIA 11.6, Rust 7.9, Python 7.5 | §31.4 |
| Core opcode mean | 1.12 tokens (pure control/compute 1.00) | §13.2, §31.4 |
| Worst atoms | `map<str,i64>` 6.12, `res<i64,str>` 5.25, `tainted<str>` 5.00, `arr<i64>` 4.12, `opt<str>` 4.00, `_:unit =` 4.00, `!diverge` 3.38, `llm.call` 3.00 | §31.4 |
| A/B variants applied to the whole corpus | ~209 tokens saved = 4.0% | §31.4 |
| Audit gate verdict | `RETHINK` | §31.4, §1 |

**What was not adopted, and why.**

* **The cache-economics model (audit §4, 52–72% cost reduction).** It is an analytical projection whose result is produced by its assumptions — four full-file re-reads and 1,200 fresh input tokens per turn attributed to Rust. Substituting a fairer assumption shrinks it, and no part of it is a measurement. Recorded in §31.4 as explicitly not evidence.
* **The structural/semantic split (audit §3).** Heuristic token classification, not a tokeniser fact. Cited in §13.3 with that label attached.
* **Automatic syntax changes.** The measured ceiling is 4%, so no v0.1 syntax was changed on the strength of it. The A/B table is recorded in §31.4 as candidates with their deltas, for a decision that also has to weigh familiarity (§15.4) and the cache (§13.1).

**Open, and deliberately left open.** Whether the 38% is a property of the language or of how these five files were authored. The corpus was hand-written against a draft grammar by a model with no compiler, no `cia fix`, and no idiom guide; every `ret` is wrapped in a fresh `ok`/`err` register. §31.4 states this as an upper bound on verbosity rather than resolving it, because resolving it requires a working verifier and a published idiom — that is Phase-1 work, not an argument.
