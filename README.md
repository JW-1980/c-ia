# Functional Design Document (FDD): C-IA

## 1. Vision & Design Principles

**C-IA** (`.cia`) is a programming language engineered exclusively to be written, read, and patched by LLM coding agents. Human readability is explicitly excluded as a design criterion.

Traditional programming languages (Python, C++, Rust) are suboptimal for LLMs due to human-centric conventions: deeply nested braces cause attention decay, whitespace sensitivity leads to scope errors, and verbose keywords waste context window and BPE tokens.

C-IA optimizes for four strict engineering metrics:

| Metric | C-IA Design Objective |
|---|---|
| **Token Density** | Every instruction and operator maps ideally to a single BPE token (short ASCII opcodes, zero boilerplate). |
| **Zero-Ambiguity Grammar** | Strict LL(1) grammar with no implicit type conversions or syntactic sugar. There is exactly one way to express any operation. |
| **Flat Structure (Flat SSA)** | No deeply nested blocks (`{ { { } } }`). Code is flat and label-addressed (similar to LLVM IR / Static Single Assignment), allowing agents to patch locally without regenerating entire scopes. |
| **Machine-Readable Feedback** | Compiler and runtime errors are never returned as prose, but as ultra-compact diagnostic tuples designed for immediate self-correction. |

## 2. Language Specification (Syntax & Semantics)

### 2.1 Structure: Flat, Addressed Instructions

Every line is a single atomic operation. Variables are immutable registers by default (`r0`, `r1`, …). Control flow operates via explicit labels (`@0`, `@loop`, `@err`), eliminating the need for an LLM to track brace depth across hundreds of lines.

- **Capabilities Header (`#cap`):** At the top of every file, the agent must explicitly declare the exact permissions required by the code (`net`, `fs`, `env`, `llm`). Without a declaration, the compiler rejects the build.
- **Explicit Typing:** No type inference that could lead to silent hallucinations; every register carries its explicit type upon creation.
- **No Exceptions:** Error handling is always explicit via Result types (`res<T,E>`) and direct branch-on-error operators (`?`).

### 2.2 Syntax Example

**Task:** Fetch JSON from a URL, sum all item prices under 50, and return the total (or `-1` on error).

```cia
#cap net,json
F main() -> i64
@0
  r0:str = "https://api.example.com/items"
  r1:res<str,e> = net.get r0
  r2:str = ? r1 @err
  r3:arr<obj> = json.parse r2
  r4:i64 = 0
  r5:i64 = len r3
  r6:i64 = 0
@loop
  br_ge r6 r5 @done
  r7:obj = idx r3 r6
  r8:i64 = get r7 "price"
  br_ge r8 50 @next
  r4 = add r4 r8
@next
  r6 = add r6 1
  jmp @loop
@done
  ret r4
@err
  ret -1
```

**Why this works for LLMs:**

- Every line follows a rigid, predictable pattern: `[dest]:[type] = [opcode] [args]`.
- An agent can fix a bug on line 11 by replacing only line 11, with zero risk of breaking indentation or leaving a dangling `}`.

### 2.3 Primitive & Agent-Native Data Types

In addition to standard systems types (`i64`, `f64`, `bool`, `str`, `bytes`, `arr<T>`, `map<K,V>`), C-IA includes native primitives for AI workflows:

- `res<T,E>`: Mandatory result wrapper for any fallible operation.
- `ctx`: Structured context buffer for sub-agent invocations.
- `schema<Name>`: Compile-time validated JSON schemas for deterministic I/O.

## 3. Compiler & Runtime Architecture

To maximize both agent iteration speed and production execution speed, C-IA uses a hybrid dual-track architecture (implemented in Rust or C for maximum performance and zero external dependencies).

### 3.1 The Compilation Pipeline

- **Lexer & LL(1) Parser:** Transforms `.cia` source into a flat Intermediate Representation (IR) in a single pass (`< 1 ms` for thousands of lines).
- **Static Verifier & Capability Checker:**
  - Validates types, register lifetimes, and unreachable labels.
  - Verifies that all invoked syscalls (`fs.write`, `net.get`) are explicitly declared in `#cap`.
- **Execution Backends (Selectable via CLI):**
  - **Fast Path — C-IA Bytecode VM (Interpreter):** Designed for the agent's write-test-fix loop. Zero compilation overhead; immediate execution inside a strict sandbox with hard limits on CPU cycles, memory, and network access.
  - **Production Path — AOT Transpiler to C / WebAssembly (Wasm):** Compiles verified C-IA IR directly into clean C source code or Wasm bytecode for native performance and cross-platform distribution.

### 3.2 Built-in Sandboxing

Because AI agents generate code meant for immediate execution, security is a core runtime primitive rather than an afterthought:

