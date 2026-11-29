# CIA: Functional Design Document

> **Status: design only. Nothing in this document is implemented.** This repository contains documents and a license, no compiler, runtime, or `cia` binary. Everything below is a target specification. All numbers (token counts, cache discounts, latencies, coverage thresholds) are **design hypotheses** to be measured, not results. Rules marked **[enforced]** are rejected mechanically by the compiler or runtime; rules marked **[policy]** depend on the agent choosing to comply and are auditable, not prevented. See §14 for what CIA deliberately does not attempt to enforce.

CIA (`.cia`) is a programming language and execution toolchain engineered exclusively for LLM coding agents. Its currencies are **tokens** and **verified runtime truth** — not human readability, developer ergonomics, or manual code maintenance.

Its central thesis is **Enforcement over Prose**: wherever a rule can be checked mechanically, it lives in the compiler, verifier, or runtime instead of in a natural-language prompt. Where it cannot, CIA says so.

**Reading guide.** §1–3 define the language. §4–5 define the runtime. §6 is the machine interface. §7–10 are the human-in-the-loop layer. §11–12 are the model-facing economics. §13 is the command surface. §14 is the honest limits.

---

## 1. Status & Roadmap

| Phase | Scope | Status |
| :--- | :--- | :--- |
| 0 — Language core | Grammar, opcode table, the price-sum example as the single acceptance test | Not started |
| 1 — `cia check` | Lexer, LL(1) parser, type check, SSA check, one locked diagnostic format | Not started |
| 2 — `cia test` | Bytecode VM, `T`-blocks, `#mock`, asserts, non-vacuity | Not started |
| 3 — Sandbox | `#cap` grant model, deterministic limits, OS-enforced scope lock | Not started |
| 4 — Verification | Mutation testing with equivalent-mutant policy, per-site error-path coverage | Not started |
| 5 — Orchestrator | Off-host trust root, signed receipts, `#registry` | Not started |
| 6 — SSP | Six packets, UI wrapper, autonomy tiers | Not started |
| 7 — Model layer | GCD integration (self-hosted), Architect/Builder routing | Not started |

Phases 0–2 are the MVP slice. Nothing past Phase 2 should be built until a tokenizer audit and a weak-model accuracy study (§12) have been run against Phase 2 output.

---

## 2. Vision & Non-Goals

**Goals**

* Every line is independently patchable without touching any other line.
* Every diagnostic is a machine-parseable tuple with a repair hint.
* Every fallible operation is visibly fallible in the type.
* Every rule that *can* be mechanically checked *is*.
* The prompt prefix stays byte-stable across agent turns.

**Non-goals — CIA is not trying to be:**

* Readable by humans. The surface syntax is for models; humans read the registry and the supervisor cards.
* A general-purpose application language. It targets agent-written tooling, glue, and verification code.
* A replacement for human review. It raises the floor against lazy cheating; it does not remove the need for a supervisor (§9, §14).
* Secure against an adversary that controls the host the toolchain runs on. The trust model (§7) requires the trust root to be off the agent's host; without that, every guarantee is advisory.
* Cheaper than Python by a fixed percentage. Token economics are hypotheses (§12).

---

## 3. Language Specification

### 3.1 Structure: Flat, Addressed Instructions

Every line is exactly one operation. Registers are immutable: **each register is assigned exactly once** (Static Single Assignment). A loop never reassigns a register; each iteration binds fresh registers through the loop's parameter list. Control flow is by explicit labels (`@0`, `@loop`, `@err`). There is no brace nesting and no indentation semantics; the two-space indent in examples is cosmetic.

Because sequential numbering (`r0, r1, …`) is incompatible with one-line patching (§11.1), registers use **stable, sparse, hierarchical names**: `r.BLOCK.SLOT` (`r.0.3`, `r.5.1`), with loop parameters named after their loop (`r.loop.acc`). Names are appended, never renumbered. `cia check` rejects duplicates and unused names.

### 3.2 Line Grammar

A `.cia` file is a sequence of lines. The first token determines the line form, so the grammar is LL(1).

| Line form | Kind | Example |
| :--- | :--- | :--- |
| `#cap cap[,cap…]` | Capability *request*, file scope | `#cap net,fs` |
| `F name(params) -> type [!effects]` | Function definition | `F main() -> i64 !net` |
| `F const name() -> type` | Constant function (opts out of §7.1 non-constant-return) | `F const version() -> str` |
| `T name` | Test-block definition | `T test_price_sum` |
| `#mock call -> literal` | Test-only fixture, legal only inside `T` | `#mock net.get "…" -> "…"` |
| `#why\|text` | Rationale directive | `#why\|skip >=50 per spec §2` |
| `#ref\|id` | Issue / requirement link | `#ref\|ISSUE-17` |
| `@name` | Label | `@loop` |
| `@name p:type [p:type …]` | Parameterised label (loop / merge point) | `@loop r.i:i64 r.acc:i64` |
| `reg:type = opcode [args…]` | Assignment | `r.0.5:i64 = len r.0.4` |
| `br_op a b @name` | Conditional branch | `br_ge r.i r.n @done` |
| `jmp @name [args…]` | Unconditional branch with arguments | `jmp @next r.sum` |
| `loop @name rA rB …` | Back-edge; rebinds label parameters | `loop @loop r.i2 r.sum` |
| `ret [value]` | Return | `ret r.acc` |
| `assert_op a b` | Test assertion, `T`-blocks only | `assert_eq r.got 30` |
| `gate id` | Suspend; emit `GATE` packet | `gate deploy` |

