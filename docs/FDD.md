# CIA — Functional Design Document

> **Status: design plus a scaffold.** There is no `cia` binary. `crates/` contains a Rust workspace (§27) in which the lexer, AST, and diagnostic types exist and every other component — parser, verifier passes, interpreter, codegen — is a stub. Everything below is a target specification unless §27.7 says otherwise.
>
> **How to read the labels.** **[ENFORCED]** — rejected mechanically by the compiler, verifier, or runtime. **[POLICY]** — depends on the agent choosing to comply; auditable after the fact, not prevented. **[OS]** — enforced only if the deployment puts the trust root outside the agent's write boundary (§7.3). Every number (token counts, latencies, cache discounts, coverage thresholds) is a **design hypothesis**, not a measurement, until the benchmark in §22 has been run.
>
> **For a cold-start coding agent:** read §3 (how to write a file), §16 (the grammar, opcode table, and worked example), and §22 (what to build first). Everything else explains *why* and *what not to build yet*.

CIA (`.cia`) is a compiled programming language and execution toolchain co-designed exclusively for LLM coding agents. Its currencies are **tokens** and **verified runtime truth** — not human readability, developer ergonomics, or manual maintenance.

Its thesis is **Enforcement over Prose**: wherever a rule can be checked mechanically, it lives in the compiler, verifier, or type system instead of in a natural-language prompt. Where it cannot, this document says so (§18).