- **Deterministic Limits:** Every execution enforces strict ceilings (`--max-ops 100000`, `--max-mem 64M`). Infinite loops in generated code are terminated immediately with a specific error code.
- **Dry-Run / Mock Mode:** The runtime can intercept `net` and `fs` calls and inject mock data, allowing the agent to rapidly unit-test its own code without real-world side effects.

## 4. The Agent Feedback Protocol (Self-Healing Loop)

Human-oriented compilers output verbose prose such as: *Error on line 14: expected type i64, but found str. Did you mean to parse it?* This wastes input tokens and forces the LLM to parse natural language.

The C-IA compiler defaults to ultra-compact, machine-parseable diagnostics:

```
E|L14|C12|TYPE_MISMATCH|exp=i64|got=str|sym=r8
W|L09|C03|UNUSED_REG|sym=r5
```

- **Format:** `Severity | Line | Column | ErrorCode | Key-Value Context`
- **Impact:** The LLM recognizes the pattern immediately, consumes ~80% fewer input tokens per error cycle, and can issue an atomic line patch to fix line 14 directly.

## 5. Toolchain & CLI (`cia`)

The entire toolchain ships as a single standalone binary (`cia`):

| Command | Function |
|---|---|
| `cia check <file.cia>` | Runs lexing, parsing, type-checking, and capability verification only (`< 2 ms`). |
| `cia run <file.cia>` | Executes immediately in the sandboxed Bytecode VM with cycle and memory limits. |
| `cia test <file.cia>` | Runs embedded T-blocks with deterministic mocks and single-line output. |
| `cia build <file.cia> --target wasm\|c` | AOT-compiles verified code into production-ready WebAssembly or C source. |
| `cia patch <file.cia> --line 14 "..."` | Atomic line replacement by the agent, automatically followed by `cia check`. |
| `cia redact <file.cia>` | Scans string literals for hardcoded secrets/API keys and blocks the build upon detection. |

## 6. Memory Model & Concurrency

LLM agents frequently introduce bugs when dealing with manual memory management (`malloc`/`free`) or complex borrow checkers. C-IA eliminates this entire class of errors using an **Arena-Based Memory Model** without garbage collection pauses:

- **Task-Scoped Arenas:** Every function invocation or agent task receives its own isolated memory arena. When the task returns (`ret`), the entire arena is freed in `O(1)` time.
- **No Shared Mutable State:** Data passed between parallel tasks is always moved (`move`) or copied—never shared via locks or mutexes. Deadlocks are syntactically impossible.
- **Structured Concurrency:** Parallel execution (e.g., concurrent API calls or sub-agent delegations) is handled via two native primitives: `spawn` and `join`.

```cia
@parallel
  t0:task<str> = spawn net.get "https://api.a.com"
  t1:task<str> = spawn net.get "https://api.b.com"
  r0:arr<res<str,e>> = join t0 t1
```

## 7. Standard Library (`std` Modules)

To prevent agents from reinventing basic utilities on every run (which burns tokens and introduces bugs), the C-IA runtime bundles a compact, strictly typed standard library. Each privileged module requires its corresponding `#cap` declaration:

| Module | Required `#cap` | Core Opcodes |
|---|---|---|
| `net` | `net` | `net.get`, `net.post`, `net.req` (built-in timeouts & retries) |
| `fs` | `fs` | `fs.read`, `fs.write`, `fs.list`, `fs.exists` (jailed to working directory) |
| `json` | none | `json.parse`, `json.dump`, `json.query` (JSONPath selection) |
| `str` | none | `str.fmt`, `str.split`, `str.match` (RE2 regex, immune to ReDoS) |
| `llm` | `llm` | `llm.call` (structured sub-model invocation with mandatory `schema<T>`) |
| `sys` | `env` | `sys.env`, `sys.time`, `sys.exit` |

## 8. Built-in Verification & Test Harness

In C-IA, unit tests are not an external framework—they are first-class language constructs (T-blocks). An agent can generate both implementation and verification inside the same file and validate immediately via `cia test <file.cia>`:

- **Deterministic Mocks:** Using `#mock` inside a T-block, the agent can intercept any `net` or `fs` call with static test fixtures.
- **Assert Opcodes:** `assert_eq`, `assert_neq`, `assert_lt`, and `assert_gt` emit compact diagnostic tuples on failure containing both expected and actual register values.

```cia
T test_price_sum
#mock net.get "https://api.example.com/items" -> "[{\"price\":20},{\"price\":60},{\"price\":10}]"
@0
  r0:i64 = call main()
  assert_eq r0 30
```

On a passing run, `cia test` outputs exactly one line (`OK|1/1|0.4ms`), keeping the agent's context window completely free of test-runner noise.