**No comments other than `#why` and `#ref`.** No `todo!()`, `pass`, or `NotImplemented`. A file that does not compile cannot be claimed as progress.

### 3.3 Core Opcodes

| Opcode | Signature | Semantics |
| :--- | :--- | :--- |
| `?` | `rD:T = ? rS:res<T,E> @err` | Unwrap. Binds `Ok`; branches to `@err` on `Err`. |
| `add`, `sub`, `mul`, `div` | `rD:num = op rA:num rB:num` | Arithmetic; operands share one numeric type. |
| `len` | `rD:i64 = len rS:arr<T>` | Element count. |
| `idx` | `rD:res<T,e> = idx rS:arr<T> rI:i64` | Element at index; `Err` if out of bounds. |
| `get` | `rD:res<T,e> = get rS:obj "key"` | Field of a JSON object; `Err` if absent or mistyped. |
| `cast` | `rD:res<T,e> = cast rS "T"` | Explicit conversion; `Err` if not representable. |
| `br_ge`, `br_gt`, `br_lt`, `br_le`, `br_eq`, `br_ne` | `br_op rA rB @name` | Branch when `rA op rB`; else fall through. |
| `jmp` | `jmp @name [rA …]` | Unconditional branch; arguments bind the label's parameters. |
| `loop` | `loop @name rA rB …` | Back-edge to a parameterised label. This is SSA's loop-carried value. |
| `call` | `rD:T = call name(args…)` | Function call. |
| `ret` | `ret [rA]` | Return; value copied into caller's arena (§5.3). |
| `move` | `rD:T = move rS:T` | Transfer ownership; `rS` becomes invalid. |
| `spawn` | `rD:task<T> = spawn call args…` | Start a call on another task; returns a handle. |
| `join` | `rD:arr<T> = join tA:task<T> tB:task<T> …` | Wait for all; results in order. All `T` equal. |
| `gate` | `gate id` | Suspend and emit `GATE` (§8). Resumes on `ALLOW`. |

### 3.4 Types

| Type | Meaning |
| :--- | :--- |
| `i64`, `f64`, `bool`, `str`, `bytes` | Scalars and strings. |
| `arr<T>` | Immutable array. |
| `map<K,V>` | Immutable ordered map. |
| `obj` | JSON object of unknown shape; readable only via `get`. |
| `res<T,E>` | Result of a fallible operation. `e` is the built-in error type. |
| `task<T>` | Handle to an in-flight `spawn`; `T` is what `join` yields. |
| `ctx` | Context buffer for sub-agent calls. |
| `schema<Name>` | Compile-time validated JSON schema for `llm.call` I/O. |

### 3.5 Canonical Example

**Task:** fetch JSON from a URL, sum all item prices under 50, return the total or `-1` on error.

```cia
#cap net
F main() -> i64 !net
@0
  r.0.0:str = "https://api.example.com/items"
  r.0.1:res<str,e> = net.get r.0.0
  r.0.2:str = ? r.0.1 @err
  r.0.3:res<arr<obj>,e> = json.parse r.0.2
  r.0.4:arr<obj> = ? r.0.3 @err
  r.0.5:i64 = len r.0.4
@loop r.i:i64 r.acc:i64
  br_ge r.i r.0.5 @done
  r.1.0:res<obj,e> = idx r.0.4 r.i
  r.1.1:obj = ? r.1.0 @err
  r.1.2:res<i64,e> = get r.1.1 "price"
  r.1.3:i64 = ? r.1.2 @err
  br_ge r.1.3 50 @skip
  r.1.4:i64 = add r.acc r.1.3
  jmp @next r.1.4
@skip
  jmp @next r.acc
@next r.sum:i64
  r.2.0:i64 = add r.i 1
  loop @loop r.2.0 r.sum
@done
  ret r.acc
@err
  ret -1
```

Every register is assigned once. `json.parse`, `idx`, and `get` all return `res<>` and are unwrapped with `?`. The `idx` on the `r.1.0` line can never fail because the dominating `br_ge` bounds the index — `cia check` proves this and exempts that `?` from error-path coverage (§7.2). The loop carries its index and accumulator as parameters and feeds fresh registers back through `loop`. Prices ≥ 50 are skipped by forwarding the unchanged accumulator through `@skip`; both paths into `@next` pass exactly one argument.

### 3.6 Test Block

```cia
T test_price_sum
#mock net.get "https://api.example.com/items" -> "[{\"price\":20},{\"price\":60},{\"price\":10}]"
@0
  r.0.0:i64 = call main()
  assert_eq r.0.0 30
```

