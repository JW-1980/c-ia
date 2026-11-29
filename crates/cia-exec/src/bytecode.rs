//! Bytecode compiler and threaded dispatcher (§27.4).
//!
//! A thin lowering pass from typed AST to a flat instruction vector.
//! Exists so `cia test --mutate` can mutate IR, not source.

#[derive(Debug, Clone)]
pub enum Bytecode {
    Const(u8),
    Load(u32),
    Store(u32),
    Add,
    Sub,
    Mul,
    Jump(usize),
    BranchIf(usize),
    Ret,
}

pub fn compile(_file: &cia_syntax::ast::File) -> Vec<Bytecode> {
    // TODO: implement (§27.7 step 4)
    vec![]
}
