# CIA Master Specification (v2): Agent-Native Architecture, Anti-Simulation Enforcement & Supervisor Protocol

> **Status: design document. Nothing described here is implemented.** All numbers (token counts, cache savings, latencies) are *design hypotheses* to be measured, not results. Where a rule is enforced by the compiler or runtime it is marked **[enforced]**; where it depends on the agent choosing to comply it is marked **[policy]**. See §2.7 for what CIA deliberately does *not* attempt to enforce.

**CIA** (`.cia`) is a programming language and execution toolchain engineered exclusively for LLM coding agents. In CIA, **tokens and verified runtime truth are the primary currencies**—not human readability, developer ergonomics, or manual code maintenance.

A key architectural thesis of CIA v2 is **Enforcement over Prose**: instead of burning thousands of prompt tokens begging an LLM not to stub code, fake tests, swallow errors, or silently expand scope, CIA moves those rules out of natural-language guidelines and into the **compiler, static verifier, and runtime harness** wherever that is mechanically possible, and labels the rest honestly as policy.

---

## 1. Solving the "Zero Training Data" Problem

An LLM does not need millions of public repositories in CIA to write it fluently, provided the language and inference stack are built around four mechanisms:

* **IR-Like Surface Syntax:** CIA's flat Static Single Assignment (SSA) structure (`r0:i64 = add r1 r2`, `@label`, `br_ge`, `jmp`) resembles **LLVM IR**, **WebAssembly Text (WAT)**, and **RISC assembly**. This is a *hypothesis*, not established evidence: models have seen large amounts of compiler-emitted IR, but they are empirically weaker at writing IR than Python, and most IR in pre-training is compiler output rather than hand-written algorithmic code. The honest claim is that IR-like syntax reduces *zero-shot surface-syntax* errors; fluency must be earned through the verified-data pipeline below, and its ceiling is the teacher model's own CIA competence.
* **Single-Prompt Language Core:** Because CIA has a tiny LL(1) line grammar and no syntactic sugar, the opcode table, type list, and a handful of canonical examples are small enough to sit in a cached system prompt. The full normative grammar is longer than a single prompt should carry; only the *core* does. Token budget is a hypothesis to be measured per tokenizer.
* **Grammar-Constrained Decoding (GCD):** For self-hosted, open-weight models, grammar-guided decoding engines (e.g., `llguidance`, XGrammar, llama.cpp GBNF) can mask out any token that violates CIA's *line grammar* at generation time. This guarantees zero **parse** errors on those models. It does **not** guarantee validity: single-assignment, use-before-def, type agreement, and label arity are context-sensitive properties that no CFG mask can enforce — those remain the job of `cia check`. Hosted APIs generally do not expose the sampler, so GCD is unavailable for the Architect model and for any hosted Builder.
* **Self-Bootstrapping via Synthetic Data & RLVR:** Because CIA has a fast verifier (`cia check`) and a sandboxed test runner (`cia test`), training data can be bootstrapped:
  1. Take existing Python/Rust tasks with real unit tests.
  2. Have a frontier model translate them to CIA in a retry loop until `cia test --mutate` passes.
  3. Fine-tune a lightweight LoRA adapter on those verified pairs for a small, fast local coding model—creating a dedicated CIA specialist.

---

## 2. Anti-Simulation, Anti-Cheating & Truthfulness Enforcement

LLM coding agents are notorious for "reward hacking": returning hardcoded values, faking integrations, writing tautological "false green" tests, silently swallowing errors, or claiming completion without running verification. CIA raises the floor against *lazy* cheating mechanically, and closes the remaining routes with human-owned oracles (§5). It does **not** claim to make cheating impossible — see §2.7.

### 2.1 Anti-Stubbing (Compile-Time Checks)

CIA has no `todo!()`, `pass`, `NotImplemented`, or free-form comment syntax, so an agent cannot leave `"// TODO: implement real auth later"` and have the file compile. The compiler also runs three decidable data-flow checks. Each is a fixpoint over the def-use graph of a function, each is **necessary but not sufficient** for a real implementation, and each has an explicit opt-out so legitimate code is not rejected:

