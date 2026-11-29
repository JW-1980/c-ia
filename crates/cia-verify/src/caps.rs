//! Capability pass — effect opcodes ⊆ #cap, declared !effects are live (§27.3).

use cia_syntax::ast::File;
use cia_syntax::diag::Diagnostic;

pub fn check(file: &File) -> Vec<Diagnostic> {
    // TODO: implement (§27.7 step 2)
    let _ = file;
    vec![]
}
