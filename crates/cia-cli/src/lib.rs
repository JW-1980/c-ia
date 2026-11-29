//! cia-cli — command-line interface for the CIA compiler toolchain.
//!
//! Commands (§27.5):
//!   cia check          — lex → parse → verify
//!   cia test           — check + tree-walk T-blocks + mocks
//!   cia test --mutate  — mutation testing on bytecode IR
//!   cia fuzz <secs>    — random valid dossier fuzzing
//!   cia patch <file> <patch> — apply .cia.patch
//!   cia fmt [--compact] — reformat / renumber registers
//!   cia fix <file>     — auto-fix common errors
//!   cia oracle run <oracles.cia> — acceptance oracle runner

pub mod cli;
pub mod commands;
