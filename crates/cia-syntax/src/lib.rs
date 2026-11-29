//! cia-syntax — lexer, LL(1) parser, and typed AST for the CIA language.
//!
//! Dependency direction: none (stdlib only).
//!
//! Implementation order (§27.7):
//!   1. lexer.rs   — single-pass tokenizer, flat token stream
//!   2. ast.rs     — typed AST nodes (Instruction, Function, File)
//!   3. parser.rs  — recursive-descent LL(1) parser
//!   4. diag.rs    — diagnostic emission (SRC|VERSION|SEVERITY|CODE|LINE|detail=...)
//!   5. span.rs    — source location tracking (byte offsets, line numbers)

pub mod ast;
pub mod diag;
pub mod lexer;
pub mod parser;
pub mod span;
pub mod types;
