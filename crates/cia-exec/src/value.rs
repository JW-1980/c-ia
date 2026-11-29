//! Runtime values — arena-backed, O(1) free (§27.4).
//!
//! `Res` is parameterised by two distinct boxed types at the value level:
//! an `Ok` payload and an `Err` payload. Keeping them separate means a
//! `res<i64,str>` can never be mistaken for a `res<i64,bool>` at runtime,
//! which matters for `try` unwrapping and for mock body type checks.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    I64(i64),
    F64(f64),
    Bool(bool),
    Str(String),
    Bytes(Vec<u8>),
    Unit,
    Arr(Vec<Value>),
    /// Insertion-ordered map (§28.3) — iteration order is deterministic.
    Map(Vec<(Value, Value)>),
    /// `Ok(Box<Value>)` and `Err(Box<Value>)` are distinct variants, so the
    /// two sides of a `res<T,E>` are never conflated.
    ResOk(Box<Value>),
    ResErr(Box<Value>),
    OptSome(Box<Value>),
    OptNone,
    Tainted(Box<Value>),
    Secret(Box<Value>),
    Auth { role: String, user: String },
    /// Handle to an in-flight `spawn` (§16.2).
    Task(u32),
    /// Stream handle; valid only within the function that created it (§26.3).
    Stream(u32),
    Chunk { value: Box<Value>, done: bool },
}

impl Value {
    pub fn is_res(&self) -> bool {
        matches!(self, Value::ResOk(_) | Value::ResErr(_))
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self { Value::I64(n) => Some(*n), _ => None }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self { Value::Str(s) => Some(s), _ => None }
    }
}

/// Arena: values keyed by register. Free is a single `clear()`.
#[derive(Debug, Default)]
pub struct Arena {
    pub values: HashMap<u32, Value>,
}

impl Arena {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, reg: u32) -> Option<&Value> {
        self.values.get(&reg)
    }

    pub fn set(&mut self, reg: u32, value: Value) {
        self.values.insert(reg, value);
    }

    /// O(1) free.
    pub fn clear(&mut self) {
        self.values.clear();
    }
}
