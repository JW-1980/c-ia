//! Typed AST — flat instruction list per function, no nested scopes (§27.2).
//!
//! Mirrors the FDD §16.1 grammar one-to-one. Program order is canonical:
//! `#cap` → `#secret` → `#authority` → `#ext` → `#schema` → `F` → `M` → `T` → `O`.

use crate::span::Span;
use crate::types::{BlockId, Reg};

/// A parsed `.cia` dossier. Every declaration kind from §16.1 is represented;
/// nothing is silently dropped.
#[derive(Debug, Clone)]
pub struct File {
    pub caps: Vec<Cap>,
    pub secrets: Vec<SecretDecl>,
    pub authorities: Vec<AuthorityDecl>,
    pub exts: Vec<ExtDecl>,
    pub schemas: Vec<Schema>,
    pub functions: Vec<Function>,
    pub migrations: Vec<Migration>,
    pub tests: Vec<TestBlock>,
    pub oracles: Vec<Oracle>,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Declarations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Cap {
    pub name: String,
    pub args: Vec<CapArg>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum CapArg {
    /// `"api.example.com"` — plain string argument
    Plain(String),
    /// `secret="API_KEY"` — named argument
    Named { key: String, value: String },
}

#[derive(Debug, Clone)]
pub struct SecretDecl {
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct AuthorityDecl {
    /// The function allowed to mint; `#authority verify_session mints PayoutApprover`
    pub function: String,
    pub role: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ExtDecl {
    pub kind: ExtKind,
    pub name: String,
    pub params: Vec<(Reg, Type)>,
    pub ret: Type,
    pub effects: Vec<String>,
    pub target: String,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtKind {
    Wasm,
    C,
    Ipc,
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub name: String,
    pub persist: bool,
    pub fields: Vec<(String, Type)>,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Functions and blocks
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<(Reg, Type)>,
    pub ret: Type,
    pub effects: Vec<String>,
    /// `#why "..."` on the line immediately before `F` (§3.3). ≤120 chars.
    pub why: Option<Why>,
    pub blocks: Vec<Block>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub label: String,
    /// `@loop(r8:i64, r9:i64)` — typed block parameters (SSA loop-carried values)
    pub params: Vec<(Reg, Type)>,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
    /// `decreases <op>` on a block header — the termination measure (§30.6).
    /// None means no measure was declared, which v0.2 rejects on a back edge.
    pub decreases: Option<(Opcode, Vec<Atom>)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Instruction {
    /// `Some(reg)` for `rN:T = ...`, `None` for `_:T = ...`
    pub target: Option<Reg>,
    /// The assignment's declared type.
    ///
    /// Syntactically optional since the v0.1 grammar (FDD §16.1.1), because the
    /// later `--infer` A/B mode must parse the same dossiers (FDD §22.6).
    /// Semantically **required** in v0.1: `cia-verify` rejects `None` with
    /// `E|TYPE_ANNOTATION_REQUIRED`. The parser never infers a type — a silent
    /// default there would hide exactly the error the annotation exists to catch.
    pub ty: Option<Type>,
    pub op: Opcode,
    pub args: Vec<Atom>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Ret(Option<Atom>),
    Jmp(JumpTarget),
    Br(Atom, JumpTarget, JumpTarget),
    Trap(String),
}

/// A jump target with its optional arguments: `@loop(r19, r18)`
#[derive(Debug, Clone)]
pub struct JumpTarget {
    pub label: String,
    pub args: Vec<Atom>,
}

// ---------------------------------------------------------------------------
// Opcodes — full FDD §16.2 surface
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Opcode {
    // Pure compute (§16.2 "Pure Compute, Logic & Conversion")
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Le, Gt, Ge,
    And, Or, Xor, Not,
    CastI64, CastF64, CastStr,
    Ok, Err, Some, None,
    Validate,
    AuthMint,
    Len,
    ArrNew, ArrPush, ArrGet,
    MapNew, MapGet, MapSet,
    Field(String),
    /// `new SchemaName { f: atom, ... }` — struct construction (§16.2).
    New(String),
    JsonParse(String),   // arg = schema name
    JsonDump,
    JsonQuery,
    StrFmt, StrSplit, StrMatch,

    // Control flow & interop
    Try, Need,
    Call(String),
    ExtCall(String),
    Spawn(String),
    Join,
    Move,

    // Privileged (require #cap and !effect)
    NetGet, NetPost, NetReq,
    FsRead, FsWrite, FsList, FsExists,
    DbQuery, DbExec,
    SysSecret, SysEnv, SysTime, SysExit,
    /// `sys.sleep <ms>` — bounded sleep inside a retry loop (§16.2, §30.6).
    SysSleep,
    LlmCall,
    Gate, Ask, Emit,

    // GUI (cia preview)
    UiBox, UiText, UiInput, UiBtn, UiBind,

    // Test-only (legal only inside T-blocks)
    AssertEq, AssertNe, AssertLt, AssertGt,

    // Parser-only: an opcode the grammar does not define. Always accompanied
    // by `E|UNKNOWN_OPCODE`, so no pass downstream can mistake it for real.
    Unknown(String),
}

impl Opcode {
    /// Canonical source spelling, used by `cia fmt` and diagnostics.
    pub fn as_str(&self) -> &'static str {
        match self {
            Opcode::Add => "add", Opcode::Sub => "sub", Opcode::Mul => "mul",
            Opcode::Div => "div", Opcode::Mod => "mod",
            Opcode::Eq => "eq", Opcode::Ne => "ne", Opcode::Lt => "lt",
            Opcode::Le => "le", Opcode::Gt => "gt", Opcode::Ge => "ge",
            Opcode::And => "and", Opcode::Or => "or", Opcode::Xor => "xor", Opcode::Not => "not",
            Opcode::CastI64 => "cast.i64", Opcode::CastF64 => "cast.f64", Opcode::CastStr => "cast.str",
            Opcode::Ok => "ok", Opcode::Err => "err", Opcode::Some => "some", Opcode::None => "none",
            Opcode::Validate => "validate", Opcode::AuthMint => "auth.mint",
            Opcode::Len => "len",
            Opcode::ArrNew => "arr.new", Opcode::ArrPush => "arr.push", Opcode::ArrGet => "arr.get",
            Opcode::MapNew => "map.new", Opcode::MapGet => "map.get", Opcode::MapSet => "map.set",
            Opcode::Field(_) => "field",
            Opcode::New(_) => "new",
            Opcode::JsonParse(_) => "json.parse", Opcode::JsonDump => "json.dump", Opcode::JsonQuery => "json.query",
            Opcode::StrFmt => "str.fmt", Opcode::StrSplit => "str.split", Opcode::StrMatch => "str.match",
            Opcode::Try => "try", Opcode::Need => "need",
            Opcode::Call(_) => "call", Opcode::ExtCall(_) => "ext.call", Opcode::Spawn(_) => "spawn", Opcode::Join => "join",
            Opcode::Move => "move",
            Opcode::NetGet => "net.get", Opcode::NetPost => "net.post", Opcode::NetReq => "net.req",
            Opcode::FsRead => "fs.read", Opcode::FsWrite => "fs.write", Opcode::FsList => "fs.list", Opcode::FsExists => "fs.exists",
            Opcode::DbQuery => "db.query", Opcode::DbExec => "db.exec",
            Opcode::SysSecret => "sys.secret",
            Opcode::SysSleep => "sys.sleep", Opcode::SysEnv => "sys.env", Opcode::SysTime => "sys.time", Opcode::SysExit => "sys.exit",
            Opcode::LlmCall => "llm.call",
            Opcode::Gate => "gate", Opcode::Ask => "ask", Opcode::Emit => "emit",
            Opcode::UiBox => "ui.box", Opcode::UiText => "ui.text", Opcode::UiInput => "ui.input",
            Opcode::UiBtn => "ui.btn", Opcode::UiBind => "ui.bind",
            Opcode::AssertEq => "assert.eq", Opcode::AssertNe => "assert.ne",
            Opcode::AssertLt => "assert.lt", Opcode::AssertGt => "assert.gt",
            Opcode::Unknown(_) => "?",
        }
    }

    /// The `!effect` this opcode requires, if any (§7.1 Layer 3).
    pub fn effect(&self) -> Option<&'static str> {
        match self {
            Opcode::NetGet | Opcode::NetPost | Opcode::NetReq => Some("net"),
            Opcode::FsRead | Opcode::FsWrite | Opcode::FsList | Opcode::FsExists => Some("fs"),
            Opcode::DbQuery | Opcode::DbExec => Some("db"),
            Opcode::SysSecret | Opcode::SysEnv | Opcode::SysTime | Opcode::SysExit => Some("env"),
            Opcode::SysSleep => Some("sys"),
            Opcode::LlmCall => Some("llm"),
            Opcode::Gate | Opcode::Ask | Opcode::Emit => Some("sup"),
            Opcode::ExtCall(_) => Some("wasm"), // refined by verifier using the #ext decl
            _ => None,
        }
    }

    /// Opcodes that may only appear inside `T`-blocks (§8.1 mock isolation).
    pub fn is_test_only(&self) -> bool {
        matches!(self, Opcode::AssertEq | Opcode::AssertNe | Opcode::AssertLt | Opcode::AssertGt)
    }
}

// ---------------------------------------------------------------------------
// Atoms, types, why
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Reg(Reg),
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Unit,
    /// A bare label used as an argument: the target of `try` / `need` (§16.2).
    /// Terminators carry their own `JumpTarget`; this exists because those two
    /// opcodes name a label in argument position.
    Label(String),
    /// A literal record: `Rate { tier: "partner", pct: 10 }`. Needed so a
    /// `#mock` can return structured data (§16.5); it is not a general
    /// expression — nesting is limited to atoms.
    Obj(Vec<(String, Atom)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    I64, F64, Bool, Str, Bytes, Unit,
    Arr(Box<Type>),
    Stream(Box<Type>),
    Chunk(Box<Type>),
    Future(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Opt(Box<Type>),
    Res(Box<Type>, Box<Type>),
    Task(Box<Type>),
    Tainted(Box<Type>),
    Secret(Box<Type>),
    Auth(String),
    Ctx,
    Obj,
    Schema(String),
}

/// `#why "..."` — the single allowed annotation (§3.3). ≤120 chars, `F`/`T` only.
#[derive(Debug, Clone)]
pub struct Why {
    pub text: String,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Migrations, tests, oracles
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Migration {
    pub name: String,
    pub from: i64,
    pub to: i64,
    pub up: Vec<Block>,
    pub down: Vec<Block>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TestBlock {
    pub name: String,
    /// `#sec`, `#expect_fail`, `#no_mutate`
    pub flags: Vec<String>,
    pub why: Option<Why>,
    pub mocks: Vec<Mock>,
    pub blocks: Vec<Block>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Mock {
    /// `#mock <target> -> <body>` — target is the opcode spelling plus filter atoms
    pub target: String,
    /// Registers bound for a lambda body: `#mock ext.call calc_vat r13 r14 -> sub r13 16`
    pub bound_regs: Vec<Reg>,
    pub body: MockBody,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum MockBody {
    Literal(Atom),
    /// Pure expression over the bound registers (must not call effects)
    Lambda(Opcode, Vec<Atom>),
}

/// Supervisor acceptance oracle — lives in `oracles.cia`, read-only (§24).
#[derive(Debug, Clone)]
pub struct Oracle {
    pub name: String,
    /// `#sec`
    pub flags: Vec<String>,
    pub desc: Option<String>,
    pub rows: Vec<OracleRow>,
    pub invariants: Vec<String>,
    pub cap_ceiling: Vec<String>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum OracleRow {
    In(Vec<(String, Atom)>),
    Out(Atom),
    Err(String),
}

impl File {
    /// Iterate every block in the file — functions, migrations, tests.
    pub fn all_blocks(&self) -> impl Iterator<Item = &Block> {
        self.functions.iter()
            .flat_map(|f| f.blocks.iter())
            .chain(self.migrations.iter().flat_map(|m| m.up.iter().chain(m.down.iter())))
            .chain(self.tests.iter().flat_map(|t| t.blocks.iter()))
    }
}

impl BlockId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