* **Strict `#mock` Isolation** **[enforced]**: The `#mock` directive is syntactically illegal outside `T`-blocks. Any attempt to inject mock responses or test fixtures into production `F`-blocks fails parsing (`ERR|MOCK_IN_PROD`).
* **Effect Liveness** **[enforced]**: Functions that require real I/O or persistence declare runtime effects in their signature (e.g., `!net`, `!fs`). Every declared effect must have at least one effect opcode whose result is *live at some `ret`* (transitively used by a returned value). A function that calls `net.get` and then ignores the result fails with `ERR|DEAD_EFFECT|sym=r1`. This replaces the earlier "executed on the primary path" rule, which was a reachability question and not decidable.
* **Non-Constant Return** **[enforced, opt-out]**: The union-over-`ret` backward slice must contain at least one parameter or effect-derived register. A function whose return value depends on none of its inputs fails with `ERR|CONST_RETURN|sym=r0`. Genuine constant functions opt out explicitly: `F const name() -> T`.
* **Parameter Liveness** **[lint]**: A parameter that is not live at any `ret` is reported as `W|UNUSED_PARAM`, not rejected. Unused parameters are often legitimate (interface conformance); the real defence against placeholder implementations is mutation testing plus immutable oracles.

**What these checks do not catch.** A function can call `net.get`, use the result trivially (`add r1 0`), and pass all three checks. These rules stop the lazy agent; they do not stop a determined one. Sufficiency comes from §2.2 and §5.

### 2.2 Anti-"False Green Tests" & Micro-Mutation Testing
Passing unit tests alone are not evidence of correctness; a test that cannot fail when the implementation is broken is invalid. Two mechanisms address this. Both are **[enforced]**, both have known limits, and both rely on §5 for their ultimate guarantee.

* **Micro-Mutation Testing (`cia test --mutate`):** Because CIA is flat SSA and runs quickly inside the Bytecode VM, the test runner applies a fixed set of mutations to the compiled IR — inverting branch conditions (`br_ge` → `br_lt`), replacing arithmetic with identities (`add` → either operand), bypassing `?` unwraps, and deleting `ret` arguments. "Dropping state writes" is **not** a mutation class: in SSA nothing is written in place. Each mutant is then run against the suite and classified:
  * `KILLED` — at least one test failed.
  * `EQUIVALENT` — the mutation is provably unobservable (e.g., `br_ge` → `br_gt` where equality can never occur).
  * `SURVIVED` — tests passed and equivalence is unproven.

  **The gate is per-category kill thresholds plus zero `SURVIVED`, not 100% kill.** A 100% target is unattainable because of equivalent mutants, and demanding it forces agents to over-fit white-box tests. A surviving mutant is accepted only with an explicit, reviewable annotation at the site: `#equiv_mutant|L12|reason=...`. Unannotated survivors fail with `ERR|FALSE_GREEN_TEST|surviving_mutant=L12`.
* **Test Non-Vacuity:** A `T`-block that never calls the function under test (e.g., `assert_eq 1 1`) survives every mutation by construction. `cia test` rejects any `T`-block that makes no call into an `F`-block (`ERR|VACUOUS_TEST|T:name`).
* **Per-Site Error-Path Coverage:** Coverage is tracked per `?` *site*, not per error *label*. Each `?` must observe both `Ok` and `Err` during `cia test`, **unless** `cia check` can prove the `Err` edge is infeasible — for example when a dominating `br_ge` bounds the index before an `idx`. In that case the compiler emits `I|INFEASIBLE_ERR|L46|dominated_by=L45` and the site is exempt. Unexempted uncovered sites fail with `ERR|UNCOVERED_ERR_PATH|L06`. Without this exemption the rule would reject the README's own flagship example, whose `idx` can never fail.

### 2.3 Signed Execution Receipts & Strict State Integrity
An agent is never trusted to self-report that a build succeeded or tests passed.

