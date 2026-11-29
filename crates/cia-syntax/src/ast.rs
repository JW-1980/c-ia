//! Typed AST — flat instruction list per function, no nested scopes (§27.2).

use crate::span::Span;
use crate::types::{BlockId, Reg};

#[derive(Debug, Clone)]
pub struct File {
    pub caps: Vec<String>,
    pub schemas: Vec<Schema>,
    pub functions: Vec<Function>,
    pub tests: Vec<TestBlock>,
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub name: String,
    pub fields: Vec<(String, Type)>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<(Reg, Type)>,
    pub ret: Type,
    pub effects: Vec<String>,
    pub why: Option<String>,
    pub blocks: Vec<Block>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub label: String,
    pub params: Vec<(Reg, Type)>,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Instruction {
    pub target: Option<Reg>,
    pub ty: Type,
    pub op: Opcode,
    pub args: Vec<Atom>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Terminator {
    Ret(Option<Atom>),
    Jmp(BlockId, Vec<Atom>),
    Br(Atom, BlockId, Vec<Atom>, BlockId, Vec<Atom>),
    Trap(String),
}

#[derive(Debug, Clone)]
pub enum Opcode {
    Add, Sub, Mul, Div, Mod,
    Eq, Ne, Lt, Le, Gt, Ge,
    Try, Need,
    Call(String),
    ExtCall(String),
    Spawn(String),
    Join,
    NetGet, NetPost,
    FsRead, FsWrite,
    JsonParse, JsonDump,
    AssertEq,
    Custom(String),
}

#[derive(Debug, Clone)]
pub enum Atom {
    Reg(Reg),
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Unit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    I64, F64, Bool, Str, Bytes, Unit,
    Arr(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Opt(Box<Type>),
    Res(Box<Type>, Box<Type>),
    Task(Box<Type>),
    Tainted(Box<Type>),
    Secret(Box<Type>),
    Auth(String),
    Schema(String),
}

#[derive(Debug, Clone)]
pub struct TestBlock {
    pub name: String,
    pub flags: Vec<String>,
    pub mocks: Vec<Mock>,
    pub blocks: Vec<Block>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Mock {
    pub target: String,
    pub body: String,
    pub span: Span,
}