Prices 20 and 10 are under 50; 60 is excluded; the expected total is 30. A passing `cia test` prints one line (§6.3).

---

## 4. Capability & Effect Model

CIA has **one** capability mechanism with three layers. Earlier drafts had two competing models (a `#cap` header and per-signature `!effects`); this section is the single authoritative definition.

**Layer 1 — Request (`#cap`)** **[enforced]**. The file declares which privileged modules it intends to use: `net`, `fs`, `env`, `llm`. The compiler rejects any call to a privileged module that is not declared (`ERR|CAP_UNDECLARED|mod=net`), and rejects any declaration that is never used (`W|CAP_UNUSED|mod=fs`). Pure modules (`json`, `str`) need no declaration. `env` is scoped per key: `#cap env:HOME,env:API_URL`.

**Layer 2 — Grant (policy ceiling)** **[enforced]**. The `#cap` header is a *request*, not a grant. The supervisor's policy file — which lives in the agent-unwritable namespace (§7.3) — defines the ceiling: `allow: net(api.example.com), fs(./data), env:API_URL`. The runtime denies any opcode that exceeds the grant, regardless of what the file declares. An agent writing `#cap net,fs,env,llm` gets nothing it was not granted.

**Layer 3 — Effects (`!effects`)** **[enforced]**. Each function declares the effects it performs: `F main() -> i64 !net`. Effects must be a subset of the file's `#cap`. The verifier checks **effect liveness**: every declared effect must have at least one effect opcode whose result is live at some `ret` (§7.1). A function that performs an undeclared effect fails (`ERR|EFFECT_UNDECLARED|F:main|eff=fs`).

`llm` is treated as **egress**: a sub-model call can exfiltrate data in its prompt, so it is granted per destination model and logged.

Upgrading the grant requires a `GATE` packet (§8). `cap_diff` in that packet is computed by the runtime, not authored by the agent.

---

## 5. Compiler & Runtime

### 5.1 Pipeline

* **Lexer & LL(1) parser** → flat IR. One pass. Hypothesis: thousands of lines in low milliseconds; not measured.
* **Static verifier**: types, single assignment, use-before-def, label arity, effect liveness, non-constant return, capability reconciliation, infeasible error-path proof. All **[enforced]**.
* **Backends**:
  * **Bytecode VM** (fast path). No code generation. Runs under the sandbox (§5.2). This is the only path `cia run` and `cia test` use.
  * **AOT to WebAssembly** (production candidate). Wasm's linear-memory sandbox is weaker than the VM's; `#cap` and deterministic limits must be re-implemented on the WASI side. Not a production path until that work exists.
  * **AOT to C** — **not a production path.** C output runs with the host's full privileges and ignores `#cap` entirely. It exists for inspection and for embedding into a host that supplies its own sandbox. The README's earlier framing of C as a production target is withdrawn.

### 5.2 Sandbox

* **Deterministic limits** **[enforced]**: `--max-ops`, `--max-mem`, `--max-time`. A program that hits a ceiling stops at that point with `ERR|LIMIT_OPS|n=100000`. Infinite loops cannot run forever.
* **Grant enforcement** **[enforced]**: every privileged opcode is checked against the grant before execution (§4 Layer 2).
* **Mock isolation** **[enforced]**: `#mock` is a parse error outside a `T`-block.
* **OS-enforced scope lock** **[enforced]**: the agent runs as an OS identity whose filesystem permissions allow writes only to the locked paths. `cia patch` also refuses out-of-lock writes, but the OS layer is what makes it real (§7.3).

### 5.3 Memory & Concurrency

* **Task-scoped arenas.** Every function call gets its own arena, freed in O(1) at `ret`. Values that outlive the arena (a `str` returned to the caller) are copied at `ret`; the verifier rejects any other escape of an arena-local reference.
* **No shared mutable state.** Data passed between tasks is moved or copied, never shared. Because there are no locks, lock-ordering deadlock cannot occur. Liveness is not automatic: a `join` on a task that never completes blocks, so the verifier rejects `join` cycles and runtime limits bound the wait.
* **Two primitives: `spawn` and `join`.** `@parallel` in examples is an ordinary label, not a third construct.

```cia
#cap net
@parallel
  r.0.0:task<res<str,e>> = spawn net.get "https://api.a.com"
  r.0.1:task<res<str,e>> = spawn net.get "https://api.b.com"
  r.0.2:arr<res<str,e>> = join r.0.0 r.0.1
```

Each `net.get` returns `res<str,e>`, so each task carries `task<res<str,e>>` and `join` yields `arr<res<str,e>>`. No result is implicitly unwrapped.

---

## 6. Diagnostic & Receipt Formats

There is exactly one machine format for each kind of output. Earlier drafts had two competing diagnostic tuples; this section is canonical. All formats are versioned (`v1`) and may only change in a major version.

### 6.1 Diagnostics (`cia check`, `cia run`)

```text
SEV|Lnn|Cnn|CODE|k=v|k=v|…
```