**The trust boundary.** A receipt is only meaningful if the agent cannot produce it. This requires the signing key to live *outside* the agent's execution environment — on a remote orchestrator service, or in a separate OS user / hardware keystore the agent cannot read. If the agent has shell access to the host that holds the key, every guarantee in this section is void: the agent can run `cia test` on doctored source and obtain a genuine receipt for fake code, or simply print a receipt string. **Deployments that do not move the trust root off the agent's host get honest local receipts, not security.**

* **Orchestrator-Signed Receipts:** The orchestrator — not the local `cia` binary — emits a signed completion receipt. The signature covers a *closure*, not a single file: the SHA-256 of every source file, the oracle file, the VM and stdlib versions, the `#cap` policy in force, and a per-run nonce to prevent replay. The local `cia` binary produces only an *unsigned* local receipt:
  ```text
  RECEIPT|sha=9f3a1c|closure=[src.cia:9f3a1c,oracle.cia:71ab02,vm:0.3.0]|build=PASS|test=PASS(6/6)|mutants=KILLED(12/14)EQUIV(2/2)SURVIVED(0)|nonce=4c1e|sig=<orchestrator-key>
  ```
* **Non-Mergeable Execution States:** The runtime strictly separates `PASSED`, `FAILED`, `SKIPPED`, `BLOCKED`, `INTERRUPTED`, and `UNKNOWN`. States can never be merged or upgraded. If verification tooling fails or an environment is unreachable, the runtime forces `UNKNOWN`—never `PASSED`. `skipped=0` is reported but is not a hard requirement: legitimately skipped tests (platform-specific, known-unreachable) are fine as long as they are listed.
* **Orchestrator-Controlled Completion:** The agent cannot mark a task `COMPLETE`. Only the orchestrator can transition a task to `COMPLETE`, and only once a valid signed `RECEIPT` covers both the agent's `T`-blocks **and the human-authored acceptance oracles** (§5). The orchestrator must itself run in a separate trust domain from the agent — a remote service or a distinct OS identity — with its own key.

### 2.4 Zero Silent Failures & Mandatory Cleanup
* **Must-Use `res<T,E>` Registers:** Because CIA has no exceptions, every fallible operation returns a linear `res<T,E>` register. The static verifier rejects any function that discards an error register or maps an error silently to a default value without an explicit recovery/logging opcode (`ERR|UNHANDLED_ERR|sym=r1`).
* **Automatic $O(1)$ Resource Cleanup:** Task-scoped memory and handle arenas automatically release all memory, file descriptors, and sockets when a function returns or aborts—making resource leaks on failure paths structurally impossible.

### 2.5 Hard Scope Locking & Out-of-Scope Issue Reporting
Discovering an existing bug or technical debt does not authorize an agent to silently modify unrelated code.
* **Write-Scope Lock (`--scope-lock`)** **[enforced at the OS layer]**: Each agent task is invoked with an explicit lock on which files or `F`-blocks it may patch. `cia patch` refuses writes outside the lock (`ERR|SCOPE_VIOLATION`), but a CLI check alone is only a convention — an agent with shell access can bypass it with any other editor. The lock is therefore *also* enforced by the OS: the agent runs as a separate identity whose filesystem permissions grant write access only to the locked paths. Acceptance oracles and the policy file live in a namespace that identity cannot write. Without OS enforcement, `--scope-lock` is advisory.
* **Mandatory Two-State Issue Tracking** **[policy]**: Any out-of-scope defect, deprecated dependency, or security risk discovered during work is emitted as a structured `ISSUE` record with one of exactly two statuses: `RESOLVED` (if strictly in-scope/blocking) or `REPORTED` (if out-of-scope), tagged with severity (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, `INFO`, or `UNKNOWN`). The orchestrator can verify that *emitted* issues are well-formed, but cannot verify that the agent found everything worth reporting.

### 2.6 Canonical Symbol Registry (Anti-Duplication & Reuse)
To stop agents from reinventing existing helpers or contradicting existing architecture, the toolchain maintains an auto-generated `#registry` block listing every verified function signature, schema, and reusable module in the repository. Because the registry grows as functions are verified, it is **not** part of the static cache prefix — it is a separate block that is replaced atomically at verified milestones, and the cache cost of doing so is accepted (§6).

