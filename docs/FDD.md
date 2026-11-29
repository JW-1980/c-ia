# CIA — Functional Design Document

> **Status: design only. Nothing in this document is implemented.** This repository contains documents and a license — no compiler, runtime, or `cia` binary. Everything below is a target specification.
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
| 1 | Status & Roadmap | What exists (nothing), build order, the MVP slice |
| 2 | Vision & Non-Goals | Why a new language; what is deliberately excluded |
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
| 31 | Opcode-Frequency Audit | Measured: opcodes are 11.4% of source; abbreviating is not worth it |

---

## 1. Status & Roadmap

| Phase | Scope | Status |
| :--- | :--- | :--- |
| 0 — Language core | Grammar (§16.1), opcode table (§16.2), minimal program (§16.3) and canonical example (§16.4) as the acceptance tests | Not started |
| 1 — `cia check` | Lexer, LL(1) parser, type check, SSA check, security types, one locked diagnostic format | Not started |
| 2 — `cia test` | Bytecode interpreter, `T`-blocks, `#mock`, `assert.*`, non-vacuity | Not started |
| 3 — Tokenizer benchmark | §22.1 — replaces every hypothesis in §13 with numbers | Not started |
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

---

## 3. Programming Model

### 3.1 Single-File Dossier

A `.cia` file is a **dossier**: one file holds the capabilities, secrets, authority grants, external bindings, schemas, functions, migrations, and self-tests for one unit of work. No multi-file OOP sprawl. The Handler (§5) projects *slices* of the dossier — registry, signatures, a single `F`-block — into the model's context on demand. The model never has to hold ten files open.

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
| Dev (`cia check`, `cia test`) | Lexer → LL(1) parser → verifier → `-O0` codegen via TinyCC | 5–30 ms for a dossier |
| Release (`cia build --release`) | Same frontend → LLVM IR (or clean C99) → optimized native | 0.5–5 s |

The frontend lowers directly to Cranelift-compatible IR with block parameters, so dev and release share one verifier. *All latencies above are design hypotheses (§22).*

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

### 8.6 Scope Lock & Issue Reporting

* **Write-scope lock** **[OS]**: the agent may patch only the locked files or `F`-blocks. `cia patch` refuses out-of-lock writes (`E|SCOPE_VIOLATION`); OS filesystem permissions make it real.
* **Two-state issue tracking** **[POLICY]**: out-of-scope defects are emitted as `ISSUE|ref=…|sev=CRITICAL\|HIGH\|MEDIUM\|LOW\|INFO\|UNKNOWN|status=RESOLVED\|REPORTED`. The Orchestrator can check that emitted issues are well-formed; it cannot check that the agent found everything.

---

## 9. Machine Diagnostics

One versioned format per output kind. Earlier drafts had two competing diagnostic tuples; this section is canonical. Formats may only change in a major version.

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

* **Locked static prefix (Tier 0)**: `[Grammar & Opcode Table] + [Stdlib Signatures] + [SSP Schema]`, version-pinned. The **Supervisor Policy is not in this block** — it changes when a `GATE` is approved, and embedding it would bust the cache at exactly that moment.
* **Canonical section order** (§3.1) and **`cia fmt`** keep the dossier byte-stable.
* **Sparse register IDs** (§3.2): a one-line patch changes exactly one line. Sequential numbering would cascade.
* **Append-only patching**: the dossier stays in the prefix; edits are appended as `cia patch` deltas. Never re-inject a modified file.
* **`#registry` and signature folding are replaced atomically at milestones**, not continuously. Each replacement costs one cache miss. That cost is accepted — pretending it does not exist would be the mistake. Folding a verified `F`-block into a one-line stub is opt-in, performed at a turn boundary, only when the token saving clearly exceeds the cache cost.
* **Short supervisor replies** (`ANS|id=12|opt=A`) add almost nothing to the context suffix.

### 13.2 Token Density

* **BPE-aware lexicon**: short lowercase opcodes (`add`, `ret`, `len`, `get`) are usually single tokens in o200k / cl100k-class vocabularies; dotted forms (`arr.get`, `cast.i64`) and sigils (`@0`, `res<str,str>`) almost always split into several. The design avoids long identifiers and multi-word operators. Hypothesis: a modest per-line density gain over Python, not a transformational one. **Exact counts must be audited per tokenizer (§22.1).**
* **No indentation semantics; one annotation**: indentation and free-form prose are a meaningful share of Python/TypeScript tokens (estimate 10–25%). CIA has flat lines and only `#why` (§3.3).
* **Batteries-included opcodes**: retries, timeouts, JSONPath, RE2 regex, structured `llm.call` are single lines.
* **Silent success**: passing checks print one short line. Verbose output only on error or `--verbose`.
* **Versioned epochs** protect the cache when the opcode table itself changes: a v0.1 prefix and a v0.2 prefix never mix.

---

## 14. Zero-Token Local Plane

The local toolchain does work that would otherwise cost model calls.

| Tool | What it does | Cost to the model |
| :--- | :--- | :--- |
| `cia fix` | Applies the `hint=` from Tier-1 diagnostics mechanically: inserts a `cast`, a `try`, a missing `#cap`. | $0$ tokens |
| `cia check` | Types, SSA, `#cap`, taint, secrets, auth. | $0$ |
| `cia test --mutate` | Runs the suite against every mutant, classifies. | $0$ |
| `cia fuzz` | 50k inputs, minimized seed on failure. | $0$ |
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
Inst        ::= Target ":" Type "=" OpExpr NL ;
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
* **The TCB is small but real.** Verifier, allocator, runtime shim. Fuzz them as hard as the applications.

### 18.3 Open Design Items

* Exact mutation-class thresholds per category.
* Whether `gate` survives AOT to Wasm, or is VM-only.
* `#registry` / Vault growth strategy for very large repositories (per-module registries, pagination).
* Whether signature folding should ever be automatic.
* A `Lambda` grammar for `#mock` that is expressive enough without becoming a second language.
* Whether `ui.*` should be in v0.1 at all, or deferred to v0.2.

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
| Type | Every opcode's operands match its signature. try/need target labels are defined. ret type matches function return. | `E|Lnn|Cnn|TYPE_MISMATCH|expected=i64|got=str` |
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

Every token and cache claim in the FDD is a hypothesis. This section defines the experiment that replaces them with measurements.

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

**The security note that changes its priority.** June 2026 research demonstrated that GCD can bypass a model's refusal alignment: by constraining the grammar, an attacker can steer a model into emitting harmful code it would otherwise decline to write. For CIA this cuts both ways. It means GCD is *not* a safety mechanism and must never be treated as one. It also means the out-of-band capability sandbox (§7, §23) is more critical than before: if the sampler can be made to emit anything grammatical, the only thing standing between that output and real harm is `#cap` ∩ policy, the OS boundary, and human oracles. **Revisit when:** Phase 8, after the weak-model study shows whether syntax errors are actually a meaningful share of retries.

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

### 30.6 Why "Parked" Is Not "Dropped"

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
