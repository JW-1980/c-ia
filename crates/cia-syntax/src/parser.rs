//! Recursive-descent LL(1) parser — one token of lookahead (§27.2).
//!
//! Mirrors the FDD §16.1 grammar. Produces a `File` that represents every
//! declaration kind; nothing is silently dropped. Error recovery: on an
//! unexpected token, skip to the next `F`/`T`/`O`/`M` declaration boundary
//! and resume, so the agent sees every parse error in one pass.

use crate::ast::File;
use crate::diag::Diagnostic;
use crate::lexer::{self, Spanned, Token};

/// Parse a source string. Returns the typed AST, or every diagnostic found.
pub fn parse(source: &str) -> Result<File, Vec<Diagnostic>> {
    let tokens: Vec<Spanned<Token>> = lexer::lex(source)?;
    let _ = tokens;
    // TODO: implement (§27.7 step 1) — build File from token stream
    Ok(File {
        caps: vec![],
        secrets: vec![],
        authorities: vec![],
        exts: vec![],
        schemas: vec![],
        functions: vec![],
        migrations: vec![],
        tests: vec![],
        oracles: vec![],
        span: crate::span::Span::new(0, source.len() as u32, 1, 1),
    })
}