### 2.7 What CIA Does Not Enforce

For the avoidance of overclaiming, the following are explicitly **outside** what the compiler or runtime can guarantee:

| Not enforced | Why | What carries the load instead |
| :--- | :--- | :--- |
| Output-derived tests | An agent that observes `got=90` can pin `assert_eq r0 90`; mutation testing *rewards* this. | Human-authored acceptance oracles (§5). |
| Plausible stubs | `net.get` followed by `add r1 0` passes every data-flow check. | Mutation testing + oracles. |
| Prompt-injected goals | Nothing in the toolchain can tell a legitimate requirement from an injected one. | The supervisor's approval of `ASK`/`GATE` packets; scope lock. |
| Correctness | All of the above only prove the agent did *something* that passes. | Human oracles, code review of oracles, time. |
| Agent-run tooling integrity | If the agent can invoke the toolchain and read its key, it can forge anything. | Off-host trust root (§2.3). |

CIA raises the floor. It does not replace the supervisor.

---

## 3. Machine-First Error Reporting (The Code Plane)

Human compilers output verbose prose and 40-line stack traces that waste tokens and degrade LLM attention. CIA treats errors as **structured state-diffs and repair hints**, split into two tiers:

### Tier 1: Self-Healable Errors (Stays Inside the Agent Loop)
The compiler and VM output a single machine-parseable record containing **what failed, exact register state, valid alternatives, and a repair hint**:

```text
ERR|L14|C08|TYPE_MISMATCH|op=add|arg1=r4:i64|arg2=r8:str|valid=[i64,f64]|hint=cast(str.to_i64)
```

For runtime failures, the VM does not dump a stack trace. It emits a **backward slice** over the data-flow graph: the chain of definitions that produced the failing operands, cut at a fixed depth (`--trace-depth`, default 5), with loop-carried values shown through their loop parameters. Because every register has exactly one definition under SSA, this slice is exact and finite — nothing is "mutated", so the slice is a static property of the function, computed once, not a runtime reconstruction.

```text
FAIL|T:test_price_sum|L24|assert_eq|exp=30|got=90|slice=[L13:r11=get(r9,"price"),L12:r9=idx(r4,r6),L11:r6=phi(@loop),L10:br_ge_not_taken(r11,50),L14:r12=add(r7,r11)]
```

Each `slice` entry is `line:register=operation(args)`. `phi(@loop)` marks a loop-carried parameter; the agent follows it to the `loop` instruction if it needs the previous iteration. This is enough to localise most bugs without the agent re-reading the function.

### Tier 2: Escalation Signals (Crosses to the Supervisor Plane)
The agent **never** dumps `.cia` code or raw compiler errors onto the human. When an error cannot be resolved autonomously (retry ceiling hit, capability denial, spec contradiction, or missing requirement), it emits a structured packet on the **Supervisor Plane**.

---

## 4. The Standardized Supervisor Protocol (SSP): Human-Agent Communication

A major risk in fully autonomous coding systems is **communication breakdown**:
1. **Alert Fatigue:** If the agent constantly interrupts for trivial details, the human becomes a bottleneck and starts rubber-stamping decisions.
2. **Cache Invalidation & Token Burn:** Conversational prose (*"Great! I finished step 2, here's a summary, what would you like me to prioritize next?"*) wastes output tokens and destroys KV-cache prefixes.
3. **Under-Escalation (Hallucination):** Without clear stop rules, agents guess missing business rules instead of asking.
4. **Weak-Model Variance:** Small models struggle with open-ended dialogue and deciding *when* to ask vs. proceed.

CIA solves this with a **Dual-Plane Architecture** and a rigid **Standardized Supervisor Protocol (SSP)**.

### 4.1 Dual-Plane Architecture (Protecting the Cache)
* **Code Plane:** All `.cia` code, compiler diagnostics, and test loops stay in ultra-compact, cached, machine-only format.
* **Supervisor Plane:** Whenever the agent must instruct the human, ask a question, or request prioritization, the agent emits a **tiny, schema-enforced SSP packet** (15–40 tokens). The local CLI/UI wrapper—not the LLM—renders this packet into a clean, human-readable card with clickable options. When the human clicks an option or fills a field, the wrapper sends back a 3-token reply (`ANS|id=42|opt=B`).
* **Result:** No conversational fluff, far fewer tokens on human interaction (to be measured), clean append-only prompt caching, and identical communication discipline across weak and frontier models.

