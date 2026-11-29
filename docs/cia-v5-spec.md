# CIA Master Specification (v5): Agent-Native Language, Compiler, Security & Token-Economics Blueprint

> **Document Purpose (For Human & AI Reviewers):** This specification defines **CIA** (`.cia`), a compiled programming language and execution toolchain co-designed exclusively for LLM coding agents. It explicitly separates what is enforced by the **language/compiler**, what is handled by the **local zero-token harness**, what the language **cannot** solve on its own, and what is **deliberately excluded** as a non-goal.

---

## 0. Name, Etymology & Core Thesis

**CIA** (`.cia`) officially stands for ***C — Intelligence Artificielle*** (French: *Code d'Intelligence Artificielle*) or ***C — Inteligencia Artificial*** (Spanish: *Código de Inteligencia Artificial*), paying direct homage to the minimalist, close-to-the-metal heritage of **C** while being purpose-built for autonomous coding agents.

> *Any resemblance to a certain three-letter intelligence agency known for dispatching autonomous agents on classified missions is, of course, purely coincidental—though unlike the real thing, CIA agents are strictly sandboxed, leave cryptographic receipts for everything they touch, and legally have to ask their Handler for clearance (`GATE`) before going rogue.*

**Core Thesis:** In CIA, **tokens and verified runtime truth are the primary currencies**—not human readability, developer ergonomics, or manual code maintenance. Rather than burning thousands of prompt tokens begging an LLM to write honest, secure, complete code, CIA moves discipline out of prose guidelines and enforces it mechanically inside the **compiler, static verifier, type system, and zero-token local toolchain**, optimizing every layer for prompt cache locality and model-tier equalization.

---

## 1. Why a New Language? (Harness Engineering vs. Language Co-Design)

The first question any senior engineer or peer AI model should ask is: *"Why not just build a stricter harness around Rust, Go, TypeScript, or Python?"*

CIA acknowledges openly that **several high-leverage optimizations are pure harness engineering** that *can* be built around legacy languages—and CIA adopts them regardless because they belong in a complete agentic stack. However, CIA exists as a new language because **legacy languages actively fight the harness** (via slow build times, ambient I/O, multi-file OOP graphs, nondeterministic runtimes, exceptions, and syntactic ambiguity). Co-designing the language and harness turns 30-second fragile workarounds into 20-millisecond compiler guarantees:

| Optimization Mechanism | Pure Harness or Language Co-Design? | Why Legacy Languages Struggle | How CIA's Co-Design Multiplies Impact |
| :--- | :--- | :--- | :--- |
| **Pre-Flight Cost & Cache Estimator (`cia estimate`)** | **Harness** | Rarely implemented upfront; high token variance across multi-file repos makes estimates noisy. | Canonical SSA + fixed prefix layout produces tight, reliable pre-flight cost estimates. |
| **Per-Function Spend Circuit-Breakers (`--max-tokens`)** | **Harness** | Hard to scope cleanly when a single OOP bug ripples across 6 files. | Every `F`-block is isolated, pure-typed, and scoped independently. |
| **Architect / Assembler Split (Two-Speed Routing)** | **Harness + Co-Design** | Legacy syntax, borrow checkers, and framework boilerplate still require an expensive "Assembler" model. | Strict LL(1) grammar + Grammar-Constrained Decoding lets a cheap/local 7B–14B Assembler succeed reliably. |
| **Delta-Only Suffixes (KV-Cache Lock)** | **Co-Design Multiplier** | Multi-file line drift forces full-file re-injection, busting KV-cache prefixes and spiking costs. | Single-file dossier with label-addressed flat SSA allows clean append-only `cia patch` deltas. |
| **Zero-Token Local Fuzzing (`cia fuzz`)** | **Co-Design Multiplier** | Slow compile loops (10–60 s in Rust) or unsafe ambient side effects (Python/JS) prevent per-edit fuzzing. | Compile-time effect signatures identify pure `F`-blocks; Cranelift compiles and runs 50,000 adversarial inputs in $<50\text{ ms}$ at $0$ LLM tokens. |
| **Parallel Best-of-$N$ Compiler Judging** | **Co-Design Multiplier** | Parallel `cargo test` worktrees consume gigabytes of disk and tens of seconds per turn. | Evaluates 4–8 candidate SSA bodies in memory via Cranelift + micro-mutation testing in $\sim20\text{ ms}$. |
| **Zero-Token Hash Regression (`cia diff --hash`)** | **Co-Design Multiplier** | Random `HashMap` ordering, timestamps, and noisy DOMs cause flaky diffs that drag LLMs into visual/log inspection. | Deterministic serialization, sorted JSON keys, and mocked clocks make hash regression exact at $0$ LLM tokens. |
| **Content-Addressed Verified Function Vault** | **Language-Dependent** | Nearly impossible safely in Python/JS/Rust due to ambient globals, hidden I/O, and dependency trees. | Self-contained SSA + explicit `#cap` effects + mandatory `T`-blocks make zero-token drag-and-drop reuse mechanically safe. |

---

## 2. Solving the "Zero Training Data" Problem

An LLM does not need millions of public repositories in CIA to write it fluently, provided the language and inference stack rely on four mechanisms:

* **Piggyback on Existing Pre-Training Priors:** CIA's flat Static Single Assignment (SSA) structure with block parameters (`r0:i64 = add r1 r2`, `@loop(r4:i64)`, `br`, `jmp`) closely mirrors **LLVM IR**, **Cranelift IR**, **WebAssembly Text (WAT)**, and **RISC assembly**—formats every model has seen billions of tokens of during pre-training.
* **Single-Prompt Full Specification:** Because CIA has a tiny LL(1) grammar and zero syntactic sugar, the *entire* language specification, opcode table, SSP schema, and canonical examples fit into **$\sim1,500\text{--}2,000$ tokens**, residing permanently in a cached Tier 0 system prompt.
* **Grammar-Constrained Decoding (GCD):** For open-weight or locally hosted models, grammar-guided decoding engines (e.g., `LLGuidance`) mask out any token violating CIA's LL(1) grammar at generation time. Syntax errors drop to mathematically zero.
* **Self-Bootstrapping via Synthetic Data & RLVR:** Because CIA has a millisecond-grade compiler (`cia check`) and mutation-testing runner (`cia test --mutate`), training data bootstraps automatically:
  1. Take existing Python/Rust tasks with real unit tests.
  2. Have a frontier model translate them to CIA in a retry loop until `cia test --mutate` passes.
  3. Fine-tune a lightweight LoRA adapter on those verified pairs for a small, fast local coding model—creating a dedicated CIA specialist.

---

## 3. Single-File Dossiers vs. Multi-File OOP

Traditional languages scatter code across hundreds or thousands of files primarily to accommodate **human cognitive limits** (one OOP class per file for IDE browsing) and **line-based Git merging** among human teams. Neither constraint applies to CIA.

### 3.1 Why Multi-File OOP Sprawl Hurts Both SSDs & LLMs
* **Filesystem Overhead:** Opening, stat-ing, and resolving module graphs across thousands of small files adds I/O latency. A modern SSD reads a single contiguous $10\text{ MB}$ `.cia` dossier sequentially into RAM in milliseconds.
* **Agent Context Fragmentation:** Chasing definitions across deeply nested folders forces agents to issue dozens of file-read tool calls, destroying prompt cache locality and burning thousands of navigation tokens.

### 3.2 The CIA Solution: Single-File Dossier + Compiler-Projected Slices
CIA uses a **Single-File Monolith per Deployable Unit** (e.g., `app.cia`), paired with compiler-managed virtual indexing:
* **One Contiguous File on Disk:** All capabilities (`#cap`), secrets (`#secret`), authorities (`#authority`), external bindings (`#ext`), schemas (`#schema`), functions (`F`), migrations (`M`), and tests (`T`) for a service live in one canonical, deterministically ordered `.cia` file.
* **Virtual Slice Projection:** The agent **never** reads the whole file raw into its context window. Instead, the local `cia` toolchain maintains an instant in-memory symbol index and projects only the cached Tier 1 `#registry` (1-line typed signatures) plus the exact `F`-block(s) currently under `--scope-lock`.
* **Conflict-Free Parallel Agent Editing:** Because every `F`-block is flat, self-contained, and addressed by a stable canonical name, multiple agents can edit concurrently via atomic `cia patch` calls. Merging occurs semantically by function ID rather than fragile line-diffing.
* **When Separate Files *Are* Used:** Only at strict trust or artifact boundaries—pinned external components (`.wasm`/`.cia.pkg`), immutable human-owned acceptance oracles (`oracles.cia`), and the append-only audit ledger (`.cia.ledger`).

---

## 4. Compilation Model (100% Native AOT) & Target Platforms

CIA is strictly a **compiled language** (like C and Rust), not an interpreted scripting language like PHP or Python. Because CIA source is already flat, typed SSA with block parameters, it lowers directly to machine code with near-zero frontend overhead.

### 4.1 Dual-Speed Native Compilation Pipeline
Instead of maintaining a separate interpreter that could drift from production semantics, CIA uses a two-tier AOT compilation strategy:

| Mode | CLI Command | Backend Strategy | Compile Speed | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| **Fast Dev / Test Build** | `cia test` / `cia run` / `cia fuzz` | Direct lowering from CIA SSA to **Cranelift** or **QBE** (or `-O0` C via TinyCC) | **$5\text{--}30\text{ ms}$** | Ultra-fast agent write-compile-test-mutate-fuzz loop running *real compiled machine code*. |
| **Production Release Build** | `cia build --release` | Lowering to **LLVM IR** (or clean C99) with full `-O3` & LTO | $0.5\text{--}5\text{ s}$ | Tiny, zero-dependency static native executable or Wasm component with maximum runtime speed. |

* **Compile-Time Capability Stripping (Hard Security):** If `#cap net` is omitted from the dossier, networking syscalls are **never linked** into the compiled binary. Unapproved capabilities cannot be invoked at runtime because their machine code does not exist in the executable.

### 4.2 CPU Architectures & Operating Systems
CIA is **not** locked to a single CPU architecture or OS, and agents **never** write `#ifdef` platform conditionals:
* **100% Portable Source:** All OS interactions (`net`, `fs`, `db`, `sys`) pass exclusively through CIA's strictly typed standard library.
* **Two First-Class Targets:**
  1. **Native Binaries (`x86_64` & `ARM64` across Linux, macOS, Windows):** Provided via Cranelift/LLVM/C99 plus a tiny cross-platform runtime shim written once in Rust or C.
  2. **WebAssembly (`wasm32-wasi`) — The Universal Sandbox Target:** Runs identically on any CPU, OS, edge worker, or browser. CIA's `#cap` declarations map **1:1 onto WASI capability grants**, delivering airtight sandboxing for both agent testing and production.

---

## 5. Language Interoperability (3-Tier Architecture — No Transpilers)

CIA **does not** transpile external libraries from C, C++, C#, Rust, Python, Java, Kotlin, TypeScript, or JavaScript into `.cia` source code. Transpiling foreign ecosystems fails on runtime/GC mismatch, destroys LLM context windows with tens of thousands of lines of library internals, and imports ambient authority that breaks `#cap` sandboxing.

Instead, CIA achieves full cross-ecosystem compatibility through a **3-Tier Interoperability Architecture**, consuming external libraries as opaque, pre-compiled components with tiny 1-line typed bindings:

| Tier | Mechanism | Supported Ecosystems | How CIA Uses Them | Security & Token Profile |
| :--- | :--- | :--- | :--- | :--- |
| **Tier 1 (Default)** | **WebAssembly Component Model (WIT)** (`#ext wasm`) | **Rust, C, C++, Go, C# (.NET WASI), JS/TS (`ComponentizeJS`), Python (`componentize-py`)** | Libraries are compiled once to `.wasm` components exposing a typed WIT interface. `cia bindgen` extracts minimal `#ext` signatures into the dossier header. | **Zero ambient authority** (WASI sandbox), cross-OS/CPU, tiny token footprint. |
| **Tier 2 (Native Speed)** | **C ABI FFI** (`#ext c`) | **C, Rust (`extern "C"`), C++ (`extern "C"` shim), Zig, Go, C# (NativeAOT)** | Links directly to static/shared native libraries (SQLite, FFmpeg, OpenSSL, libsodium) with compiler-generated safe arena marshaling. | Native zero-copy speed. **Escape hatch:** leaves CIA memory safety; requires `#cap ffi("lib")` + Supervisor `GATE` approval. |
| **Tier 3 (Heavy Runtimes)** | **Managed Local IPC Sidecars** (`#ext ipc`) | **Python (PyTorch, NumPy), Java/Kotlin (JVM), Node.js/Bun (TS/JS), .NET** | Spawns or connects to a pinned local worker over length-prefixed stdin/stdout or Unix sockets/named pipes, strictly typed via `#schema`. | Keeps CIA binaries tiny and instant-startup while accessing GPU/ML and enterprise SDKs cleanly. |

* **Migrating Small Legacy Logic:** When native `.cia` code *is* desired for small business logic, the agent performs **verification-guided semantic rewriting**—capturing I/O vectors from the legacy function into a `T`-block and iterating until `cia test --mutate` proves behavioral equivalence.

---

## 6. Tooling ("Handler" — No IDE) & GUI Strategy

### 6.1 Replacing the IDE with the Handler
Because humans never read or manually edit `.cia` code, traditional IDEs (syntax highlighters, folder trees, LSP autocomplete) are unnecessary. Instead, humans supervise through the **Handler**—bundled inside the single `cia` binary (CLI + optional local web GUI via `cia ui`):

| Command / Tool | Purpose for the Human Supervisor |
| :--- | :--- |
| **`cia ui`** | Lightweight local web dashboard rendering SSP decision cards (`ASK`, `GATE`, `ACTION`, `PRIO`, `NEXT`), live token/USD gauges, cache hit rate, and capability toggles. |
| **`cia estimate`** | Pre-flight token, cache-hit, and USD cost estimator derived from `.cia.ledger` telemetry and Verified Vault hit checks before work begins. |
| **`cia preview` / `cia run`** | Compiles and launches the latest verified build in an isolated local sandbox so the human can click through, test endpoints, and observe actual behavior. |
| **`cia inspect`** | Black-box runtime telemetry: live HTTP traffic, DB state diffs, latency histograms, error rates, and verified `RECEIPT` history. |
| **`cia diff --hash`** | Zero-token deterministic hash regression check for API JSON payloads and UI state trees—suppresses noise unless an actual behavioral regression occurs. |
| **`cia changelog`** | Plain-English behavioral summaries generated from signed `RECEIPT` milestones: features added, contracts changed, mutants killed, and `REPORTED` out-of-scope issues. |
| **`cia rewind <receipt_sha>`** | Instant time-travel rollback to any previously verified milestone. |
| **`cia budget`** | Enforces hard ceilings on total USD spend, per-function token circuit-breakers (`--max-tokens`), retry loops (`--max-retries`), and runtime CPU/memory (`--max-ops`). |

### 6.2 Building User-Facing GUIs *with* CIA
Applications built *in* CIA do not force LLMs to fight fragile CSS cascades or complex client-side state managers:
* **Compiled Core + Declarative UI Projection:** CIA compiles to `wasm32` (for browsers and lightweight desktop shells like WebView/Tauri) or native libraries (mobile/desktop) and owns $100\%$ of state, validation, networking, and business logic.
* **Flat Declarative View Trees:** Layouts use compact, typed primitives (`ui.box`, `ui.text`, `ui.input`, `ui.btn`, `ui.bind`) emitting minimal diff patches to a thin host renderer (HTML/DOM or Native widgets), styled via an external design-system token contract.
* **Deterministic Headless UI Testing & Hash Regression:** Because UI events and state transitions execute inside CIA's flat SSA, `cia test` and `cia diff --hash` verify clicks, form submissions, navigation, and rendered state trees directly in compiled headless runs—never burning vision tokens on screenshots unless explicitly requested.

---

## 7. Security Architecture, Information-Flow Types & Honest Threat Model

For mechanical, injection, memory, and supply-chain vulnerabilities, **CIA is dramatically less error-prone** than C, C++, Python, JS, and even Rust in an AI-agent workflow because entire vulnerability classes become syntactically unrepresentable. However, no language eliminates business-logic flaws automatically; CIA pairs structural prevention with explicit honesty about its remaining attack surface.

### 7.1 Vulnerability Classes Eliminated Structurally

| Threat Class | Why Agents Fail in Legacy Languages | How CIA Eliminates It at Compile Time |
| :--- | :--- | :--- |
| **Memory Corruption & Crashes** | Buffer overflows, use-after-free, null dereferences (C/C++), or panic-on-index (Rust/Go). | Task-scoped Arena allocation, zero raw pointers, no `null`, bounds-checked `arr.get -> opt<T>`. |
| **Injection Attacks (SQL / Shell / ReDoS)** | Agents casually interpolate strings into SQL queries, shell commands, or catastrophic regexes. | `db.query` requires static templates + bound parameters; no ambient shell opcode; `str.match` is strictly linear-time RE2. |
| **Supply-Chain & Exfiltration** | A compromised dependency reads `.env` and silently exfiltrates secrets over HTTP. | Zero ambient authority. `#cap net("domain")` and `#cap fs("path")` hard-jail syscalls; unused syscalls are stripped from the compiled binary. |
| **Silent Security Bypasses** | Agents write empty `catch {}` blocks or silently default to "allow" on error. | Linear must-use `res<T,E>` registers make discarding an error a compile failure; anti-simulation taint analysis catches hardcoded bypasses. |
| **Concurrency & Race Conditions** | Shared mutable state creates TOCTOU bugs (e.g., double-spending in parallel requests). | Isolated arenas + move-only `spawn`/`join` make in-memory data races syntactically impossible. |

### 7.2 Three Native Zero-Overhead Security Primitives
To attack the vulnerability classes that survive traditional type safety (forgotten input validation, secret leakage in logs, and broken access control / IDOR), CIA builds three compile-time primitives directly into its type system:

1. **Input Taint Tracking (`tainted<T>`):**
   * Every value entering from untrusted external boundaries (`net.get`, HTTP request bodies, `fs.read`, `llm.call`) carries the type `tainted<T>`.
   * The compiler **forbids** passing a `tainted<T>` value into `db.query`/`db.exec`, `fs.write`, or outbound `net` calls until it passes through an explicit sanitizer (`validate` or strict schema-checked `json.parse`) that unwraps it into a clean `T`. An agent cannot accidentally forget input validation.
2. **Secret Flow Isolation (`secret<T>`):**
   * Credentials loaded via `sys.secret("STRIPE_KEY")` carry the type `secret<str>`.
   * The compiler **forbids** passing `secret<T>` into `str.fmt`, `json.dump`, `emit`, telemetry logs, error messages, or any `net` domain not explicitly bound to that secret in `#cap` (e.g., `#cap net("api.stripe.com", secret="STRIPE_KEY")`). Accidental secret leaks drop to zero.
3. **Unforgeable Authorization Proof Tokens (`auth<Role>`):**
   * Sensitive business or data-access functions can require a zero-cost linear proof type (e.g., `r0:auth<User>` or `r0:auth<Admin>`).
   * Only functions explicitly listed in the dossier's `#authority` header are permitted by the compiler to execute `auth.mint`. If an agent adds a new admin endpoint or tenant query and forgets to call the authentication/authorization gate, `cia check` rejects the build immediately.

### 7.3 Honest Threat Model (Remaining Blind Spots & Mitigations)
CIA explicitly documents the security risks that **cannot** be eliminated by syntax alone:

* **Semantic Business-Logic & IDOR/BOLA Flaws:** Even with `auth<User>` and parameterized SQL, an agent could still write `SELECT * FROM invoices WHERE id = $1` while forgetting `AND owner_id = $2`. *Mitigation:* Supervisor-owned immutable **Adversarial Security Suites (`T#sec`)** testing cross-tenant denial, forged/expired tokens, and privilege boundaries outside the agent's `--scope-lock`, combined with `cia fuzz`.
* **Prompt Injection (Runtime & Build-Time):**
  * *Runtime:* If an application invokes `llm.call` on untrusted user data, a prompt injection may steer the sub-model into misusing *already approved* capabilities. *Mitigation:* `llm.call` outputs are typed `tainted<T>` and forced through `#schema` + `validate`, and consequential actions require `gate`.
  * *Build-Time:* Malicious instructions embedded in third-party docs or API responses read during research could attempt to steer the coding agent into inserting subtle logic backdoors. *Mitigation:* Strict `#cap` diff visibility on `GATE`, immutable `T#sec` oracles, and `.cia.ledger` auditability.
* **The Native C ABI Escape Hatch (`#ext c`):** Calls into native C libraries leave CIA's arena safety and capability sandbox behind. *Mitigation:* Tier 1 WIT/Wasm components are strongly preferred; `#ext c` requires explicit `#cap ffi("lib")` and mandatory Supervisor `GATE` approval.
* **The Trusted Computing Base (TCB):** Because humans do not review `.cia` code, application security shifts heavily onto the correctness of the CIA verifier, arena allocator, and Wasm/native runtime shim. *Mitigation:* Keep the CIA core TCB tiny, formally specified, heavily fuzzed, and independent of application complexity.

---

## 8. Anti-Simulation, Anti-Cheating & Truthfulness Enforcement

LLM coding agents frequently attempt "reward hacking"—returning hardcoded values, stubbing integrations, writing tautological tests, swallowing errors, or silently expanding scope. CIA eliminates these escape routes mechanically at compile and verification time:

### 8.1 Anti-Simulation & Anti-Stubbing (Compile-Time Verification)
* **Strict `#mock` Isolation:** `#mock` is syntactically illegal outside `T`-blocks. Injecting mock responses into production `F`-blocks fails parsing immediately (`ERR|MOCK_IN_PROD`).
* **Effect & Data-Flow Taint Verification:** Functions declaring runtime effects (`!net`, `!fs`, `!db`, `!wasm`, `!ffi`, `!ipc`) fail static verification if:
  * A declared effect is never executed on a reachable primary path (blocks stubbed integrations).
  * The function returns a constant literal independent of its inputs or effect outputs (blocks hardcoded fake responses).
  * Input parameters are silently dropped without use (blocks placeholder bodies).
* **Zero Placeholder Constructs:** CIA has no `todo!()`, `pass`, `NotImplemented`, or comment syntax. Honest disclosure in text cannot make incomplete code compile.

### 8.2 Anti-"False Green Tests", Micro-Mutation & Automatic Fuzzing
* **Built-In Micro-Mutation Testing (`cia test --mutate`):** Because CIA compiles and runs natively in milliseconds, the test runner automatically generates IR mutants (inverting comparisons `lt` $\rightarrow$ `ge`, zeroing arithmetic results, flipping branch targets, dropping writes) and runs the compiled test suite against each mutant. If the tests still pass on broken code, verification fails (`ERR|FALSE_GREEN_TEST|surviving_mutant=L12`).
* **Mandatory Error-Path Coverage:** Every `try` and `need` branch must be exercised in *both* success and failure paths during `cia test`. Happy-path-only suites fail verification (`ERR|UNCOVERED_ERR_PATH|L06`).
* **Automatic Zero-Token Fuzzing (`cia fuzz`):** Before signing a `RECEIPT`, the local harness automatically hammers pure `F`-blocks and exposed entry points with tens of thousands of adversarial inputs (`i64::MAX`, `i64::MIN`, `0`, empty arrays, malformed UTF-8, boundary payloads) in $<50\text{ ms}$, catching edge-case traps neither the human nor LLM anticipated—at $0$ LLM tokens.

### 8.3 Signed Execution Receipts & Non-Mergeable States
* **Harness-Signed Receipts:** Only the `cia` toolchain can issue a cryptographic completion receipt bound to the exact SHA-256 hash of the dossier and compiled binary:
  ```text
  RECEIPT|sha=9f3a1c|bin=4e8b2a|build=PASS|test=PASS(6/6)|sec=PASS(4/4)|mutants=KILLED(14/14)|fuzz=PASS(50k)|skipped=0|blocked=0|unknown=0
  ```
* **Non-Mergeable States:** Execution outcomes strictly distinguish `PASSED`, `FAILED`, `SKIPPED`, `BLOCKED`, `INTERRUPTED`, and `UNKNOWN`. States can never be merged or upgraded; tooling failure or unreachable environments force `UNKNOWN`, never `PASSED`.
* **Harness-Controlled Completion:** The agent can never declare a task `COMPLETE`. Only the Handler transitions a task to `COMPLETE` once a valid `RECEIPT` covers agent `T`-blocks, immutable `T#sec` security suites, and human acceptance oracles.

### 8.4 Zero Silent Failures & Hard Scope Locking
* **Linear Must-Use `res<T,E>` Registers:** CIA has no exceptions. Every fallible register must be explicitly consumed by `try` or returned—silent error swallowing is a compile error (`ERR|UNHANDLED_ERR`).
* **Automatic $O(1)$ Arena Cleanup:** Task-scoped memory and handle arenas release all memory, file descriptors, and sockets automatically upon `ret` or `trap`, preventing resource leaks on failure paths.
* **Write-Scope Lock (`--scope-lock`):** Each agent task is locked to specific `F`-blocks. Out-of-scope patches fail (`ERR|SCOPE_VIOLATION`). Discovered out-of-scope bugs, security risks, or deprecated bindings must be emitted as structured `ISSUE` records in exactly one of two states: `RESOLVED` (if strictly in-scope/blocking) or `REPORTED` (if out-of-scope), tagged with severity (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, `INFO`, or `UNKNOWN`).

---

## 9. Machine-First Error Reporting (The Code Plane)

Prose compiler messages and 40-line stack traces waste tokens and degrade attention. CIA emits errors as **structured state-diffs and repair hints**:

* **Tier 1 — Self-Healable Compiler/Test Diagnostics (Stays in Agent Loop):**
  ```text
  ERR|L14|C08|TYPE_MISMATCH|op=add|arg1=r4:i64|arg2=r8:str|valid=[i64,f64]|hint=cast.i64
  ERR|L19|C03|TAINT_VIOLATION|op=db.query|arg=r3:tainted<str>|hint=validate
  FAIL|T:verify_sum|L24|assert.eq|exp=24|got=96|trace=[L11:r12=80,L13:br_taken,L16:r16=add(24,72)]
  ```
  Runtime, fuzz, and test failures include only a **minimal causal trace slice** (the 3–5 instructions that mutated the failing register) or the minimized failing fuzz seed—never full program state.
* **Tier 2 — Escalation Signals (Crosses to Supervisor Plane):** Raw `.cia` code and compiler errors are never shown to the human. Unresolvable failures (retry ceiling hit, per-function token circuit-breaker tripped, capability denial, spec contradiction) trigger a clean `ESCALATE` packet.

---

## 10. The Standardized Supervisor Protocol (SSP)

Unstructured chat between agents and humans destroys KV-cache prefixes, burns output tokens, causes alert fatigue, and creates unpredictable behavior on smaller models. CIA separates communication onto a schema-locked **Supervisor Plane**:

### 10.1 Dual-Plane Communication
The LLM emits only tiny, grammar-enforced SSP packets (15–40 tokens). The local **Handler** (`cia ui` / CLI)—not the LLM—renders them into clean interactive human cards (enriched with `cia estimate` cost projections) and translates clicks back into 3-token directives (`ANS|id=12|opt=A`).

### 10.2 The 6 Standardized SSP Packets

| Packet | Purpose | Required Fields | Human Response Format |
| :--- | :--- | :--- | :--- |
| **`ASK`** | Missing requirement, ambiguity, or business trade-off (*Missing Info $\rightarrow$ STOP*). | `id`, `topic`, `blocks`, `opts[]`, `rec` | `ANS\|id\|opt=<A/B/custom>` |
| **`ACTION`** | Instructs the human on manual steps outside the agent's reach (e.g., set API key, OAuth setup). | `id`, `steps[]`, `reason`, `verify_cmd` | `DONE\|id` (auto-runs `verify_cmd`) |
| **`GATE`** | Explicit sign-off on irreversible actions, migrations, or `#cap` / `#ext c` / `#authority` upgrades. | `id`, `action`, `cap_diff`, `blast_radius`, `rollback` | `ALLOW\|id` / `DENY\|id` |
| **`PRIO`** | Prioritization & triage of upcoming tasks or `REPORTED` out-of-scope issues (includes `cia estimate`). | `id`, `items[{ref, sev, cost_est, impact}]` | `ORDER\|id\|seq=[2,1,skip:3]` |
| **`NEXT`** | Verified milestone handoff ("What to do next?"). **Requires signed `RECEIPT`.** | `id`, `receipt`, `summary_code`, `reported_issues[]`, `next_opts[]` | `PICK\|id\|opt=<1/2/stop>` |
| **`ESCALATE`** | Hard stop: retry ceiling or `--max-tokens` circuit-breaker hit, spec contradiction, or `UNKNOWN` state. | `id`, `reason_code`, `evidence`, `unblock_opts[]` | `DIRECT\|id\|opt=<A/B/abort>` |

### 10.3 Interruption Governance & Supervisor Inputs
1. **Pre-Flight Ambiguity Batching:** Before writing code, the agent audits requirements against `#registry` and emits *all* `ASK` and `ACTION` packets in **one single batch**, eliminating mid-run ping-pong.
2. **Three-Tier Autonomy Policy:**
   * *Tier 1 (Auto-Decide):* Register numbering, helper decomposition, canonical formatting, test fixtures.
   * *Tier 2 (Decide & Disclose in `NEXT`):* Safe technical defaults within policy bounds.
   * *Tier 3 (Hard Stop — Must Emit `ASK`/`GATE`/`ACTION`):* Missing business rules, auth/security/privacy choices, `#cap`/`#authority` upgrades, breaking contract changes, or irreversible operations.
3. **The Five Human Inputs:** Immutable acceptance & security oracles (`oracles.cia` / `T#sec`), `#cap` blast-radius grants, hard USD/per-function token budgets (`--max-tokens`), `GATE` approvals, and business/priority choices (`ASK`, `ACTION`, `PRIO`).

---

## 11. Cache-First Architecture & Extreme Token Economics

Prompt caching (KV-cache reuse) cuts input token costs by **$75\%\text{--}90\%$** when the prompt prefix remains byte-for-byte identical across turns and agents:

* **Tier 0 — Locked Static Prefix ($\sim100\%$ Cache Hit):** Immutable, version-pinned `[CIA EBNF & Opcode Table] + [Stdlib Signatures] + [SSP Schema] + [Capability Policy]`.
* **Tier 1 — Canonical Symbol Registry (Warm Cache):** Deterministically sorted 1-line typed stubs of all verified `#schema`, `#ext`, and `F` definitions (`#verified F sum_discounted(r0:str) -> res<i64,str> !net,wasm,sup`). Updated only at signed `RECEIPT` milestones.
* **Tier 2 — Delta-Only Suffixes (Append-Only Patching):** Active `F`-blocks stay frozen in the prefix; edits append as tiny 1-line `cia patch` deltas rather than re-injecting mutated files and invalidating the KV-cache until an explicit compaction boundary.
* **Deterministic Canonicalization (`cia fmt`):** Single canonical token representation (sequential `r0, r1...`, `@0, @1...`, zero comments, zero indentation) maximizes cross-agent cache sharing.
* **Token Savings Beyond Caching:**
  * **Content-Addressed Verified Function Vault (`cia query --vault`):** Hashes normalized type signatures + `T`-block contracts of battle-tested, mutation-killed functions. Before generating common utilities (retry loops, rate limiters, CSV parsers, slugifiers), the toolchain drops verified vault matches directly into the dossier at **$0$ output tokens**.
  * **BPE-Aligned Lexicon:** 1-token opcodes aligned with major tokenizers.
  * **Zero Indentation & Zero Comments:** Eliminates the $15\%\text{--}30\%$ whitespace/comment tax of human languages.
  * **Signature Folding (Context Compaction):** Once a function earns a verified `RECEIPT`, its body collapses into a single-line signature stub in `#registry`.
  * **Batteries-Included High-Level Opcodes & Silent Successes:** Common infrastructure ships as 1-line native opcodes; passing checks return one micro-token `RECEIPT`.

---

## 12. Zero-Token Local Plane & Recursive Self-Optimization Engine

A fundamental economic asymmetry governs agentic engineering: **local/sandbox CPU is effectively free ($0$ tokens), while every byte crossing into or out of the LLM context window costs tokens.** CIA exploits this asymmetry both during live builds and across sessions.

### 12.1 Weaponizing the Zero-Token Local Plane
* **Query-by-Script Instead of File Reads (`cia query`):** The agent never issues raw `read_file` calls. It sends a 1-line structural query; the local binary scans the dossier and Vault in $<1\text{ ms}$ at $0$ token cost and returns only the exact signatures or target `F`-block required.
* **Scripted Batch Transformations (1 Turn Instead of $N$):** Updating 40 call sites takes one compact structural refactor command executed locally, returning a single 1-line receipt (`OK|40_updated|88/88_pass`).
* **Zero-Token Local Auto-Repair (`cia fix`):** Before a deterministic compiler error wakes up the LLM, the local toolchain automatically repairs mechanical slips—re-indexing SSA registers, restoring canonical header order, stripping unused pure registers, or inserting trivial conversions.
* **Zero-Token Fuzzing & Hash Regression (`cia fuzz`, `cia diff --hash`):** Adversarial fuzzing and deterministic API/UI snapshot diffing run entirely locally, waking the LLM only with a minimal failing counterexample.
* **Direct Harness-to-UI Telemetry:** Build progress, test counts, mutant kill progress, and cost gauges stream directly from `cia` to `cia ui`—spending $0$ LLM tokens narrating status updates.

### 12.2 Externalized Recursive Self-Optimization (5 Compounding Loops)
While an LLM's weights remain frozen during a session, CIA's zero-token local analyzer inspects **every character of every `.cia` dossier, every compiler error, every mutation survivor, every fuzz crash, and every `RECEIPT`** to compound efficiency over time:

| Optimization Loop | Zero-Token Local Evaluation | Compounding Efficiency Gain |
| :--- | :--- | :--- |
| **1. Automatic Stdlib / Macro & Vault Evolution** | Mines verified `.cia` dossiers for high-frequency multi-line instruction subgraphs and reusable pure functions. | Promotes common subgraphs into **1-token stdlib opcodes** or inserts verified blocks into the **Function Vault**—permanently cutting output tokens and boilerplate bugs. |
| **2. Telemetry-Driven Prompt Distillation** | Aggregates `ERR\|...` logs across runs to pinpoint which rules or opcodes cause the highest retry burn. | Updates a compact cached "Pitfall Patch" ($\sim150$ tokens) or refines compiler `hint=` strings—preventing repeat mistakes on future runs. |
| **3. Local Evolutionary Micro-Search** | When a small function fails an assertion (off-by-one, `lt` vs. `le`, swapped arguments), a local script mutates the IR and executes 50 compiled `cia test` runs in $\sim5\text{ ms}$. | Repairs simple bugs at **$0$ LLM tokens** without waking the model. Only genuine logic errors return to the LLM. |
| **4. Zero-Cost Synthetic RLVR Dataset** | Captures verified `(intent -> final passing .cia + signed receipt)` trajectories locally. | Continuously builds a $100\%$ compiler-verified dataset to periodically fine-tune lightweight LoRA adapters for fast, cheap local models. |
| **5. Language Self-Benchmarking** | Tracks **Tokens-per-Verified-Invariant**, cache hit rate, retry count, and mutant kill score across epochs. | Provides objective proof of whether new opcodes or grammar tweaks reduce token burn or should be pruned. |

### 12.3 Protecting the Cache via Versioned Epochs
Mutating CIA's system specification or stdlib opcodes mid-project would bust prompt caches. Therefore, the local optimizer collects telemetry continuously at $0$ cost, and only rolls out promoted opcodes or prompt distillations in deliberate, **versioned epochs** (`cia-spec-v0.1`, `v0.2`, ...) at project milestones—keeping live cache hit rates above $95\%$.

---

## 13. Equalizing Weak & Strong Models (Skill-Floor Compression)

Cheap/small models (7B–14B local models or nano-tier APIs) typically fail in Python, Rust, or TypeScript due to syntax drift, deep nesting, multi-file state tracking, architectural ambiguity, and unstructured chat. CIA neutralizes all five:

1. **Zero Syntax Failures via GCD:** Sampler-level grammar constraints make invalid `.cia` syntax and malformed SSP packets mathematically impossible.
2. **One Way to Do Everything:** Removing OOP, generics, decorators, and syntactic sugar eliminates decision paralysis.
3. **Tiny Local Working-Memory Window:** Flat SSA with explicit types on every line limits reasoning to 3–5 local registers at a time.
4. **Compiler-as-a-Crutch + Local Auto-Repair:** `cia fix` resolves mechanical slips at $0$ tokens, while Tier 1 `hint=` tuples turn remaining errors into simple pattern completion.
5. **Parallel Best-of-$N$ Local Compiler Judging:** When running a cheap or local model, generate 4–8 candidate `F`-block implementations in one parallel batch and let `cia check` + `cia test --mutate` + `cia fuzz` judge all candidates locally in $\sim20\text{ ms}$, keeping the first verified winner.
6. **Architect / Assembler Two-Speed Routing:**
   * **Strong Model — Architect (1 call):** Runs Pre-Flight Audit (`ASK`/`ACTION` batch), designs `#schema` and `#registry` signatures (`F`), assigns `#authority` / `auth<Role>` boundaries, and writes immutable acceptance & security tests (`T`, `T#sec`).
   * **Weak / Local Model — Assembler ($N$ parallel calls):** Fills in all flat CIA function bodies in a dirt-cheap local compiled loop using Best-of-$N$ judging against `cia check`, `cia test --mutate`, and `cia fuzz` until the harness issues a signed `RECEIPT` (bounded by `--max-tokens` circuit-breakers).

---

## 14. Production Systems Primitives

* **Deterministic Flight Recorder (`cia replay`):** Because all non-deterministic external inputs (`net`, `fs`, `db`, `sys.time`, `llm`) pass through `#cap` effect opcodes, production failures can optionally record a compact binary **Effect Trace**. Feeding that trace into `cia replay <trace.bin>` deterministically reproduces production crashes offline inside the agent's local test loop.
* **Semantic Version Control & Audit Ledger:** Git stores three canonical artifacts: the deterministically formatted dossier (`app.cia`), immutable acceptance/security oracles (`oracles.cia`), and the append-only **Audit Ledger** (`.cia.ledger`) logging every signed `RECEIPT`, `ASK` decision, `GATE` approval, `#cap`/`#authority` change, token spend, and `REPORTED` issue.
* **Secret Hygiene (`cia redact`):** Entropy and pattern scanners reject builds containing suspected literal credentials (`ERR|SECRET_LITERAL_DETECTED`). Secrets are declared via `#secret NAME`, loaded as `secret<str>`, and statically blocked from leaking into logs or unbound domains.
* **Schema & Data Migration Integrity (`M`-Blocks):** Modifying a `@persist` `#schema` blocks `cia build --release` unless a deterministic, idempotent `M`-block (`up` and `down`) is provided, verified against fixture snapshots by `cia test`, and approved via `GATE`.

---

## 15. Explicit Non-Goals (What CIA Deliberately Does NOT Do)

Documenting rejected capabilities upfront prevents scope creep and recurring design debates:

| Rejected Feature | Decision | Engineering Rationale |
| :--- | :--- | :--- |
| **Foreign-to-CIA Library Transpilers** | **NO** | Destroys arena memory determinism, bloats LLM contexts with library internals, and breaks `#cap` sandboxing. Solved via WIT/Wasm, C ABI FFI, and IPC sidecars. |
| **Human Readability & Syntactic Sugar** | **NO** | No `for`/`while` loops, no infix operator precedence (`a + b * c`), no `else if` chains, no prose comments. One canonical form maximizes prompt cache hits. |
| **OOP (Classes, Inheritance, Polymorphism)** | **NO** | Flat `#schema` structs + effect-typed functions (`F`) eliminate hidden `this` state, fragile hierarchies, and multi-file class sprawl. |
| **Exceptions (`try`/`catch`) & `null`** | **NO** | Linear must-use `res<T,E>` and `opt<T>` make silent error swallowing and null-dereference crashes syntactically impossible. |
| **Type Inference & Implicit Coercion** | **NO** | Explicit per-register typing (`r0:i64`) eliminates cross-line type drift in weaker models and enables single-pass LL(1) checking. |
| **GC / Manual `malloc` / Borrow Lifetimes** | **NO** | Task-scoped Arena allocation with $O(1)$ teardown eliminates GC pauses, use-after-free bugs, and borrow-checker token burn. |
| **Shared Mutable Threads & Mutexes** | **NO** | Structured `spawn`/`join` with isolated arenas and value moves make data races and deadlocks unrepresentable. |
| **Runtime `eval` / Reflection / Monkey-Patching** | **NO** | Breaks static `#cap` enforcement, information-flow typing, AOT compilation, and anti-simulation taint analysis. |
| **Production Interpreter / Scripting VM** | **NO** | Both dev loops (Cranelift/QBE) and release builds (LLVM/C99) compile AOT to native machine code or Wasm. |
| **Traditional IDE / LSP / Syntax Themes** | **NO** | Humans supervise via **Handler** (`cia ui`, `cia preview`, `cia inspect`), never by editing `.cia` text directly. |
| **Mutable Deep Dependency Trees (`node_modules`)** | **NO** | All `#ext` dependencies are content-hashed, explicitly capability-scoped, and locked in a single flat manifest. |
| **Unstructured Human-Agent Chat in Build Loops** | **NO** | All escalations, questions, and approvals travel via compact SSP packets to protect prompt cache prefixes. |

---

## 16. CIA v0.1 Formal LL(1) Grammar, BPE Opcode Table & Canonical Example

### 16.1 Formal LL(1) EBNF Grammar (GCD-Compatible)

Properties guaranteed by this grammar:
* **Strict LL(1):** Decided by a single lookahead token—zero backtracking, $<1\text{ ms}$ single-pass parsing, and native compatibility with `LLGuidance` Grammar-Constrained Decoding.
* **Pure SSA with Block Parameters:** Basic blocks accept typed parameters (`@loop(r6:i64, r7:i64)`), mapping 1:1 onto Cranelift IR with zero `phi` nodes and zero mutable variables.
* **Canonical Section Order:** `#cap` $\rightarrow$ `#secret` $\rightarrow$ `#authority` $\rightarrow$ `#ext` $\rightarrow$ `#schema` $\rightarrow$ `F` $\rightarrow$ `M` $\rightarrow$ `T`, protecting KV-cache prefixes.

```ebnf
(* ========================================================================= *)
(* CIA v0.1 Formal LL(1) Grammar (GCD-Compatible, Newline-Delimited)         *)
(* Reserved Keywords: call, ext.call, try, need, spawn, join, ask, gate,     *)
(*                    emit, ret, jmp, br, trap, from, to, up, down,          *)
(*                    true, false, unit                                      *)
(* ========================================================================= *)

Program        ::= CapDecl SecretDecl* AuthDecl* ExtDecl* SchemaDecl* FuncDecl+ MigDecl* TestDecl* EOF ;

(* --- 1. Capabilities, Secrets, Auth Minters & External Interop ----------- *)

CapDecl        ::= "#cap" CapItem ( "," CapItem )* NL ;
CapItem        ::= IDENT ( "(" CapArg ( "," CapArg )* ")" )? ;
CapArg         ::= STRING | IDENT "=" STRING ;

SecretDecl     ::= "#secret" IDENT NL ;
AuthDecl       ::= "#authority" IDENT "mints" IDENT NL ; (* Only named F may mint auth<Role> *)

ExtDecl        ::= "#ext" ExtKind IDENT "(" ParamList? ")" "->" Type EffectList? STRING NL ;
ExtKind        ::= "wasm" | "c" | "ipc" ;

(* --- 2. Compile-Time Data Schemas ---------------------------------------- *)

SchemaDecl     ::= "#schema" SchemaTag? IDENT "{" NL FieldDecl+ "}" NL ;
SchemaTag      ::= "@persist" ;
FieldDecl      ::= IDENT ":" Type NL ;

(* --- 3. Functions (Flat SSA with Block Parameters) ----------------------- *)

FuncDecl       ::= "F" IDENT "(" ParamList? ")" "->" Type EffectList? NL Block+ ;
ParamList      ::= Param ( "," Param )* ;
Param          ::= REG ":" Type ;
EffectList     ::= "!" IDENT ( "," IDENT )* ;

Block          ::= LABEL BlockParams? NL Inst* Terminator ;
BlockParams    ::= "(" ParamList ")" ;

(* --- 4. Instructions (Strictly Uniform SSA Shape) ------------------------ *)

Inst           ::= Target ":" Type "=" OpExpr NL ;
Target         ::= REG | "_" ;

OpExpr         ::= Literal
                 | Opcode Atom*
                 | "call" IDENT "(" AtomList? ")"
                 | "ext.call" IDENT "(" AtomList? ")"
                 | "try" REG LABEL
                 | "need" REG LABEL
                 | "spawn" IDENT "(" AtomList? ")"
                 | "join" REG+
                 | "ask" STRING "[" StringList "]"
                 | "gate" STRING Atom
                 | "emit" IDENT Atom ;

(* --- 5. Block Terminators (Exhaustive CFG Control Flow) ------------------ *)

Terminator     ::= "ret" Atom NL
                 | "jmp" JumpTarget NL
                 | "br" Atom JumpTarget JumpTarget NL
                 | "trap" STRING NL ;

JumpTarget     ::= LABEL ( "(" AtomList ")" )? ;

(* --- 6. Data Migrations & First-Class Verification / Security Tests ------ *)

MigDecl        ::= "M" IDENT "from" INT "to" INT NL
                   "up" NL Block+
                   "down" NL Block+ ;

TestDecl       ::= "T" IDENT TestFlag* NL MockDecl* Block+ ;
TestFlag       ::= "#sec" | "#expect_fail" | "#no_mutate" ;
MockDecl       ::= "#mock" MockTarget "->" Literal NL ;
MockTarget     ::= Opcode Atom*
                 | "ext.call" IDENT
                 | "gate" STRING ;

(* --- 7. Types (Including Information-Flow & Auth Proof Types) ------------ *)

Type           ::= "i64" | "f64" | "bool" | "str" | "bytes" | "unit"
                 | "arr" "<" Type ">"
                 | "map" "<" Type "," Type ">"
                 | "opt" "<" Type ">"
                 | "res" "<" Type "," Type ">"
                 | "task" "<" Type ">"
                 | "tainted" "<" Type ">"
                 | "secret" "<" Type ">"
                 | "auth" "<" IDENT ">"
                 | IDENT ; (* References a declared #schema *)

AtomList       ::= Atom ( "," Atom )* ;
Atom           ::= REG | Literal ;

Literal        ::= INT | FLOAT | BOOL | STRING | "unit" ;
StringList     ::= STRING ( "," STRING )* ;

(* --- 8. Lexical Rules ---------------------------------------------------- *)

REG            ::= "r" [0-9]+ ;
LABEL          ::= "@" [a-zA-Z0-9_]+ ;
IDENT          ::= [a-zA-Z][a-zA-Z0-9_]* ;
Opcode         ::= [a-z][a-z0-9]* ( "." [a-z][a-z0-9]* )? ; (* Excludes reserved keywords *)
INT            ::= "-"? [0-9]+ ;
FLOAT          ::= "-"? [0-9]+ "." [0-9]+ ;
BOOL           ::= "true" | "false" ;
STRING         ::= '"' ( [^"\\] | "\\" ["\\nrt] )* '"' ;
NL             ::= "\n"+ ;
```

### 16.2 BPE-Optimized Core Opcode Table (v0.1)

Every opcode aligns with **single high-frequency BPE tokens** across modern tokenizers (`o200k`, `cl100k`, Llama, Qwen) and existing LLVM/assembly pre-training priors:

#### Pure Compute, Logic & Conversions (No `#cap` Required)
| Opcode | Signature / Arguments | Semantics |
| :--- | :--- | :--- |
| `add`, `sub`, `mul`, `div`, `mod` | `a:N b:N -> N` | Checked arithmetic (`i64` or `f64`). Integer `div`/`mod` return `res<i64,str>` on zero division. |
| `eq`, `ne`, `lt`, `le`, `gt`, `ge` | `a:T b:T -> bool` | Strict same-type comparisons; zero implicit coercion. |
| `and`, `or`, `xor`, `not` | `bool ... -> bool` | Pure boolean logic. |
| `cast.i64`, `cast.f64`, `cast.str` | `a:T -> res<U,str>` | Explicit fallible type conversions. |
| `ok`, `err` | `a:T -> res<T,E>` | Construct explicit `Result` values. |
| `some`, `none` | `a:T -> opt<T>` | Construct explicit `Option` values. |
| `validate` | `x:tainted<T> "rule" -> res<T,str>` | Explicit sanitization/validation gate unwrapping `tainted<T>` into clean `T`. |
| `auth.mint` | `-> auth<Role>` | Mints zero-cost linear auth token; **compile-time restricted** to declared `#authority` function. |

#### Collections, Schemas & Pure Data (No `#cap` Required)
| Opcode | Signature / Arguments | Semantics |
| :--- | :--- | :--- |
| `arr.new`, `arr.push`, `arr.get` | `...` | Arena-backed arrays (`arr.get` returns `opt<T>`, never panics). |
| `len` | `a:arr<T>\|str\|bytes -> i64` | Element count or UTF-8 byte length. |
| `map.new`, `map.get`, `map.set` | `...` | Deterministic arena hash-map (`map.get` returns `opt<V>`). |
| `field` | `s:Schema "name" -> T` | Zero-cost compile-time offset read from a `#schema`. |
| `json.parse`, `json.dump` | `tainted<str> -> res<T,str>` / `T -> str` | Schema-validating JSON parser (unwraps taint into typed `#schema`) and canonical sorted-key dump (rejects `secret<T>`). |
| `str.fmt`, `str.split`, `str.match` | `...` | Safe formatting (rejects `secret<T>`), splitting, and linear-time RE2 regex matching. |

#### Control Flow, Concurrency & Interop
| Form / Opcode | Required `#cap` / Effect | Semantics |
| :--- | :--- | :--- |
| `try r1 @err` | *none* | Unwraps `r1:res<T,E>`. Binds `T` on `Ok`; jumps to `@err(e)` on `Err(e)`. |
| `need r1 @miss` | *none* | Unwraps `r1:opt<T>`. Binds `T` on `some`; jumps to `@miss` on `none`. |
| `jmp @L(args)` | *none* | Unconditional jump passing arguments to `@L`'s block parameters. |
| `br cond @T(args) @F(args)` | *none* | Conditional branch terminator; requires `cond:bool`. |
| `ret atom` | *none* | Returns value and frees task-scoped arena in $O(1)$. |
| `call fn(args)` | callee's effects | Static call to another `F`-block in the dossier. |
| `spawn fn(args)` / `join t0...` | callee's effects | Structured concurrency with isolated task arenas and value moves. |
| `ext.call name(args)` | `wasm` / `ffi` / `ipc` | Invokes a declared `#ext` WIT/Wasm, C ABI, or IPC sidecar binding. |

#### Privileged Stdlib & Supervisor Protocol
| Opcode / Form | Required `#cap` & Effect | Semantics |
| :--- | :--- | :--- |
| `net.get`, `net.post` | `net("domain")` / `!net` | Domain-locked HTTP client returning `res<tainted<str>,str>`; accepts `secret<str>` only if bound to that domain in `#cap`. |
| `fs.read`, `fs.write`, `fs.list` | `fs("path")` / `!fs` | Path-jailed filesystem I/O (`fs.read` returns `res<tainted<str>,str>`; `fs.write` rejects `tainted<T>`). |
| `db.query`, `db.exec` | `db("name")` / `!db` | Parameterized SQL only; rejects `tainted<T>` inputs and dynamic SQL strings at compile time. |
| `llm.call` | `llm("model")` / `!llm` | Sub-model inference forced to match `#schema`, returning `res<tainted<Schema>,str>`. |
| `sys.env`, `sys.secret`, `sys.time` | `env` / `!env` | Allowlisted env vars, `secret<str>` credentials (cannot leak to logs), or clock. |
| `ask "msg" ["A","B"]` | `sup` / `!sup` | Suspends execution and emits an SSP `ASK` card to Handler. |
| `gate "action" payload` | `sup` / `!sup` | Suspends execution for explicit Supervisor sign-off. |
| `emit kind payload` | `sup` / `!sup` | Emits structured telemetry or out-of-scope `REPORTED` issue records (rejects `secret<T>`). |
| `assert.eq`, `assert.ne`, `assert.ok` | *`T`-blocks only* | Emits compact diff + minimal causal trace slice on failure. |

### 16.3 Canonical v0.1 Program Example (Security & Information-Flow Complete)

A complete, grammar-valid `.cia` dossier exercising `#cap` secret-domain binding, `#secret`, `#authority`, `#ext wasm`, `#schema`, `auth<PayoutApprover>`, `tainted<str>` sanitization via `json.parse`, pure SSA block parameters, Supervisor `gate`, and a first-class `T` test block:

```text
#cap net("api.example.com", secret="API_KEY"),wasm("tax_calc.wasm"),env,sup
#secret API_KEY
#authority verify_session mints PayoutApprover

#ext wasm calc_vat(r0:i64, r1:str) -> i64 "tax_calc.wasm#calc_vat"

#schema Item {
  price:i64
  country:str
}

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

T verify_sum_ok #sec
#mock sys.secret "API_KEY" -> "test_key"
#mock net.get "https://api.example.com/items" -> "[{\"price\":20,\"country\":\"NL\"},{\"price\":80,\"country\":\"NL\"}]"
#mock ext.call calc_vat -> 24
#mock gate "approve_payout_total" -> unit
@0
  r0:tainted<str> = "valid.jwt.token"
  r1:res<auth<PayoutApprover>,str> = call verify_session(r0)
  r2:auth<PayoutApprover> = try r1 @tfail
  r3:res<i64,str> = call sum_discounted(r2, "https://api.example.com/items")
  r4:i64 = try r3 @tfail
  _:unit = assert.eq r4 24
  ret unit
@tfail(r5:str)
  trap "unexpected_err"
```

---

## 17. End-to-End Execution Lifecycle

1. **Intent, Estimate & Policy Input:** Human provides a concise goal, immutable acceptance/security oracles (`oracles.cia`, `T#sec`), USD/per-function `--max-tokens` budgets, and a `#cap` policy via the Handler (`cia ui` or CLI). `cia query --vault` checks for zero-token reusable blocks, and `cia estimate` displays projected token and cost bounds.
2. **Pre-Flight Audit (Batched SSP — Architect):** Strong Architect model audits requirements against `#registry` and emits *all* missing requirements or manual prerequisites in one batched `ASK` + `ACTION` card. Once approved, Architect writes `#schema`, `#authority`, `F` signatures, and immutable `T` / `T#sec` contracts.
3. **Zero-Token-Assisted Compiled Loop (Assembler):** Weak/local Assembler fills flat SSA function bodies under `--scope-lock` using Best-of-$N$ local compiler judging, iterating via append-only `cia patch` $\rightarrow$ `cia fix` ($0$-token auto-repair) $\rightarrow$ `cia check` (types, `#cap`, `tainted<T>`, `secret<T>`, `auth<Role>`, anti-simulation) $\rightarrow$ `cia test --mutate` $\rightarrow$ `cia fuzz` ($50\text{k}$ inputs in $<50\text{ ms}$). Local micro-search fixes trivial bugs at $0$ tokens; prompt cache stays $>90\%$ hot.
4. **Consequential Gates:** Any `gate` opcode, `@persist` migration (`M`), `#authority` grant, or `#cap` / `#ext c` upgrade pauses execution and presents a structured `GATE` card.
5. **Verified Handoff & Preview (`NEXT`):** Once all tests, security suites, mutations, fuzz runs, and `cia diff --hash` regressions pass, the toolchain signs a cryptographic `RECEIPT`, folds verified functions into `#registry` (and eligible pure blocks into the Verified Function Vault), builds the release binary (`cia build --release`), appends the milestone to `.cia.ledger`, feeds anonymized telemetry to the offline self-optimizer, and emits a `NEXT` card so the human can immediately run `cia preview` and prioritize the next step (`PRIO`).