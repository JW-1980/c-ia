//! Mock dispatch — `#mock` bodies evaluated in place of effect opcodes (§16.5).
//!
//! Matching rules: the target's first word is the opcode spelling
//! (`net.get`, `ext.call`, `gate`); any further literal atoms are filters the
//! harness may use later. A register atom in the target binds that argument for
//! the body, in order.
//!
//! ```text
//! #mock db.exec -> 1
//! #mock net.get "https://a.example/p1" -> page1
//! #mock ext.call calc_vat r13 r14 -> sub r13 16
//! ```

use crate::value::Value;
use cia_syntax::ast::{Atom, Mock, MockBody, Opcode};

/// The set of mocks active for the current `T`-block.
#[derive(Debug, Default)]
pub struct MockSet<'a> {
    mocks: Vec<&'a Mock>,
}

impl<'a> MockSet<'a> {
    pub fn new(mocks: impl IntoIterator<Item = &'a Mock>) -> Self {
        Self { mocks: mocks.into_iter().collect() }
    }

    pub fn is_empty(&self) -> bool {
        self.mocks.is_empty()
    }

    /// Find the mock whose opcode matches this call.
    pub fn find(&self, opcode: &str, args: &[Value]) -> Option<&'a Mock> {
        let first_str = args.iter().find_map(|a| match a {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        });
        let matching: Vec<&Mock> = self
            .mocks
            .iter()
            .copied()
            .filter(|m| target_opcode(&m.target) == opcode)
            .collect();
        if let Some(s) = first_str {
            if let Some(m) = matching.iter().find(|m| {
                target_filter(&m.target).map_or(false, |f| s.contains(&f) || f.contains(s))
            }) {
                return Some(m);
            }
        }
        matching
            .iter()
            .copied()
            .find(|m| target_filter(&m.target).is_none())
            .or_else(|| matching.first().copied())
    }

    /// Evaluate a mock body. Literal bodies are constant; lambda bodies are a
    /// pure opcode over the bound registers.
    pub fn eval(&self, mock: &Mock, args: &[Value]) -> Option<Value> {
        match &mock.body {
            MockBody::Literal(atom) => Some(atom_to_value(atom)),
            MockBody::Lambda(op, body_atoms) => {
                if op.effect().is_some() {
                    return None; // E|MOCK_ESCAPE is the verifier's job (§8.1)
                }
                let resolved: Vec<Value> = body_atoms
                    .iter()
                    .map(|a| match a {
                        Atom::Reg(r) => mock
                            .bound_regs
                            .iter()
                            .position(|b| b == r)
                            .and_then(|i| args.get(i).cloned())
                            .unwrap_or(Value::Unit),
                        other => atom_to_value(other),
                    })
                    .collect();
                eval_pure_op(op, &resolved)
            }
        }
    }
}

/// The opcode part of a mock target string.
fn target_opcode(target: &str) -> &str {
    target.split_whitespace().next().unwrap_or("")
}

