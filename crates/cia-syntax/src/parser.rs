//! Recursive-descent LL(1) parser — one token of lookahead (§27.2).

use crate::ast::File;
use crate::diag::Diagnostic;
use crate::lexer::{self, Spanned, Token};

pub fn parse(source: &str) -> Result<File, Vec<Diagnostic>> {
    // TODO: implement (§27.7 step 1)
    let _ = (source,);
    let _: Vec<Spanned<Token>> = lexer::lex(source)?;
    Ok(File {
        caps: vec![],
        schemas: vec![],
        functions: vec![],
        tests: vec![],
    })
}
