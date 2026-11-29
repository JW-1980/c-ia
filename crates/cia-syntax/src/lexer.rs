//! Single-pass lexer — produces a flat token stream (§27.2).

use crate::diag::{Diagnostic, Severity};
use crate::span::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Declarations
    Cap,
    Secret,
    Authority,
    Ext,
    Schema,
    Func,
    Test,
    Migration,
    Oracle,
    Mock,
    Why,
    Version,

    // Identifiers and literals
    Ident(String),
    Upper(String),
    Reg(u32),
    Label(String),
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),

    // Operators and delimiters
    Arrow,      // ->
    Colon,      // :
    Comma,      // ,
    LParen,     // (
    RParen,     // )
    LBracket,   // [
    RBracket,   // ]
    LBrace,     // {
    RBrace,     // }
    Lt,         // <
    Gt,         // >
    Eq,         // =
    Bang,       // !
    Hash,       // #
    At,         // @
    Dot,        // .
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Spanned<T> {
    pub token: T,
    pub span: Span,
}

pub fn lex(source: &str) -> Result<Vec<Spanned<Token>>, Vec<Diagnostic>> {
    // TODO: implement (§27.7 step 1)
    let _ = source;
    Ok(vec![])
}