| Field | Values |
| :--- | :--- |
| `SEV` | `E` error (blocks), `W` warning, `I` info |
| `Lnn`, `Cnn` | Line and column, 1-based, zero-padded |
| `CODE` | Uppercase snake, stable across versions (see §6.4) |
| `k=v` | Zero or more context pairs; `hint=` carries a repair hint |

```text
E|L14|C08|TYPE_MISMATCH|op=add|arg1=r.1.4:i64|arg2=r.1.3:str|valid=[i64,f64]|hint=cast(r.1.3,"i64")
W|L09|C03|UNUSED_REG|sym=r.0.5
I|L46|C10|INFEASIBLE_ERR|dominated_by=L45
```

### 6.2 Runtime failure (`cia run`)

```text
FAIL|T:name|Lnn|op|k=v|slice=[line:reg=op(args),…]
```

The `slice` is a **backward slice** over the data-flow graph — the definitions that produced the failing operands, cut at `--trace-depth` (default 5). Under SSA each register has one definition, so the slice is exact and finite. `phi(@loop)` marks a loop-carried value.

```text
FAIL|T:test_price_sum|L24|assert_eq|exp=30|got=90|slice=[L13:r.1.3=get(r.1.1,"price"),L12:r.1.1=idx(r.0.4,r.i),L11:r.i=phi(@loop),L14:r.1.4=add(r.acc,r.1.3)]
```

### 6.3 Test summary (`cia test`)

```text
TEST|pass=n/m|mut=KILLED(a/b)EQUIV(c/d)SURVIVED(e)|ms=t
```

A clean run with no survivors prints `TEST|pass=1/1|mut=KILLED(0/0)EQUIV(0/0)SURVIVED(0)|ms=0.4`.

### 6.4 Receipt (orchestrator-issued)

```text
RECEIPT|v=1|closure=[src.cia:9f3a1c,oracle.cia:71ab02,vm:0.3.0]|policy=net(api.example.com)|build=PASS|test=PASS(6/6)|mut=KILLED(12/14)EQUIV(2/2)SURVIVED(0)|nonce=4c1e|sig=<orchestrator-key>
```

A receipt is signed by the **orchestrator**, never by the local `cia` binary (§7.2). It covers a *closure*: every source file, the oracle file, VM version, policy in force, and a per-run nonce.

### 6.5 Diagnostic codes

| Code | Sev | Meaning |
| :--- | :--- | :--- |
| `TYPE_MISMATCH` | E | Register used where a different type is required. |
| `SSA_VIOLATION` | E | Register assigned more than once. |
| `USE_BEFORE_DEF` | E | Register read before its unique definition. |
| `LABEL_ARITY` | E | Branch passes wrong number of arguments to a parameterised label. |
| `MOCK_IN_PROD` | E | `#mock` outside a `T`-block. |
| `CAP_UNDECLARED` | E | Privileged module used without `#cap`. |
| `EFFECT_UNDECLARED` | E | Function performs an effect it did not declare. |
| `DEAD_EFFECT` | E | Declared effect's result is never live at a `ret`. |
| `CONST_RETURN` | E | Return value depends on no parameter or effect. |
| `UNHANDLED_ERR` | E | A `res<>` is discarded without `?`. |
| `SCOPE_VIOLATION` | E | Write outside `--scope-lock`. |
| `VACUOUS_TEST` | E | `T`-block calls no `F`-block. |
| `FALSE_GREEN_TEST` | E | Unannotated surviving mutant. |
| `UNCOVERED_ERR_PATH` | E | `?` site never observed `Err` and not proven infeasible. |
| `LIMIT_OPS`, `LIMIT_MEM`, `LIMIT_TIME` | E | Sandbox ceiling reached. |
| `UNUSED_REG`, `UNUSED_PARAM`, `CAP_UNUSED` | W | Assigned/declared but unused. |
| `INFEASIBLE_ERR` | I | `?` site's `Err` edge proven unreachable; exempt from coverage. |

---

## 7. Verification & Anti-Cheating

LLM coding agents are notorious for reward hacking: hardcoded returns, faked integrations, tautological tests, swallowed errors, claiming completion without verification. CIA raises the floor against *lazy* cheating mechanically, and closes the remaining routes with human-owned oracles (§10). It does not make cheating impossible — §14 lists exactly what is out of reach.

### 7.1 Compile-Time Data-Flow Checks

Three decidable fixpoints over each function's def-use graph. Each is **necessary, not sufficient**, and each has an explicit opt-out so legitimate code is not rejected.

| Check | Rule | Code | Opt-out |
| :--- | :--- | :--- | :--- |
| Effect liveness **[enforced]** | Every declared `!effect` has at least one effect opcode whose result is live at some `ret`. | `E\|DEAD_EFFECT` | None. Drop the declaration instead. |
| Non-constant return **[enforced]** | The union-over-`ret` backward slice contains at least one parameter or effect-derived register. | `E\|CONST_RETURN` | `F const name() -> T` |
| Parameter liveness **[lint]** | A parameter not live at any `ret`. | `W\|UNUSED_PARAM` | n/a — warning only |