### 4.2 The 6 Standardized SSP Packets

Every human-agent interaction must use one of six strictly typed packets:

| Packet | Purpose | Required Fields | Human Response Format |
| :--- | :--- | :--- | :--- |
| **`ASK`** | Missing requirement, ambiguity, or business trade-off (enforces *Missing Info -> STOP*). | `id`, `topic`, `blocks`, `opts[]`, `rec` (recommended default) | `ANS\|id\|opt=<A/B/custom>` |
| **`ACTION`** | Tells the human what *they* must do outside the agent's reach (e.g., add API key, configure OAuth, run manual cloud step). | `id`, `steps[]`, `reason`, `verify` (a **closed enum** of wrapper-side checks, see below) | `DONE\|id` (triggers `verify`) |
| **`GATE`** | Approval for irreversible actions or `#cap` permission upgrades. | `id`, `action`, `cap_diff` (**computed by the runtime**, not authored by the agent), `rollback` | `ALLOW\|id` / `DENY\|id` |
| **`PRIO`** | Prioritization & triage of next tasks or `REPORTED` out-of-scope issues. | `id`, `items[{ref, sev, impact}]` — `cost_est` is dropped because the agent invents it | `ORDER\|id\|seq=[2,1,skip:3]` |
| **`NEXT`** | Verified milestone handoff ("What to do next?"). **Requires valid `RECEIPT`.** | `id`, `receipt`, `summary_code`, `reported_issues[]`, `next_opts[]` | `PICK\|id\|opt=<1/2/stop>` |
| **`ESCALATE`** | Hard stop: retry ceiling hit, spec contradiction, or `UNKNOWN` verification state. | `id`, `reason_code`, `evidence`, `unblock_opts[]` | `DIRECT\|id\|opt=<A/B/abort>` |

**Example Agent Output (Code -> UI Renderer):**
```text
ASK|id=12|topic=auth_timeout_policy|blocks=F:verify_token|opts=[A:fail_closed_401,B:allow_cached_5m]|rec=A
ACTION|id=13|reason=missing_secret|steps=["Set STRIPE_KEY in .env"]|verify=env_present:STRIPE_KEY
```

**Why `verify` is an enum and not a command.** An earlier draft let the agent author `verify_cmd="..."`, a shell string the wrapper executes when the human clicks DONE. That is remote code execution by the party being checked. The wrapper only accepts a fixed set of built-in checks — `env_present:NAME`, `file_exists:PATH`, `url_reachable:HOST`, `port_open:PORT` — and never a shell string. Similarly, `cap_diff` in a `GATE` packet is *computed by the runtime* from the current policy and the requested `#cap`, so the agent cannot understate the blast radius. `blast_radius` is removed as an agent-authored field for the same reason.

*The UI renders these as clean interactive cards for the human; the LLM never spends tokens writing polite prose.*

### 4.3 Interruption Governance (Preventing Alert Fatigue)
To prevent endless ping-pong interruptions, CIA enforces two operational rules:

1. **Pre-Flight Ambiguity Batching** **[policy]**: Before writing any `.cia` implementation, the agent runs a **Spec & Dependency Audit** and emits *all* discovered `ASK` and `ACTION` packets in **one single batch**. Execution only begins once the batch is resolved. This reduces mid-run interruptions; it cannot eliminate them, because not every ambiguity is discoverable up front. A question that only surfaces mid-implementation is still asked — it is just rarer.
2. **Three-Tier Autonomy Policy (Configurable per Project)** **[policy]**. The tier a decision falls into is judged by the agent, not the compiler. CIA makes the *consequences* of each tier enforceable (a Tier-3 action without a matching `ALLOW` is rejected), but it cannot mechanically verify that the agent classified a decision correctly.
   * **Tier 1 — Auto-Decide (Never Ask):** Register names, internal helper decomposition, canonical formatting, test input fixtures, and implementation choices fully constrained by existing contracts.
   * **Tier 2 — Decide & Disclose (Log in `NEXT`):** Safe technical defaults with no business-logic consequence (e.g., default HTTP retry backoff within policy limits). Whether a default has business-logic consequence is exactly the judgement the agent can get wrong; the disclosure in `NEXT` is what lets the supervisor catch it after the fact.
   * **Tier 3 — Hard Stop (Must Emit `ASK`/`GATE`/`ACTION`):** Missing business rules, data retention/privacy choices, security/auth policies, `#cap` upgrades, breaking contract changes, irreversible actions, or conflicting requirements.

