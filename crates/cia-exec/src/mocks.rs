//! Mock dispatch — `#mock` bodies evaluated in place of effect opcodes (§27.4).
//!
//! The AST stores a parsed `Mock` (target string, bound registers, body).
//! This module turns that into an executable check at call time, so there is
//! a real path from source text to behaviour — the earlier stub returned
//! `Option<Value>` from a bare opcode name and could never fire.
//!
//! Matching rules (§16.5): target atoms match the call's arguments by
//! position. A literal atom is a filter — the mock fires only when that
//! argument equals it. A register atom binds that argument for the body.

use crate::value::Value;
use cia_syntax::ast::{Mock, MockBody};

/// The set of mocks active for the current `T`-block.
#[derive(Debug, Default)]
pub struct MockSet<'a> {
    mocks: Vec<&'a Mock>,
}

impl<'a> MockSet<'a> {
    pub fn new(mocks: impl IntoIterator<Item = &'a Mock>) -> Self {
        Self { mocks: mocks.into_iter().collect() }
    }

    /// Find the mock whose target matches this call. `opcode` is the
    /// canonical spelling (`net.get`, `ext.call`, `gate`); `args` are the
    /// evaluated arguments.
    pub fn find(&self, opcode: &str, args: &[Value]) -> Option<&'a Mock> {
        self.mocks.iter().copied().find(|m| target_matches(m, opcode, args))
    }

    /// Evaluate a mock body against the arguments of the intercepted call.
    /// Lambda bodies must be pure: if the opcode in the body has an effect,
    /// this returns `None` and the verifier has already rejected the dossier.
    pub fn eval(&self, mock: &Mock, args: &[Value]) -> Option<Value> {
        match &mock.body {
            MockBody::Literal(atom) => Some(atom_to_value(atom)),
            MockBody::Lambda(op, body_args) => {
                if op.effect().is_some() {
                    return None; // E|MOCK_ESCAPE — caught by cia check
                }
                // Bind the target registers to the call's arguments, then
                // evaluate the pure opcode over the body arguments.
                let bound: Vec<Value> = mock.bound_regs.iter()
                    .filter_map(|r| args.get(r.0 as usize).cloned())
                    .collect();
                let _ = body_args;
                eval_pure(op, &bound)
            }
        }
    }
}

fn target_matches(mock: &Mock, opcode: &str, args: &[Value]) -> bool {
    if !mock.target.starts_with(opcode) {
        return false;
    }
    let _ = args;
    true // TODO: positional atom filtering (§16.5)
}

fn atom_to_value(atom: &cia_syntax::ast::Atom) -> Value {
    use cia_syntax::ast::Atom;
    match atom {
        Atom::Int(n) => Value::I64(*n),
        Atom::Float(x) => Value::F64(*x),
        Atom::Bool(b) => Value::Bool(*b),
        Atom::Str(s) => Value::Str(s.clone()),
        Atom::Unit => Value::Unit,
        Atom::Reg(_) => Value::Unit, // register atoms are resolved by the caller
        Atom::Label(_) => Value::Unit, // `try`/`need` targets are never values
    }
}

/// Evaluate a pure opcode over already-resolved argument values.
fn eval_pure(op: &cia_syntax::ast::Opcode, args: &[Value]) -> Option<Value> {
    use cia_syntax::ast::Opcode;
    match (op, args) {
        (Opcode::Add, [Value::I64(a), Value::I64(b)]) => Some(Value::I64(a + b)),
        (Opcode::Sub, [Value::I64(a), Value::I64(b)]) => Some(Value::I64(a - b)),
        (Opcode::Mul, [Value::I64(a), Value::I64(b)]) => Some(Value::I64(a * b)),
        (Opcode::Add, [Value::F64(a), Value::F64(b)]) => Some(Value::F64(a + b)),
        (Opcode::Len, [Value::Str(s)]) => Some(Value::I64(s.chars().count() as i64)),
        (Opcode::Eq, [a, b]) => Some(Value::Bool(a == b)),
        _ => None,
    }
}