**What these do not catch.** `net.get` followed by `add r1 0` passes all three. These stop the lazy agent, not the determined one.

### 7.2 Mutation Testing & Test Validity

Passing tests are not evidence unless the tests *can* fail.

* **Mutation classes** **[enforced]**: branch inversion (`br_ge`→`br_lt`), arithmetic identity (`add`→either operand), `?`-bypass, `ret`-argument deletion. "Dropping state writes" is not a class — in SSA nothing is written in place.
* **Classification**: each mutant is `KILLED` (a test failed), `EQUIVALENT` (provably unobservable, e.g. `br_ge`→`br_gt` when equality cannot occur), or `SURVIVED` (tests passed, equivalence unproven).
* **The gate is per-category thresholds plus zero unannotated `SURVIVED` — not 100% kill.** 100% is unattainable because of equivalent mutants, and demanding it forces white-box over-fitting. A survivor is accepted only with a reviewable annotation at the site: `#why|equiv_mutant L12 reason=…`. Unannotated survivors fail with `E|FALSE_GREEN_TEST|surviving_mutant=L12`.
* **Test non-vacuity** **[enforced]**: a `T`-block that calls no `F`-block survives every mutation by construction. `E|VACUOUS_TEST|T:name`.
* **Per-site error-path coverage** **[enforced]**: every `?` must observe both `Ok` and `Err` during `cia test`, *unless* `cia check` proves the `Err` edge infeasible (a dominating `br_ge` bounding an `idx`), in which case it emits `I|INFEASIBLE_ERR` and the site is exempt. Without this exemption the rule rejects the canonical example in §3.5.

### 7.3 Trust Boundary & Receipts

**A receipt is meaningful only if the agent cannot produce it.** This requires the signing key to live outside the agent's execution environment: a remote orchestrator, or a separate OS identity / hardware keystore the agent cannot read.

| Component | Where it lives | Why |
| :--- | :--- | :--- |
| Signing key | Orchestrator, off the agent's host | If the agent can read the key, it can forge any receipt. |
| Local `cia` binary | Agent's host | Produces *unsigned local receipts* only. Honest bookkeeping, not security. |
| Acceptance oracles | Agent-unwritable namespace | Only human-approved oracles count toward `COMPLETE`. |
| Policy file (grants) | Agent-unwritable namespace | `#cap` is a request; the policy is the grant. |
| Scope lock | OS filesystem permissions on the agent's identity | A CLI check is a convention; `sed -i` bypasses it. |

**Deployment rule.** If the trust root is on the agent's host, every guarantee in §7 is advisory. The toolchain detects this configuration and labels receipts `LOCAL-UNSIGNED` so nobody mistakes them for attestation.

### 7.4 Execution States

`PASSED`, `FAILED`, `SKIPPED`, `BLOCKED`, `INTERRUPTED`, `UNKNOWN`. States are never merged or upgraded. If verification tooling fails or an environment is unreachable, the state is `UNKNOWN` — never `PASSED`. `skipped` is reported, not forbidden; platform-specific skips are legitimate if listed.

### 7.5 Completion

The agent cannot mark a task `COMPLETE`. Only the orchestrator can, and only when a signed `RECEIPT` covers both the agent's `T`-blocks **and** the human-approved oracles. The orchestrator must run in a separate trust domain from the agent.

### 7.6 Scope Lock & Issue Reporting

* **Write-scope lock** **[enforced at OS layer]**: the agent may patch only the locked files or `F`-blocks. `cia patch` refuses out-of-lock writes (`E|SCOPE_VIOLATION`); the OS layer makes it real.
* **Two-state issue tracking** **[policy]**: out-of-scope defects are emitted as `ISSUE|ref=…|sev=CRITICAL\|HIGH\|MEDIUM\|LOW\|INFO\|UNKNOWN|status=RESOLVED\|REPORTED`. The orchestrator can check that emitted issues are well-formed; it cannot check that the agent found everything.

---

## 8. Supervisor Protocol (SSP)

### 8.1 Dual-Plane Architecture

* **Code Plane**: `.cia` source, diagnostics, test loops. Machine-only, cached, never shown to the human raw.
* **Supervisor Plane**: when the agent must ask, instruct, or request approval, it emits a schema-enforced packet. The local wrapper — not the LLM — renders it as a card. The human's click becomes a short directive (`ANS|id=42|opt=B`).

Result: no conversational prose, fewer tokens on human interaction (to be measured), an append-only prompt cache, and the same communication discipline from weak and frontier models.

### 8.2 The Six Packets