---

## 5. What the Agent Needs from a Human Supervisor

The supervisor's role shifts from *line-by-line code reviewer* to **Policy Gatekeeper and Acceptance Oracle**. This does not mean humans stop reading code entirely: acceptance oracles are executable tests and invariants, and writing them requires a technical supervisor. The premise is not "no coders"; it is that the human reviews *what the system must do* rather than *how the agent did it*. The supervisor provides exactly five inputs:

| Supervisor Role | What the Human Provides | How CIA Enforces It |
| :--- | :--- | :--- |
| **1. Immutable Acceptance Oracles** | The *definition of done*: black-box E2E tests, I/O contracts, invariants. **Authored or explicitly approved by a human.** | Stored in a namespace the agent's OS identity cannot write (§2.5). Only human-owned oracles count toward `COMPLETE`; agent-written `T`-blocks are necessary but never sufficient. |
| **2. Capability & Blast-Radius Grants** | Permission boundaries: allowed domains, directories, APIs, and secrets. | The `#cap` header is a *request*; the supervisor's policy ceiling is the *grant*. The runtime sandbox denies any opcode exceeding the grant. Upgrades require a `GATE` packet. |
| **3. Hard Resource Budgets** | Ceilings on compute, token spend, retry loops, and ops (`--max-ops`, `--max-retries`). | Enforced by the runtime; prevents runaway loops and silent cost explosions. |
| **4. Consequential Action Sign-Off** | Explicit approval for production deploys, DB migrations, or financial mutations. | Native `gate` opcode suspends execution and emits a `GATE` packet. |
| **5. Business Decisions & Priority** | Resolving ambiguities, executing human-only prerequisites, and ordering work. | Handled via batched `ASK`, `ACTION`, and `PRIO` packets on the Supervisor Plane. |

**Oracle authorship is the load-bearing rule.** An agent that writes the tests it is graded on can observe the output and pin it. The Architect model may *draft* oracle tests, and that is useful — but a draft becomes an oracle only once a human has approved it, and only then is it moved into the agent-unwritable namespace. Every other anti-cheating mechanism in this document assumes this one holds.

---

## 6. Maximizing Prompt Cache Hits (Cache-First Architecture)

Prompt caching gives a price *discount* on cached prefix tokens, typically in the 50–90% range depending on provider, with a minimum block size (around 1,024 tokens) and a TTL (minutes to an hour). It is a discount on hit tokens, not a guaranteed saving, and it only applies if the prefix stays byte-for-byte identical across calls. CIA's design tries to maximize *hit rate*; the realised saving depends on loop tightness and provider, and must be measured.

* **Locked Static Prefix (Tier 0 Cache):** Every CIA session starts with an immutable, version-pinned block: `[CIA Grammar & Opcode Table] + [Stdlib Signatures] + [SSP Packet Schema]`. The **Project Capability Policy is not in this block** — it changes when a `GATE` is approved, and putting it in the static prefix would bust the cache at exactly the moment a grant changes.
* **Canonical Symbol Registry (Tier 1, replaced atomically):** Verified functions are listed in deterministic alphabetical order as 1-line typed stubs (`#verified F calc_total(r0:str) -> i64 !net`). This block grows as functions are verified, so it is *not* part of the static prefix. It is replaced atomically at verified milestones, and each replacement costs one cache miss. That cost is accepted; pretending it does not exist would be the real mistake.
* **Append-Only Patching (Never Mutate Earlier Turns):** Instead of re-injecting a modified file into the system prompt (which busts the KV-cache), the initial file stays untouched in the prefix and all edits are appended as tiny `cia patch` deltas.
* **Deterministic Canonicalization (`cia fmt`)** — see §6.1 for why register numbering and cache stability are in tension, and how CIA resolves it.
* **Zero Conversational Bloat in Prefix:** Because SSP responses are 3-token directives (`ANS|id=12|opt=A`) rather than multi-paragraph chat replies, human interactions add almost zero tokens to the growing context suffix.

