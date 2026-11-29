//! Bytecode compiler and threaded dispatcher (§27.4).
//!
//! A thin lowering pass from typed AST to a flat instruction vector. Exists
//! so `cia test --mutate` can mutate IR, not source. Every opcode in §16.2
//! has a bytecode form; `Try`/`Need` lower to an explicit conditional jump
//! so the mutator can invert them (§8.2 arithmetic-identity and ?-bypass).

use crate::value::Value;
use cia_syntax::ast::File;

#[derive(Debug, Clone)]
pub enum Instr {
    // Data movement
    Const(Value),
    Load(u32),
    Store(u32),
    Move(u32),

    // Pure compute
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Le, Gt, Ge,
    And, Or, Xor, Not,
    CastI64, CastF64, CastStr,

    // Constructors
    Ok, Err, Some, None,
    ArrNew, ArrPush, ArrGet,
    MapNew, MapGet, MapSet,
    Field(u16),            // schema field index, resolved at compile time
    Len,
    Validate(u16),         // validation rule id

    // Control flow
    Jump(usize),
    BranchIf(usize, usize),
    Call(usize),           // function index
    ExtCall(u16),          // #ext declaration index
    Spawn(usize),
    Join,
    Try { ok: usize, err: usize },
    Need { some: usize, none: usize },
    Ret,
    Trap(u16),             // message id

    // Privileged — one per effect surface (§27.4)
    NetGet, NetPost, NetReq,
    FsRead, FsWrite, FsList, FsExists, FsReadStream,
    DbQuery, DbExec,
    SysSecret, SysEnv, SysTime, SysExit,
    LlmCall, LlmCallStream,
    Gate, Ask, Emit,

    // Test-only (legal only inside T-blocks)
    AssertEq, AssertNe, AssertLt, AssertGt,

    // Security types
    AuthMint,
    Taint,
    Untaint,
}

/// A compiled function: flat instruction list plus a label→pc table.
#[derive(Debug)]
pub struct CompiledFn {
    pub name: String,
    pub instrs: Vec<Instr>,
    pub labels: std::collections::HashMap<String, usize>,
}

pub fn compile(_file: &File) -> Vec<CompiledFn> {
    // TODO: implement (§27.7 step 4) — lower each Function::blocks to Instr
    vec![]
}

/// Apply a mutation class to the IR (§8.2). The mutator works on bytecode,
/// never on source, so the source stays byte-stable for the prompt cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mutant {
    BranchInvert,
    ArithmeticIdentity,
    TryBypass,
    RetArgDelete,
}

pub fn mutate(_fns: &mut [CompiledFn], _class: Mutant) {
    // TODO: implement (§27.7 step 4)
}