**Name.** *CIA* stands for **C — Intelligence Artificielle** (*Code d'Intelligence Artificielle*) / **C — Inteligencia Artificial** (*Código de Inteligencia Artificial*): a nod to C's close-to-the-metal minimalism, rebuilt for autonomous agents. Any resemblance to a certain three-letter agency is coincidental — though unlike the real thing, CIA agents are sandboxed, leave cryptographic receipts for everything they touch, and must ask their Handler for clearance (`GATE`) before going rogue.

---

## 0. Document Map

| § | Title | What it settles |
| :--- | :--- | :--- |
| 1 | Status & Roadmap | What exists (a scaffold), build order, the MVP slice |
| 2 | Vision & Non-Goals | Why a new language; what is deliberately excluded; peer designs |
| 3 | Programming Model | Single-file dossier, flat SSA, how an agent writes `.cia` |
| 4 | Compilation & Targets | Dual-speed native pipeline, CPUs, OSes, interop tiers |
| 5 | The Handler | Tooling without an IDE; GUI strategy |
| 6 | Security Type System | `tainted<T>`, `secret<T>`, `auth<Role>`; eliminated vulnerability classes |
| 7 | Capability, Trust & Sandbox | `#cap` as request vs. policy as grant; the trust boundary; AOT escapes |
| 8 | Verification & Anti-Cheating | Data-flow checks, mutation, fuzz, error coverage, receipts |
| 9 | Machine Diagnostics | One versioned format for errors, failures, test output, receipts |
| 10 | Supervisor Protocol (SSP) | The seven packets; which fields the agent may not author |
| 11 | Autonomy & Escalation | The three tiers; dispute resolution |
| 12 | Supervisor Roles | Who authors oracles; the Technical Supervisor |
| 13 | Cache & Token Economics | Prefix stability; sparse registers; hypotheses to measure |
| 14 | Zero-Token Local Plane | `cia fix`, Best-of-N, Function Vault, self-optimization loops |
| 15 | Weak & Strong Model Routing | Architect / Assembler split; what SSA does and does not do |
| 16 | Language Reference | EBNF grammar, opcode table, canonical example |
| 17 | Production Primitives | Flight recorder, audit ledger, secret hygiene, migrations |
| 18 | Not Enforced & Known Breakages | The honest limits |
| 19 | End-to-End Lifecycle | One task from intent to `NEXT` |
| 20 | CLI Reference | Every command |
| 21 | Design Reconciliation | How v1/v2/v5 and the review were merged |
| 22 | Validation Plan | Tokenizer benchmark; weak-model study; what must be proven first |
| 23 | Process & Privilege Architecture | How to build the trust boundary on each platform |
| 24 | Oracle File Format | O-files: `#in` / `#out` / `#err` / `#invariant` |
| 25 | Patching Semantics | Gap-allowed registers; append-only patch wire format |
| 26 | Async I/O & WASI 0.3 | `stream<T>` / `chunk<T>` / `future<T>` lifetime rules |
| 27 | MVP Compiler Blueprint | 4-crate Rust structure; 40 golden fixtures; build order |
| 28 | Semantic Edge-Case Table | Traps vs. errors; overflow; NaN; UTF-8; exhaustion tuples |
| 29 | Tokenizer Benchmark Protocol | 5-task corpus; 4-tokenizer matrix; agent trial |
| 30 | Parked for Post-MVP | Good ideas that must not block the thesis test |
| 31 | Opcode-Frequency Audit | Measured: opcodes are 11.4% of source; and the 8-vocabulary token audit (§31.4): CIA +38% vs Rust |
| 32 | Compiler Engineering Constraints | Data layout, pass discipline, backend choice, whole-program wins |
| 33 | Research Inputs & Verification | Every external claim this document leans on, and its status |

---

## 1. Status & Roadmap

| Phase | Scope | Status |
| :--- | :--- | :--- |
| 0 — Language core | Grammar (§16.1), opcode table (§16.2), minimal program (§16.3) and canonical example (§16.4) as the acceptance tests | Frozen by this document |
| 1 — `cia check` | Lexer, LL(1) parser, type check, SSA check, security types, one locked diagnostic format | In progress — lexer, AST, diagnostic types and the annotation pass (`TYPE_ANNOTATION_REQUIRED`, §16.1.1) exist and are tested; the parser and the SSA/type/#cap passes proper are stubs (§27.7) |
| 2 — `cia test` | Bytecode interpreter, `T`-blocks, `#mock`, `assert.*`, non-vacuity | Not started |
| 3 — Tokenizer benchmark | §22.1 — replaces every hypothesis in §13 with numbers | **Partially done** — 8 vocabularies, 5 tasks, 3 languages measured (§31.4). Result: CIA +38% vs Rust, gate `RETHINK`; retry and cache halves unmeasured |
| 4 — Sandbox | `#cap` ∩ policy, deterministic limits, OS-enforced scope lock | Not started |
| 5 — Verification | Mutation with equivalent quarantine, fuzz, effect-boundary coverage | Not started |
| 6 — Orchestrator | Off-host trust root, signed receipts, `#registry`, ledger | Not started |
| 7 — SSP | Seven packets, Handler UI wrapper, autonomy tiers | Not started |
| 8 — Model layer | GCD integration, Architect/Assembler routing, Function Vault | Not started |

**Phases 0–3 are the MVP slice.** Nothing past Phase 3 should be built until the tokenizer benchmark and weak-model study have been run against real Phase-2 output. The core thesis — *LLMs write and patch flat-SSA CIA with fewer tokens and retries than Rust or Python* — is exactly that, a thesis. Prove it before building the rest.

---

## 2. Vision & Non-Goals

### 2.1 Why a New Language

Harness engineering (better prompts, better tools around Python) helps, but it cannot remove the language's own costs: brace nesting that decays attention, whitespace that creates scope errors, verbose keywords that waste tokens, and a grammar loose enough that an agent can write a tautological test and have it compile. CIA co-designs the language with the harness so that:

* every line is independently patchable without touching any other line;
* every diagnostic is a machine-parseable tuple with a repair hint;
* every fallible operation is visibly fallible in the type;
* every privileged effect is declared, granted, and recorded;
* the prompt prefix stays byte-stable across agent turns.

### 2.2 Non-Goals

| Rejected | Why | Replaced by |
| :--- | :--- | :--- |
| Human readability, syntactic sugar | No `for`/`while`, no infix, no OOP, no generics, no decorators. One way to do everything. | Handler renders state for humans (§5). |
| Foreign-to-CIA transpilers | Destroys arena determinism, bloats context with library internals, breaks `#cap`. | WIT/Wasm, C ABI FFI, IPC sidecars (§4.3). |
| Exceptions (`throw`/`catch`) | Implicit control flow hides failure paths from the verifier. | Explicit `res<T,E>` + `try` (§16.2). |
| Shared mutable state, locks | Data races and lock-ordering deadlock become unrepresentable. | Move/copy between tasks; `spawn`/`join` (§3.4). |
| Garbage collection | Non-deterministic pauses; unsuitable for a 20 ms hypothesis. | Task-scoped arenas freed in O(1) (§3.4). |
| General application language | Not a goal to replace Python for human-written software. | Agent-written tooling, glue, verification, services. |
| Security against a host-controlling adversary | If the agent owns the host, every guarantee is advisory. | Off-host trust root (§7.3); otherwise `LOCAL-UNSIGNED`. |
| Replacing human review | Raises the floor against *lazy* cheating only. | Technical Supervisor + oracles (§12). |

### 2.3 Peer Designs (2026): What to Copy and What to Reject

CIA is not the only attempt at an agent-first language. Five projects in this space overlap enough to be evidence for or against specific design choices. Their numbers are **self-reported and not reproduced here** (§33 records status).

| Project | Shape | Copied into CIA | Rejected, and why |
| :--- | :--- | :--- | :--- |
| **Vera** (`aallan/vera`, veralang.dev) | Wasm/WASI; no variable names at all — typed De Bruijn slots `@T.n`; mandatory `requires`/`ensures`/`effects`; three-tier Z3 | Termination discipline and the contract-lowering audit (§30.6, §30.8) | Mandatory contracts on every function, and name-free slots: the first slows the MVP, the second contradicts §13.3. |
| **Quasar** (`arXiv:2506.12202`) | Language specialized for LLM *code actions*; static call graph identifies independently dispatchable external calls | Static `gate` batching from the call graph (§11) | The performance results are about tool-calling agents, not compiled programs. Nothing else transfers. |
| **Grenat** (`itsmedit/grenat`) | Rust frontend → Cranelift (dev) + LLVM (release); effects, taint, Perceus RC, cassettes | The `-25%` average / `+18%` short-task token warning (§13.2, §22.6) | Reference counting, effects beyond `#cap`, and a two-backend split (§32.3). |
| **Promise** (`promise-language/promise`) | Go + ANTLR4 → LLVM 22 | Confirms *zero macros, zero conditional compilation* (§2.2, §3.3) | Human-oriented syntax: a Pratt parser and AST are cost CIA does not pay (§32.4). |
| **`wys`** (`1ppe1/wys`) | Rust → LLVM | Confirms *enforcement over prose* for capabilities, approvals, budgets | Python-like surface syntax. |

**The honest tension.** Vera is the extreme of terseness — it removes names entirely — and reports strong `pass@1` on its own benchmark. The semantic-density argument (§13.3) says the opposite about identifiers. Both can be right: structural terseness and naming are different variables, and Vera's benchmark does not isolate them. §22.6 is the experiment that decides it for CIA; until then this document does not claim the answer.

---

## 3. Programming Model

### 3.1 Single-File Dossier

A `.cia` file is a **dossier**: one file holds the capabilities, secrets, authority grants, external bindings, schemas, functions, migrations, and self-tests for one unit of work. No multi-file OOP sprawl. The Handler (§5) projects *slices* of the dossier — registry, signatures, a single `F`-block — into the model's context on demand. The model never has to hold ten files open.

**The dossier is also the skeleton.** A 2026 study of agentic navigation argues for a persistent *program skeleton* — a stable index of capabilities, boundaries and signatures — so an agent stops rediscovering the architecture every session. CIA gets this structurally rather than by maintenance: the canonical section order (§16.1) *is* the skeleton, and `#registry` plus signature folding (§13.1) is its compact projection. Both are derived from the dossier by a deterministic pass, so the skeleton cannot drift from the code — which is the failure mode of a hand-written architecture document, and the one thing a multi-file layout cannot promise.

Canonical section order, which protects the cache prefix (§13): `#cap` → `#secret` → `#authority` → `#ext` → `#schema` → `F` → `M` → `T`.

### 3.2 Flat SSA with Block Parameters

Every line is exactly one operation. **Each register is assigned exactly once** (Static Single Assignment). There are no mutable variables and no `phi` nodes; loops carry values through **block parameters** — a label may declare typed parameters, and every jump to it passes arguments:

```text
@loop(r8:i64, r9:i64)
  …
  jmp @loop(r19, r18)
```

This maps 1:1 onto Cranelift IR. The model never tracks brace depth; it tracks a short list of named values per block.

**Register names are immutable handles, not positions.** `r0`, `r14`, `r201` are unique IDs. **Gaps and non-sequential order are allowed. Renumbering is forbidden** **[ENFORCED]**. Inserting a line allocates the next unused integer; deleting a line leaves a gap. This is what makes a one-line patch change exactly one line, and it is why `cia fmt` never renumbers. (An earlier draft proposed sequential `r0, r1, …`; that forces every insertion to cascade.)

### 3.3 No Placeholders, One Comment Form

There is no `todo!()`, `pass`, `NotImplemented`, or free-form comment syntax. Honest disclosure in prose cannot make incomplete code compile.

Exactly one annotation is allowed: **`#why "…"`**, on an `F`-block line only, optional, capped at 120 characters, disallowed inside basic blocks **[ENFORCED]**. It carries business intent across agent hand-offs — *"skip prices ≥ 50 per spec §2"* — and is the one thing a patching agent cannot reconstruct from the code.

### 3.4 Memory & Concurrency

* **Task-scoped arenas.** Every function call gets its own arena, freed in O(1) at `ret`. Values that outlive the arena are copied at `ret`; the verifier rejects any other escape of an arena-local reference **[ENFORCED]**.
* **No shared mutable state.** Data passed between tasks is moved or copied, never shared **[ENFORCED]**. With no locks, lock-ordering deadlock is unrepresentable. Liveness is not automatic: a `join` on a task that never completes blocks, so the verifier rejects `join` cycles and runtime limits bound the wait.
* **Two primitives.** `spawn fn(args)` starts a call on another task; `join t0 t1 …` waits and yields results in order.

### 3.5 Errors: `res<T,E>` and `opt<T>`

Every fallible operation returns `res<T,E>`. Every possibly-absent value returns `opt<T>`. Both are unwrapped explicitly, and both unwraps are *terminators* that branch:

```text
r4:tainted<str> = try r3 @fail       (* r3:res<tainted<str>,str>; binds T or jumps to @fail with e *)
r12:Item       = need r11 @oob       (* r11:opt<Item>; binds some or jumps to @oob *)
```

**Error label arity.** A `try` target label must declare exactly one `str` parameter, which receives the error value; a `need` target declares zero parameters **[ENFORCED]**. This is a correction to the v5 grammar, which had no slot for the error argument.

---

## 4. Compilation & Targets

### 4.1 Dual-Speed Native Pipeline

CIA compiles **100% native AOT**; there is no interpreter in the production path.

| Speed | Path | Hypothesis |
| :--- | :--- | :--- |
| Dev (`cia check`, `cia test`) | Lexer → LL(1) parser → verifier → in-process Cranelift JIT (native) or Wasmtime/Winch (Wasm). No subprocess, no external linker. | 5–30 ms for a dossier |
| Release (`cia build --release`) | Same frontend → Cranelift object emission → linked with `mold`/`wild` (Linux), `lld` (macOS/Windows) | 0.5–5 s |

The frontend lowers directly to Cranelift-compatible IR with block parameters, so dev and release share one verifier. *All latencies above are design hypotheses (§22).*

**Revision (superseding the TinyCC and LLVM-first paths).** An earlier draft compiled the dev path through TinyCC and the release path through LLVM IR. Both are now rejected for the inner loop: a compiler or linker subprocess costs a process spawn plus syscalls on every `cia check`, which dominates a 5 ms budget, and it puts a shell in the agent's hot path (§32.2 rule 8). Cranelift is a Rust library, accepts CIA's block-parameter IR nearly 1:1, and is one dependency for both JIT and AOT. LLVM is **deferred, not dropped**: revisit only if profiling (§22.4) shows auto-vectorisation that Cranelift cannot reach (§32.3).

### 4.2 CPU Architectures & Operating Systems

Target tier 1: x86-64 and AArch64 on Linux, macOS, Windows. Tier 2: RISC-V, WebAssembly (via the `wasm` backend in §4.3). Hypothesis: a 10 MB dossier parses in low milliseconds on a modern core.

### 4.3 Language Interoperability — Three Tiers, No Transpilers

| Tier | Mechanism | Sandbox status | Required |
| :--- | :--- | :--- | :--- |
| **1 — WIT/Wasm components** | `#ext wasm name(…) -> T "file.wasm#export"` | **Stays inside the sandbox.** Wasm's linear-memory model plus WASI capabilities. | `#cap wasm("file")` |
| **2 — C ABI FFI** | `#ext c name(…) -> T "lib#symbol"` | **Leaves the sandbox.** Native code runs with the host's privileges. | `#cap ffi("lib")` **and** a Supervisor `GATE` |
| **3 — IPC sidecars** | `#ext ipc name(…) -> T "unix:///path"` | Sandboxed by the OS at the socket boundary. | `#cap ipc("path")` |

Tier 1 is strongly preferred. Tier 2 is the escape hatch and is gated accordingly.

---

## 5. The Handler — Tooling Without an IDE

Humans never read or manually edit `.cia` code. The **Handler** (`cia ui`, a local web UI bundled in the `cia` binary) replaces the IDE:

| View | What it shows |
| :--- | :--- |
| `cia preview` | Renders the app the dossier describes, live, from the sandboxed run. |
| `cia inspect` | Current `#registry`, each `F`-block signature with its receipt status, the `#cap` grant. |
| `cia changelog` | Human-readable summary of every applied patch, derived from `.cia.ledger`. |
| `cia rewind` | Time-travel rollback to any receipted state. |
| `cia budget` | Token and cost spend per function, against `--max-tokens`. |
| `cia estimate` | Projected token and cost bounds before a task starts. |
| `cia diff --hash` | Structural diff of two dossiers by canonical hash, for regression checks. |

**Building user-facing GUIs with CIA.** A dossier may describe a GUI with the `ui.*` opcodes (`ui.box`, `ui.text`, `ui.input`, `ui.btn`, `ui.bind`); `cia preview` renders it. The GUI is data, not code the agent has to debug pixel-by-pixel.

**Important boundary.** The Handler is a *rendering and policy surface*. The signing key and the orchestrator that issues receipts are **not** part of the Handler binary the agent can invoke (§7.3).

---

## 6. Security Type System

CIA eliminates several vulnerability classes *structurally* — they cannot be expressed — and shrinks the rest with three zero-overhead information-flow types.

### 6.1 Structurally Eliminated **[ENFORCED]**

| Class | Why it is unrepresentable |
| :--- | :--- |
| Memory unsafety, use-after-free, double-free | Arena allocation; no pointers; O(1) scoped free. |
| Data races, lock-ordering deadlock | No shared mutable state; move-only across tasks. |
| SQL injection | `db.query` is parameterized only; string concatenation into SQL is not an opcode. |
| Unchecked integer overflow | `add`/`sub`/`mul` are checked by default. |
| SSRF to undeclared domains | `net.*` requires `#cap net("domain")` and the runtime refuses other hosts. |
| Path traversal | `fs.*` is jailed to `#cap fs("path")`. |
| Regex DoS | `str.match` is RE2: linear time by construction. |
| Implicit fallthrough, unreachable-after-return | Blocks end in exactly one terminator. |

### 6.2 Three Information-Flow Types

| Type | Means | Rule **[ENFORCED]** |
| :--- | :--- | :--- |
| `tainted<T>` | A value that came from an untrusted source (`net.*`, `fs.read`, `llm.call`, user input). | Cannot be passed to a privileged sink (`db.query`, `fs.write`, `ext.call`) or used as a branch condition until it passes `validate x "rule" -> res<T,str>`. |
| `secret<T>` | A value loaded via `sys.secret "NAME"` from a `#secret` declaration. | Cannot enter `str.fmt`, `json.dump`, logs, or `net.*` to any domain it is not bound to in `#cap`. `cia check` rejects leaks at compile time. |
| `auth<Role>` | A linear proof that a role check passed, minted only by the function named in `#authority`. | Required as a parameter by any function that performs a protected effect. Cannot be copied; consumed on use. |

**Domain-bound secrets.** `#cap net("api.example.com", secret="API_KEY")` binds the secret to exactly that host. Passing it to `net.post` on another domain is a compile error.

### 6.3 Honest Threat Model — What Types Cannot Fix

| Remaining risk | Why | Mitigation |
| :--- | :--- | :--- |
| Business-logic / IDOR-BOLA flaws | `auth<User>` and parameterized SQL do not stop `SELECT … WHERE id=$1` without `AND owner_id=$2`. | Supervisor-owned adversarial security oracles (§12) testing cross-tenant denial, forged/expired tokens, privilege boundaries. |
| Prompt injection at runtime | An app that calls `llm.call` on untrusted input can be steered into misusing *already-approved* capabilities. | `llm.call` returns `tainted<T>`; outputs forced through `#schema` + `validate`; consequential actions require `gate`. |
| Prompt injection at build time | Malicious instructions in third-party docs can steer the coding agent into a subtle backdoor. | `cap_diff` on every `GATE` is runtime-computed; immutable oracles; `.cia.ledger` audit trail. |
| The C ABI escape hatch | `#ext c` leaves arena safety and `#cap` behind. | Tier 1 Wasm preferred; `#ext c` needs `#cap ffi` plus a `GATE`. |
| The trusted computing base | Humans do not review `.cia`, so security rests on the verifier, allocator, and runtime shim. | Keep the TCB tiny, formally specified, fuzzed, independent of application size. |

---

## 7. Capability, Trust & Sandbox

### 7.1 Three Layers — Request, Grant, Effect

CIA has **one** capability mechanism. Earlier drafts had two competing ones (a `#cap` header and per-signature `!effects`); this is the single authoritative model.

**Layer 1 — Request (`#cap`)** **[ENFORCED]**. The dossier declares what it intends to use. The compiler rejects any privileged opcode not declared (`E|CAP_UNDECLARED|mod=net`) and warns on declarations never used.

```text
#cap net("api.example.com", secret="API_KEY"),wasm("tax_calc.wasm"),env,sup
```

Capabilities: `net("domain")`, `fs("path")`, `db("name")`, `wasm("file")`, `ffi("lib")`, `ipc("path")`, `env`, `llm("model")`, `sup`. `env` is per-key: `#cap env:HOME`. `llm` is treated as **egress** — a sub-model call can exfiltrate data in its prompt.

**Layer 2 — Grant (Supervisor Policy)** **[OS]**. `#cap` is a *request*, not a grant. The grant is the **Supervisor Policy**, an out-of-band file the agent cannot write:

```text
allow: net("api.example.com"), wasm("tax_calc.wasm"), env:API_URL
deny:  ffi, llm
```

The runtime intersects request ∩ grant and denies anything else, regardless of what the dossier declares. An agent writing `#cap net,fs,env,llm,ffi` gets only what the policy already allowed. Upgrading the grant requires a `GATE` packet (§10).

**Layer 3 — Effects (`!effects`)** **[ENFORCED]**. Each function declares the effects it performs: `F sum(…) -> i64 !net,wasm`. Effects must be a subset of the file's `#cap`. The verifier checks effect liveness (§8.1).

### 7.2 Compile-Time Capability Stripping

If `#cap net` is absent (or not granted), the networking syscalls are **never linked** into the compiled binary. The denial is structural: there is no code path to the network at all. This holds for the Wasm and native backends alike, and it is the mechanism that makes `#cap` meaningful in release builds.

### 7.3 The Trust Boundary

**A receipt is meaningful only if the agent cannot produce it.** This requires the signing key, the orchestrator, and the oracle files to live *outside the agent's write boundary*.

| Component | Lives in | Why |
| :--- | :--- | :--- |
| Signing key | Supervisor Orchestrator — separate OS user, container, or remote service | If the agent can read the key, it can forge any receipt. |
| Supervisor Policy | Read-only bind mount into the agent's sandbox | The agent may read the grant; it may not change it. |
| Acceptance oracles (`oracles.cia`) | Read-only directory owned by the Supervisor | Only human-approved oracles count toward `COMPLETE`. |
| Local `cia` binary | Agent's sandbox | Produces *unsigned local receipts* only. |
| Scope lock | OS filesystem permissions on the agent's identity | A CLI check is a convention; `sed -i` bypasses it. |

**Enforcement mechanisms by platform** **[OS]**: Linux — seccomp + Landlock; Windows — AppContainer / Job Objects; Wasm — WASI host bindings. The runtime refuses to issue a signed receipt unless it can confirm the trust root is off-host; otherwise receipts are labelled `LOCAL-UNSIGNED`.

**Deployment rule.** If the trust root is on the agent's host, every `[OS]` guarantee in this document is advisory. The toolchain detects this and labels receipts accordingly, so nobody mistakes local bookkeeping for attestation.

---

## 8. Verification & Anti-Cheating

LLM coding agents are notorious for reward hacking: hardcoded returns, stubbed integrations, tautological tests, swallowed errors, silent scope expansion. CIA raises the floor against *lazy* cheating mechanically, and closes the remaining routes with human-owned oracles (§12). It does **not** make cheating impossible — §18 lists exactly what stays out of reach.

### 8.1 Compile-Time Data-Flow Checks

Three decidable fixpoints over each function's def-use graph. Each is **necessary, not sufficient**, and each has an explicit opt-out so legitimate code is not rejected.

| Check | Rule | Code | Scope / opt-out |
| :--- | :--- | :--- | :--- |
| Effect liveness **[ENFORCED]** | Every declared `!effect` has at least one effect opcode whose result is live at some `ret`. | `E\|DEAD_EFFECT` | Functions with `!effects`. None; drop the declaration instead. |
| Non-constant return **[ENFORCED]** | The return value's backward slice contains at least one parameter or effect-derived register. | `E\|CONST_RETURN` | **Only** functions declaring side effects (`!net`, `!fs`, `!db`, …) or with unused non-trivial inputs. Pure constants like `F answer() -> i64 { ret 42 }` are fine. |
| Parameter liveness **[lint]** | A parameter not live at any `ret`. | `W\|UNUSED_PARAM` | Warning only. |

**Mock isolation** **[ENFORCED]**: `#mock` outside a `T`-block is a parse error (`E|MOCK_IN_PROD`).

**What these do not catch.** `net.get` followed by `add r1 0` passes all three. These stop the lazy agent, not the determined one.

### 8.2 Mutation Testing

Passing tests are not evidence unless the tests *can* fail. `cia test --mutate` applies a fixed set of mutation classes to the IR and runs the suite against each mutant:

| Class | Example |
| :--- | :--- |
| Branch inversion | `lt` → `ge`, `br` targets swapped |
| Arithmetic identity | `add a b` → `a`; `mul` → `1` |
| Fallible bypass | `try` → unconditional unwrap |
| Terminator mutation | `ret x` → `ret unit` |

"Dropping state writes" is **not** a class — in SSA nothing is written in place.

**Classification.** Each mutant is `KILLED` (a test failed), `EQUIVALENT` (provably unobservable, e.g. `lt` → `le` when equality cannot occur), or `SURVIVED` (tests passed, equivalence unproven).

**The gate is a configurable kill threshold plus an EQUIVALENT quarantine list — not 100% kill** **[ENFORCED]**. 100% is unattainable because of equivalent mutants, and demanding it forces agents to over-fit white-box tests. A survivor is accepted only with a reviewable annotation at the site: `#why "equiv_mutant L12: price never equals 50"`. Unannotated survivors fail with `E|FALSE_GREEN_TEST|surviving_mutant=L12`.

**Test non-vacuity** **[ENFORCED]**: a `T`-block that calls no `F`-block survives every mutation by construction. `E|VACUOUS_TEST|T:name`.

### 8.3 Automatic Fuzzing (`cia fuzz`)

For every `F`-block, `cia fuzz` generates inputs from the parameter types (schema-aware: valid `Item`s, malformed JSON, boundary integers, oversized strings) and checks invariants: no `trap`, no arena overrun, no `tainted<T>` reaching a sink, `secret<T>` never in output. Hypothesis: 50,000 inputs in under 50 ms, since the function is compiled native. A failing seed is minimized and reported in the FAIL tuple (§9.2).

### 8.4 Error-Path Coverage

Coverage is tracked per `try`/`need` *site*, and required **only at fallible effect boundaries**: `net.*`, `fs.*`, `db.*`, `json.parse`, `ext.call`, `llm.call`. Each such site must observe both `Ok` and `Err` during `cia test` **[ENFORCED]**. Internal bounds checks (`arr.get`, `idx`) are exempt: a dominating bound check usually makes their `Err` edge infeasible, and `cia check` emits `I|INFEASIBLE_ERR|L46|dominated_by=L45` when it can prove so. Unexempted uncovered sites fail with `E|UNCOVERED_ERR_PATH|L06`.

*Why this scope.* An earlier rule demanded coverage of every unwrap; it rejected the canonical example in §16.4, whose `need r11 @oob` can never fire after the `lt r8 r7` bound.

### 8.5 Signed Receipts & Non-Mergeable States

**Receipts are signed by the Supervisor Orchestrator, never by the local `cia` binary** **[OS]**. The signature covers a *closure*, not a file: every source file, the oracle file, the policy hash, the VM/stdlib version, and a per-run nonce to prevent replay.

```text
RECEIPT|v=1|closure=[app.cia:9f3a1c,oracles.cia:71ab02]|policy=a3f9|rt=0.3.0|build=PASS|test=PASS(6/6)|mut=KILLED(12/14)EQUIV(2/2)SURVIVED(0)|fuzz=OK(50k)|oracle=PASS(3/3)|nonce=4c1e|sig=<orchestrator-key>
```

**Non-mergeable states.** `PASSED`, `FAILED`, `SKIPPED`, `BLOCKED`, `INTERRUPTED`, `UNKNOWN`. States are never merged or upgraded. If verification tooling fails or an environment is unreachable, the state is `UNKNOWN` — never `PASSED`. `skipped` is reported, not forbidden.

**Completion.** The agent cannot mark a task `COMPLETE`. Only the Orchestrator can, and only when a signed `RECEIPT` covers both the agent's self-tests **and** the human-approved oracles. Agent `T`-blocks are necessary and never sufficient (§12).

### 8.5.1 Attested Envelopes and Verdict Records (v0.2)

The `RECEIPT|…` line above is a **display format**, not an attestation. It is a pipe-delimited string: convenient in a log, easy to re-type, and not independently checkable. §18.1 already concedes the consequence — *if the agent can invoke `cia` and read its key, it can forge anything* — and §7.3 answers it for the signing key, not for the record being signed. The v0.2 replacement keeps the line for the Handler UI and puts the authority in a signed envelope:

* **Envelope** — a DSSE (Dead Simple Signing Envelope) wrapping an in-toto statement (`application/vnd.in-toto+json`). Payload is canonical bytes, signature is detached and verifiable offline, key lives off-host (§7.3).
* **Subject** — every artifact by digest, not by filename: dossier bytes, oracle bytes, each test/mutation/fuzz/sim result, the active capability grant, the policy hash.
* **Predicate** — the typed verification claim: `build`, `test`, `mut`, `fuzz`, `oracle`, `sim`, plus `trust=OS|POLICY` (§7.3) and the runtime version.
* **Verdict Record** — the completion decision itself, as an artifact: it cites the envelope digest and every evidence digest, applies a **deterministic completion rule** over exactly those digests, and carries an upper time bound for the run. Re-checking the record later either reproduces the verdict or fails; it can never silently pass on altered or post-hoc evidence.

**What this buys.** Replay is impossible (nonce), substitution is detectable (digests), and "the agent edited the tests and then claimed PASS" becomes a digest mismatch rather than an argument. It closes the *bookkeeping* hole only. It does not close "the agent wrote a tautological test that a human approved" — that stays with §12 oracles.

**Honest status.** `draft-lemonnier-scitt-decision-provenance`, `draft-gruszka-audit-decision-receipts` and `draft-wright-verdict-record` are IETF **internet-drafts**, not standards; they expire, get renamed, and may never be ratified. CIA therefore adopts the *shape* — DSSE + in-toto is already a stable, widely implemented format — and treats the draft-specific field names as a versioned adapter behind `cia receipt verify`, pinned by draft name and date (§9.4). Do not let an expired draft become a dependency of the compiler.

**Not adopted:** agent-self-attestation of behaviour, and anything that requires the agent's cooperation to be true. Every field in the envelope is computed by the Orchestrator, not supplied by the agent.

### 8.6 Scope Lock & Issue Reporting

* **Write-scope lock** **[OS]**: the agent may patch only the locked files or `F`-blocks. `cia patch` refuses out-of-lock writes (`E|SCOPE_VIOLATION`); OS filesystem permissions make it real.
* **Two-state issue tracking** **[POLICY]**: out-of-scope defects are emitted as `ISSUE|ref=…|sev=CRITICAL\|HIGH\|MEDIUM\|LOW\|INFO\|UNKNOWN|status=RESOLVED\|REPORTED`. The Orchestrator can check that emitted issues are well-formed; it cannot check that the agent found everything.

---

## 9. Machine Diagnostics

One versioned format per output kind. Earlier drafts had two competing diagnostic tuples; this section is canonical. Formats may only change in a major version.

**`CODE` is a semantic word, never a numeric shorthand.** `TYPE_MISMATCH`, not `TM` or `E42`. A numeric code is a lookup the model performs from memory on every diagnostic; the word is self-describing at zero cost, and the same rule that keeps names long (§13.3) applies to the one string the agent reads most often.

### 9.1 Diagnostics (`cia check`, `cia run`)

```text
SEV|Lnn|Cnn|CODE|k=v|k=v|…
```

`SEV` ∈ {`E` blocks, `W` warns, `I` info}. `L`/`C` are 1-based, zero-padded. `CODE` is stable across versions (§9.5). `hint=` carries a repair hint.

```text
E|L14|C08|TYPE_MISMATCH|op=add|arg1=r4:i64|arg2=r8:str|valid=[i64,f64]|hint=cast.i64
E|L19|C03|TAINT_VIOLATION|op=db.query|arg=r3:tainted<str>|hint=validate
W|L09|C03|UNUSED_REG|sym=r5
I|L46|C10|INFEASIBLE_ERR|dominated_by=L45
```

### 9.2 Runtime failure (`cia run`, `cia test`, `cia fuzz`)

```text
FAIL|T:name|Lnn|op|k=v|slice=[line:reg=op(args),…]|seed=<minimized-input>
```

`slice` is a **backward slice** over the data-flow graph: the definitions that produced the failing operands, cut at `--trace-depth` (default 5). Under SSA each register has one definition, so the slice is exact and finite. `phi(@loop)` marks a loop-carried value. `seed` appears only for fuzz failures.

```text
FAIL|T:verify_sum|L24|assert.eq|exp=24|got=96|slice=[L10:r13=field(r12,"price"),L9:r12=need(r11),L12:r16=ext.call(calc_vat),L13:r17=add(r9,r16)]
```

### 9.3 Test summary (`cia test`)

```text
TEST|pass=n/m|mut=KILLED(a/b)EQUIV(c/d)SURVIVED(e)|cov=ok(x/y)infeasible(z)|ms=t
```

Clean run: `TEST|pass=1/1|mut=KILLED(0/0)EQUIV(0/0)SURVIVED(0)|cov=ok(4/4)infeasible(1)|ms=0.4`.

### 9.4 Receipt

See §8.5. Issued only by the Orchestrator.

### 9.5 Diagnostic codes

| Code | Sev | Meaning |
| :--- | :--- | :--- |
| `TYPE_MISMATCH` | E | Register used where a different type is required. |
| `TYPE_ANNOTATION_REQUIRED` | E | Assignment has no `:Type` and the verifier is in v0.1 mode. `--infer` downgrades this to an inference attempt (§16.1.1). |
| `SSA_VIOLATION` | E | Register assigned more than once. |
| `USE_BEFORE_DEF` | E | Register read before its unique definition. |
| `LABEL_ARITY` | E | Jump passes wrong number of arguments to a parameterised label. |
| `TRY_ARITY` | E | `try` target does not declare exactly one `str` param, or `need` target declares any. |
| `MOCK_IN_PROD` | E | `#mock` outside a `T`-block. |
| `CAP_UNDECLARED` | E | Privileged module used without `#cap`. |
| `EFFECT_UNDECLARED` | E | Function performs an effect it did not declare. |
| `DEAD_EFFECT` | E | Declared effect's result is never live at a `ret`. |
| `CONST_RETURN` | E | Effectful function's return depends on no input. |
| `UNHANDLED_ERR` | E | A `res<>` or `opt<>` is discarded without `try`/`need`. |
| `TAINT_VIOLATION` | E | `tainted<T>` reached a sink without `validate`. |
| `SECRET_LEAK` | E | `secret<T>` reached a log, format, or unbound domain. |
| `AUTH_MISSING` | E | Protected effect without the required `auth<Role>` parameter. |
| `AUTH_MINTER` | E | `auth.mint` outside the function named in `#authority`. |
| `WHY_TOO_LONG` / `WHY_IN_BLOCK` | E | `#why` over 120 chars, or inside a basic block. |
| `SCOPE_VIOLATION` | E | Write outside `--scope-lock`. |
| `VACUOUS_TEST` | E | `T`-block calls no `F`-block. |
| `FALSE_GREEN_TEST` | E | Unannotated surviving mutant. |
| `UNCOVERED_ERR_PATH` | E | Effect-boundary `try` never observed `Err`. |
| `SECRET_LITERAL_DETECTED` | E | Entropy/pattern scanner found a credential literal. |
| `MIGRATION_MISSING` | E | `@persist` schema changed without an `M`-block. |
| `LIMIT_OPS`, `LIMIT_MEM`, `LIMIT_TIME` | E | Sandbox ceiling reached. |
| `UNUSED_REG`, `UNUSED_PARAM`, `CAP_UNUSED` | W | Assigned/declared but unused. |
| `INFEASIBLE_ERR` | I | Unwrap's error edge proven unreachable; exempt from coverage. |

---

## 10. Supervisor Protocol (SSP)

### 10.1 Dual-Plane Communication

* **Code Plane**: `.cia` source, diagnostics, test loops. Machine-only, cached, never shown raw to the human.
* **Supervisor Plane**: when the agent must ask, instruct, or request approval, it emits a schema-enforced packet. The Handler — not the LLM — renders it as a card. The human's click becomes a short directive (`ANS|id=42|opt=B`).

Result: no conversational prose, fewer tokens on human interaction (to be measured), an append-only prompt cache, the same discipline from weak and frontier models.

### 10.2 The Seven Packets

| Packet | Purpose | Required fields | Human response |
| :--- | :--- | :--- | :--- |
| **`ASK`** | Missing requirement, ambiguity, trade-off. Enforces *missing info → stop*. | `id`, `topic`, `blocks`, `opts[]`, `rec` | `ANS\|id\|opt=<A/B/custom>` |
| **`ACTION`** | What the *human* must do outside the agent's reach. | `id`, `steps[]`, `reason`, `check` (closed enum, §10.3) | `DONE\|id` |
| **`GATE`** | Approval for irreversible actions, `#cap` / `#ext c` upgrades, `#authority` grants, migrations. | `id`, `action`, `cap_diff` (runtime-computed), `rollback` | `ALLOW\|id` / `DENY\|id` |
| **`PRIO`** | Triage of tasks or `REPORTED` issues. | `id`, `items[{ref, sev, impact}]` | `ORDER\|id\|seq=[2,1,skip:3]` |
| **`NEXT`** | Verified milestone handoff. Requires a valid `RECEIPT`. | `id`, `receipt`, `summary_code`, `reported_issues[]`, `next_opts[]`, `decided[]` | `PICK\|id\|opt=<1/2/stop>` |
| **`ESCALATE`** | Hard stop: retry ceiling, token circuit-breaker, spec contradiction, `UNKNOWN` state. | `id`, `reason_code`, `evidence`, `unblock_opts[]` | `DIRECT\|id\|opt=<A/B/abort>` |
| **`DISPUTE`** | The Assembler believes an approved oracle is wrong. | `id`, `oracle_ref`, `failing_input`, `observed`, `expected`, `proposed_fix` | `FIX_ORACLE\|id` / `UPHOLD\|id` |

```text
ASK|id=12|topic=auth_timeout_policy|blocks=F:verify_token|opts=[A:fail_closed_401,B:allow_cached_5m]|rec=A
ACTION|id=13|reason=missing_secret|steps=["Set STRIPE_KEY in .env"]|check=CHECK_ENV_PRESENT:STRIPE_KEY
```

`DISPUTE` exists because the Assembler cannot write the oracle namespace. Without it, a wrong oracle deadlocks the Builder or — worse — teaches it to game the test.

### 10.3 Agent-Authored Fields Are an Attack Surface

Three fields in earlier drafts let the agent supply data the wrapper then trusted. All are removed or made mechanical:

| Was | Problem | Now |
| :--- | :--- | :--- |
| `verify_cmd` — a shell string run when the human clicked `DONE` | Remote code execution by the party being checked. | `check`, a **closed enum** of Handler-native checks: `CHECK_FILE_EXISTS:PATH`, `CHECK_HTTP_STATUS:URL=200`, `CHECK_ENV_PRESENT:NAME`, `CHECK_TCP_LISTEN:PORT`. Never a shell string. |
| `blast_radius` — the agent's description of what a `GATE` changes | The agent can understate it. | Removed. `cap_diff` is **computed by the runtime** from the current policy and the requested `#cap`. |
| `cost_est` in `PRIO` | The agent invents it. | Removed. `impact` is a severity enum, not a number. |

---

## 11. Autonomy & Escalation Policy

**The tier a decision falls into is judged by the agent. CIA makes the *consequences* of each tier enforceable, not the classification.**

| Tier | Rule | Enforced? | What the toolchain guarantees |
| :--- | :--- | :--- | :--- |
| **1 — Auto-decide** | Register IDs, helper decomposition, formatting, test fixtures, choices fully constrained by contracts. | n/a | Nothing to enforce. |
| **2 — Decide & disclose** | Safe technical defaults with no business consequence (e.g. retry backoff within policy). | **[POLICY]** | Every Tier-2 decision must appear in the next `NEXT` packet's `decided[]`; the Orchestrator rejects a `NEXT` with an empty list when decisions were logged. Whether a default *had* business consequence is the agent's judgement and can be wrong. |
| **3 — Hard stop** | Missing business rules, privacy, auth, `#cap` upgrades, `#authority`, migrations, breaking contracts, irreversible actions, conflicting requirements. | **[ENFORCED consequence]** | A Tier-3 action without a matching `ALLOW`/`ANS` is rejected by the runtime (`gate`, `#cap` reconciliation, `M`-block gate). Whether the agent *recognised* a decision as Tier-3 is policy. |

**Pre-flight batching** **[POLICY]**: before implementation, the Architect runs a Spec & Dependency Audit and emits all `ASK`/`ACTION` packets in one batch. This *reduces* mid-run interruptions; it cannot eliminate them. A mid-implementation question is still asked.

**Interruption governance.** Alert fatigue is the failure mode: a human who is asked every five minutes starts rubber-stamping. Batching, the three tiers, and runtime-computed `cap_diff` all serve one goal — ask rarely, and when you ask, make the answer a single click.

**Static `gate` batching [POLICY, v0.2].** Pre-flight batching is temporal; this is structural. A dossier is closed-world, so the Handler can walk the call graph *before* execution and find `gate` sites that are genuinely independent: no ordering edge between them, no shared `#cap` upgrade, no data flow from one to the next. Independent gates become one decision card with one row per item, each row carrying its own runtime-computed `cap_diff` and its own `rollback`. Constraints, because this is the one place where fewer interruptions could mean less scrutiny:

* Batch only within one tier (§11). A Tier-3 irreversible action never rides along with a Tier-2 default.
* A gate whose `cap_diff` *adds* a capability is never batched — it is asked alone.
* The human denies per row; a partial denial re-asks only the remaining rows, and the denied ones stay denied for the run.
* If the call graph cannot prove independence, the gates stay separate. Conservative failure is the correct failure.

Quasar reports −22% approval interactions overall and −52% on batchable tasks for tool-calling agents; that is a different setting and is not a measurement of CIA (§33). This proposal would add an optional `batch[]` to the `GATE` packet; §10.2 stays unchanged until it ships.

---

## 12. Supervisor Roles & Acceptance Oracles

The supervisor's role shifts from line-by-line reviewer to **Technical Supervisor**: someone who writes black-box specs, capability policies, and acceptance tables without ever reading `.cia` implementation code. The premise is not "no coders" — it is that the human reviews *what the system must do*, not *how the agent did it*.

### 12.1 Self-Tests vs. Oracles — the Load-Bearing Separation

| | Agent self-tests (`T`) | Supervisor acceptance oracles (`O`) |
| :--- | :--- | :--- |
| Authored by | The agent (Architect / Assembler). | The human, or a human-approved draft. |
| Live in | The dossier, inside the agent's `--scope-lock`. | `oracles.cia`, in a **read-only directory** the agent cannot write. |
| Use mocks | Yes (`#mock`). | Never — they run against the real effect layer or a Supervisor-controlled fixture. |
| Count toward `COMPLETE` | **No.** Internal regression only. | **Yes.** This is the proof. |
| Shape | Unit-level, white-box. | Black-box input/output tables on the public `F` signatures. |

**Why this is the one rule everything else rests on.** An agent that writes the tests it is graded on can observe the output and pin it: it sees `got=90` and writes `assert.eq r0 90`. Mutation testing *rewards* this, because any change to the buggy code breaks the pinned test, so every mutant is "killed". No compiler can detect this. The only defence is that the oracle came from someone who did not see the implementation.

An `O`-file is a table, not code:

```text
O sum_discounted
#in  auth=verify_session("valid.jwt.token") url="https://fixture.example/items" items=[{price:20,country:"NL"},{price:80,country:"NL"}]
#out 24
#in  auth=verify_session("") url="https://fixture.example/items" items=[]
#out err:"empty_token"
```

### 12.2 The Five Supervisor Inputs

| # | Role | What the human provides | How CIA enforces it |
| :--- | :--- | :--- | :--- |
| 1 | **Acceptance oracles** | Black-box I/O tables, security oracles (`O#sec`), invariants. **Human-authored or explicitly approved.** | Read-only namespace (§7.3). Agent `T`-blocks are necessary, never sufficient. |
| 2 | **Capability grants** | The Supervisor Policy: allowed domains, paths, secrets, models. | `#cap` is the request; policy is the grant (§7). Runtime denies any excess. Upgrades need `GATE`. |
| 3 | **Resource budgets** | Ceilings on compute, tokens (`--max-tokens`), retries, ops. | Enforced by runtime. |
| 4 | **Consequential sign-off** | Deploys, migrations, `#authority` grants, `#ext c`. | `gate` opcode suspends and emits `GATE`. |
| 5 | **Business decisions** | Ambiguities, human-only prerequisites, priority. | Batched `ASK`, `ACTION`, `PRIO`. |

**Oracle authorship is the load-bearing rule.** The Architect may *draft* oracle tables; a draft becomes an oracle only when a human approves it and it moves into the read-only directory. Every other anti-cheating mechanism in this document assumes this holds.

---

## 13. Cache & Token Economics

Everything in this section is a **design hypothesis** (§22). Each item is cheap to measure once a tokenizer and a corpus exist.

### 13.1 Prompt Cache

Prompt caching gives a price *discount* on cached prefix tokens, typically 50–90% depending on provider, with a minimum block size (around 1,024 tokens) and a TTL of minutes to an hour. It applies only when the prefix is byte-for-byte identical across calls. CIA maximises *hit rate*; the realised saving depends on loop tightness and must be measured.

**The breakpoint rule.** Caching is exact-prefix matching from token 0: one changed byte anywhere before the breakpoint invalidates every token after it. Segment order is therefore a design decision, not an implementation detail. Segments, in ascending order of change frequency:

1. **Tool definitions** — byte-identical for the whole session.
2. **Versioned spec and opcode table** (Tier 0) — changes only at a version boundary.
3. **Frozen dossier snapshot** — canonically ordered, deterministically formatted (§3.1, `cia fmt`).
4. **Append-only patch deltas and the conversation so far.**
5. **Latest diagnostic, `NEXT` packet, or `SSP` reply** — one short line at most.

Everything in 1–3 must be stable enough that only a milestone boundary changes it; anything that would place a timestamp, a session ID, an unordered map key or a hostname before the breakpoint does not go in the prompt at all.

* **Locked static prefix (Tier 0)**: `[Grammar & Opcode Table] + [Stdlib Signatures] + [SSP Schema]`, version-pinned. The **Supervisor Policy is not in this block** — it changes when a `GATE` is approved, and embedding it would bust the cache at exactly that moment.
* **Canonical section order** (§3.1) and **`cia fmt`** keep the dossier byte-stable.
* **Sparse register IDs** (§3.2): a one-line patch changes exactly one line. Sequential numbering would cascade.
* **Append-only patching**: the dossier stays in the prefix; edits are appended as `cia patch` deltas. Never re-inject a modified file.
* **`#registry` and signature folding are replaced atomically at milestones**, not continuously. Each replacement costs one cache miss. That cost is accepted — pretending it does not exist would be the mistake. Folding a verified `F`-block into a one-line stub is opt-in, performed at a turn boundary, only when the token saving clearly exceeds the cache cost.
* **Short supervisor replies** (`ANS|id=12|opt=A`) add almost nothing to the context suffix.
* **Freeze the tool schema and the sampling settings.** Editing a tool definition, or toggling a reasoning/effort setting mid-session, invalidates the cached prefix on the hosted APIs that expose those knobs. The model-facing tool surface is therefore deliberately small and byte-identical for the session — much smaller than the CLI surface in §20 — and a tool-schema change is a version event, performed at a milestone, never mid-task.
* **Minimum prefix sizes are per-model facts.** Providers differ, and a prefix below the threshold is simply not cached. The "around 1,024" above is a placeholder to replace with measured per-deployment values, not a constant to code against.
* **The TTL is a deadline the loop must beat.** Entries expire after minutes of inactivity, so a toolchain that compiles, tests and fuzzes in milliseconds keeps the prefix hot, while a 45-second build or a chatty turn lets it go cold. This is the strongest argument for the zero-token local plane (§14) that has nothing to do with the model.

### 13.2 Token Density

* **BPE-aware lexicon — measured (§31.4).** Pure opcodes are 1.00–1.12 tokens across eight modern vocabularies (`add`, `br`, `ret`, `try`, `len`, `field`), which is the best result in the language. Everything else costs more: dotted forms (`net.get`, `json.parse`) are 2.00; `r0` is 2.00; `res<i64,str>` is 5.25 and `map<str,i64>` is 6.12; `llm.call` is 3.00. The old hypothesis — "a modest per-line density gain over Python" — is **false as measured**: CIA is 11.6 tokens per line against Rust's 7.9 and Python's 7.5, because the mandatory `rN:type = ` prefix costs about half of every line. See §31.4 for the full table and what it does and does not imply.
* **No indentation semantics; one annotation**: indentation and free-form prose are a structural share of Python/TypeScript tokens. CIA has flat lines and only `#why` (§3.3). Measured (§31.4), Python still costs 7.5 tokens per line against CIA's 11.6, so whatever indentation saves, CIA's annotation prefix costs more. The audit does not decompose Python's per-line spend, so the indentation share remains unmeasured.
* **Batteries-included opcodes**: retries, timeouts, JSONPath, RE2 regex, structured `llm.call` are single lines.
* **Silent success**: passing checks print one short line. Verbose output only on error or `--verbose`.
* **Short tasks do not amortise.** An agent-language project reports −25% tokens against Python on a long task but **+18% on a short one**: the fixed overhead of spec, prompt and unfamiliarity dominates when the program is small. CIA's Tier 0 prefix must stay lean (§13.1), and §22.1 must report short tasks separately instead of averaging them into a win.
* **Versioned epochs** protect the cache when the opcode table itself changes: a v0.1 prefix and a v0.2 prefix never mix.

### 13.3 Semantic Density, Not Abbreviation

*Correction to §13.2, which said "the design avoids long identifiers". That was a guess. Two independent lines of evidence contradict it: this repository's own audit (§31) measures ~3% of source in opcode characters and recommends against abbreviating, and the semantic-density argument below says short names cost more than they save.*

* **Two kinds of token.** *Structural* tokens — braces, semicolons, indentation, `pub`/`fn`/`export`, scaffolding, type-relaundering ceremony — carry no information about the program. *Semantic* tokens — a descriptive field name, an explicit type, a label, a `#why` line — carry information the agent needs to make a correct edit; they are an investment. **Measured correction:** the claim that CIA "has almost none" of the structural kind is false. On the five-task corpus the audit's heuristic split puts semantic content at 22–41% of tokens (an estimate, not a tokeniser fact), and roughly half of every line is the `rN:type = ` prefix. CIA's structural cost is not ceremony — it is the annotation every line is required to carry (§31.4).
* **The rule.** Structural syntax and opcodes stay terse (§16.2, audited in §31). Names of `F` blocks, `#schema` types and fields are descriptive and have **no length cap**: `invoice_owner_id` beats `own`, `calculate_vat_adjusted_total` beats `vat`. `#why` stays (§3.3).
* **The grammar does not change.** `IDENT` is already `[a-z][a-zA-Z0-9_]*` (§16.1). This is a naming policy **[POLICY]**, not a syntax change, and `cia fmt` never renames.
* **Why it is cheap to allow.** A long name costs one or two extra tokens per occurrence and buys the patching agent the correct referent on every read. A wrong referent costs a retry — hundreds of tokens for a ten-token saving. Distinctive names also help the cache (§13.1): a patch changes one line, and the line is identifiable.
* **The cache economics, which decide the argument.** In a warm session the extra tokens are *cached input* (roughly 10–15% of full rate), while the tokens saved are reasoning and output tokens (roughly full rate, and typically several times the input price). Two extra cached tokens to avoid thirty uncached ones is not a close call. The one thing that really destroys the economics is mutating the prefix — not adding a word to it.
* **Where terseness still wins.** Registers stay `rN` (positional and mechanical, not names). Labels stay short and local. Opcodes stay as §16.2 defines them. Diagnostic `CODE`s stay words, never numeric shorthand (§9).
* **The model tier matters.** The Assembler (§15.1) is the weak or local model with the least spare reasoning budget. A name that costs it nothing to read and saves it a guess is worth more, not less, than the same name for the Architect — which is the opposite of the intuition that terseness helps small models.
* **Do not over-read the evidence.** The semantic-density paper's controlled experiment is on *log formats*, not code generation: compressing a human-readable log line into a symbolic form cut input tokens **17%** and raised total session cost **67%**, because the burden moved into the model's reasoning phase. That mechanism transfers plausibly to identifiers but has not been measured on code, and Vera (§2.3) reports the opposite extreme — no names at all — working well on its own benchmark. This subsection is therefore a hypothesis with a stated direction, decided by the naming ablation in §22.6, not a measured result.

---

## 14. Zero-Token Local Plane

The local toolchain does work that would otherwise cost model calls.

| Tool | What it does | Cost to the model |
| :--- | :--- | :--- |
| `cia fix` | Applies the `hint=` from Tier-1 diagnostics mechanically: inserts a `cast`, a `try`, a missing `#cap`. | $0$ tokens |
| `cia check` | Types, SSA, `#cap`, taint, secrets, auth. | $0$ |
| `cia test --mutate` | Runs the suite against every mutant, classifies. | $0$ |
| `cia fuzz` | 50k inputs, minimized seed on failure. | $0$ |
| `cia sim --seed <u64> --runs N` | Deterministic simulation: virtual clock, RNG, HTTP latency/timeouts/drops, DB busy locks, `spawn`/`join` scheduling, from one seed. Same seed ⇒ same failure, at zero model cost (§30.9). | $0$ |
| `cia check --stream` | Checks each line as it is produced and stops at the first *final* error, handing back the last clean checkpoint line (§32.5). | $0$ |
| `cia query --vault` | Searches the Verified Function Vault for a reusable pure block. | $0$ |
| `cia estimate` | Projects token and cost bounds before a task. | $0$ |

**Best-of-N local judging** **[POLICY]**: for a cheap or local Assembler, generate 4–8 candidate `F`-block bodies in one parallel batch, then let `cia check` + `cia test --mutate` + `cia fuzz` judge all of them locally, keeping the first verified winner. Hypothesis: ~20 ms. The model is paid for N attempts; the *judging* is free.

**Verified Function Vault.** Pure `F`-blocks with a `RECEIPT` and no effects are eligible for the Vault. `cia query --vault` matches a needed signature against vault entries and injects a `#verified` stub instead of asking the model to rewrite it. Entries are content-addressed by canonical hash. Hypothesis: ~150 tokens per avoided rewrite. The Vault is **not** in the static prefix; it is a separate block replaced at milestones (§13.1).

### 14.1 Self-Optimization Loops

Five compounding loops, all fed by `.cia.ledger`:

| Loop | Signal | Improves |
| :--- | :--- | :--- |
| Repair rules | Which `hint=` values the agent accepted vs. retried | `cia fix` coverage |
| Fuzz corpus | Seeds that found bugs | Fuzz input distribution |
| Vault ranking | Which vault entries were reused | Retrieval order |
| Opcode lexicon | Which opcodes the model most often mistyped | Token / synonym choices in the next version |
| Tokenizer fit | Measured token counts per construct | Opcode spelling in the next version |

All telemetry is local and anonymized. The optimizer is offline; it changes tooling, never the language at runtime.

---

## 15. Weak & Strong Model Routing

### 15.1 Architect / Assembler

* **Architect (strong model, few calls)**: reads human intent, runs the pre-flight audit (`ASK`/`ACTION` batch), designs `#schema` and `#registry` signatures, assigns `#authority` / `auth<Role>` boundaries, *drafts* oracle tables and `O#sec` for human approval, writes `F` signatures.
* **Assembler (weak or local model, many calls)**: fills in the flat `F`-block bodies under `--scope-lock`, using Best-of-N local judging, iterating `cia patch → cia fix → cia check → cia test --mutate → cia fuzz` until the Orchestrator issues a `RECEIPT`. Bounded by `--max-tokens` circuit-breakers.
* **Dispute**: when the Assembler believes an approved oracle is wrong, it emits `DISPUTE` (§10.2). A human decides.

CIA compresses the *implementation* skill floor. It does not compress the *design* skill floor.

### 15.2 What SSA Does and Does Not Do for Weak Models

Flat SSA with explicit types makes every dependency **local and greppable** — each line names exactly what it reads. This is a real aid to patching. It is **not** true that a model "only reasons over 3–5 registers at a time": the canonical example uses 25 registers with loop-carried block parameters, and register pressure grows with function size. SSA removes value *mutation*, not data-flow tracking. Correctness of a whole function remains a global constraint, and small models are demonstrably weaker at exactly that. Hypothesis to test (§22.2), not a fact.

### 15.3 Grammar-Constrained Decoding

* **What it guarantees**: zero *parse* errors — on self-hosted open-weight models with a grammar-enabled sampler (`llguidance`, XGrammar, GBNF-style masks over §16.1).
* **What it does not**: single-assignment, use-before-def, type agreement, label arity, `auth<Role>` provenance are context-sensitive. No CFG mask can enforce them. Those still fail at `cia check` and enter the repair loop.
* **Where it is unavailable**: hosted APIs generally do not expose the sampler. The Architect and any hosted Assembler get no GCD benefit.
* **What a partial constrainer does**: it *hurts*. June 2026 work reports that a constrainer that is misaligned with the target language, or incomplete over it, produces worse output than unconstrained decoding: the mask shifts the distribution and the model spends its probability mass on grammatical nonsense instead of on the intent. A mask is net-positive only when it is sound *and* complete over the language it claims to enforce.
* **Why that applies directly to CIA**: CIA's remaining error classes are context-sensitive — single assignment, block-parameter arity, use-before-def, `#cap` reconciliation. A line-level CFG mask cannot express any of them, so a "CIA mask" built today is the incomplete-constrainer case by construction. That is the technical reason for the deferral, independent of the security reason in §30.1.

### 15.4 IR-Like Syntax Is a Hypothesis

CIA's SSA form resembles LLVM IR, WAT, and RISC assembly. Models have seen large amounts of compiler-emitted IR, but they are empirically weaker at *writing* IR than Python, and most IR in pre-training is compiler output, not hand-written algorithmic code. The honest claim: IR-like syntax reduces zero-shot *surface-syntax* errors. Fluency must be earned (§22.3).

---

## 16. Language Reference (v0.1)

This section is normative. A coding agent with no other context can write `.cia` from it.

### 16.1 Formal Grammar

Properties:

* **Line-oriented, newline-delimited.** One instruction per line. Indentation is cosmetic.
* **Strict LL(1).** The first token of every line decides its form. No backtracking. The type keywords and opcodes are **reserved**, so `Type` is decided on one lookahead. *(Correction to v5: the reserved list omitted `res`, `opt`, `arr`, `map`, `task`, `tainted`, `secret`, `auth`, `mints`, and the opcode names; without them `Type ::= … | IDENT` is not LL(1).)*
* **Pure SSA with block parameters.** No `phi`, no mutable variables. Maps 1:1 to Cranelift IR.
* **Canonical section order**: `#cap` → `#secret` → `#authority` → `#ext` → `#schema` → `F` → `M` → `T`.

```ebnf
(* CIA v0.1 Grammar — newline-delimited, LL(1), GCD-compatible *)
(* Reserved: all Opcode names; call ext.call try need spawn join ask gate emit
   ret jmp br trap from to up down mints true false unit
   i64 f64 bool str bytes arr map opt res task tainted secret auth
   #why (directive)                                                        *)

Program     ::= CapDecl SecretDecl* AuthDecl* ExtDecl* SchemaDecl*
               FuncDecl+ MigDecl* TestDecl* OracleDecl* EOF ;

(* --- Directives ----------------------------------------------------------- *)
CapDecl     ::= "#cap" CapItem ( "," CapItem )* NL ;
CapItem     ::= CapName ( "(" CapArg ( "," CapArg )* ")" )? ;
CapName     ::= "net" | "fs" | "db" | "wasm" | "ffi" | "ipc" | "env" | "llm" | "sup" ;
CapArg      ::= STRING | "secret" "=" STRING | IDENT "=" STRING ;
WhyDecl     ::= "#why" STRING NL ;                 (* ≤120 chars; own line, immediately before an F or T decl *)
SecretDecl  ::= "#secret" UPPER NL ;
AuthDecl    ::= "#authority" IDENT "mints" UPPER NL ;
ExtDecl     ::= "#ext" ExtKind IDENT "(" ParamList? ")" "->" Type EffectList? STRING NL ;
ExtKind     ::= "wasm" | "c" | "ipc" ;
SchemaDecl  ::= "#schema" SchemaTag? SchemaIdent "{" NL FieldDecl+ "}" NL ;
SchemaTag   ::= "@persist" ;
FieldDecl   ::= IDENT ":" Type NL ;

(* --- Functions ------------------------------------------------------------ *)
FuncDecl    ::= WhyDecl? "F" IDENT "(" ParamList? ")" "->" Type EffectList? NL Block+ ;
ParamList   ::= Param ( "," Param )* ;
Param       ::= REG ":" Type ;
EffectList  ::= "!" IDENT ( "," IDENT )* ;

Block       ::= LABEL BlockParams? NL Inst* Terminator ;
BlockParams ::= "(" ParamList ")" ;

(* --- Instructions --------------------------------------------------------- *)
Inst        ::= Target ( ":" Type )? "=" OpExpr NL ;   (* annotation optional in
               syntax, required by v0.1 verification — see §16.1.1. LL(1) holds:
               the token after Target decides ":" vs "=".                       *)
Target      ::= REG | "_" ;
OpExpr      ::= Literal
             | Opcode Atom*
             | "call" IDENT "(" AtomList? ")"
             | "ext.call" IDENT "(" AtomList? ")"
             | "try" REG TRY_LABEL          (* target declares exactly one str param *)
             | "need" REG NEED_LABEL        (* target declares zero params *)
             | "spawn" IDENT "(" AtomList? ")"
             | "join" REG+                 (* first REG is target; rest are tasks *)
             | "ask" STRING "[" StringList "]"
             | "gate" STRING Atom
             | "emit" IDENT Atom ;

(* --- Terminators ---------------------------------------------------------- *)
Terminator  ::= "ret" Atom NL
             | "jmp" JumpTarget NL
             | "br" Atom JumpTarget JumpTarget NL
             | "trap" STRING NL ;
JumpTarget  ::= LABEL ( "(" AtomList ")" )? ;

(* --- Migrations, tests, oracles ------------------------------------------ *)
MigDecl     ::= "M" IDENT "from" INT "to" INT NL "up" NL Block+ "down" NL Block+ ;
TestDecl    ::= WhyDecl? "T" IDENT TestFlag* NL MockDecl* Block+ ;
TestFlag    ::= "#sec" | "#expect_fail" | "#no_mutate" ;
MockDecl    ::= "#mock" MockTarget "->" MockBody NL ;
MockTarget  ::= Opcode Atom*                    (* atoms match the call's args by position; literals filter, REG binds *)
             | "ext.call" IDENT REG*         (* REGs bind the call's args in order for a lambda body *)
             | "gate" STRING ;
MockBody    ::= Literal | Lambda ;           (* Lambda: input-dependent, pure ops only *)
Lambda      ::= OpExpr ;                    (* may reference the REGs bound in MockTarget; must be pure (no res, no effects) *)
OracleDecl  ::= "O" IDENT OracleFlag* NL OracleRow+ ;   (* lives in oracles.cia, read-only *)
OracleFlag  ::= "#sec" ;
OracleRow   ::= ( "#in" | "#out" ) KvList NL ;

(* --- Types ---------------------------------------------------------------- *)
Type        ::= "i64" | "f64" | "bool" | "str" | "bytes" | "unit"
             | "arr" "<" Type ">"
             | "map" "<" Type "," Type ">"
             | "opt" "<" Type ">"
             | "res" "<" Type "," Type ">"
             | "task" "<" Type ">"
             | "tainted" "<" Type ">"
             | "secret" "<" Type ">"
             | "auth" "<" UPPER ">"
             | "ctx"                             (* structured context buffer for sub-agent invocations *)
             | "obj"                              (* unknown-shape JSON; readable via `field` after `json.parse` with `#schema` *)
             | SchemaIdent ;                      (* a declared #schema name; checked at verify *)
SchemaIdent ::= [A-Z][a-zA-Z0-9_]* ;          (* schema names are Capitalised, ≥2 chars *)
UPPER       ::= [A-Z][a-zA-Z0-9_]* ;          (* role and secret names: PayoutApprover, API_KEY — Capitalised, >=2 chars *)

(* --- Lexical -------------------------------------------------------------- *)
REG         ::= "r" [0-9]+ ;                  (* immutable handle; gaps allowed *)
LABEL       ::= "@" [a-zA-Z0-9_]+ ;
TRY_LABEL   ::= LABEL ;                       (* verifier: BlockParams = ( REG ":" "str" ) *)
NEED_LABEL  ::= LABEL ;                       (* verifier: BlockParams absent *)
IDENT       ::= [a-z][a-zA-Z0-9_]* ;          (* lower-case: opcodes, functions, params *)
Opcode      ::= [a-z][a-z0-9]* ( "." [a-z][a-z0-9]* )? ;  (* excludes reserved; br_ge etc. are sugar forms *)
INT         ::= "-"? [0-9]+ ;
FLOAT       ::= "-"? [0-9]+ "." [0-9]+ ;
BOOL        ::= "true" | "false" ;
STRING      ::= '"' ( [^"\\] | "\\" ["\\nrt] )* '"' ;
AtomList    ::= Atom ( "," Atom )* ;
Atom        ::= REG | Literal ;
Literal     ::= INT | FLOAT | BOOL | STRING | "unit" ;
StringList  ::= STRING ( "," STRING )* ;
KvList      ::= IDENT "=" Literal ( "," IDENT "=" Literal )* ;
NL          ::= "\n"+ ;
```

**Verdict on the v5 grammar.** The v5 grammar was LL(1)-sound for every line of its own example except `try`: `try REG LABEL` carried no error argument, yet `@deny(r6:str)` expected one. The `TRY_LABEL` constraint above fixes that. `trap` was used in the example and grammar but missing from the opcode table; it is listed in §16.2.

**Keyword vs. schema-name ambiguity.** Declaration keywords are single uppercase letters (`F`, `T`, `O`, `M`), and `SchemaIdent` and `UPPER` also start uppercase. To keep the first token unambiguous, **a `#schema` name must be at least two characters** (`Item`, `User`) **[ENFORCED]** — `F`, `T`, `O`, `M` on their own are always declarations. Function names are lowercase (`IDENT`); role and secret names are `UPPER` (`PayoutApprover`, `API_KEY`); schema names are Capitalised. `SchemaIdent` and `UPPER` share a lexical pattern; the **verifier** resolves them by declaration kind (`#schema` vs `#authority`/`#secret`), and rejects a name declared as both. *(Correction to v5: it used uppercase `PayoutApprover` and `API_KEY` while its `IDENT` rule required lowercase — the canonical example did not parse under its own grammar.)*

### 16.1.1 Optional Annotation, Required by v0.1

An assignment may now be written `r10 = add r4 r9`. The v0.1 verifier **rejects** it, with the same message it would give for any other missing information:

```text
E|L14|C01|TYPE_ANNOTATION_REQUIRED|fn=charge_card|block=@body|hint=add `:TYPE` after the target, or pass --infer
```

**Why the grammar allows it while the language forbids it.** Two reasons, both about measurement. The Step-4 trial has to compare one syntax against the other with the *same* binary and the same verifier; if the annotation is a grammar requirement, the leaner variant needs a second parser release and a corpus rewrite that can never be a like-for-like comparison. And a parser that accepts both costs one optional production, whereas retrofitting one later means re-releasing the grammar.

**What the measurement already says about whether the leaner variant wins.** Dropping local annotations saves **887 of 5232 tokens (17.0%)** on the five-task corpus, which would leave CIA at roughly 4326 against Rust's 3898 (eight-vocabulary mean) — still **+11%**, so it shrinks the gap without closing it (§31.4). More importantly for design, only **156 of those 887 tokens (3.0%)** sit on scalar annotations that an opcode signature determines with certainty (`i64`, `str`, `bool`). The other **731 (14.0%)** are composite types — `res<…>`, `opt<…>`, `arr<…>` — mostly on `db.query`, `net.get`, `json.parse` and `llm.call`, whose result type comes from the schema or the remote contract and is *not* recoverable from the opcode. Removing those annotations does not remove the information; it moves it somewhere the compiler cannot see.

**What `--infer` is and is not.** In v0.1 it is a **measurement mode**: it suppresses `TYPE_ANNOTATION_REQUIRED`, marks the program as unannotated, and nothing downstream may claim verification for it — no `cia build`, no receipt, no `PASSED`. It is not an inference engine, and `cia check --infer` on a program that would fail the type pass must still fail it. `cia fix` may only insert a type it has seen in the same `F` block; it may never guess one, because a guessed annotation is worse than a missing one: the missing one is a diagnostic, the guessed one is a false green.

### 16.2 Core Opcode Table (v0.1)

Opcode spellings are chosen to be *friendly* to common BPE tokenizers; they are **not** guaranteed single tokens. That must be audited (§22.1).

#### Pure Compute, Logic & Conversion — no `#cap`

| Opcode | Signature | Semantics |
| :--- | :--- | :--- |
| `add`, `sub`, `mul` | `a:N b:N -> N` | Checked arithmetic (`i64` or `f64`); overflow is a `trap`. |
| `div`, `mod` | `a:i64 b:i64 -> res<i64,str>` | Returns `Err` on zero division. |
| `eq`, `ne`, `lt`, `le`, `gt`, `ge` | `a:T b:T -> bool` | Strict same-type comparison. |
| `and`, `or`, `xor`, `not` | `bool … -> bool` | Pure boolean logic. |
| `cast.i64`, `cast.f64`, `cast.str` | `a:T -> res<U,str>` | Explicit fallible conversion. |
| `ok`, `err` | `a:T -> res<T,E>` | Construct a `Result`. |
| `some`, `none` | `a:T -> opt<T>` | Construct an `Option`. |
| `validate` | `x:tainted<T> "rule" -> res<T,str>` | Sanitize; the only way `tainted<T>` becomes `T`. |
| `auth.mint` | `-> auth<Role>` | Mint a linear auth token. **Compile-restricted** to the `#authority` function. |
| `len` | `a:arr<T>\|str\|bytes -> i64` | Element count or UTF-8 byte length. |
| `arr.new`, `arr.push`, `arr.get` | `… -> arr<T>` / `arr<T> T -> arr<T>` / `arr<T> i64 -> opt<T>` | Arena-backed arrays; `arr.get` never panics. |
| `map.new`, `map.get`, `map.set` | `…` | Deterministic arena map; `map.get -> opt<V>`. |
| `field` | `s:Schema "name" -> T` | Zero-cost compile-time offset read. |
| `json.parse` | `tainted<str> -> res<T,str>` | Schema-validating; unwraps taint into typed `#schema`. |
| `json.dump` | `T -> str` | Canonical sorted-key dump; rejects `secret<T>`. |
| `json.query` | `obj "JSONPath" -> arr<obj>` | JSONPath selection on a parsed JSON value — **deferred to v0.2**; v0.1 requires explicit field access via `field` or `#schema`. |
| `str.fmt`, `str.split`, `str.match` | `…` | Safe format (rejects `secret<T>`); split; RE2 linear-time match. |

#### Control Flow & Interop

| Form | `#cap` / effect | Semantics |
| :--- | :--- | :--- |
| `try r1 @err` / `? r1 @err` | none | Unwrap `res<T,E>`; bind `T` or jump to `@err(e)`. `?` is sugar for `try`. |
| `need r1 @miss` | none | Unwrap `opt<T>`; bind `T` or jump to `@miss`. |
| `jmp @L(args)` / `loop @L(args)` | none | Jump; args bind `@L`'s parameters. `loop` is a synonym for `jmp` to a parameterised label, making loop-carried SSA explicit. |
| `br cond @T(args) @F(args)` / `br_ge`/`br_gt`/`br_lt`/`br_le`/`br_eq`/`br_ne` | none | Conditional terminator; `cond:bool`. Family forms `br_ge a b @L` are sugar for `br (ge a b) @L @next`. |
| `ret atom` | none | Return; arena freed in O(1). |
| `trap "msg"` | none | Abort with a FAIL tuple. Not catchable. |
| `call fn(args)` | callee's effects | Static call within the dossier. |
| `spawn fn(args)` / `join t0 t1` | callee's effects | Structured concurrency; isolated arenas; value moves. |
| `ext.call name(args)` | `wasm` / `ffi` / `ipc` | Invoke a declared `#ext` binding. |
| `move rD rS` | none | Transfer ownership; `rS` is invalidated. Moves are implicit across `spawn`/`join`; `move` is explicit within a function. |

#### Privileged — `#cap` and effect required

| Opcode | `#cap` / effect | Semantics |
| :--- | :--- | :--- |
| `net.get`, `net.post`, `net.req` | `net("domain")` / `!net` | Domain-locked HTTP; returns `res<tainted<str>,str>`; `net.req` is parameterized with inline timeout/retry. Accepts `secret<str>` only if bound to that domain. |
| `fs.read`, `fs.write`, `fs.list`, `fs.exists` | `fs("path")` / `!fs` | Path-jailed. `fs.read -> res<tainted<str>,str>`; `fs.write` rejects `tainted<T>`. `fs.exists -> res<bool,str>`. |
| `db.query`, `db.exec` | `db("name")` / `!db` | Parameterized SQL only; rejects `tainted<T>`. |
| `sys.secret` | `env` / `!env` | Load a `#secret` as `secret<T>`. |
| `sys.env`, `sys.time`, `sys.exit` | `env` / `!env` | Read env vars (`res<str,str>`); clock; exit. |
| `llm.call` | `llm("model")` / `!llm` | Structured sub-model call; input/output validated against `#schema`; returns `res<tainted<T>,str>`. |
| `gate "id" atom` | `sup` / `!sup` | Suspend; emit `GATE`; resume on `ALLOW`. |
| `ask "q" ["a","b"]` | `sup` / `!sup` | Emit `ASK`; bind the reply as `str`. |
| `emit "topic" atom` | `sup` / `!sup` | Emit a `NEXT`/`PRIO` field. |
| `ui.box`, `ui.text`, `ui.input`, `ui.btn`, `ui.bind` | none | GUI primitives for `cia preview`. |

#### Test-only opcodes — legal only inside `T`-blocks

| Opcode | Signature | Semantics |
| :--- | :--- | :--- |
| `assert.eq`, `assert.ne`, `assert.lt`, `assert.gt`, `assert.neq` | `a:T b:T -> unit` | Compare; on failure emit a `FAIL` tuple (§9.2) with both values. Target is `_`. `assert.neq` is a synonym for `assert.ne`; the README's spelling is supported for compatibility. |
| `#mock` (directive) | `target -> body` | Intercept an opcode, `ext.call`, or `gate` with a literal or pure lambda (§16.5). |

Every opcode used in §16.3 and §16.4 is defined in §16.2. A `T`-block may use any production opcode plus these test-only forms.

### 16.3 Minimal First Program

Before the canonical example, the smallest useful dossier. Every agent should be able to produce this from §16.1–16.2 alone:

```text
#cap env

F scale_add(r0:i64, r1:i64) -> i64
@0
  r2:i64 = mul r0 r1
  r3:i64 = add r0 r2
  ret r3

T scale_add_ok
@0
  r0:i64 = call scale_add(100, 20)
  _:unit = assert.eq r0 2100
  ret unit
```

No capabilities are needed beyond `env` (which every dossier has). One function, one block, three instructions, one self-test. `scale_add(100, 20) = 100 + 100×20 = 2100`. `cia check` passes; `cia test` prints `TEST|pass=1/1|mut=KILLED(3/3)EQUIV(0/0)SURVIVED(0)|…` — every mutant (`mul→r0` gives 200, `add→r2` gives 2000, `ret→unit` fails the type) changes the result.

### 16.4 Canonical Program

A complete, grammar-valid dossier exercising `#cap` secret-domain binding, `#secret`, `#authority`, `#ext wasm`, `#schema`, `auth<PayoutApprover>`, `tainted<str>` sanitization, block parameters, `gate`, and a `T` self-test.

```text
#cap net("api.example.com", secret="API_KEY"),wasm("tax_calc.wasm"),env,sup
#secret API_KEY
#authority verify_session mints PayoutApprover

#ext wasm calc_vat(r0:i64, r1:str) -> i64 "tax_calc.wasm#calc_vat"

#schema Item {
  price:i64
  country:str
}

#why "verify_session: bearer token in, linear PayoutApprover proof out"
F verify_session(r0:tainted<str>) -> res<auth<PayoutApprover>,str>
@0
  r1:res<str,str> = validate r0 "bearer_jwt"
  r2:str = try r1 @deny
  r3:bool = ne r2 ""
  br r3 @grant @deny("empty_token")
@grant
  r4:auth<PayoutApprover> = auth.mint
  r5:res<auth<PayoutApprover>,str> = ok r4
  ret r5
@deny(r6:str)
  r7:res<auth<PayoutApprover>,str> = err r6
  ret r7

#why "sum: VAT-inclusive total of items priced below 50, gated before payout"
F sum_discounted(r0:auth<PayoutApprover>, r1:str) -> res<i64,str> !net,wasm,env,sup
@0
  r2:secret<str> = sys.secret "API_KEY"
  r3:res<tainted<str>,str> = net.get r1 r2
  r4:tainted<str> = try r3 @fail
  r5:res<arr<Item>,str> = json.parse r4
  r6:arr<Item> = try r5 @fail
  r7:i64 = len r6
  jmp @loop(0, 0)
@loop(r8:i64, r9:i64)
  r10:bool = lt r8 r7
  br r10 @body @finish(r9)
@body
  r11:opt<Item> = arr.get r6 r8
  r12:Item = need r11 @oob
  r13:i64 = field r12 "price"
  r14:str = field r12 "country"
  r15:bool = lt r13 50
  br r15 @add_item @next(r9)
@add_item
  r16:i64 = ext.call calc_vat(r13, r14)
  r17:i64 = add r9 r16
  jmp @next(r17)
@next(r18:i64)
  r19:i64 = add r8 1
  jmp @loop(r19, r18)
@finish(r20:i64)
  _:unit = gate "approve_payout_total" r20
  r21:res<i64,str> = ok r20
  ret r21
@oob
  r22:res<i64,str> = err "idx_oob"
  ret r22
@fail(r23:str)
  r24:res<i64,str> = err r23
  ret r24

T verify_sum_ok
#mock sys.secret "API_KEY" -> "test_key"
#mock net.get "https://api.example.com/items" -> "[{\"price\":20,\"country\":\"NL\"},{\"price\":80,\"country\":\"NL\"}]"
#mock ext.call calc_vat r13 r14 -> sub r13 16
#mock gate "approve_payout_total" -> unit
@0
  r0:tainted<str> = "valid.jwt.token"
  r1:res<auth<PayoutApprover>,str> = call verify_session(r0)
  r2:auth<PayoutApprover> = try r1 @tfail
  r3:res<i64,str> = call sum_discounted(r2, "https://api.example.com/items")
  r4:i64 = try r3 @tfail
  _:unit = assert.eq r4 4
  ret unit
@tfail(r5:str)
  trap "unexpected_err"
```

**Trace.** Items are `{20, NL}` and `{80, NL}`. Only 20 is `< 50`, so `calc_vat(20, "NL")` is called once; the mock lambda binds `r13=20` and returns `sub 20 16 = 4`. The sum is **4**, and `assert.eq r4 4` passes.

**Why the mock is a lambda and not a constant.** v5 mocked `calc_vat` as the constant `24`. A constant mock makes the test false-green under CIA's own mutation rule: `lt r13 50 → gt` survives (80 is > 50, calls the mock, still 24), and `add r9 r16 → r16` survives (0 + 24 = 24). With an input-dependent mock, `lt → gt` yields `80 − 16 = 64 ≠ 4` and is killed; `add → r16` yields 4, so it is a genuine `SURVIVED` candidate — but `add` is in the arithmetic-identity class and `r9 + r16 → r16` is only equivalent when `r9 = 0` on the single iteration, which a second oracle row (two items under 50) breaks. The self-test now *can* fail, which is the whole point. Lambda bodies must be pure (no `res`-returning ops, no effects) so they never need a `try`.

**This is still a self-test, not an oracle.** The acceptance oracle for `sum_discounted` lives in `oracles.cia` (§12.1), uses a Supervisor-controlled fixture instead of `#mock`, and was written by a human who never saw this body.

**Deliberate infeasibility.** `need r11 @oob` can never fire: `lt r8 r7` at the top of the loop bounds the index. `cia check` emits `I|INFEASIBLE_ERR` and the site is exempt from coverage (§8.4). This is by design and demonstrates the exemption.

### 16.5 Test Flags and Mocks

| Flag | Meaning |
| :--- | :--- |
| `#sec` | Security self-test: exercises denial paths (forged token, cross-tenant access). Still a self-test. |
| `#expect_fail` | The test is expected to produce a `FAIL`; used to check that a defence actually fires. |
| `#no_mutate` | Exclude from mutation runs (for inherently unstable fixtures). Reviewed by the Orchestrator; overuse is flagged. |

`#mock` targets: any opcode, `ext.call name` (optionally followed by registers to bind for a lambda), or `gate "id"`. **Target atoms match the call's arguments by position**: a literal atom is a filter (the mock fires only when that argument equals it), and a register atom binds that argument for use in the body. The body is either a literal or a lambda over the bound registers; lambda bodies must be pure. **Mocks are only legal inside `T`-blocks** (§8.1).

---

## 17. Production Primitives

* **Deterministic flight recorder (`cia replay`)**: because every non-deterministic input (`net`, `fs`, `db`, `sys.time`, `llm`) passes through a `#cap` effect opcode, production runs can optionally record a compact binary **Effect Trace**. `cia replay trace.bin` reproduces a crash offline inside the agent's local loop, deterministically.
* **Audit ledger (`.cia.ledger`)**: append-only; records every signed `RECEIPT`, `ASK` decision, `GATE` approval, `#cap`/`#authority` change, token spend, and `REPORTED` issue. `cia changelog` and `cia rewind` are views over it. Git stores three artifacts: the dossier, `oracles.cia`, and the ledger.
* **Secret hygiene (`cia redact`)**: entropy and pattern scanners reject builds containing suspected literal credentials (`E|SECRET_LITERAL_DETECTED`). Secrets are declared via `#secret NAME`, loaded as `secret<T>`, and statically blocked from logs and unbound domains.
* **Schema migrations (`M`-blocks)**: modifying a `@persist` `#schema` blocks `cia build --release` unless a deterministic, idempotent `M name from 1 to 2` with `up` and `down` blocks exists, is verified against fixture snapshots by `cia test`, and is approved via `GATE`.

---

## 18. Not Enforced & Known Breakages

### 18.1 What CIA Does Not Enforce

| Not enforced | Why | What carries the load instead |
| :--- | :--- | :--- |
| Output-derived tests | An agent that observes `got=90` can pin `assert.eq r0 90`; mutation testing *rewards* this. | Human-authored oracles (§12). |
| Plausible stubs | `net.get` followed by `add r1 0` passes every data-flow check. | Mutation + fuzz + oracles. |
| Prompt-injected goals | Nothing in the toolchain can tell a legitimate requirement from an injected one. | Supervisor approval of `ASK`/`GATE`; scope lock; `cap_diff`. |
| Correctness | All of the above only prove the agent did *something* that passes. | Human oracles, review of oracles, time. |
| Tooling integrity on the agent's host | If the agent can invoke `cia` and read its key, it can forge anything. | Off-host trust root (§7.3). |
| Tier classification | Whether a decision is "no business consequence" is the agent's judgement. | Disclosure in `NEXT`; supervisor review. |
| Business-logic flaws (IDOR, etc.) | Types cannot express *whose* record this is. | `O#sec` oracles, fuzz, review. |

### 18.2 Known Breakages

* **`#ext c` leaves the sandbox.** Gated by `#cap ffi` and a `GATE`; still the largest hole in the model.
* **Wasm's linear-memory sandbox is weaker than native + seccomp.** `#cap` must be re-implemented on the WASI host side; until then `wasm` is a production *candidate*.
* **Registry and Vault updates bust the cache.** Accepted; minimised by atomic replacement at milestones.
* **GCD unavailable on hosted models.** The Architect gets no syntax guarantee.
* **Oracle disputes serialise.** A human must adjudicate `DISPUTE`; the Assembler waits.
* **Constant mocks make tests false-green.** Mitigated by the lambda form and by non-vacuity; not eliminated for self-tests. Oracles do not use mocks at all.
* **CIA is 38% larger than idiomatic Rust on the measured corpus (§31.4).** 5236 vs 3793 tokens over five tasks, 0/5 won, consistent across eight vocabularies. The design's compactness claim is contradicted by measurement, and the fallback thesis — fewer retries, free local verification, cache economics — is not yet measured at all.
* **The TCB is small but real.** Verifier, allocator, runtime shim. Fuzz them as hard as the applications.

### 18.3 Open Design Items

* Exact mutation-class thresholds per category.
* Whether `gate` survives AOT to Wasm, or is VM-only.
* `#registry` / Vault growth strategy for very large repositories (per-module registries, pagination).
* Whether signature folding should ever be automatic.
* A `Lambda` grammar for `#mock` that is expressive enough without becoming a second language.
* Whether `ui.*` should be in v0.1 at all, or deferred to v0.2.
* Whether termination checking (§30.6) is enforceable in v0.1 without a measurable retry cost, and whether `#diverge` should be an effect or a directive.
* Whether the contract-lowering audit (§30.8) can be exact on Cranelift and on the direct Wasm emitter, or needs a backend-obliged side table.
* Whether `gate` batching (§11) can be proven independent from the call graph alone, or needs a data-flow witness.

---

## 19. End-to-End Lifecycle

1. **Intent & policy.** The Technical Supervisor provides a goal, human-authored oracles (`oracles.cia`, `O#sec`), per-function `--max-tokens` budgets, and the Supervisor Policy via the Handler (`cia ui` or CLI). `cia estimate` projects token and cost bounds; `cia query --vault` checks for reusable verified blocks.
2. **Pre-flight audit (Architect).** The strong model audits requirements against `#registry` and emits *all* missing requirements and manual prerequisites in one batched `ASK` + `ACTION` card. Once approved, it writes `#schema`, `#authority`, `F` signatures, *drafts* oracle tables for human approval, and writes its own `T` self-tests.
3. **Compiled loop (Assembler).** The weak or local model fills `F`-block bodies under `--scope-lock` using Best-of-N, iterating `cia patch → cia fix → cia check → cia test --mutate → cia fuzz`. The local plane repairs mechanical slips at zero tokens.
4. **Consequential gates.** Any `gate` opcode, `@persist` migration, `#authority` grant, or `#cap` / `#ext c` upgrade pauses execution and presents a `GATE` card with a runtime-computed `cap_diff`.
5. **Verified handoff (`NEXT`).** The Orchestrator — in its separate trust domain — verifies the closure against the human oracles, issues a signed `RECEIPT`, folds verified functions into `#registry` and eligible pure blocks into the Vault, builds the release binary, appends the milestone to `.cia.ledger`, feeds anonymized telemetry to the offline optimizer, and emits a `NEXT` card with `decided[]`, `REPORTED` issues, and `PRIO` options. The Supervisor runs `cia preview`.

---

## 20. CLI Reference

Planned as a single standalone binary. Nothing exists yet.

| Command | Phase | Function |
| :--- | :--- | :--- |
| `cia check <file>` | 1 | Lex, parse, type check, SSA, `#cap` ∩ policy, taint/secret/auth, data-flow checks, infeasible-path proof. Emits §9.1. |
| `cia fix <file>` | 1 | Apply `hint=` mechanically. Zero tokens. |
| `cia test <file>` | 2 | Run `T`-blocks with mocks; non-vacuity; effect-boundary coverage. Emits §9.3. |
| `cia test --mutate <file>` | 5 | Mutation testing with quarantine list. |
| `cia fuzz <file>` | 5 | Type-directed fuzzing with seed minimization. |
| `cia sim --seed <u64> --runs N` | 4 | Deterministic simulation: virtual time, RNG, network/lock faults, replay by seed. |
| `cia check --stream` | 3 | Line-boundary incremental checking; emits the last clean checkpoint for mid-generation repair. |
| `cia run <file>` | 2 | Execute under deterministic limits. |
| `cia replay <trace.bin>` | 5 | Deterministic replay of a recorded Effect Trace. |
| `cia patch <file> --line N "…"` | 1 | Atomic line replacement, then `cia check`. Refuses out-of-lock writes. |
| `cia fmt <file>` | 1 | Normalise whitespace and opcode synonyms. **Never renumbers.** |
| `cia build --release` | 4 | Optimized native binary. Blocked without receipts and a passing oracle run. |
| `cia build --target wasm` | 4 | Wasm; production *candidate* (§18.2). |
| `cia redact <file>` | 1 | Secret literal scan. |
| `cia registry` | 6 | Regenerate `#registry` from verified functions. |
| `cia query --vault` | 8 | Search the Verified Function Vault. |
| `cia estimate` | 6 | Project token and cost bounds. |
| `cia diff --hash` | 6 | Structural diff by canonical hash. |
| `cia receipt verify <file>` | 6 | Verify an Orchestrator signature against the closure. |
| `cia ui` / `cia preview` | 7 | Handler UI; live app render. |
| `cia inspect` / `cia changelog` / `cia rewind` / `cia budget` | 7 | Ledger and state views. |
| `cia oracle run <oracles.cia>` | 6 | Run human oracles against the dossier. Orchestrator-only. |

`cia redact` was deferred from earlier drafts to a pre-commit hook; it is listed here because the `secret<T>` type makes it a language concern.

---

## 21. Design Reconciliation

This document merges four sources. Where they disagreed, this is what won and why.

| Topic | v1 (README) | v2 | v5 (authoritative for content) | **This FDD** | Why |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Name | C-IA | CIA | CIA | **CIA** | One name. |
| Unwrap | `?` | `?` | `try` / `need` | **`try` / `need`** | v5; `opt<T>` needs its own. |
| Error arg | implicit | implicit | grammar omitted it | **`try` target declares one `str` param** | Fixes v5's `try r1 @deny` arity bug. |
| Registers | sequential | `r.N.M` | `rN`, gaps | **`rN`, gaps allowed, no renumbering** | Writer's choice; fewer dots than `r.N.M`, no cascade. |
| Capabilities | `#cap` | `#cap` + `!effects` | `#cap` + `!effects`, `#cap` as grant | **Request ∩ Policy, then `!effects`** | Fix A. |
| Receipts | none | orchestrator | toolchain-signed | **Orchestrator-signed, off-host** | Fix A. |
| `verify_cmd` | — | shell string | shell string | **`check` closed enum** | Fix B — RCE. |
| Oracles | — | Architect drafts | Architect writes "immutable" | **Human-authored `O`-files, read-only; `T` never counts** | Fix C — load-bearing. |
| GCD | — | "mathematically zero" | "mathematically zero" | **Zero parse errors, self-hosted only** | Fix D. |
| Err coverage | — | every `?` | every `try`/`need` | **Effect boundaries only + infeasibility exemption** | Fix E1. |
| Mutation gate | — | 100% | 100% | **Threshold + EQUIVALENT quarantine** | Fix E2. |
| Constant return | — | all functions | all functions | **Effectful functions only** | Fix E3. |
| Comments | none | `#why\|`, `#ref\|` | none | **`#why "…"` on `F` only, ≤120 chars** | Fix G. |
| Audience | — | "non-coder" | "non-coder" | **Technical Supervisor** | Fix H. |
| LL(1) reserved set | — | — | incomplete | **Complete** | Audit finding. |
| Canonical example | — | — | constant mock; uppercase names under a lowercase `IDENT` rule | **Lambda mock; expected 4; `UPPER` token for roles/secrets** | Audit finding — v5 example was false-green and did not parse under its own grammar. |
| Diagnostics | `E\|L\|C\|…` | `SEV\|L\|C\|CODE\|k=v` | `ERR\|…` / `FAIL\|…` | **`SEV\|…` + `FAIL\|…` + `TEST\|…` + `RECEIPT\|…`** | One format per kind. |
| C target | production | inspection | Tier 2 FFI | **Gated escape hatch** | Leaves sandbox. |
| `DISPUTE` packet | — | proposed | — | **Adopted** | Fix I. |
| Numbers | asserted | hypotheses | asserted | **Hypotheses, with §22 to measure** | Fix I. |
| Identifiers | — | short | short | **Structural syntax and opcodes terse; names descriptive, no cap** | §13.2 guessed the opposite; §31 measured it, §13.3 corrects it. |
| GCD | "zero syntax errors" | "mathematically zero" | "mathematically zero" | **Parked; a partial mask is measured to make output worse** | §15.3, §30.1. |
| Dev codegen | TinyCC subprocess | TinyCC | TinyCC | **In-process Cranelift JIT / Winch** | No subprocess or linker in the inner loop (§4.1, §32.2). |
| Release codegen | LLVM | LLVM | LLVM/C99 | **Cranelift object + `mold`/`wild`; LLVM deferred** | One backend, one bug surface (§32.3). |
| Receipt | — | plaintext | toolchain-signed plaintext | **`RECEIPT\|…` display + DSSE/in-toto envelope + Verdict Record** | Closes Blocker #1 (§8.5.1). |
| Type annotation | implicit everywhere | required everywhere | required everywhere | **Optional in the grammar, required by v0.1 verification** | Keeps one binary for the `--infer` A/B (§16.1.1, §22.6) without weakening v0.1 |

**Preserved from v5 unchanged in substance:** single-file dossier (§3.1), formal grammar (§16.1), opcode table (§16.2), three security types (§6.2), `T#sec` / `O#sec`, `cia fuzz`, `cia replay`, `M`-blocks, `#ext` three-tier interop, `.cia.ledger`, Function Vault, Best-of-N, `cia fix`, Handler / `cia ui`, `opt<T>`, `#authority`, `#secret`, domain-bound secrets.

**Dropped from v5:** `cia redact` as a *pre-commit* concern (now a language concern via `secret<T>`); `#ref\|` (the ledger records issue links). **Added from README (v1):** `ctx` type (§16.1 grammar, not yet used in examples); `json.query` opcode (§16.2, deferred to v0.2); `move` opcode (§16.2, explicit within a function).

---

## 22. Validation Plan

The spec is honest about its numbers. This plan replaces them.

### 22.1 Tokenizer Benchmark

Take the same five programs — the canonical example plus four of increasing size — written in CIA, Rust, and Python. Count tokens under o200k, cl100k, Qwen, and DeepSeek tokenizers. Report per-construct costs (`res<str,str>`, `arr.get`, `@loop(...)`, a typical line). Output: a table in §13.2 replacing every "usually" and "almost always". **Run before Phase 4.**

### 22.2 Weak-Model Study

Give the same 30 tasks to a small local model in (a) Python, (b) Rust, (c) CIA with `cia check` + `cia fix` in the loop. Measure pass@1, tokens to first green, retries. Tests §15.2 directly. **Run before Phase 5.**

### 22.3 Teacher Competence

Before investing in the training-data bootstrap: have a frontier model write 50 CIA programs zero-shot against §16. Measure `cia check` pass rate and the error classes. If the teacher cannot write CIA, the student cannot either.

### 22.4 Latency

Measure `cia check`, `cia test --mutate`, `cia fuzz` on a 10 MB dossier. Replace every "ms" in §4, §8, §14.

### 22.5 The One Question

Everything above serves one question: *do LLMs write and patch flat-SSA CIA with fewer tokens and fewer retries than Rust or Python?* If the answer is no, the architecture is still useful — but the thesis needs rework before anything past Phase 3 is built.

**Half of that question now has an answer, and it is no.** On five tasks CIA costs 38% more tokens than Rust and 94% more than Python, across eight vocabularies (§31.4). That kills the *compactness* half of the thesis but says nothing about retries, which is the other half and the one that matters more. The Step-4 trial is now the load-bearing experiment, not a confirmation run.

### 22.6 Naming Ablation (decides §13.3)

Two peer projects point in opposite directions: Vera removes names entirely and reports strong results; the semantic-density argument says names are an investment (§2.3). Neither measured CIA, so run the experiment rather than pick a side.

* **Material.** Ten representative tasks, each dossier written twice from the same semantics: descriptive names (`calculate_vat_adjusted_total`, `invoice_owner_id`) and aggressive abbreviations (`vat`, `own`). Both parse; both verify; only `IDENT` spelling differs.
* **Protocol.** The §22.2 weak-model study, unchanged: same tasks, same models, pass@1 / tokens to first green / retry count, plus the class of error the agent then makes when *patching* the file — the case where a short name finally costs a wrong referent.
* **Mechanism already exists.** `cia check --infer` (§16.1.1) suppresses the annotation requirement in the same binary, so both corpora run through one verifier. The leaner corpus is produced mechanically (strip the annotation where the opcode signature determines the type, keep it at effect boundaries — measured at 623 tokens, §31.4) and does **not** need a second parser.
* **Report the cost breakdown, not one number.** Input, cached input, reasoning and output tokens separately. The published 17%/67% result (§13.3) is a *composition* effect: input fell, cost rose, because the burden moved into reasoning. A single "tokens" figure would hide exactly the thing being tested.
* **Outcome.** If abbreviation wins on total session cost, §13.3 is wrong and the policy reverses. If it is neutral or worse, descriptive names stay. Neutral counts as a win for descriptive names: readability for the Supervisor is then free.
* **Cost.** A rename of existing fixtures and one study run. This is the cheapest experiment in §22 and the only one that can settle the question.

### 22.7 Termination-Check Retry Cost (decides §30.6)

Before enabling `decreases` by default, measure the share of weak-model retries attributed to `NO_DECREASE` on the same ten tasks. A conservative check that prevents one runaway loop but generates fifteen retries is a net loss; the same check that generates two is a bargain. Report both the share and the loops it caught.

---

## 23. Process & Privilege Architecture

§7.3 states the *requirements* of the trust boundary. This section specifies *how to build it*. Every deployment must satisfy all three rows; partial enforcement is not safe.

### 23.1 Threat Model

The agent is a code-writing process running inside a sandbox. It can read its own dossier, write `.cia` source files, and invoke `cia check` / `cia test`. It **cannot**:

* Forge a signed `RECEIPT` (no signing key).
* Modify oracles or policy after human approval (no write access).
* Mark a task `COMPLETE` (only the Orchestrator transitions this state).
* Escape the write scope to alter the Supervisor's files or OS state.

The Orchestrator and the signing key are the trust root. If an attacker controls the agent process, those two things must remain out of reach. Everything else is a consequence.

### 23.2 Platform Enforcement Profiles

| Platform | Isolation mechanism | Capability enforcement | Notes |
| :--- | :--- | :--- | :--- |
| **Linux (native)** | Separate OS user + separate home directory. Agent runs as UID `cia-agent`; Orchestrator as `cia-orc`. Agent's home is a mount namespace with `MS_RDONLY` bind-mounts for oracles and policy. | `seccomp` syscall filter (no `execve`, `ptrace`, `keyctl`, `bpf` from the agent); `Landlock` file-system access rules matching `#cap`; cgroup v2 `memory.max` and `pids.max`. | `seccomp` must be enabled before the agent process can exec `cia check`. The kernel enforces it; a `sed -i` into the policy file changes nothing because the agent's UID has no write permission on the bind-mount source. |
| **Linux (container)** | Agent in a rootless container with a read-only volume for oracles (`-v oracles:/oracles:ro`) and policy (`-v policy:/policy:ro`). Orchestrator on the host. | Same `seccomp` + `Landlock` profile inside the container; host kernel enforces resource limits via cgroups. | Rootless is mandatory — a root-owned process inside the container can mount over a read-only bind. |
| **macOS / iOS** | Separate App Sandbox entitlements. Agent: no `com.apple.security.files.user-selected.read-write` on oracles directory. Orchestrator: separate process group with broader entitlements. | `sandbox-exec` profile or App Sandbox; `#cap` enforced by the CIA runtime, not the OS — Apple has no equivalent to `seccomp` for third-party apps. | Weakest platform. OS enforcement is advisory; the runtime check is the hard gate. Receipts must be verified against an off-device Orchestrator for full assurance. |
| **Windows** | AppContainer for the agent process; Orchestrator runs as the user. Agent's ACL on the oracles directory grants `GENERIC_READ` only. | AppContainer capability restrictions; Job Object memory and process limits. `#cap` enforced by runtime. | AppContainer isolates the filesystem by default; no extra mount step needed. |
| **Wasm / WASI** | Component composed of two components: agent (with `wasi:io/stream` and `wasi:filesystem` preopen scoped to the dossier) and orchestrator (with `wasi:keyvalue` + signing). | WASI capability model; no ambient authority. The agent component cannot write to the orchestrator's KV store or call its signing function. | WASI 0.3 primitives (§26) map cleanly onto this. The trust boundary is a composition boundary — the two components cannot be fused at the Wasm level. |

### 23.3 The Write Boundary

The agent's *write boundary* is the set of paths it can create or modify. Receipts, oracles, and policy live outside it.

```text
/opt/cia/
  agent/
    scope/               # agent's write scope (cia patch writes here)
      app.cia
      app.cia.ledger
    run/                 # ephemeral (temp files, sandbox scratch)
  oracles/               # ro-bind-mount, owned by ciao-orc:oracles-group, mode 0440
      oracles.cia
      O#sec/
  policy/                # ro-bind-mount, owned by ciao-orc:oracles-group, mode 0440
      policy.toml
  keys/                  # owned by ciao-orc, mode 0400, agent UID has no ACL entry
      signing.key
  bin/
      ciao                # orchestrator binary (signs receipts, validates closure)
      cia                 # agent binary (unsigned local receipts only)
```

**Rule**: if the agent can write the oracles directory, all `[OS]` guarantees in this document become `[POLICY]` — i.e., auditable after the fact, not prevented. The receipt format includes a `trust=OS` or `trust=POLICY` flag so downstream consumers are never fooled.

### 23.4 The Closed Check Enum (verify_cmd replacement)

`verify_cmd` was a shell string — RCE by design. The replacement is a closed enum of Handler-native checks that take typed parameters and never invoke a shell.

| Check | Parameters | What it tests | Capability |
| :--- | :--- | :--- | :--- |
| `CHECK_FILE_EXISTS` | `PATH` | File exists inside the agent's read scope. | `fs` |
| `CHECK_HTTP_STATUS` | `URL=STATUS` | HTTP GET returns the given status code. | `net` |
| `CHECK_ENV_PRESENT` | `NAME` | Environment variable is set in the runtime. | `env` |
| `CHECK_TCP_LISTEN` | `HOST:PORT` | TCP socket is accepting connections. | `net` |
| `CHECK_SQLITE_ROW_COUNT` | `DB=TABLE>=N` | Table has at least N rows after a query. | `db` |
| `CHECK_WASM_EXPORT` | `MODULE=FUNCTION` | Named Wasm export is callable and returns a type. | `wasm` |
| `CHECK_SECRET_BOUND` | `NAME=DOMAIN` | Secret is bound to the given domain in policy. | `env` |

No parameter is ever interpolated into a shell command. The Handler executes each check in-process and emits a typed `RESULT|check=...|pass=true|detail=...` tuple. Parameters that look like shell metacharacters are rejected at parse time with `E|BAD_CHECK_PARAM`.

### 23.5 Scope Lock Enforcement

* **CLI level**: `cia patch` refuses writes outside the scope lock (`E|SCOPE_VIOLATION`).
* **OS level**: on Linux, `Landlock` rules restrict the agent's file descriptors to the `scope/` directory. On other platforms, the runtime enforces the same restriction in-process — but the OS does not prevent a compromised runtime from bypassing it.
* **Receipt level**: every `RECEIPT` includes a `scope_hash` (SHA-256 of the scope directory listing at build time). If the scope changed between `cia check` and Orchestrator verification, the receipt is `SCOPE_MISMATCH`, not `PASS`.

### 23.6 Receipt Hierarchy

| Receipt kind | Who signs | Trust level | When issued |
| :--- | :--- | :--- | :--- |
| `LOCAL-UNSIGNED` | Local `cia` binary | None — advisory only | Every `cia test` run |
| `RECEIPT` | Supervisor Orchestrator | Full — counts toward `COMPLETE` | After `oracle run` passes, `T`-blocks pass, closure hash matches |

A `LOCAL-UNSIGNED` receipt is useful for iteration. A `RECEIPT` is what makes a milestone externally verifiable. Mixing them up is the failure mode this architecture exists to prevent.

---

## 24. Oracle File Format (O-files)

The Technical Supervisor writes oracles. They are not code. They must be writeable by a human in under 15 minutes, auditable by reading them, and unambiguously verifiable by a machine.

### 24.1 Shape

An `oracles.cia` file is a plain-text table per function, with three sections per function:

```text
O sum_discounted
#desc "Sum of item prices with VAT, gated before payout"
#in  auth=verify_session("valid.jwt.token") url="https://fixture.example/items" items=[{price:20,country:"NL"},{price:80,country:"NL"}]
#out 24
#err "empty_token"
#invariant sum >= 0
```

```text
O add_tax
#desc "a + a*b"
#in  a=100 b=20
#out 2100
```

**Fields:**

| Field | Required | Meaning |
| :--- | :--- | :--- |
| `O <ident>` | Yes | Oracle name — must match a public `F` function's name. |
| `#desc "..."` | Yes | Natural-language description. <=200 chars. Not interpreted by the verifier; used by the Orchestrator's diff reports. |
| `#in` | Yes | One or more input rows. Each row is a typed argument list that the Orchestrator can deserialize and pass to the function. |
| `#out` | No (if `#err` present) | Expected return value. Must match the function's declared return type. |
| `#err` | No (if `#out` present) | Expected error string. Mutually exclusive with `#out` for that row. |
| `#invariant "..."` | No | A pure assertion over the function's inputs and output, written as a CIA expression. The verifier evaluates it after each run. |

### 24.2 Input Serialization

`#in` rows use a literal syntax that mirrors CIA's expression grammar but with string-quoted top-level values:

* Scalars (`i64`, `bool`, `str`): `a=100`, `flag=true`, `name="NL"`
* Arrays: `[1, 2, 3]`, `["a", "b"]`
* Schema records: `[{price:20,country:"NL"}]`
* `auth<Role>`: `auth=verify_session("token-string")`
* `secret<T>`: never appears in `#in` — secrets are injected by the runtime from the Supervisor's vault, not supplied by the oracle.

The Orchestrator parses `#in` rows at verification time, not at parse time. This means adding a row never changes the dossier's hash.

### 24.3 Oracle Invariants

`#invariant` is the Supervisor's way of saying "I don't care what the exact number is, but it must satisfy this relation." Examples:

```text
#invariant sum >= 0 && sum <= a * 1000
#invariant contains(items, {country:"NL"}) || err != ""
#invariant len(response) > 0
```

Invariants are pure expressions over the function's inputs (in scope as named variables) and its output (`out`, `err`). They may not call functions, allocate, or reference secrets. The verifier evaluates them in a sandboxed expression evaluator after each `#out` or `#err` row. A failed invariant emits `E|Lnn|Cnn|INVARIANT|expr=...|got=...`.

### 24.4 Oracle Capability Ceiling

An oracle file declares its own `#cap` ceiling. The Orchestrator runs oracles inside a runtime whose capabilities do not exceed this ceiling. If the dossier requests `#cap net,fs,db` but the oracle file says `#cap net`, the `fs` and `db` paths are exercised against mocks only — they cannot affect oracle results.

```text
#cap net,env
```

This is the Supervisor's statement: "I approve this dossier to touch the network and environment variables, and nothing else, during acceptance." The runtime enforces it regardless of what the dossier requests.

### 24.5 Oracle File Integrity

* Oracle files are append-only. The Orchestrator never overwrites; it writes new versions with a content hash suffix (`oracles.cia.v3a7f2`).
* The dossier's `oracles_hash` field (§3.1) must match the current oracle file hash. Mismatch -> `E|ORACLE_HASH_MISMATCH`.
* Draft oracles (written by the Architect, not approved by a human) live in `drafts/oracles.cia` inside the agent's scope. They never count toward `COMPLETE` and never appear in a `RECEIPT`.

---

## 25. Patching Semantics and Register Allocation

### 25.1 Register Allocation

Registers are immutable handles with gaps allowed. The register file is a map, not a dense array.

* **Gaps are legal.** `r0`, `r14`, `r209` can coexist in the same function. The parser assigns a register when the instruction is written; it does not compact.
* **Renumbering is forbidden** `[ENFORCED]`. Inserting one instruction must not cascade into renumbering every register after it. This is the rule that makes prompt-cache-friendly patching possible.
* **Block parameters consume a register number.** `@loop(r8:i64, r9:i64)` declares that `r8` and `r9` are live on entry. The parser assigns block-param registers from the function's register map; the writer must not reuse them as assignment targets within the block.
* **Register reuse across blocks.** A register assigned in one block may be assigned in another if their live ranges do not overlap. The verifier's liveness pass checks this.

**Why gaps matter for caching.** LLM prompt caches key on byte-prefix. If inserting one instruction at line 45 renumbers `r3` -> `r4` across 200 lines, every cached completion from line 45 onward is cold. Gaps absorb insertions: a new instruction at line 45 takes `r11` (unused), and nothing after it changes.

### 25.2 Patch Syntax

Patches are append-only. The `cia patch` tool emits them in this format:

```text
@fn:verify_session
+45  r6:str = try r1 @deny
~52  r8:i64 = lt r7 r9          # renumbered from r11 because r11 was used at +45
```

| Prefix | Meaning | Line reference |
| :--- | :--- | :--- |
| `+N` | Insert instruction at line N within the named function's block. | `+45` |
| `-N` | Delete line N. | `-52` |
| `~N` | Modify line N (the instruction is replaced; the line number stays). | `~12` |

Lines are addressed by `@fn:line`, where `fn` is the function name. Block-level addressing uses `@fn:@label`. Within a block, lines are numbered from 0 in source order.

**Compaction trigger.** Gaps are never auto-compacted. Compaction is explicit: `cia fmt --compact` renumbers registers sequentially and rewrites all line references in mocks, `br`/`jmp` targets, and the patch log. This produces a cold-cache event and must be a deliberate choice.

### 25.3 Patch Application Rules

1. Patches apply in order. A `+N` that targets a line that now exists after a previous `+N` in the same patch is an error (`E|PATCH_COLLISION`).
2. Deleting a line that is a `br`/`jmp`/`ret` target without updating the caller is an error (`E|DANGLING_LABEL`).
3. A `~N` that changes a register must update all references to that register within the function. `cia patch` does this mechanically; hand-written patches that violate SSA are rejected by the verifier.
4. The patch log (`.cia.patch`) is append-only. Each entry is a hash of the previous entry plus the new patch. The Orchestrator verifies the chain before signing a `RECEIPT`.

### 25.4 Immutability

Registers are single-assignment in the IR. The source file is text, so a writer *can* write:

```text
r3:i64 = add r0 r1
r3:i64 = mul r2 r5
```

But the parser rejects this with `E|Lnn|Cnn|SSA_VIOLATION|reg=r3`. The patch tool enforces the same rule: a `~N` that reassigns an existing register is rejected unless the previous assignment was in a line that is also being deleted in the same patch.

---

## 26. Async I/O, Streaming and WASI 0.3 Alignment

### 26.1 The Problem

CIA models I/O as request/response: `net.get` returns a `res<tainted<str>,str>`, `fs.read` returns the whole file. This works for small payloads. It breaks for:

* Streaming 5 GB through a 64 MB arena.
* Chunked HTTP upload with progress events.
* SSE/streaming LLM output (`llm.call` returning tokens as they arrive).
* A TCP listener that holds a connection open indefinitely.

None of these fit the current model without either unbounded allocation or rewriting the entire I/O surface.

### 26.2 WASI 0.3 as the Target ABI

WASI 0.3.0 (June 2026) moved `stream`, `future`, and async function primitives into the WebAssembly Component Model. WASI 0.3.1 (August 2026) added a native `map` type. CIA's existing types map onto these primitives directly:

| CIA type | WASI 0.3 primitive | Notes |
| :--- | :--- | :--- |
| `task<T>` | `future<T>` | One-shot; `join` is `future.await`. |
| `stream<T>` | `input-stream` / `output-stream` | Pull-based; chunks are bounded by `chunk_size`. |
| `res<T,E>` | `result<T,E>` | WASI's `result` type; `try`/`need` map directly. |
| `map<K,V>` | WASI 0.3.1 `map` | Ordered, deterministic — matches CIA's guarantee. |

**Why this matters.** If CIA's Tier-1 `#ext wasm` backend targets WASI 0.3 component types, the async and streaming surface is *inherited*, not invented. The host runtime (Wasmtime, WasmEdge) provides the pollable I/O; CIA provides the type discipline. This is the correct layering.

### 26.3 Stream Types and Lifetime Rules

```text
stream<T>     <- pull-based sequence of T; created by fs.read_stream, net.get_stream
chunk<T>      <- one chunk: value + done flag; size bounded by chunk_size
future<T>     <- one-shot async result; created by spawn, llm.call_stream
```

**Arena + stream lifetime interaction.** A stream holds no data in the arena. Each `chunk` read pulls into a fresh, bounded buffer that is consumed or moved within the same block. The arena's O(1) free-on-ret property is preserved because no stream-allocated data survives past the `ret` that reads it.

**Rule**: a `stream<T>` handle is valid for the lifetime of the function that created it. It cannot be returned or stored in a schema — the verifier rejects `ret stream<i64>` with `E|STREAM_ESCAPE`. Long-lived streams must be consumed in a `loop` block that reads chunks until `done`, processes each, and exits.

```text
F stream_sum(path:str) -> i64 !fs
@0
  r0:stream<i64> = fs.read_stream(path)
  r1:i64 = 0
@loop(r1, r0)
  r2:chunk<i64> = stream.next r9
  r3:bool = chunk.done r2
  br r3 @finish(r1) @body
@body
  r1:i64 = add r1 (chunk.value r2)
  jmp @loop(r1, r9)
@finish(r1)
  ret r1
```

### 26.4 Async Opcodes

| Opcode | Signature | Semantics |
| :--- | :--- | :--- |
| `spawn fn(args)` | callee's effects | Returns `task<T>`; function runs concurrently in isolated arena. |
| `join t0 t1` | callee's effects | Blocks until both futures resolve; yields `(T, U)`. |
| `stream.next s` | none | Pull one `chunk<T>` from a `stream<T>`. Returns `chunk<T>`. |
| `chunk.value c` | none | Extract the value from a completed chunk. |
| `chunk.done c` | none | `true` if this is the final chunk. |
| `llm.call_stream "prompt" schema` | `llm` / `!llm` | Returns `stream<T>`; tokens arrive as chunks. |

`spawn`/`join` are already in the opcode table (§16.2). `stream.*` and `chunk.*` are new additions for v0.2 — the grammar and type system already support them; only the runtime bindings are missing.

### 26.5 Backend Alignment

| Backend | Async / streaming strategy | Status |
| :--- | :--- | :--- |
| **Wasm (Tier 1)** | Map `task<T>` -> WASI `future`, `stream<T>` -> WASI `input-stream`/`output-stream`. Host provides pollable I/O. | Target for v0.1 MVP runtime. |
| **Native (Tier 2)** | libuv or io_uring event loop; `stream` backed by bounded ring buffer. | v0.2+. |
| **FFI / IPC (Tier 3)** | Caller-managed buffers; CIA sees fixed-size `bytes` chunks. | Deferred. |
| **GCD-integrated** | Async opcodes produce stream tokens in the grammar; the constrained sampler yields one opcode per poll cycle. | v0.2+; GCD spec is §15.3. |

**What this does not require.** A bespoke async runtime, green threads, or coroutine transform. WASI 0.3 supplies the primitives; CIA supplies the types and the verifier ensures lifetimes. The runtime's job is wiring, not invention.

---

## 27. MVP Compiler Blueprint

The MVP proves the thesis: can an LLM write and patch flat-SSA CIA with fewer tokens and fewer retries than Rust or Python? To answer that, we need a compiler that turns a .cia dossier into something runnable — not a production-grade toolchain, but one that implements enough of the spec to run the golden test suite, the canonical example, and the benchmark tasks from §22.1-§22.3.

### 27.1 Crate Structure

Four crates, strict dependency direction. No crate may import a crate to its right.

```
cia-syntax       <- lexer, parser, AST
cia-verify       <- SSA checker, type checker, #cap checker
cia-exec         <- tree-walk interpreter + bytecode compiler
cia-cli          <- command-line interface, test harness, patch tool
```

**Why a tree-walk interpreter for the MVP.** AOT codegen (LLVM IR, Wasmtime) adds weeks of work and a long feedback loop. A tree-walk interpreter over the typed AST is correct by construction for the language's semantics, debuggable, and fast enough for a dossier. The bytecode compiler is a thin lowering pass that produces a flat instruction vector — it exists so `cia test --mutate` can mutate IR, not source. AOT backends replace `cia-exec`'s codegen path without changing the frontend.

### 27.2 cia-syntax

**Responsibility:** turn a .cia file into a typed AST. Nothing else.

| Component | Detail |
| :--- | :--- |
| Lexer | Single-pass, no buffering. Produces a flat token stream. Reserved words are matched first; IDENT falls through to `[a-z][a-zA-Z0-9_]*`; UPPER to `[A-Z][a-zA-Z0-9_]*`. |
| Parser | LL(1), recursive-descent. One token of lookahead. Error recovery: on unexpected token, skip to the next F/T/O/M declaration boundary and resume. |
| AST | Flat list of Instruction nodes per function. No nested scopes. Labels are a HashMap per function. |
| Diagnostics | Every error is `SRC|VERSION|SEVERITY|CODE|LINE|detail=...`. No prose. The same format is used by all four crates. |
| #why | Stored on the nearest preceding F/T declaration node. Not part of the IR; emitted in diagnostics and diffs. |

**Dependency:** none (stdlib only).

### 27.3 cia-verify

**Responsibility:** reject invalid dossiers before any code runs. Three passes over the typed AST, in order.

| Pass | What it checks | Output |
| :--- | :--- | :--- |
| SSA | Each register is assigned exactly once. Block-param registers are declared by the label, not by assignment. | `E|Lnn|Cnn|SSA_VIOLATION|reg=r3` |
| Type | Every opcode's operands match its signature. try/need target labels are defined. ret type matches function return. Every assignment carries its annotation in v0.1 mode. | `E|Lnn|Cnn|TYPE_MISMATCH|expected=i64|got=str` |
| #cap | Every effect opcode's effect is in the file's #cap. Every declared !effect is live at some ret. Mock targets are inside T-blocks only. | `E|Lnn|Cnn|CAP_MISSING|effect=net` |

**Dependency:** cia-syntax.

**Non-goals for MVP:** parameter liveness (lint only, W|UNUSED_PARAM), constant-return check (E|CONST_RETURN) — both can be added in a single pass after the MVP runs.

### 27.4 cia-exec

**Responsibility:** execute a verified dossier. Two backends behind one interface.

| Backend | How it works | When to use |
| :--- | :--- | :--- |
| Tree-walk | Recursive eval over the typed AST. Arena is a HashMap<Reg,Value>; arena free is a single clear(). | cia check, cia test in dev. |
| Bytecode | Flat instruction vector; threaded dispatch loop. Same arena model. | cia test --mutate (mutations apply to bytecode IR, not source). |

**Arena model for the interpreter:**

Every function call creates a fresh Arena. Values that outlive the arena (return values) are cloned or moved out before clear(). The verifier ensures no arena-local reference escapes.

**Mock dispatch.** During cia test, if a #mock matches the current opcode, the mock's body is evaluated instead. Mock bodies are pure functions over the current register state — they cannot call effect opcodes. The verifier enforces this: a mock that calls net.get is E|MOCK_ESCAPE.

**WASI runtime bindings (v0.1):**

| Effect | WASI 0.3 binding | CIA opcode surface |
| :--- | :--- | :--- |
| !net | wasi:http/types | net.get, net.post |
| !fs | wasi:filesystem/readonly + filesystem preopen | fs.read, fs.write, fs.list |
| !db | #ext wasm import from SQLite Wasm module | db.query, db.exec |
| !env | wasi:cli/env | sys.env, sys.time, sys.exit |
| !llm | #ext wasm import from LLM client module | llm.call |
| !wasm | wasm:runtime/instance | ext.call |

In v0.1, !db and !llm are #ext wasm calls to pre-built modules. The CIA runtime doesn't implement SQL or HTTP — it loads Wasm modules that do. This is the correct boundary: the language defines the type discipline (taint, secret, schema), the host provides the implementation.

**Dependency:** cia-syntax, cia-verify.

### 27.5 cia-cli

**Responsibility:** user interface, orchestration, the cia test loop.

| Command | What it does | Depends on |
| :--- | :--- | :--- |
| cia check <file> | Lex -> parse -> SSA check -> type check -> #cap check | cia-syntax, cia-verify |
| cia test <file> | cia check + tree-walk all T-blocks + mocks + asserts | cia-exec |
| cia test --mutate | Apply mutation classes to bytecode IR, re-run T-blocks, report kill count | cia-exec |
| cia fuzz <file> <seconds> | Random valid instruction sequences, run through cia check, look for crashes or panics | cia-exec |
| cia patch <file> <patch> | Apply a .cia.patch file: insert, delete, modify instructions. Enforce SSA and collision rules. | cia-syntax |
| cia fmt [--compact] | Reformat source (whitespace, comments). --compact renumbers registers sequentially. | cia-syntax |
| cia fix <file> | Auto-fix common errors: add missing #cap declarations, reorder effects, fill unused register gaps. | cia-verify |
| cia oracle run <oracles.cia> | Deserialize #in rows, execute against the dossier, compare to #out/#err, evaluate #invariant | cia-exec |

**Dependency:** all three other crates.

### 27.6 Golden Test Suite

40 fixtures in tests/golden/. Each fixture is a .cia dossier and a .expected file containing the exact diagnostic output.

**Valid dossiers (20):** empty, one_pure, canonical (§16.4), mutual_recursion, spawn_join, schema_roundtrip, secret_flow, mock_lambda, try_need_both, gate_suspend, auth_bound, t_sec_block, m_block, str_safe, arr_map_ops, conditional_br, loop_carried, try_q_sugar, obj_field, ctx_pass.

**Broken dossiers (20):** ssa_reassign (E|SSA_VIOLATION), cap_missing (E|CAP_MISSING), type_mismatch (E|TYPE_MISMATCH), mock_in_prod (E|MOCK_IN_PROD), mock_escape (E|MOCK_ESCAPE), dead_effect (E|DEAD_EFFECT), const_return (E|CONST_RETURN), dangling_label (E|DANGLING_LABEL), uncovered_err (E|UNCOVERED_ERR_PATH), scope_violation (E|SCOPE_VIOLATION), stream_escape (E|STREAM_ESCAPE), secret_dump (E|SECRET_LEAK), bad_check_param (E|BAD_CHECK_PARAM), infeasible_coverage (I|INFEASIBLE_ERR), patch_collision (E|PATCH_COLLISION), oracle_hash_mismatch (E|ORACLE_HASH_MISMATCH), upper_reserved (E|RESERVED_NAME), schema_ident_short (E|SCHEMA_NAME_SHORT), bad_invariant (E|INVARIANT), overflow_trap (runtime trap).

### 27.6.1 Parser Status (implemented, November 2026)

`parse()` is real and lossless. What that means precisely:

* **All 40 golden fixtures parse**, and so do the corpus dossiers that use only §16.2 opcodes. `cia check` on 35 of 40 fixtures exits 0; the other five exit 1 with the diagnostic their `.expected` file already predicted (`MOCK_IN_PROD`, `SCHEMA_NAME_SHORT`, or an undefined opcode).
* **Lossless by contract.** `parse_lossy()` returns `(File, Vec<Diagnostic>)` — always an AST, always the diagnostics — and `parse()` is the thin wrapper that turns the diagnostics into `Err`. Whenever the parser recovers, the caller still gets the functions that did parse.
* **Recovery is bounded to a line and stops before a declaration.** A typo inside one instruction cannot consume the next `F`, `T`, `M`, `O`, `#` directive or `@label`; that failure mode used to turn one error into a lost function plus one bogus error per following line.
* **Every token consumed or reported.** No loop can spin: each recovery path either advances or is bounded by the token count.

**Grammar completions the AST needed** (the §16.1 draft under-specified these, and the canonical example uses them):

| Added | Why |
| :--- | :--- |
| `Inst ::= Target ( ":" Type )? "=" OpExpr NL` | The annotation A/B (§16.1.1) |
| `try` / `need` target as a label **argument** | The AST had no slot for it; `Atom::Label` is that slot |
| `new Schema { field: atom, … }` | Used by the canonical example and every corpus task |
| `decreases <op>` on a block header | §30.6 termination measure |
| `stream<T>`, `chunk<T>`, `future<T>` | §26 async types; the type table omitted them |
| `sys.sleep` | Retry/backoff is impossible without it (§16.2) |

**What the parser exposed, rather than caused.** Three corpus tasks and three fixtures use opcodes §16.2 never defined — `crypto.jwt_verify`, `net.get_raw`, `add.chk`, `fs.read_stream`, `check.http_status`, `opt.is_some`. `cia check` now reports them as `UNKNOWN_OPCODE` instead of failing to parse, which is the correct layer for the diagnostic and makes the spec gap visible. Ten golden fixtures also used named parameters (`F f(url:str)`) against a grammar that requires registers; they were migrated to `rN`, and the `?` unwrap sugar in `18_try_q_sugar` was migrated to `try`. That migration is recorded here because it changed the acceptance tests' input.

### 27.6.2 Interpreter Status (implemented, November 2026)

`cia test` executes. The tree-walk interpreter runs a dossier's `T` blocks over
the CFG, with block parameters, `try`/`need` unwrapping, `res`/`opt`, `arr`,
`#schema` values, a small JSON codec, and bounded steps.

* **Effects are never performed.** Anything with an effect must be covered by a
  `#mock`; an unmocked effect is a test failure with a named effect, not a
  network call. That is what makes `cia test` deterministic — and it is the one
  runtime property a Python or Rust test suite cannot have for free.
* **A mock supplies the payload; the declared type supplies the wrapper.** In a
  `res<Page,str>` slot, `#mock net.get -> new Page { … }` yields `Ok(Page)`, so
  call sites keep the `try r @fail` shape they have in production code. Mocks
  are scoped by their quoted first argument, so two `db.query` calls reading
  different tables can return different rows.
* **Coverage of the current corpus:** `cia test` passes on 32 of the 40 golden
  fixtures and on all three draft benchmark tasks. Of the eight failures, five
  are fixtures the verifier is *supposed* to reject, one expects a runtime trap,
  and one is a mock-escape case — i.e. the interpreter is not the limiting
  factor.
* **What it caught that the compiler did not:** a `try` whose target register
  was annotated `res<…>` instead of the unwrapped type. The interpreter failed
  at run time; the verifier accepted it, because the type pass is still a stub.
  That is an argument for implementing §27.3's type pass before any optimisation.

### 27.7 Implementation Order

Build in this order. Each step produces a runnable, testable binary.

1. **cia-syntax** — lexer + parser + AST + diagnostics. Validate against §16.1 grammar. Test: all 20 valid + 20 broken dossiers parse to the correct AST shape or emit the correct parse error.
2. **cia-verify** — SSA + type + #cap passes. Test: golden suite items 2-14 (SSA, type, cap errors).
3. **cia-exec (tree-walk)** — arena-based interpreter. Test: golden suite items 1, 3-10, 12, 15-20 (functional execution).
4. **cia-exec (bytecode)** — flat IR lowering + threaded dispatch. Test: mutation suite runs against bytecode, not source.
5. **cia-cli** — all commands wired up. Test: end-to-end cia check && cia test && cia oracle run on the canonical example.
6. **cia fuzz** — random valid dossier generator (constrained by the grammar). Run for 24 hours; fix any crash or infinite loop.

**Stop point for MVP.** After step 5, you have a compiler that can read, verify, execute, and test CIA programs. That is enough to run the tokenizer benchmark (§22.1), the weak-model study (§22.2), and the teacher-competence test (§22.3). Everything after that is optimization.

---

## 28. Semantic Edge-Case Table

The FDD describes CIA's behavior in most cases. This table fills the gaps — the cases where "obvious" behavior is actually ambiguous and two implementations can diverge. Every row here is [ENFORCED] by the verifier or runtime: there is exactly one defined behavior, and cia check must reject a dossier that relies on an undefined case before it runs.

### 28.1 Arithmetic

| Case | Behavior | Rationale |
| :--- | :--- | :--- |
| i64 overflow (add, sub, mul) | **Trap.** E|Lnn|C01|ARITH_OVERFLOW\|op=add\|a=MAX\|b=1. The instruction does not wrap, saturate, or return res<i64,str>. The agent must check bounds explicitly (compare, br). | Traps are unambiguous. Wrapping silently produces wrong answers that are hard to debug. res<i64,str> on every arithmetic op would bloat every calculation with try/need. |
| i64 division by zero | **Error return.** div and mod return res<i64,str>; zero division yields Err("div_zero"). | Division by zero is a recoverable condition. Trapping would require try on every division. |
| f64 NaN in eq/ne | eq NaN NaN -> **true**. ne NaN NaN -> **false**. NaN in lt/le/gt/ge -> **false**. | IEEE-754 total ordering for eq/ne; unordered for comparisons. Consistent across all backends. |
| f64 -0.0 in eq/ne | -0.0 == 0.0 -> **true**. -0.0 != 0.0 -> **false**. | IEEE-754 requires this. |
| f64 -0.0 in lt/le/gt/ge | -0.0 < 0.0 -> **false**. -0.0 > 0.0 -> **false**. | Same as IEEE-754. |
| f64 NaN bit pattern | **Canonical.** Every NaN-producing operation yields the one canonical quiet-NaN pattern; a backend must not preserve host-specific payloads. | x86-64, AArch64 and Wasm then agree bit-for-bit, which §8.5.1 digests and `cia diff --hash` depend on. Emulating x86 NaN payload rules on ARM costs a branch on every float op for a bit nobody reads. |

### 28.2 Strings and Bytes

| Case | Behavior | Rationale |
| :--- | :--- | :--- |
| str encoding | **UTF-8.** Every str value is valid UTF-8. The verifier rejects a string literal containing invalid UTF-8 bytes at parse time (E|Lnn|Cnn|BAD_UTF8). fs.read returns res<tainted<str>,str> — the Err case covers invalid UTF-8 in file contents. | CIA has no raw-string type. If you want bytes, use bytes. |
| len on str | **UTF-8 scalar value count** (grapheme cluster count is deferred to v0.2). len "cafe" -> 4. | UTF-8 scalar values are what the lexer tokenizes on. |
| len on bytes | **Raw byte count.** len [0xFF, 0x00] -> 2. | bytes is opaque. |
| str slicing | **Byte-indexed, validated.** str.slice(r0, 1, 3) returns bytes 1-2; if the range splits a multi-byte codepoint, it returns Err("str_slice_split_utf8") as res<str,str>. | Byte indexing is O(1). Validation prevents mojibake. |

### 28.3 Collections

| Case | Behavior | Rationale |
| :--- | :--- | :--- |
| map<K,V> iteration order | **Insertion order, guaranteed.** map.set appends to the iteration sequence. The verifier rejects map.set inside a T-block with W|NONDETERMINISTIC_MAP if the mock could observe order-dependent results. | Determinism is a design requirement (§16). Insertion order is O(1) to maintain. |
| map.get on missing key | Returns opt<V>. The need/try pattern handles absence. | Same as arr.get. No runtime error. |
| arr.get out of bounds | Returns opt<T>. The need pattern handles absence. | Bounds-checked; never traps. |
| arr.push capacity | **Arena-backed, unbounded.** arr.push extends the arena allocation. The arena's memory.max cgroup limit is the hard ceiling. | The arena model trades bounded-per-instruction allocation for a bounded-total ceiling. Documented in §14. |

### 28.4 Resource Exhaustion

| Case | Behavior | Tuple emitted |
| :--- | :--- | :--- |
| --max-ops trips | Execution halts. Current instruction is not completed. | FAIL|Lnn|C01|LIMIT_OPS|ops=15000\|limit=10000 |
| --max-mem trips | Arena allocation halts. Current function returns Err("mem_limit") as res<T,str>. | E|Lnn|C01|MEM_LIMIT\|used=64MiB\|limit=64MiB |
| --max-tokens trips (LLM call) | llm.call returns Err("token_limit"). No partial output. | E|Lnn|C01|TOKEN_LIMIT\|used=8000\|limit=5000 |
| Stack depth (recursive call) | call depth limit enforced at entry. If exceeded, return Err("call_depth"). | E|Lnn|C01|CALL_DEPTH\|depth=256\|limit=128 |
| Open file descriptors | Runtime tracks open FDs per arena. If the OS limit is reached, fs.open returns Err("fd_limit"). | E|Lnn|C01|FD_LIMIT |

**Why these are errors, not traps.** Resource exhaustion is recoverable: the agent can catch the error, log it, retry with smaller inputs, or escalate to ASK. Trapping is for logic bugs (overflow, SSA violation, type mismatch) that the agent must fix before re-running.

### 28.5 Traps vs. Errors — Summary

| Kind | Examples | Agent action |
| :--- | :--- | :--- |
| **Trap** (abort) | Arithmetic overflow, SSA violation, type mismatch, trap "msg" | Fix the code; re-run. |
| **Error** (recoverable) | net.get fails, div by zero, --max-ops trips, fs.open FD limit | Handle with try/need, retry, or escalate. |

This distinction is enforced at the type level: div returns res<i64,str> (recoverable); add returns i64 and traps (logic bug if it overflows). The agent's own trap "msg" is always an abort.

---

## 29. Tokenizer Benchmark Protocol

Every token and cache claim in the FDD is a hypothesis. This section defines the experiment that replaces them with measurements. **Status:** the token-counting half has been executed on five tasks and eight vocabularies; results, and the fact that they falsify the compactness claim, are in §31.4. The agent-trial half (§29.5) has not been run.

### 29.1 Hypothesis Under Test

**Primary:** CIA programs use fewer total tokens (source + prompts + retries) than equivalent Rust or Python programs for the same task, when written by a frontier LLM.

**Secondary:** The flat-SSA structure and gap-allowed register allocation (§25) produce fewer token edits across 10-20 patch cycles than equivalent Python programs.

**Null:** CIA does not beat Rust or Python on either primary or secondary metrics. In that case, the architecture may still be useful for deterministic verification, but the thesis — that LLMs code better in CIA — fails and must be reworked.

### 29.2 Task Corpus

Five tasks, chosen to span the effect surface and match realistic agent work:

| # | Task | Effects exercised | Why it matters |
| :--- | :--- | :--- | :--- |
| T1 | **HTTP + JSON filtering.** Fetch a paginated JSON API, filter items where price > threshold, sum the total. | net.get, json.parse, json.dump, schema | The most common agent pattern. Tests taint flow, schema validation, and string handling. |
| T2 | **SQLite CRUD.** Insert N records, query with a parameterized filter, update one, delete by ID, report counts. | db.query, db.exec, auth<Role> | Tests parameterized SQL, the auth security type, and the !db capability. |
| T3 | **Retry state machine.** Fetch from an endpoint with exponential backoff, max 5 retries, emit NEXT on success or ASK on persistent failure. | net.get, emit, ask, loop | Tests the control-flow surface (loop-carried SSA) and the supervisor interaction packets. |
| T4 | **Auth check + pagination.** Verify a JWT, list paginated resources, compute a signed response with HMAC. | sys.secret, net.post, auth<Admin>, json.dump | Tests secret handling, the secret<T> type, and domain-bound secrets. |
| T5 | **Streaming aggregation.** Read a 10 MB JSONL file line-by-line, compute a running sum, write results to a CSV. | fs.read_stream, stream.next, arr.push, fs.write | Tests the streaming surface (§26) and the arena + stream lifetime interaction. |

Each task has a fixed specification (input format, output format, error cases). The specification is given to the model in the same format for all three languages.

### 29.3 Tokenizer Matrix

| Tokenizer | Provider | Why include it |
| :--- | :--- | :--- |
| o200k | OpenAI | Baseline for GPT-4o class models. The most common production tokenizer. |
| cl100k | OpenAI | Widely deployed; GPT-4 and many tools use it. Different splits from o200k. |
| Qwen | Alibaba | Used by Qwen2.5, one of the most common open-weight models. |
| DeepSeek | DeepSeek | DeepSeek-V3/R1 tokenizer. Relevant because DeepSeek is a common local/API target for agents. |

**Per-construct cost table.** For each of the 20 constructs listed below, measure the token count of a minimal program that uses exactly one instance of that construct. This produces a cost table that §13.2 can reference with real numbers.

### 29.4 Measurement Protocol

**Phase 1: Construct costs (day 1).** For each construct, write the minimal CIA, Rust, and Python program. Tokenize each under all four tokenizers. Record per-tokenizer, per-language cost.

**Phase 2: Full-program costs (day 2-3).** For each of the five tasks: write the program in CIA, Rust, and Python — by the same LLM, same prompt, same session context. Tokenize the source. Count the total tokens: source tokens + prompt tokens + retry tokens until passing check.

**Phase 3: Patch-cycle costs (day 4-5).** For each full program: introduce 5 realistic edits (bug fix, new feature, error handling improvement). Measure the diff size in tokens for each edit, per language. Compare CIA's gap-allowed register model (§25) against Python's sequential model.

### 29.5 Agent Trial Protocol

**Setup:** Same five tasks, same model, three language conditions.

| Condition | Model | Tooling |
| :--- | :--- | :--- |
| CIA | Frontier LLM (GPT-4o / Claude Sonnet) | cia check + cia fix in the loop. Agent can see diagnostics and iterate. |
| Rust | Same model | cargo check in the loop. |
| Python | Same model | python -m py_compile / ruff in the loop. |

**Metrics:** Pass@1, tokens to first green (total input + output tokens from first prompt to passing check), retries (number of iterations), final token count (source tokens of the working program).

**Weak-model trial:** Repeat with a small local model (Qwen2.5-7B or equivalent). If CIA's structured grammar and machine diagnostics give the weak model a measurable advantage, that is a finding as important as the primary thesis.

**Control:** Run each condition 3 times with different random seeds. Report median and interquartile range, not mean. LLM output is non-normal; means are misleading.

### 29.6 Reporting

Results go into a BENCHMARKS.md file. Format: per-construct cost table, full-program totals, patch-cycle diff sizes, pass@1 rates.

**Failure criteria.** If CIA does not achieve at least one of: (a) lower total tokens than Rust on >=3/5 tasks, (b) lower retries than Rust on >=3/5 tasks, or (c) higher pass@1 than Rust — then the primary thesis is not supported by the data, and the architecture should be reframed as a verification layer for existing languages rather than a language for agents.


---

## 30. Parked for Post-MVP

Everything in this section is a genuine multiplier and none of it should be built before the benchmark in §29 has been run. The reason is simple: each item makes CIA *better* once the core thesis holds, and each is a way to avoid finding out whether it holds. They are parked here so they are not forgotten and not started early.

### 30.1 Grammar-Constrained Decoding (GCD)

**What it is.** A sampler-level mask that forbids any token violating the §16.1 line grammar, so the model can only emit parseable CIA.

**Where it works.** Self-hosted open-weight models via `llguidance`, XGrammar, or llama.cpp GBNF, exposed through vLLM and SGLang. A growing subset of hosted APIs also supports CFG masks. It guarantees zero *parse* errors and nothing more: single-assignment, type agreement, label arity, and `auth<Role>` provenance are context-sensitive and still fail at `cia check` (§15.3).

**Why it is parked.** It is a model-layer optimisation. It cannot tell you whether LLMs write *better* CIA than Rust; it only removes one error class on one class of model. Measure the thesis first.

**The evidence, stated precisely.** The jailbreak paper (`arXiv:2606.11817`) attacks *attacker-supplied* grammars, so CIA's fixed grammar narrows that surface — but does not remove it: a fixed code grammar still excludes natural-language refusals from the continuation set. The load-bearing paper for *design* is the degradation result (`arXiv:2606.21619`): misaligned or incomplete constraining produces worse code than unconstrained decoding, and a CIA mask on day one would be exactly that case (§15.3).

**Preconditions before it is reconsidered** — all four are required, not a menu:

1. The mask is sound *and* complete over §16.1 and over the type/SSA environment, i.e. it can express single assignment, block-parameter arity and use-before-def.
2. The weak-model study (§22.2) shows parse errors are a material share of retries. At 2% of retries this is not worth a dependency.
3. It demonstrably beats `cia check` + `hint=` repair on **tokens to green**, not merely on first-token validity.
4. Code-modality refusal alignment is provided, or the deployment never exposes the model to untrusted goals. CIA does not depend on refusal alignment — the sandbox carries that load — but a deployment that does must add it.

**Revisit when:** after Phase 8, and only if preconditions 1–3 hold.

### 30.2 Verified Function Vault

**What it is.** A content-addressed store of pure `F`-blocks that have earned a `RECEIPT`. `cia query --vault` matches a needed signature and injects a `#verified` stub instead of asking the model to rewrite the function (§14).

**Why it is parked.** It saves tokens only once there is a corpus of verified functions to draw from, which requires a working verifier and a body of real CIA code. Build the compiler first; the Vault is empty until then.

### 30.3 Mutation Quarantine

**What it is.** The `EQUIVALENT` classification and the `#why "equiv_mutant ..."` annotation that lets a human review and accept a surviving mutant instead of demanding 100% kill (§8.2).

**Why it is parked.** The *threshold* gate is in MVP scope (§27.3, `cia test --mutate`). The *quarantine workflow* — a reviewable list, a sign-off step, ledger integration — is UX on top of a mechanism that has to exist first.

### 30.4 UI Projections

**What it is.** The `ui.*` opcodes and `cia preview` that render a dossier's interface live (§5).

**Why it is parked.** Whether `ui.*` belongs in v0.1 at all is an open design item (§18.3). It is a large surface with no bearing on the thesis.

### 30.5 AI-Gateway Cost Routing

**What it is.** A per-project gateway in front of the model layer that enforces `--max-tokens` budgets in USD, routes each task to the cheapest model tier that can handle it (Architect vs. Assembler, §15.1), and records spend per function in `.cia.ledger`.

**Why it is parked.** It is the natural home for the Architect/Assembler split and the Function Vault ranking signal, and it is where CIA's token economics turn into an invoice. But it is infrastructure, not evidence. Pair it with the Vault and Mutation Quarantine as the v0.2+ package once §29 has numbers.

### 30.6 Termination Discipline (`decreases` / `#diverge`)

**What it is.** A static obligation on every backward branch: it must show that some measure decreases, or the enclosing `F` block must declare that it may not return.

**Why it matters here.** `jmp` and `br` back edges are unbounded. The only thing that stops a runaway loop today is the runtime's `--max-ops` fuel, which means the agent discovers the bug as `LIMIT_OPS` **after** paying for the entire generation (§28.4) — and the trip is a trap, so `try` cannot handle it as a recoverable error path. A fuel ceiling is a backstop, not a verification result.

**Sketch of the language delta.** One optional trailing clause on a backward `br`/`jmp`, and one opt-out directive:

```text
@loop(r3:i64):
  r9:bool = gt r3 0
  br r9 @body @exit   decreases r3
```

The checker needs no theorem prover: the decreased operand must be an integer block parameter, and the value passed on the back edge must be provably smaller (a `sub` by a positive constant, or a value derived from a strict subterm). Anything unprovable is an error with a `hint=`, never a warning — and the message must name both escapes: add the clause, or declare `#diverge` on the `F` block.

**Why the opt-out is mandatory.** A server loop, an event pump, and a Supervisor that waits forever are all legitimate. Without `#diverge` the check rejects correct programs and the agent learns to game it. With `#diverge`, non-termination becomes a **declared property**: it appears in the receipt, it is visible in review, and the Function Vault can require its absence for pure blocks.

**The risk, stated first.** This is the rare feature that can *cause* retries rather than prevent them: a conservative checker on a weak model is a new error class. Measure the share of retries attributed to `E|NO_DECREASE` (proposed code — §9.5 is untouched until it ships) before enabling it by default. Enforced from v0.2; v0.1 dossiers get `W|NO_DECREASE`. Precedent: Vera v0.2 made exactly this move.

### 30.7 Optional SMT Contracts with Strength Certification

**What it is.** `req` / `ens` clauses on selected `F` blocks, discharged by Z3 or cvc5, with an automated check that the contract is neither vacuous nor weak.

**Scope, deliberately narrow.** Optional, and only on blocks that carry business consequence — billing, entitlements, authorization. Never mandatory: a mandatory contract on every function multiplies the Assembler's failure surface and buys nothing on a JSON transform.

**Decidable fragment only.** Expressions range over parameters, constants and `#schema` fields — no I/O, no loops, nothing on strings beyond equality and prefix. That keeps every query in a QF_LIA-class fragment the solver answers in milliseconds. Three verdicts, and `UNKNOWN` is not a pass: it downgrades the receipt predicate to `smt=UNKNOWN` (§8.5.1) rather than failing the build.

**The reward-hack this invites, and the counter.** An agent that can write the contract can write `req: false`, or a postcondition so weak that `ret 0` satisfies it. A proof of a vacuous specification certifies nothing. Three checks therefore accompany every proof:

1. **Non-vacuity** — the precondition must be satisfiable (the solver must produce a model). `req: false` dies here.
2. **Strength** — mutate the body with the existing mutation engine (§8.2) and require the postcondition to *reject* every mutant. A postcondition that survives mutants is decoration.
3. **Certificates** — where strength cannot be certified, emit a weakness certificate instead: an alternative implementation that also verifies, plus a witness input where the two disagree (the DafnyCert pattern). The certificate is checkable by the Orchestrator, not by the agent.

**Why parked.** Contracts are a v0.3+ multiplier on a verifier that does not exist yet, and the strength machinery is only meaningful once mutation testing (§8.2) is trustworthy.

### 30.8 Contract-Lowering Audit (no silently dropped checks)

**What it is.** A verifier mode that proves every declared guard, contract and type invariant ends in exactly one of three states: statically discharged, present as an emitted runtime check in the compiled artifact, or explicitly exempted and recorded.

**The failure it prevents.** A front end reports `ens` as proven while codegen drops the check, or an `arr.get` bounds check vanishes in a fast path. No test suite catches this by construction: the cases that would have tripped the check are the ones nobody wrote. It is the highest-severity bug class for a compiler whose entire claim is that the agent can trust the verifier — and it is the class Wasmtime has hit in production (§32.2).

**How.** The required-check set is derived from the source (a set, not a heuristic); the emitted set is recovered from the artifact (a trap-site scan, or a side table the backend is obliged to produce). Set difference = dropped check. Zero LLM tokens, no solver, runs in CI on every commit. Precedent: Vera's `vera verify` audits exactly this against the compiled Wasm module and flags unlowerable postconditions.

### 30.9 Deterministic Simulation Runner (`cia sim`)

**What it is.** A single-binary simulation harness built into the host runtime: `cia sim --seed <u64> --runs 5000`. Every non-deterministic source CIA can reach is replaced by a model driven by one seed — virtual clock, RNG, HTTP latency/timeout/drop, DB busy and contention, filesystem faults, and the `spawn`/`join` schedule (a seeded choice at each yield point).

**Why CIA can do this and Python cannot.** The fault model is *complete*: `#cap` is the only route to the outside world, so there is no unmodelled nondeterminism left to leak in. A flaky Python traceback is a story; a `cia sim` traceback is a seed that replays bit-identically. `cia replay` already replays a recorded trace (§20); `cia sim` generates the trace that exposes the bug.

**The honest limit.** It finds *logic* bugs under failure and scheduling assumptions — duplicated work after a timeout, partial writes, lock-contention ordering. It finds no races, because CIA has no shared mutable state (§3.4) and therefore no data races: that class is gone, not simulated. It says nothing about real hardware timing.

**Why parked anyway.** It is a host feature, not a compiler feature, and it is worth far more once real dossiers contain retry and timeout logic. Industry practice (Polar Signals, TestFlows) argues for it; that is practice, not evidence about CIA (§33).

### 30.10 Why "Parked" Is Not "Dropped"

Each of these was proposed for a reason. The discipline this section enforces is sequencing, not scope reduction: nothing here blocks the one experiment the whole design rests on. If §29 shows CIA beats Rust on tokens or retries, every item above becomes cheaper to justify. If it does not, none of them would have saved the thesis.


---

## 31. Opcode-Frequency Audit (measured)

Every design in this document prefers short opcodes. Before spending design effort on abbreviating them, the corpus in this repository was measured: 45 `.cia` files (40 golden fixtures + 5 benchmark tasks), 685 non-comment lines, 12,391 non-comment source characters.

### 31.1 Where the characters actually are

| Category | Characters | Share |
| :--- | :--- | :--- |
| Opcode spellings | 1,418 | 11.4% |
| Type annotations (`:T`) | ~2,402 | 19.4% |
| String literals | ~1,231 | 9.9% |
| Register references (`rN`) | ~950 | 7.7% |
| Indentation | 780 | 6.3% |
| Punctuation, names, arguments | remainder | 45.3% |

**Opcodes are 11.4% of the source.** Abbreviating every dotted opcode to two letters saves roughly 393 characters across all 45 files — about 3% of the corpus. The single most frequent opcode is `ret` (88 occurrences, 264 characters), and it is already three characters long. There is nothing left to win there.

### 31.2 Top opcode frequencies

| Opcode | Count | Chars | Opcode | Count | Chars |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `ret` | 88 | 264 | `json.parse` | 6 | 60 |
| `try` | 32 | 96 | `arr.get` | 6 | 42 |
| `add` | 19 | 57 | `field` | 6 | 30 |
| `err` | 19 | 57 | `sys.secret` | 5 | 50 |
| `jmp` | 18 | 54 | `assert.eq` | 5 | 45 |
| `br` | 18 | 36 | `db.exec` | 5 | 35 |
| `net.get` | 11 | 77 | `validate` | 8 | 64 |
| `call` | 9 | 36 | `need` | 7 | 28 |

### 31.3 Conclusion — optimise types, not opcodes

Three findings, in order of leverage:

1. **Do not abbreviate opcodes.** The saving is ~3% of source and it costs readability for the patching agent, plus a vocabulary mismatch with the LLVM-IR prior that §15.4 relies on. Keep `json.parse`, not `jp`.
2. **Type annotations are the largest single reducible category** (~19%). But CIA requires an explicit type on every assignment for exactly the reason §3 makes clear: it removes inference errors. The defensible reduction is not dropping them, it is keeping them short — which the type vocabulary already does (`i64`, `str`, `res<str,str>`). Revisit only if the tokenizer audit (§22.1) shows `:res<tainted<str>,str>` splitting badly; if it does, the fix is a type alias (`tstr = tainted<str>`), not inference.
3. **Indentation (6.3%) is already cosmetic.** CIA has no indentation semantics. The two-space indent in examples exists only so humans can read the spec; a writer agent could emit zero-indent output and save those 780 characters immediately. That is a `cia fmt` flag, not a language change.

**Status.** This is the first measured number in the document. It is derived from the repository's own corpus, not from the §29 benchmark, which is the real test. It should be re-run after the corpus grows, and the char-based figures should be replaced with token counts once the four tokenizers have been run.

### 31.4 Cross-Vocabulary Token Audit (measured, November 2026)

The first real measurement of the thesis, on eight BPE vocabularies with `tiktoken` v5: `o200k_base`, `cl100k_base`, `deepseek_v4`, `kimi_k3`, `glm5`, `qwen3_5`, `llama4`, `mistral_v15`. Corpus: five tasks (concurrency + SQLite, CRUD with validation, RBAC/IDOR, retry/backoff, JSON aggregate + Wasm call), each implemented in CIA, Rust and Python under the parity rules of `benchmarks/SPEC_EQUIVALENCE.md`.

| Task | CIA | Rust | Python | CIA vs Rust |
| :--- | ---: | ---: | ---: | ---: |
| 01 price-drop poller | 1819 | 1354 | 838 | +34.3% |
| 02 sqlite invoice CRUD | 977 | 768 | 563 | +27.2% |
| 03 RBAC auth guard | 833 | 768 | 541 | +8.5% |
| 04 HTTP retry backoff | 831 | 465 | 376 | +78.7% |
| 05 JSON filter/aggregate | 776 | 438 | 381 | +77.2% |
| **Total (`o200k_base`)** | **5236** | **3793** | **2699** | **+38.0%** |

The eight-vocabulary means give the same answer (+37.1% vs Rust), so this is not an artefact of one tokenizer. Tokens per non-empty line: **CIA 11.6, Rust 7.9, Python 7.5.**

**Verdict: the token-compactness claim fails on this corpus.** CIA wins 0/5 tasks against idiomatic Rust and costs roughly double Python. The audit's own pass/tune/rethink gate — pass requires beating Rust on at least 4 of 5 tasks — classifies this as `RETHINK`, and §22.5 already says what that means: the thesis must be relocated, not defended.

**Where the tokens actually are.** Not the opcodes. Pure control and compute opcodes average **1.12 tokens** across the eight vocabularies: `add`, `br`, `ret`, `try`, `need`, `len`, `field` are all 1.00. The cost is structural and per-line:

| Construct | Tokens (8-vocab avg) | Note |
| :--- | ---: | :--- |
| `res<i64,str>` | 5.25 | splits `res`, `<i`, `64`, `,str`, `>` — the single most frequent costly atom |
| `map<str,i64>` | 6.12 | worst type constructor measured |
| `tainted<str>` | 5.00 | `ta`+`inted` |
| `arr<i64>` | 4.12 | |
| `opt<str>` | 4.00 | |
| `r0` / `r201` | 2.00 / 2.25 | every register costs two tokens |
| `_:unit = ` | 4.00 | on every discarded effect |
| `llm.call` | 3.00 | splits `ll`+`m`+`.call` |
| `auth.claims` | 3.25 | splits `auth`+`.claim`+`s` |
| `!diverge` | 3.38 | splits `!`+`div`+`erge` |
| `net.get`, `json.parse`, `db.exec` | 2.00 | dotted forms always split at the dot |

Every line of CIA begins with `rN:type = `, and a measured assignment line is 11.25 tokens against a right-hand side of 5–7, so **roughly half of a typical line is the annotation prefix**. 187 of the corpus's 450 non-empty lines are typed assignments.

**The A/B variants do not rescue it.** The audit tested syntax alternatives; the winners are small and the losers are instructive:

| Change | Delta per occurrence | Assessment |
| :--- | ---: | :--- |
| `res<i64,str>` → `i64!str` | −1.12 | worth taking |
| `opt<T>` → `T?` | −2.00 | worth taking |
| `arr<T>` → `[T]` | −1.00 | worth taking |
| `_:unit = ` → `_ = ` | −1.25 | worth taking |
| `  rN:T = ` → `  rN:T=` | −0.38 | cosmetic, free |
| `net.get` → `get`, `arr.get` → `idx` | −1.00 each | conflicts with §31.3 and §15.4 (LLVM-IR familiarity) |
| `res(T,E)` | 0.00 | no benefit |
| `br cond a b` → `br_lt …` | **+3.12** | fusion is worse than composition |

Applying every winner to the corpus saves about **209 tokens — 4.0%** (§31.4 counts `res<` 83×, `opt<` 8×, `arr<` 14×, `_ :unit` 12×, 187 spacing edits). Four percent does not close a 38% gap, and it is smaller than the variance between two competent authors. **Syntax tuning is not the lever.**

**Fork A, measured separately.** One structural variant is not spelling but deletion: drop the `:Type` on local assignments and let the compiler infer. Measured line-by-line on the same corpus with the same eight vocabularies (baseline 5232 tokens on this line-summed method; the whole-file audit mean is 5344.6):

| Variant | Tokens saved | CIA total | vs Rust (mean) |
| :--- | ---: | ---: | ---: |
| Drop annotations only where an opcode signature determines the type | 623 (11.9%) | 4609 | +18% |
| Drop **all** local annotations | **887 (17.0%)** | 4345 | +11% |
| …plus no spaces around `=` | 906 (17.3%) | 4326 | +11% |

Three things follow. **The ceiling:** even deleting every annotation, CIA stays ~11% larger than Rust on this corpus, so Fork A is an improvement, not a rescue. **The composition:** 623 of the 887 tokens (70%) are on 145 lines whose result type the opcode determines — `add`, `lt`, `len`, `field`, `try`, `need`, `call` — and those 264 remaining tokens are on `db.query`, `net.get`, `json.parse` and `llm.call`, where the type comes from the schema or the remote contract and *deleting the annotation deletes information rather than ceremony*. (The count is conservative: `spawn`, `new` and `validate` are also determinable and were left in the kept set.) **The spacing surprise:** the A/B table priced `r10:i64 = ` → `r10:i64=` at −0.38 tokens per occurrence, but applied to the whole corpus it yields only **19 tokens**, because BPE already merges the space.

That is why §16.1.1 keeps the annotation mandatory in v0.1 and makes only the *grammar* flexible: the 12% is real and worth measuring, but it is not reachable without either an inference pass over effect calls or a policy that guesses at exactly the boundary the types exist to protect.

**Why the number is an upper bound on CIA's verbosity, not a verdict on the language.** Three biases push against CIA in this corpus, and one pushes for it:

* The `.cia` files are hand-authored against a draft grammar with no compiler and no style guide, so they wrap every `ret` in a fresh `ok`/`err` register and use a temporary for every intermediate. A verifying compiler with a published idiom would not require that, and no `cia fix` pass has ever run over them.
* CIA carries `#cap`, `#ext`, `#authority` and `#schema` inside the measured file; Rust and Python exclude `Cargo.toml` and requirements, and enforce none of it.
* Claude and Gemini publish no offline vocabulary; `o200k_base` is a proxy for both.
* In CIA's favour: no optimizer or common-subexpression elimination exists yet, so repeated boilerplate that a compiler would erase is still counted.

**What follows, concretely.** Three conclusions the document now has to live with:

1. **The compactness thesis is false as stated** (§0, §22.5). CIA is a *larger* source language than Rust on realistic tasks. Anything that claims otherwise is now contradicted by a measurement.
2. **The cost is the mandatory typed prefix and 2-token handles, not the opcode table.** So §31.3's conclusion ("optimise types, not opcodes") is confirmed and sharpened: the reducible mass is `rN:type = ` on every line and the angle-bracket type syntax, not `add` versus `ad`.
3. **The remaining thesis is the one in §22.5's fallback:** fewer retries, zero-token local verification, and cache economics. That is exactly what the Step-4 trial measures and exactly what has *not* been measured. The audit's cache model (its §4) is an **analytical projection**, not a measurement: its 52–72% cost reduction comes from assumptions it chose — four full-file re-reads and 1,200 fresh input tokens per turn for Rust — and substituting a fairer assumption would shrink it. Do not quote that number as evidence.

**Reproduction.** The harness is `cia-step1-tokenizer-audit` (Rust, one dependency: `tiktoken = "5"`), run with `cargo run --release`; it writes `results/audit_report.md` and `results/audit_results.json`. It is not in this repository yet; adding it under `benches/token-audit/` would make §31.4 reproducible from a clean checkout, which it currently is not.

---

## 32. Compiler Engineering Constraints

§27 says *what* to build and in what order. This section says how to build it without re-learning failures the field has already paid for. Every item names the bug it prevents, because a rule nobody can trace to a real failure gets deleted by the next contributor.

### 32.1 Flat CFG SSA is the mainstream choice now

V8 replaced its decade-old Sea-of-Nodes IR (TurboFan) with Turboshaft, a basic-block CFG SSA with block parameters, reporting roughly 2× faster compilation, 3–7× fewer L1 cache misses, and one load-elimination pass up to 190× faster. The motivating bug class was effect ordering: re-scheduling floating nodes back into linear code *after* optimising them was a recurring source of correctness and security defects.

CIA's §3.2 form is the same shape for the same reasons. **Rule:** never adopt a Sea-of-Nodes or node-per-operation graph for effectful code. Effectful operations (`net.*`, `fs.*`, `db.*`, `gate`, `spawn`) stay anchored in their basic block and are never re-associated; only pure operations may be rewritten.

### 32.2 Ten rules, each traceable to a real bug

| # | Rule | Failure it prevents |
| :--- | :--- | :--- |
| 1 | **Full-width checked `u32` handles** for instructions, blocks and types. Never bit-pack an ID into a 20- or 24-bit field. | A packed index truncating at scale: the wrong type handle reaches codegen, the program miscompiles, and no diagnostic fires. Wasmtime shipped this class and fixed it by moving to checked `u32` with explicit ceilings. |
| 2 | **Hot/cold split.** Spans, line/column and `#why` live in parallel cold tables; the instruction record never carries them. | Metadata changing optimisation behaviour (GHC's profiling ticks broke common-block elimination) and L1 pressure from data the hot loop never reads. |
| 3 | **Iterative traversals only.** Parser, dominator, verifier and optimiser use explicit `Vec` worklists; no call-stack recursion. | Stack exhaustion on a large dossier — in a verifier that is a crash instead of a rejected input. Mesa hit exactly this on musl's small thread stacks. |
| 4 | **IR lint after every pass** in debug and CI: re-check SSA, types, terminator shape. | Miscompiles attributed to the wrong pass, which is why GHC's `Core Lint` exists. |
| 5 | **Dense `BitVec` liveness and dominance**, indexed by register ID — not hash sets or trees. | Allocation churn in the hottest passes, where GHC measured a large win from the same change. |
| 6 | **Deterministic output.** Same input ⇒ bit-identical artifact and byte-identical diagnostics regardless of thread count: per-thread diagnostics merged in span order, fixed emission order. | `cia diff --hash`, reproduction and receipt digests silently depending on how many cores were free. |
| 7 | **No subprocess in the inner loop.** `cia check`, `cia test` and `cia fuzz` never spawn a compiler, assembler or linker. | Latency that dwarfs a 5 ms budget, and a shell sitting in the agent's hot path (§23.4's rule, applied to the toolchain itself). |
| 8 | **One IR from parse to lowering.** No CST → AST → HIR → MIR ladder. | The whole "this pass forgot the new node" class, plus thousands of lines of representation code. |
| 9 | **Every rewrite rule is checked** before it ships: SMT-proved where the rule is arithmetic (§32.7), property-fuzzed otherwise. | Hand-written algebraic rewrites that break signed edge cases — the Mesa `nir_opt_algebraic` class. |
| 10 | **No query engine.** No Salsa-style incremental database until an interactive editor exists. | Lock contention and cycle handling in a compiler no human types into; per-function content hashing plus skipping unchanged `F` blocks already gives instant incremental verification. |

### 32.3 Backend and linker choice

| Backend | Compile speed | Code quality | Role in `ciac` |
| :--- | :--- | :--- | :--- |
| **Cranelift** (native Rust library) | fast | ~80–85% of LLVM `-O2` | **Primary**, for both JIT and AOT |
| **Direct Wasm emitter** (WASI 0.3) | under 1 ms | portable | **Primary portable target**; the sandbox *is* the security model (§7) |
| Wasmtime + Winch | single-pass | baseline | `cia test` / `cia fuzz` under the sandbox, in-process |
| TPDE | 10–20× faster than `-O0` | baseline ±9% | Reference only — C++, x86-64/AArch64 only |
| QBE | very fast | ~70% of `-O2` | Rejected: external process, no SIMD, no Windows |
| Copy-and-patch | ~100× faster than `-O0` | baseline | Rejected: per-target stencil maintenance |
| LLVM | 20–50 ms per file | gold standard | **Deferred** to v1.0+, only if §22.4 shows a Cranelift-bound bottleneck |

Two rules follow, and both are already reflected in §4.1:

* **One optimising backend.** Cranelift for dev and release. Maintaining Cranelift-for-dev plus LLVM-for-release doubles the miscompilation surface and the test matrix, for a code-quality delta that nobody has measured to matter on CIA workloads. If the release artifact is a Wasm component, the same backend serves both.
* **The linker appears only in `cia build --release`.** `mold` or `wild` on Linux, embedded `lld` on macOS and Windows. `mold`'s parallelism is well documented, but a linker is a per-build cost, never a per-check cost.

### 32.4 What source-is-IR actually buys

The wins below are properties of the language, not optimisations bolted onto a backend. They are the real counter-argument to "CIA is just terse Rust".

* **Alias freedom without alias analysis.** No raw pointers, no shared mutable state, no mutable globals (§2.2, §3.4), so every arena buffer is provably disjoint. `noalias` can be asserted on every parameter and arena slice with no interprocedural analysis — which is where C and C++ compilers spend their time.
* **Static last-use in-place mutation.** Flat SSA means every register has one definition, so a backward bitset scan over a block decides whether this use is the last. A proven last use lowers the pure functional update (`arr.push`, `map.set`) to a destructive in-place write in the task arena. Languages that keep immutability in the source pay a reference count for the same result; CIA can prove it instead of checking it.
* **Closed-world layout.** A dossier is the whole program: field reordering and dead-field stripping are safe (no `offsetof` escapes unless it crosses `#ext c`), `arr<Item>` over a loop that only reads `Item.price` can be laid out structure-of-arrays, and a dossier without `#cap net` links no TLS driver at all.
* **Zero frontend recovery.** No macro expansion, no type inference, no borrow checking, no `mem2reg`: the source already *is* typed SSA. Four heavy stages that exist in other languages solely to recover facts CIA states outright.

**Two caveats.** Layout transforms must be switchable (`--no-layout-opt`) so a debugging session sees the source's own structure, and they must never change float bit patterns (§28.1) or move a trap site the audit expects (§30.8).

### 32.5 Streaming checkpoints are nearly free here

Trellis retrofitted streaming compiler feedback onto Clang and `tsc` and reports up to +13% compilation rate and +11% test pass rate at comparable token consumption. In CIA the checkpoint is nearly trivial: a newline is a semantic boundary, and the checkpoint is two integers — instruction count and symbol-table watermark. Diagnostics are *final* on the line that causes them, because use-before-def and implicit typing are forbidden (§16.1, §3.2). So `cia check --stream` can stop at line 6 instead of paying for forty more doomed lines, and rollback is a truncation to the line-5 checkpoint.

The external percentages are not CIA's percentages, and this section does not adopt them. The reason to build it is different: in a line-oriented language the feature is a few hundred lines of code, so any measured gain is nearly free. Separately, feeding compiler diagnostics back into a model has been measured at −75% syntax errors and −87% undefined references; `cia check` already captures the cheap half of that by refusing to spend tokens on output it is about to reject.

### 32.6 Division of labour with the model

ACCLAIM reports up to 1.25× over LLVM `-O3` by pairing a model with a compiler at different abstraction levels: the model proposes an algorithmic restructure (an O(n) loop replaced by closed-form arithmetic), and the compiler performs the mechanical lowering, register allocation, scheduling and vectorisation. Neither alone reaches that.

CIA's §14.1 self-optimization loop already has the acceptance rule that keeps this honest: a proposed hot-block rewrite must pass `cia test --mutate` and `cia fuzz` and beat the recorded benchmark, or it is discarded and the ledger records the failure. What the model can do that the compiler cannot is worth paying for; what the compiler does better is worth zero tokens.

### 32.7 The compiler is the TCB, so verify the compiler

Humans do not review `.cia`, so correctness rests on the verifier and the backend. That makes a compiler bug a security bug, and it makes "trust the compiler" a claim that needs evidence rather than confidence.

* **Express every rewrite and lowering rule in a small typed rule language** (the ISLE pattern) and SMT-check the rules themselves with cvc5 or z3, caching proofs in CI. Arrival (OOPSLA 2025) reports rule chaining cutting hand-written specs by 2.6× and catching a real signed-division overflow in Cranelift in seconds.
* **The claim is affordable only because the surface is small.** 45 opcodes, no undefined behaviour, no pointer provenance. "Verify the TCB" is not achievable for LLVM and is achievable for `ciac`; that is the point of the language's constraints.
* **Differential testing across three executions** — interpreter, Wasm and native — on the same dossier. Any disagreement is a bug in one of them, and it is found without a model in the loop.
* **§30.8 is the runtime half of the same argument:** the audit proves the emitted checks exist; this subsection proves the transforms between them preserve meaning.

---

## 33. Research Inputs & Verification

This document leans on external work of uneven quality, so each source carries its confidence explicitly. The rule: **nothing may cite a number it has not measured or labelled as reported.** Where a claim is load-bearing for a design decision, say which one.

| Source | Status | Used in |
| :--- | :--- | :--- |
| Vera (`aallan/vera`, veralang.dev) | Project verified to exist and match the description; benchmark numbers are self-reported | §2.3, §30.6, §30.8 |
| Quasar (`arXiv:2506.12202`, v2 Aug 2026) | Abstract verified; the 16%/42% runtime and 22%/52% approval figures are the authors' | §2.3, §11 |
| Trellis (`arXiv:2605.15238`) | Abstract verified; earlier version carried a different title | §32.5 |
| Compiler-feedback ablation (`arXiv:2601.12146`) | Not independently checked | §32.5 |
| CodeSpear (`arXiv:2606.11817`) | Abstract and public repository verified | §15.3, §30.1 |
| Partial-constrainer degradation (`arXiv:2606.21619`) | Not independently checked — the load-bearing claim for §30.1's deferral | §15.3, §30.1 |
| Semantic density (`arXiv:2604.07502`) | Abstract verified, including the −17% input-token / +67% session-cost result. Note: that experiment is on *log formats*, not code generation | §13.3, §13.1, §22.6 |
| DafnyCert (`arXiv:2611.15548`) | Abstract verified | §30.7 |
| `mold` (`arXiv:2608.23228`) | Abstract verified | §32.3 |
| Arrival (OOPSLA 2025), `VeriISLE`, `aegraph` RFC | Not independently checked | §32.7 |
| Wasmtime advisories (`CVE-2026-115889`, `CVE-2026-115893`) | Advisory numbering taken as reported; the *bug class*, not the number, is what drives §32.2 | §32.2 |
| V8 Turboshaft post-mortem, GHC and Mesa bug reports | Not independently checked; used as engineering precedent, not as evidence about CIA | §32.1, §32.2 |
| IETF internet-drafts (decision provenance, audit receipts, verdict records) | **Drafts, not standards.** They expire and get renamed | §8.5.1 |
| Grenat, Promise, `wys` | Repositories not inspected; used for convergence signal only | §2.3 |

**Rejected inputs, recorded so they are not re-litigated in the abstract.**

* **Inference-engine synergies** (vLLM lossless suffix speculative decoding, composable non-prefix KV-cache reuse). Both are properties of the serving stack, not of the language. "CIA repeats canonical idioms, therefore acceptance rates rise" is unmeasurable today and would be true of any low-entropy target format. No spec change. If self-hosting becomes the primary deployment, measure acceptance rate on CIA dossiers against Python dossiers — that single number decides whether it matters.
* **Mandatory contracts on every function** (§2.3): correct in principle, unaffordable before the verifier exists.
* **Grammar-constrained decoding as a v0.1 feature** (§15.3, §30.1): measured to hurt when partial.
* **Human-readable syntax, macros, conditional compilation** (§2.2, §3.3): unchanged and not revisited.

**How to use this table.** A reviewer should be able to break this document by opening the sources in the *reported* rows and finding them wrong. Rows marked *not independently checked* are the first candidates for that, and the design decisions they carry are stated so they can be reversed in one sentence if the source does not hold.

---

## 34. Cost Levers, and What This Project Actually Implements

Static tokens were the wrong headline (§31.4). The bill for one verified task is four input buckets plus output, divided by whether the agent succeeded at all. The complete measurement protocol — what to log, which provider fields carry it, and why three runs per cell is the minimum — is in `benches/token-audit/benchmarks/COST_PROTOCOL.md`. This section records the design levers and their honest status.

| Rank | Lever | Why it dominates | Status in CIA |
| :--- | :--- | :--- | :--- |
| 1 | **Model tier** | A budget model that passes costs 10–50× less than a frontier model that passes. Nothing else competes with this. | **Unmeasured.** Depends on §22.2; the language features that should help (explicit types, one-line diagnostics, no borrow checker) are the hypothesis under test |
| 2 | **Turns × context volume** | Halving turns roughly halves the bill at fixed prefix size. | **Partly built:** zero-token local plane (§14) exists as spec; `cia check` is now fast and silent on success |
| 3 | **Output + reasoning tokens** | 5× input price, and the only bucket a *larger* file makes worse directly | **Measured** (§31.4): +38% vs Rust; 12% recoverable by dropping annotations the opcode already determines |
| 4 | **Cache stability** | Cache writes bill at 1.25–2× input; a re-injected file busts the whole prefix | **Specified**, not yet measurable: append-only patching (§25) and frozen prefixes (§13.1) need a working `cia patch` |

**Two ideas worth implementing that are not yet code.**

* **Turn cost attribution in the receipt.** `.cia.ledger` already records spend; §8.5.1 records the closure. Adding the four token buckets and `turns` to the envelope predicate makes "USD per verified task" a field of the artifact rather than a spreadsheet exercise. Cheap: it is data the Orchestrator already has.
* **Retry-cause tagging.** A failed turn's diagnostic `CODE` is the cheapest signal available for "what actually costs retries". Aggregating it per task (as §22.7 does for `NO_DECREASE`) turns the retry lever from a guess into a ranked list, at zero model tokens.

**What was implemented in this pass, and what it cost.** The parser (§27.6.1), the annotation mode (§16.1.1), the cost protocol, and three cost-sensitive benchmark drafts (tasks 07 retry pressure, 08 patch cost, 06 the cost ledger itself). No cost lever in the table above is proven reduced. The protocol exists so that the next measurement can prove or refute one — and the honest expectation, given +38% tokens, is that the win has to come from levers 1 and 2 or not at all.