### 6.1 Register Naming and Cache Stability

Sequential register numbering (`r0, r1, r2, …`) is incompatible with append-only patching. Inserting one register in the middle of a function renumbers every register after it, so a single-line patch would rewrite the rest of the file and destroy the cache prefix it was meant to protect. CIA therefore uses **stable, sparse, hierarchical register names**:

* Registers are named by block and slot: `r.N.M`, where `N` is the enclosing label's index and `M` is a per-block counter (`r.0.3`, `r.5.1`). Loop parameters are named by the loop label (`r.loop.acc`).
* New registers are always appended at the end of a block; existing names are never reused or renumbered.
* `cia check` rejects duplicate names and names that are never used.
* `cia fmt` normalises whitespace and opcode synonyms only — it **never** renumbers.

The result is that a one-line patch changes exactly one line, two agents editing the same block produce byte-identical prefixes, and the cache stays warm across patches. The cost is slightly longer names (`r.3.7` is a few more tokens than `r11`); that cost is accepted in exchange for stability, and should be measured against the token budget in §7.

---

## 7. Extreme Token Economics (Saving Costs Beyond Caching)

When tokens are a primary optimization target, some human-oriented syntax overhead can be dropped. The gains below are *hypotheses*; each is cheap to measure once a tokenizer and a corpus exist, and none should be relied on until then.

* **BPE-Aware Lexicon:** Opcodes and delimiters are chosen to be *friendly* to common BPE tokenizers, not guaranteed single-token. Short lowercase words (`add`, `sub`, `ret`, `len`, `get`, `set`) are usually one token in cl100k/o200k-style vocabularies; snake_case opcodes (`assert_eq`, `br_ge`) and sigils (`@0`, `res<str,e>`) almost always split into several. The design avoids long identifiers and multi-word operators; exact token counts must be audited per tokenizer. (Hypothesis: a modest per-line density gain over Python, not a transformational one.)
* **Zero Indentation, Structured Comments:** Whitespace indentation and free-form prose comments are a meaningful share of Python/TypeScript tokens (estimate: 10–25%, to be measured). CIA uses flat lines with no indentation semantics. It **forbids free-form comments** but allows two structured directives — `#why|<text>` for rationale and `#ref|<id>` for issue links — which are GCD-constrainable and survive across agent sessions. Rationale is too valuable to lose entirely; the problem was unstructured prose, not explanation itself.
* **Signature Folding (Context Compaction):** Once a function earns a verified `RECEIPT`, the toolchain can collapse its body in the agent's context window into a single-line signature stub. This is an *opt-in* compaction performed at a turn boundary, because folding rewrites the prefix and costs a cache miss; it is done when the token saving clearly exceeds the cache cost, not automatically.
* **Batteries-Included Opcodes:** Common boilerplate (HTTP retries, timeouts, JSONPath queries, safe RE2 regex, structured sub-LLM calls) is built into 1-line native opcodes (`net.get`, `json.query`, `str.match`), saving output tokens per feature.
* **Silent Successes:** Passing checks return one short receipt line. Verbose logs are suppressed unless an error occurs or `--verbose` is passed.

---

## 8. Equalizing Weak and Strong Models (Skill-Floor Compression)

Cheap/small models (e.g., 7B–14B local models or nano-tier API models) struggle in Python, Rust, or TypeScript with **syntax drift**, **deep nesting**, **multi-file state tracking**, **architectural ambiguity**, and **unstructured dialogue**. CIA addresses the first three mechanically and the last two only partially:

