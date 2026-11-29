# CIA — Coded Intelligence Artificielle / Artificial Intelligence Code

> **Status: design only. Nothing in this repository is implemented.**
> The canonical specification is [`docs/FDD.md`](docs/FDD.md). Read that file. This README explains how the repo is organized.

## What this is

CIA (`.cia`) is a programming language co-designed for LLM coding agents. Its design goals are token efficiency, zero-ambiguity grammar, flat SSA structure, and machine-readable diagnostics. Human readability is not a design criterion.

This repository contains only design documents — no compiler, runtime, or `cia` binary exists.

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
  FDD.md           ← Functional Design Document (canonical spec, ~1 600 lines)
  cia-v5-spec.md   ← archived source specs
  cia-v2-spec.md
tests/
  golden/          ← 40 fixtures: 20 valid + 20 broken (acceptance tests)
  golden.rs        ← harness (activates when compiler exists)
  corpus.rs        ← benchmark corpus presence test
benches/corpus/   ← 5 tasks × 3 languages (CIA / Rust / Python)
```

## Reading guide

Start at [`docs/FDD.md`](docs/FDD.md):

- **§0** — document map and reading guide
- **§3** — how to write a `.cia` file
- **§16** — grammar, opcode table, and worked examples (the language reference)
- **§22** — what to build first (validation plan)

All numbers (token counts, latencies, coverage thresholds) are **design hypotheses**, not measurements. The benchmark in §22 is the path to real numbers.