fn target_filter(target: &str) -> Option<String> {
    let start = target.find('"')?;
    let rest = &target[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn atom_to_value(atom: &Atom) -> Value {
    match atom {
        Atom::Int(n) => Value::I64(*n),
        Atom::Float(x) => Value::F64(*x),
        Atom::Bool(b) => Value::Bool(*b),
        Atom::Str(s) => Value::Str(s.clone()),
        Atom::Unit => Value::Unit,
        Atom::Reg(_) => Value::Unit,
        Atom::Label(l) => Value::Str(l.clone()),
        Atom::Obj(fields) => Value::Map(
            fields
                .iter()
                .map(|(k, v)| (Value::Str(k.clone()), atom_to_value(v)))
                .collect(),
        ),
    }
}

/// Pure opcodes usable in a mock body. Deliberately small: a mock is a stub, not
/// a second language (§16.5).
pub fn eval_pure_op(op: &Opcode, args: &[Value]) -> Option<Value> {
    let i = |v: &Value| match v {
        Value::I64(n) => Some(*n),
        _ => None,
    };
    Some(match (op, args) {
        (Opcode::Add, [a, b]) => Value::I64(i(a)? + i(b)?),
        (Opcode::Sub, [a, b]) => Value::I64(i(a)? - i(b)?),
        (Opcode::Mul, [a, b]) => Value::I64(i(a)? * i(b)?),
        (Opcode::Div, [a, b]) if i(b)? != 0 => Value::I64(i(a)? / i(b)?),
        (Opcode::Eq, [a, b]) => Value::Bool(a == b),
        (Opcode::Ne, [a, b]) => Value::Bool(a != b),
        (Opcode::Lt, [a, b]) => Value::Bool(i(a)? < i(b)?),
        (Opcode::Le, [a, b]) => Value::Bool(i(a)? <= i(b)?),
        (Opcode::Gt, [a, b]) => Value::Bool(i(a)? > i(b)?),
        (Opcode::Ge, [a, b]) => Value::Bool(i(a)? >= i(b)?),
        (Opcode::Ok, [v]) => Value::ResOk(Box::new(v.clone())),
        (Opcode::Err, [v]) => Value::ResErr(Box::new(v.clone())),
        (Opcode::Some, [v]) => Value::OptSome(Box::new(v.clone())),
        (Opcode::None, _) => Value::OptNone,
        (Opcode::Len, [Value::Arr(v)]) => Value::I64(v.len() as i64),
        (Opcode::Len, [Value::Str(s)]) => Value::I64(s.chars().count() as i64),
        // `New` in a mock body: alternating field-name / value atoms.
        (Opcode::New(_), atoms) => {
            let mut fields = Vec::new();
            let mut idx = 0;
            while idx + 1 < atoms.len() {
                fields.push((atoms[idx].clone(), atoms[idx + 1].clone()));
                idx += 2;
            }
            Value::Map(fields)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cia_syntax::ast::{Mock, MockBody};
    use cia_syntax::span::Span;
    use cia_syntax::types::Reg;

    fn mock(target: &str, body: MockBody) -> Mock {
        Mock { target: target.into(), bound_regs: Vec::new(), body, span: Span::new(0, 0, 1, 1) }
    }

    #[test]
    fn literal_body_returns_its_value() {
        let m = mock("db.exec", MockBody::Literal(Atom::Int(1)));
        let set = MockSet::new([&m]);
        let found = set.find("db.exec", &[]).expect("match");
        assert_eq!(set.eval(found, &[]), Some(Value::I64(1)));
    }

    #[test]
    fn target_filters_by_opcode_not_by_prefix() {
        let m = mock("net.get", MockBody::Literal(Atom::Str("p".into())));
        let set = MockSet::new([&m]);
        assert!(set.find("net.get", &[]).is_some());
        assert!(set.find("net.post", &[]).is_none());
        assert!(set.find("net", &[]).is_none());
    }

    #[test]
    fn lambda_binds_registers_in_order() {
        // `#mock ext.call calc_vat r13 r14 -> sub r13 16`
        let mut m = mock(
            "ext.call",
            MockBody::Lambda(Opcode::Sub, vec![Atom::Reg(Reg(13)), Atom::Int(16)]),
        );
        m.bound_regs = vec![Reg(13), Reg(14)];
        let set = MockSet::new([&m]);
        let found = set.find("ext.call", &[]).expect("match");
        let out = set.eval(found, &[Value::I64(20), Value::I64(0)]);
        assert_eq!(out, Some(Value::I64(4)));
    }

    #[test]
    fn effectful_lambda_body_is_refused() {
        let m = mock("ext.call", MockBody::Lambda(Opcode::NetGet, vec![]));
        let set = MockSet::new([&m]);
        let found = set.find("ext.call", &[]).expect("match");
        assert_eq!(set.eval(found, &[]), None);
    }
}
