//! cia-verify — SSA checker, type checker, and capability verifier.
//!
//! Three passes over the typed AST, in order (§27.3):
//!   1. ssa.rs   — each register assigned exactly once
//!   2. types.rs  — opcode operand types, ret matches signature
//!   3. caps.rs   — effect opcodes ⊆ #cap, declared !effects are live

pub mod caps;
pub mod ssa;
pub mod types;
