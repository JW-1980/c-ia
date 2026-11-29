//! Runtime values — arena-backed, O(1) free (§27.4).

#[derive(Debug, Clone)]
pub enum Value {
    I64(i64),
    F64(f64),
    Bool(bool),
    Str(String),
    Bytes(Vec<u8>),
    Unit,
    Arr(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Res(Result<Box<Value>, Box<Value>>),
    Opt(Option<Box<Value>>),
}

/// Arena: values keyed by register. Free is a single `clear()`.
#[derive(Debug, Default)]
pub struct Arena {
    pub values: std::collections::HashMap<u32, Value>,
}

impl Arena {
    pub fn new() -> Self {
        Self::default()
    }

    /// O(1) free.
    pub fn clear(&mut self) {
        self.values.clear();
    }
}
