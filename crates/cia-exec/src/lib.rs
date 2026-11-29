//! cia-exec — tree-walk interpreter and bytecode runner for CIA dossiers.
//!
//! Two backends behind one interface (§27.4):
//!   - Tree-walk: recursive eval over typed AST (dev / cia check)
//!   - Bytecode:  flat IR lowering + threaded dispatch (mutations)
//!
//! WASI 0.3 runtime bindings for v0.1 effects:
//!   !net  → wasi:http/types
//!   !fs   → wasi:filesystem preopens
//!   !db   → #ext wasm (SQLite Wasm module)
//!   !env  → wasi:cli/env
//!   !llm  → #ext wasm (LLM client module)

pub mod bytecode;
pub mod interpreter;
pub mod json;
pub mod mocks;
pub mod runtime;
pub mod value;