| Packet | Purpose | Required fields | Human response |
| :--- | :--- | :--- | :--- |
| **`ASK`** | Missing requirement, ambiguity, trade-off. Enforces *missing info → stop*. | `id`, `topic`, `blocks`, `opts[]`, `rec` | `ANS\|id\|opt=<A/B/custom>` |
| **`ACTION`** | What the *human* must do outside the agent's reach. | `id`, `steps[]`, `reason`, `verify` (closed enum, §8.3) | `DONE\|id` |
| **`GATE`** | Approval for irreversible actions or `#cap` upgrades. | `id`, `action`, `cap_diff` (runtime-computed), `rollback` | `ALLOW\|id` / `DENY\|id` |
| **`PRIO`** | Triage of tasks or `REPORTED` issues. | `id`, `items[{ref, sev, impact}]` | `ORDER\|id\|seq=[2,1,skip:3]` |
| **`NEXT`** | Verified milestone handoff. Requires a valid `RECEIPT`. | `id`, `receipt`, `summary_code`, `reported_issues[]`, `next_opts[]` | `PICK\|id\|opt=<1/2/stop>` |
| **`ESCALATE`** | Hard stop: retry ceiling, spec contradiction, `UNKNOWN` state, disputed oracle. | `id`, `reason_code`, `evidence`, `unblock_opts[]` | `DIRECT\|id\|opt=<A/B/abort>` |

```text
ASK|id=12|topic=auth_timeout_policy|blocks=F:verify_token|opts=[A:fail_closed_401,B:allow_cached_5m]|rec=A
ACTION|id=13|reason=missing_secret|steps=["Set STRIPE_KEY in .env"]|verify=env_present:STRIPE_KEY
```

### 8.3 Agent-Authored Fields Are an Attack Surface

Two fields in earlier drafts let the agent supply data that the wrapper then trusted:

* **`verify_cmd`** was a shell string executed when the human clicked `DONE`. That is remote code execution by the party being checked. Replaced by `verify`, a **closed enum** the wrapper understands: `env_present:NAME`, `file_exists:PATH`, `url_reachable:HOST`, `port_open:PORT`. Never a shell string.
* **`cap_diff`** and **`blast_radius`** described what a `GATE` would change, in the agent's words. The agent can understate it. `cap_diff` is now computed by the runtime from the current policy and the requested `#cap`; `blast_radius` is removed. `cost_est` in `PRIO` is removed for the same reason — the agent invents it.

---

## 9. Autonomy & Escalation Policy

**The tier a decision falls into is judged by the agent. CIA makes the *consequences* of each tier enforceable, not the classification.**

| Tier | Rule | Enforced? | What the toolchain guarantees |
| :--- | :--- | :--- | :--- |
| **1 — Auto-decide** | Register names, helper decomposition, formatting, test fixtures, choices fully constrained by contracts. | n/a | Nothing to enforce. |
| **2 — Decide & disclose** | Safe technical defaults with no business consequence (e.g. retry backoff within policy). | **[policy]** | The disclosure *must* appear in the next `NEXT` packet; the orchestrator rejects a `NEXT` with an empty `decided[]` list when Tier-2 decisions were logged. Whether a default *had* a business consequence is the agent's judgement and can be wrong. |
| **3 — Hard stop** | Missing business rules, privacy, auth, `#cap` upgrades, breaking contracts, irreversible actions, conflicting requirements. | **[enforced consequence]** | A Tier-3 action without a matching `ALLOW`/`ANS` is rejected by the runtime (`gate`, `#cap` reconciliation). Whether the agent *recognised* a decision as Tier-3 is policy. |

**Pre-flight batching** **[policy]**: before implementation, the agent runs a Spec & Dependency Audit and emits all `ASK`/`ACTION` packets in one batch. This *reduces* mid-run interruptions; it cannot eliminate them, because not every ambiguity is discoverable up front. A mid-implementation question is still asked.

**Oracle dispute** **[enforced]**: when a Builder concludes an approved oracle is wrong, it must not work around it. It emits `ESCALATE|reason_code=ORACLE_DISPUTED|evidence=<receipt>` and a human decides. Without this, the Builder deadlocks or games the test.

---

## 10. Supervisor Roles & Acceptance Oracles

The supervisor's role shifts from line-by-line reviewer to **policy gatekeeper and acceptance oracle**. This does not mean humans stop reading code: oracles are executable tests and invariants, and writing them requires a technical supervisor. The premise is that the human reviews *what the system must do*, not *how the agent did it*.

| # | Role | What the human provides | How CIA enforces it |
| :--- | :--- | :--- | :--- |
| 1 | **Acceptance oracles** | Definition of done: black-box E2E tests, I/O contracts, invariants. **Human-authored or explicitly approved.** | Agent-unwritable namespace (§7.3). Agent-written `T`-blocks are necessary, never sufficient. |
| 2 | **Capability grants** | Allowed domains, directories, APIs, secrets. | `#cap` is the request; policy is the grant (§4). Runtime denies any excess. Upgrades need `GATE`. |
| 3 | **Resource budgets** | Ceilings on compute, tokens, retries, ops. | `--max-ops`, `--max-retries` enforced by runtime. |
| 4 | **Consequential sign-off** | Deploys, migrations, financial mutations. | `gate` opcode suspends and emits `GATE`. |
| 5 | **Business decisions** | Ambiguities, human-only prerequisites, priority. | Batched `ASK`, `ACTION`, `PRIO`. |