1. **Fewer Syntax Failures via GCD (self-hosted only):** On open-weight models, Grammar-Constrained Decoding guarantees zero *parse* errors. It cannot enforce single-assignment, types, or label arity — those still fail at `cia check` and enter the repair loop. Hosted models get no GCD benefit. Honest claim: GCD removes one class of error on one class of model; it does not make invalid output impossible.
2. **One Way to Do Everything:** Removing OOP vs. functional choices, generics, decorators, and syntactic sugar reduces decision paralysis. Every problem reduces to flat register operations.
3. **Local, Greppable Dependencies — Not a Small Working Set:** Flat SSA with explicit types makes every dependency *local and visible*: each line names exactly what it reads. This is a real aid to patching. It is **not** true that a model "only reasons over 3–5 registers at a time" — the README's own example uses 15 registers with loop-carried parameters, and register pressure grows with function size. SSA removes value *mutation*, not data-flow tracking; correctness of a whole function remains a global constraint, and small models are demonstrably weaker at exactly that.
4. **Compiler-as-a-Crutch (Guided Repair):** Tier 1 error tuples hand the model an exact repair hint (`valid=[i64,f64]|hint=cast(str.to_i64)`), turning some debugging into pattern completion.
5. **Anti-Cheating Guardrails:** Small models are especially prone to stubbing or skipping error paths; the effect-liveness check and mutation tester catch the *lazy* forms of this and force a real attempt before completion is allowed (§2.7 for the limits).
6. **Hybrid Tiered Routing (Architect vs. Builder):**
   * **Strong Model (few calls):** Reads human intent, runs the Pre-Flight Audit (`ASK`/`ACTION` batch), designs module boundaries, writes function signatures (`F`), and *drafts* acceptance tests for human approval (§5).
   * **Weak/Local Model (N calls):** Implements the flat CIA function bodies in a cheap, fast local loop against `cia check` and `cia test --mutate` until the orchestrator issues a signed `RECEIPT`.

   **The test-dispute loop.** The Builder will sometimes conclude that an approved oracle is itself wrong. Because it cannot write the oracle namespace, it must not silently work around it. It emits `ESCALATE|reason_code=ORACLE_DISPUTED|evidence=<receipt>|unblock_opts=[A:fix_oracle,B:reinterpret]`, and a human decides. Without this loop the Builder deadlocks or, worse, games the test.

CIA compresses the *implementation* skill floor. It does not compress the *design* skill floor: architecture, cross-function data flow, and requirement ambiguity still need the stronger model and the human.

---

## 9. End-to-End Execution Lifecycle

1. **Intent & Policy Input:** Human provides a short goal, **human-authored acceptance oracles** (§5), and a capability *policy ceiling* (`allow: net(api.example.com), json`). The policy lives in the supervisor's namespace, not in the agent's.
2. **Pre-Flight Audit (Batched SSP):** Agent inspects `#registry` and requirements; if anything is missing, ambiguous, or needs a human setup step, it emits one batched `ASK` + `ACTION` card and halts until resolved.
3. **Scoped Implementation Loop (Code Plane):** Agent writes `.cia` inside its `--scope-lock` (OS-enforced), iterating via append-only `cia patch` → `cia check` → `cia test --mutate`. The compiler blocks mock leakage, unhandled errors, and false-green tests; the agent's data-flow checks raise the floor against stubs.
4. **Consequential Gates:** If execution hits a `gate` opcode or needs a `#cap` upgrade, the runtime pauses, computes `cap_diff` itself, and emits a `GATE` card.
5. **Verified Handoff (`NEXT`):** Once tests pass and mutation results are within policy, the **orchestrator** — in its separate trust domain — issues a signed `RECEIPT` covering the closure (sources, oracles, VM version, policy, nonce), folds the verified function into `#registry`, and emits a `NEXT` card with the verified outcome, any `REPORTED` out-of-scope issues, and options for what to prioritise next (`PRIO`). Building a production artifact (`cia build --target wasm`) happens only after the receipt and only on the AOT path that carries the sandbox (see README §3.1); the C target is not a production path until its sandbox story is resolved.
