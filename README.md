# CIA — Coded Intelligence Artificielle / Artificial Intelligence Code

> **Status: design plus a scaffold.** No `cia` binary exists. The lexer, typed AST and diagnostics are implemented; the parser, verifier passes and interpreter are stubs (see *Current status* below).
> The canonical specification is [`docs/FDD.md`](docs/FDD.md). Read that file. This README explains how the repo is organized.

## What this is

CIA (`.cia`) is a programming language co-designed for LLM coding agents. Its design goals are token efficiency, zero-ambiguity grammar, flat SSA structure, and machine-readable diagnostics. Human readability is not a design criterion.

This repository contains the design documents plus a Rust scaffold for the compiler. There is no working compiler, runtime, or `cia` binary yet.

## Repository layout

```
Cargo.toml         ← Rust workspace (4 crates)
README.md          ← this file
LICENSE            ← MIT
crates/
  cia-syntax/      ← lexer, LL(1) parser, typed AST (no deps)
  cia-verify/      ← SSA, type, #cap checks (deps: cia-syntax)
  cia-exec/        ← tree-walk interpreter + bytecode runner (deps: syntax, verify)
  cia-cli/         ← `cia` binary: check, test, fuzz, patch, fmt, fix, oracle
docs/
  FDD.md           ← Functional Design Document (canonical spec, ~1 900 lines)
  research/        ← research input log: what was adopted, what was rejected, and why
  cia-v5-spec.md   ← archived source specs
  cia-v2-spec.md
tests/
  golden/          ← 40 fixtures: 20 valid + 20 broken (acceptance tests)
  golden.rs        ← harness (activates when compiler exists)
  corpus.rs        ← benchmark corpus presence test
benches/corpus/   ← 5 tasks × 3 languages (CIA / Rust / Python)
```

## Building the compiler

Rust 1.100+ is required. The four-crate workspace builds with:

```sh
cargo check --workspace
```

On Android / Termux-derived environments the linker needs two extra search
paths for `libunwind`. See [.cargo/README.md](.cargo/README.md), or run:

```sh
RUSTFLAGS="-L $PREFIX/lib -L $PREFIX/aarch64-linux-android/lib" cargo build --workspace
```

**Current status:** `cargo check --workspace` and `cargo build --workspace`
both pass, and `cargo test --workspace` is green. `cia --version` prints
`cia 0.1.0`. The lexer, typed AST, diagnostic format and the verifier's
assignment-annotation pass (`TYPE_ANNOTATION_REQUIRED`, FDD §16.1.1) are
implemented and tested; the parser, the SSA/type/#cap passes proper, and the
interpreter are stubs. `cia check` on a golden
fixture currently emits parse errors because the fixtures use `# Expected:`
comment headers, which are not CIA syntax — CIA has no comment form other
than `#why` (§3.3). That mismatch is the next thing to fix when implementing
the parser: the fixture headers should live in a separate `.expected` file,
not in the dossier itself.

## Reading guide

Start at [`docs/FDD.md`](docs/FDD.md):

- **§0** — document map and reading guide
- **§3** — how to write a `.cia` file
- **§16** — grammar, opcode table, and worked examples (the language reference)
- **§22** — what to build first (validation plan)
- **§32** — compiler engineering constraints, for whoever writes the code
- **§33** — every external claim the spec leans on, and its verification status

All numbers (token counts, latencies, coverage thresholds) are **design hypotheses**, not measurements. The benchmark in §22 is the path to real numbers.