**Oracle authorship is the load-bearing rule.** An agent that writes the tests it is graded on can observe the output and pin it — and mutation testing *rewards* output-pinning because it kills more mutants. The Architect model may *draft* oracle tests; a draft becomes an oracle only when a human approves it and it moves into the agent-unwritable namespace. Every other anti-cheating mechanism assumes this holds.

---

## 11. Cache & Token Economics

Everything in this section is a **design hypothesis**. Each item is cheap to measure once a tokenizer and a corpus exist; none should be relied on until then.

### 11.1 Prompt Cache

Prompt caching gives a price *discount* on cached prefix tokens, typically 50–90% depending on provider, with a minimum block size (around 1,024 tokens) and a TTL of minutes to an hour. It is a discount on hit tokens, not a guaranteed saving, and it applies only when the prefix is byte-for-byte identical across calls.

* **Locked static prefix (Tier 0)**: `[CIA Grammar & Opcode Table] + [Stdlib Signatures] + [SSP Packet Schema]`, version-pinned. The **Project Capability Policy is not in this block** — it changes when a `GATE` is approved, and embedding it would bust the cache at exactly that moment.
* **Symbol registry (Tier 1, replaced atomically)**: verified functions as 1-line typed stubs (`#verified F calc_total(r.0.0:str) -> i64 !net`), deterministic alphabetical order. Grows as functions are verified, so it is *not* in the static prefix; it is replaced atomically at milestones, and each replacement costs one cache miss. That cost is accepted.
* **Append-only patching**: the initial file stays in the prefix; edits are appended as `cia patch` deltas. Never re-inject a modified file.
* **Sparse register names** (§3.1): a one-line patch changes exactly one line, so the prefix survives. Sequential numbering would renumber everything after an insertion.
* **`cia fmt` never renumbers.** It normalises whitespace and opcode synonyms only.
* **Short supervisor replies** (`ANS|id=12|opt=A`) add almost nothing to the context suffix.

### 11.2 Token Density

* **BPE-aware lexicon**: short lowercase opcodes (`add`, `ret`, `len`, `get`) are usually single tokens in common vocabularies; snake_case (`assert_eq`, `br_ge`) and sigils (`@0`, `res<str,e>`) almost always split. The design avoids long identifiers and multi-word operators. Hypothesis: a modest per-line density gain over Python, not a transformational one. Exact counts must be audited per tokenizer.
* **No indentation semantics, structured comments**: indentation and free-form prose are a meaningful share of Python/TypeScript tokens (estimate 10–25%, to be measured). CIA has flat lines. It forbids free-form comments but allows `#why|` and `#ref|` (§3.2), which are GCD-constrainable and survive across agent sessions. Rationale is too valuable to lose; the problem was unstructured prose, not explanation.
* **Signature folding**: once a function has a `RECEIPT`, its body can be collapsed to a signature stub in the agent's context. This is opt-in and performed at a turn boundary, because folding rewrites the prefix and costs a cache miss. Done when the token saving clearly exceeds the cache cost — not automatically.
* **Batteries-included opcodes**: retries, timeouts, JSONPath, RE2 regex, structured `llm.call` are single lines.
* **Silent success**: passing checks print one short line. Verbose output only on error or `--verbose`.

### 11.3 Training-Data Bootstrap

Because `cia check` and `cia test` are fast and deterministic, training data can be bootstrapped:

1. Take existing Python/Rust tasks with real tests.
2. Have a frontier model translate them to CIA in a retry loop until `cia test --mutate` passes.
3. Fine-tune a lightweight adapter on the verified pairs for a small, fast local model.

**The ceiling is the teacher.** If the frontier model's zero-shot CIA is mediocre, the synthetic data is mediocre, and the student inherits that. Measure teacher competence before investing in the student.

---

## 12. Architect / Builder Split & Model Layer

### 12.1 IR-Like Syntax Is a Hypothesis, Not a Free Lunch

CIA's SSA form resembles LLVM IR, WAT, and RISC assembly. Models have seen large amounts of compiler-emitted IR, but they are empirically weaker at *writing* IR than Python, and most IR in pre-training is compiler output, not hand-written algorithmic code. The honest claim: IR-like syntax reduces zero-shot *surface-syntax* errors. Fluency must be earned (§11.3).

### 12.2 Grammar-Constrained Decoding

* **What it guarantees**: zero *parse* errors, on self-hosted open-weight models, via `llguidance` / XGrammar / GBNF-style masks over the line grammar.
* **What it does not**: single-assignment, use-before-def, type agreement, label arity are context-sensitive — no CFG mask can enforce them. Those still fail at `cia check` and enter the repair loop.
* **Where it is unavailable**: hosted APIs generally do not expose the sampler. The Architect model and any hosted Builder get no GCD benefit.

### 12.3 What SSA Does and Does Not Do for Weak Models

Flat SSA with explicit types makes every dependency **local and greppable** — each line names exactly what it reads. This is a real aid to patching. It is **not** true that a model "only reasons over 3–5 registers at a time": the canonical example uses 15 registers with loop-carried parameters, and register pressure grows with function size. SSA removes value *mutation*, not data-flow tracking. Correctness of a whole function remains a global constraint, and small models are demonstrably weaker at exactly that.

