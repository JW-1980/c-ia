# CIA — Coded Intelligence Artificielle / Artificial Intelligence Code

> **Status: design only. Nothing in this repository is implemented.**
> The canonical specification is [`docs/FDD.md`](docs/FDD.md). Read that file. This README explains how the repo is organized.

## What this is

CIA (`.cia`) is a programming language co-designed for LLM coding agents. Its design goals are token efficiency, zero-ambiguity grammar, flat SSA structure, and machine-readable diagnostics. Human readability is not a design criterion.

This repository contains only design documents — no compiler, runtime, or `cia` binary exists.

## Repository layout

```
README.md          ← this file
LICENSE            ← MIT
docs/FDD.md        ← Functional Design Document (canonical spec, ~1 000 lines)
docs/cia-v5-spec.md← v5 source spec (archived; superseded by FDD.md)
docs/cia-v2-spec.md← v2 source spec (archived; historical reference)
```

## Reading guide

Start at [`docs/FDD.md`](docs/FDD.md):

- **§0** — document map and reading guide
- **§3** — how to write a `.cia` file
- **§16** — grammar, opcode table, and worked examples (the language reference)
- **§22** — what to build first (validation plan)

All numbers (token counts, latencies, coverage thresholds) are **design hypotheses**, not measurements. The benchmark in §22 is the path to real numbers.