### 12.4 Routing

* **Architect (strong model, few calls)**: reads human intent, runs the pre-flight audit, designs module boundaries, writes `F` signatures, *drafts* oracle tests for human approval.
* **Builder (weak or local model, many calls)**: implements function bodies in a cheap loop against `cia check` and `cia test --mutate` until the orchestrator issues a `RECEIPT`.
* **Dispute**: when the Builder believes an approved oracle is wrong, it emits `ESCALATE|reason_code=ORACLE_DISPUTED` (§9). A human decides.

CIA compresses the *implementation* skill floor. It does not compress the *design* skill floor.

---

## 13. CLI & Toolchain

Planned as a single standalone binary. Nothing exists yet.

| Command | Function |
| :--- | :--- |
| `cia check <file>` | Lex, parse, type check, SSA check, effect/capability reconciliation, infeasible-path proof. Emits §6.1 diagnostics. |
| `cia run <file>` | Execute in the sandboxed Bytecode VM under deterministic limits. |
| `cia test <file>` | Run `T`-blocks with mocks; non-vacuity and per-site error coverage. Emits §6.3. |
| `cia test --mutate <file>` | Mutation testing per §7.2. |
| `cia build <file> --target wasm` | AOT to WebAssembly (production candidate, §5.1). |
| `cia build <file> --target c` | AOT to C — **inspection only**, not a production path. |
| `cia patch <file> --line N "…"` | Atomic line replacement, followed by `cia check`. Refuses out-of-lock writes. |
| `cia fmt <file>` | Normalise whitespace and opcode synonyms. **Never renumbers.** |
| `cia registry` | Regenerate the `#registry` block from verified functions. |
| `cia receipt verify <file>` | Verify an orchestrator signature against the closure. |

`cia redact` (secret scanning) from earlier drafts is deferred: it belongs in a pre-commit hook, not the language toolchain, and its detection method was unspecified.

---

## 14. Failure Modes, Non-Enforced Guarantees & Open Items

### 14.1 What CIA Does Not Enforce

| Not enforced | Why | What carries the load instead |
| :--- | :--- | :--- |
| Output-derived tests | An agent that observes `got=90` can pin `assert_eq r0 90`; mutation testing *rewards* this. | Human-authored acceptance oracles (§10). |
| Plausible stubs | `net.get` followed by `add r1 0` passes every data-flow check. | Mutation testing + oracles. |
| Prompt-injected goals | Nothing in the toolchain can tell a legitimate requirement from an injected one. | Supervisor approval of `ASK`/`GATE`; scope lock. |
| Correctness | All of the above only prove the agent did *something* that passes. | Human oracles, review of oracles, time. |
| Tooling integrity on the agent's host | If the agent can invoke the toolchain and read its key, it can forge anything. | Off-host trust root (§7.3). |
| Tier classification | Whether a decision is "no business consequence" is the agent's judgement. | Disclosure in `NEXT`; supervisor review. |

### 14.2 Known Breakages

* **Wasm sandbox is weaker than the VM's.** `#cap` and limits must be re-implemented on the WASI side before `--target wasm` is a production path.
* **Registry updates bust the cache.** Accepted; minimised by atomic replacement at milestones.
* **GCD unavailable on hosted models.** The Architect gets no syntax guarantee.
* **Oracle dispute is a serialisation point.** A human must adjudicate; the Builder waits.

### 14.3 Open Design Items

* Exact mutation-class thresholds per category.
* Whether `gate` survives AOT to Wasm, or is VM-only.
* The `#registry` growth strategy for very large repositories (pagination, per-module registries).
* Whether signature folding should ever be automatic, or remain opt-in.
* A tokenizer audit across cl100k, o200k, and common open vocabularies to replace §11.2's estimates with numbers.
* A weak-model accuracy study (Python vs CIA on the same tasks) to validate or retire §12.3.

### 14.4 Migration from Earlier Drafts

| Earlier draft | This document |
| :--- | :--- |
| `C-IA` / `CIA` used interchangeably | `CIA` throughout. |
| `#cap` header *and* per-signature `!effects` as competing models | One three-layer model (§4). |
| `E\|L14\|C12\|TYPE_MISMATCH\|exp=i64\|got=str` and `ERR\|…\|hint=…` | One format: `SEV\|L\|C\|CODE\|k=v` (§6.1). |
| `OK\|1/1\|0.4ms` and `RECEIPT\|…` | `TEST\|…` for test output; `RECEIPT\|…` only for orchestrator attestation (§6.3–6.4). |
| Sequential registers `r0, r1, …` | Sparse hierarchical names `r.BLOCK.SLOT` (§3.1). |
| 100% mutation kill | Per-category thresholds + `EQUIVALENT` + annotated survivors (§7.2). |
| `verify_cmd`, `blast_radius`, `cost_est` | Removed; `verify` is a closed enum, `cap_diff` is runtime-computed (§8.3). |
| C as a production target | Inspection only (§5.1). |
| Free comments banned outright | `#why\|` and `#ref\|` allowed (§3.2). |
