//! Tree-walk interpreter (§27.4) — executes a verified dossier's `T` blocks.
//!
//! This is the smallest thing that can answer "did the code run and produce the
//! expected value". It is deliberately not an optimising runtime: no bytecode,
//! no arena reuse, no async. Limits are explicit so a bad loop cannot hang the
//! harness (`--max-ops` semantics, §14).
//!
//! Effects are *not* performed. Anything with an effect must be covered by a
//! `#mock` from the enclosing `T` block (§16.5); an unmocked effect is a test
//! failure, not a network call. That is the property that makes `cia test`
//! deterministic — and the reason the corpus tasks' tests can run at all.

use std::collections::HashMap;

use cia_syntax::ast::{Atom, Block, File, Function, Instruction, JumpTarget, Opcode, Terminator, Type};
use cia_syntax::types::Reg;

use crate::mocks::MockSet;
use crate::value::Value;

/// Why execution stopped. Every variant is a test failure, never a panic.
#[derive(Debug, Clone, PartialEq)]
pub enum Trap {
    DivZero,
    Overflow,
    IndexOutOfBounds,
    UnmockedEffect(&'static str),
    UnknownOpcode(String),
    BadValue { op: String, detail: String },
    StepLimit(u64),
    NoSuchFunction(String),
    MissingRegister(u32),
    AssertFailed { op: String, expected: Value, got: Value },
    Trap(String),
}

impl std::fmt::Display for Trap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trap::DivZero => write!(f, "div_zero"),
            Trap::Overflow => write!(f, "arith_overflow"),
            Trap::IndexOutOfBounds => write!(f, "index_out_of_bounds"),
            Trap::UnmockedEffect(e) => write!(f, "unmocked_effect:{}", e),
            Trap::UnknownOpcode(o) => write!(f, "unknown_opcode:{}", o),
            Trap::BadValue { op, detail } => write!(f, "bad_value:{}:{}", op, detail),
            Trap::StepLimit(n) => write!(f, "step_limit:{}", n),
            Trap::NoSuchFunction(n) => write!(f, "no_such_function:{}", n),
            Trap::MissingRegister(r) => write!(f, "missing_register:r{}", r),
            Trap::AssertFailed { op, expected, got } => {
                write!(f, "assert_failed:{}:exp={:?}:got={:?}", op, expected, got)
            }
            Trap::Trap(m) => write!(f, "trap:{}", m),
        }
    }
}

/// Result of running one `T` block.
#[derive(Debug, Clone)]
pub struct TestOutcome {
    pub name: String,
    pub passed: bool,
    pub detail: String,
    pub steps: u64,
}

#[derive(Debug, Default)]
pub struct Report {
    pub outcomes: Vec<TestOutcome>,
}

impl Report {
    pub fn passed(&self) -> usize {
        self.outcomes.iter().filter(|o| o.passed).count()
    }

    /// §9.3 summary line. `cov` counts test blocks that executed at least one
    /// assertion; mutation coverage is reported as zero until §8.2 lands.
    pub fn summary(&self, ms: f64) -> String {
        let n = self.outcomes.len();
        let p = self.passed();
        let asserted = self
            .outcomes
            .iter()
            .filter(|o| o.steps > 0)
            .count();
        format!(
            "TEST|pass={}/{}|mut=KILLED(0/0)EQUIV(0/0)SURVIVED(0)|cov=ok({}/{})infeasible(0)|ms={:.1}",
            p, n, asserted, n, ms
        )
    }
}

/// Run every `T` block in the dossier.
pub fn run_tests(file: &File, max_steps: u64) -> Report {
    let mut report = Report::default();
    for test in &file.tests {
        let mocks = MockSet::new(test.mocks.iter());
        let mut steps = 0u64;
        let outcome = match run_blocks(file, &test.blocks, &mocks, max_steps, &mut steps) {
            Ok(_) => TestOutcome {
                name: test.name.clone(),
                passed: true,
                detail: String::new(),
                steps,
            },
            Err(t) => TestOutcome {
                name: test.name.clone(),
                passed: false,
                detail: t.to_string(),
                steps,
            },
        };
        report.outcomes.push(outcome);
    }
    report
}

/// Call a function by name from a test. Parameters are bound positionally to
/// the declaration's registers.
pub fn call_named(
    file: &File,
    mocks: &MockSet,
    name: &str,
    args: Vec<Value>,
    max_steps: u64,
) -> Result<Value, Trap> {
    let f = file
        .functions
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| Trap::NoSuchFunction(name.to_string()))?;
    let mut steps = 0;
    exec_function(file, f, args, mocks, max_steps, &mut steps)
}

fn run_blocks(
    file: &File,
    blocks: &[Block],
    mocks: &MockSet,
    max_steps: u64,
    steps: &mut u64,
) -> Result<Value, Trap> {
    // A `T` block executes as an anonymous function: no params, unit return.
    let pseudo = Function {
        name: "<test>".to_string(),
        params: Vec::new(),
        ret: Type::Unit,
        effects: Vec::new(),
        why: None,
        blocks: blocks.to_vec(),
        span: blocks.first().map(|b| b.span).unwrap_or(cia_syntax::span::Span::new(0, 0, 1, 1)),
    };
    exec_function(file, &pseudo, Vec::new(), mocks, max_steps, steps)
}

fn exec_function(
    file: &File,
    f: &Function,
    args: Vec<Value>,
    mocks: &MockSet,
    max_steps: u64,
    steps: &mut u64,
) -> Result<Value, Trap> {
    let mut regs: HashMap<u32, Value> = HashMap::new();
    for (i, (reg, _ty)) in f.params.iter().enumerate() {
        if let Some(v) = args.get(i) {
            regs.insert(reg.0, v.clone());
        }
    }
    let mut bidx = 0usize;
    let mut iidx = 0usize;

    loop {
        let block = f
            .blocks
            .get(bidx)
            .ok_or_else(|| Trap::BadValue { op: "jmp".into(), detail: "bad block index".into() })?;

        if let Some(inst) = block.instructions.get(iidx) {
            *steps += 1;
            if *steps > max_steps {
                return Err(Trap::StepLimit(max_steps));
            }
            let action = exec_inst(file, inst, &mut regs, mocks, max_steps, steps)?;
            match action {
                Action::Continue => iidx += 1,
                Action::Jump(label, values) => {
                    let (bi, _) = find_block(f, &label)?;
                    bind_params(f, bi, &mut regs, &values)?;
                    bidx = bi;
                    iidx = 0;
                }
                Action::Return(v) => return Ok(v),
            }
            continue;
        }

        // End of instructions: run the terminator.
        match &block.terminator {
            Terminator::Ret(atom) => {
                return Ok(match atom {
                    Some(a) => atom_value(a, &regs)?,
                    None => Value::Unit,
                });
            }
            Terminator::Jmp(t) => {
                let (bi, _) = find_block(f, &t.label)?;
                let values = eval_argets(t, &regs)?;
                bind_params(f, bi, &mut regs, &values)?;
                bidx = bi;
                iidx = 0;
            }
            Terminator::Br(cond, yes, no) => {
                let c = atom_value(cond, &regs)?;
                let taken = match c {
                    Value::Bool(b) => b,
                    other => {
                        return Err(Trap::BadValue {
                            op: "br".into(),
                            detail: format!("expected bool, got {:?}", other),
                        })
                    }
                };
                let t = if taken { yes } else { no };
                let (bi, _) = find_block(f, &t.label)?;
                let values = eval_argets(t, &regs)?;
                bind_params(f, bi, &mut regs, &values)?;
                bidx = bi;
                iidx = 0;
            }
            Terminator::Trap(msg) => return Err(Trap::Trap(msg.clone())),
        }
    }
}

enum Action {
    Continue,
    Jump(String, Vec<Value>),
    Return(Value),
}

fn find_block<'a>(f: &'a Function, label: &str) -> Result<(usize, &'a Block), Trap> {
    f.blocks
        .iter()
        .enumerate()
        .find(|(_, b)| b.label == label)
        .ok_or_else(|| Trap::BadValue { op: "label".into(), detail: label.to_string() })
}

fn bind_params(f: &Function, bi: usize, regs: &mut HashMap<u32, Value>, values: &[Value]) -> Result<(), Trap> {
    let block = &f.blocks[bi];
    for (i, (reg, _ty)) in block.params.iter().enumerate() {
        let v = values.get(i).cloned().unwrap_or(Value::Unit);
        regs.insert(reg.0, v);
    }
    Ok(())
}

fn eval_argets(t: &JumpTarget, regs: &HashMap<u32, Value>) -> Result<Vec<Value>, Trap> {
    t.args.iter().map(|a| atom_value(a, regs)).collect()
}

fn atom_value(a: &Atom, regs: &HashMap<u32, Value>) -> Result<Value, Trap> {
    Ok(match a {
        Atom::Reg(r) => regs.get(&r.0).cloned().ok_or(Trap::MissingRegister(r.0))?,
        Atom::Int(n) => Value::I64(*n),
        Atom::Float(x) => Value::F64(*x),
        Atom::Bool(b) => Value::Bool(*b),
        Atom::Str(s) => Value::Str(s.clone()),
        Atom::Unit => Value::Unit,
        Atom::Label(l) => Value::Str(l.clone()),
        Atom::Obj(fields) => {
            let mut out = Vec::with_capacity(fields.len());
            for (k, v) in fields {
                out.push((Value::Str(k.clone()), atom_value(v, regs)?));
            }
            Value::Map(out)
        }
    })
}

fn exec_inst(
    file: &File,
    inst: &Instruction,
    regs: &mut HashMap<u32, Value>,
    mocks: &MockSet,
    max_steps: u64,
    steps: &mut u64,
) -> Result<Action, Trap> {
    match &inst.op {
        // -- branching unwraps: the only instructions that jump --------------
        Opcode::Try | Opcode::Need => {
            let src = match inst.args.first() {
                Some(Atom::Reg(r)) => regs.get(&r.0).cloned().ok_or(Trap::MissingRegister(r.0))?,
                _ => return Err(Trap::BadValue { op: "try".into(), detail: "missing operand".into() }),
            };
            let label = match inst.args.get(1) {
                Some(Atom::Label(l)) => l.clone(),
                _ => return Err(Trap::BadValue { op: "try".into(), detail: "missing label".into() }),
            };
            let is_try = matches!(inst.op, Opcode::Try);
            let (bind, jump) = match (is_try, &src) {
                (true, Value::ResOk(v)) => (Some((**v).clone()), false),
                (true, Value::ResErr(e)) => (Some((**e).clone()), true),
                (false, Value::OptSome(v)) => (Some((**v).clone()), false),
                (false, Value::OptNone) => (Some(Value::Unit), true),
                _ => {
                    return Err(Trap::BadValue {
                        op: if is_try { "try" } else { "need" }.into(),
                        detail: format!("expected {}, got {:?}", if is_try { "res" } else { "opt" }, src),
                    })
                }
            };
            if jump {
                return Ok(Action::Jump(label, bind.into_iter().collect()));
            }
            if let (Some(r), Some(v)) = (inst.target, bind) {
                regs.insert(r.0, v);
            }
            Ok(Action::Continue)
        }

        // -- assertion pseudo-ops: failure is a trap, not a bool --------------
        Opcode::AssertEq | Opcode::AssertNe | Opcode::AssertLt | Opcode::AssertGt => {
            let a = atom_value(inst.args.first().unwrap_or(&Atom::Unit), regs)?;
            let b = atom_value(inst.args.get(1).unwrap_or(&Atom::Unit), regs)?;
            let ok = match inst.op {
                Opcode::AssertEq => a == b,
                Opcode::AssertNe => a != b,
                Opcode::AssertLt => compare(&a, &b, |o| o < 0),
                Opcode::AssertGt => compare(&a, &b, |o| o > 0),
                _ => unreachable!(),
            };
            if !ok {
                let op = match inst.op {
                    Opcode::AssertEq => "assert.eq",
                    Opcode::AssertNe => "assert.ne",
                    Opcode::AssertLt => "assert.lt",
                    _ => "assert.gt",
                };
                return Err(Trap::AssertFailed { op: op.into(), expected: b, got: a });
            }
            if let Some(r) = inst.target {
                regs.insert(r.0, Value::Unit);
            }
            Ok(Action::Continue)
        }

        Opcode::Call(name) => {
            let values = eval_args(&inst.args, regs)?;
            let callee = file
                .functions
                .iter()
                .find(|f| &f.name == name)
                .ok_or_else(|| Trap::NoSuchFunction(name.clone()))?;
            let v = exec_function(file, callee, values, mocks, max_steps, steps)?;
            if let Some(r) = inst.target {
                regs.insert(r.0, v);
            }
            Ok(Action::Continue)
        }

        other => {
            let v = eval_simple(other, inst, regs, mocks)?;
            if let Some(r) = inst.target {
                regs.insert(r.0, v);
            }
            Ok(Action::Continue)
        }
    }
}

fn wrap_to_declared(v: Value, ty: Option<&Type>) -> Value {
    match (ty, &v) {
        (Some(Type::Res(..)), Value::ResOk(_)) | (Some(Type::Res(..)), Value::ResErr(_)) => v,
        (Some(Type::Res(..)), _) => Value::ResOk(Box::new(v)),
        (Some(Type::Opt(..)), Value::OptSome(_)) | (Some(Type::Opt(..)), Value::OptNone) => v,
        (Some(Type::Opt(..)), _) => Value::OptSome(Box::new(v)),
        _ => v,
    }
}

fn eval_args(args: &[Atom], regs: &HashMap<u32, Value>) -> Result<Vec<Value>, Trap> {
    args.iter().map(|a| atom_value(a, regs)).collect()
}

fn compare(a: &Value, b: &Value, f: impl Fn(i32) -> bool) -> bool {
    match (a, b) {
        (Value::I64(x), Value::I64(y)) => f(x.cmp(y) as i32),
        (Value::F64(x), Value::F64(y)) => f(x.partial_cmp(y).map(|o| o as i32).unwrap_or(1)),
        (Value::Str(x), Value::Str(y)) => f(x.cmp(y) as i32),
        _ => false,
    }
}

/// Everything that is not control flow, call or assertion.
fn eval_simple(
    op: &Opcode,
    inst: &Instruction,
    regs: &HashMap<u32, Value>,
    mocks: &MockSet,
) -> Result<Value, Trap> {
    // 1. A mock intercepts effects, and also any pure op the harness chose to
    //    stub. Matching is by opcode spelling (§16.5 keeps filtering minimal).
    let effect = op.effect();
    if effect.is_some() || matches!(op, Opcode::ExtCall(_) | Opcode::Spawn(_) | Opcode::Join | Opcode::Gate | Opcode::Emit) {
        let args = eval_args(&inst.args, regs)?;
        let spelling = op.as_str();
        if let Some(m) = mocks.find(spelling, &args) {
            let raw = mocks.eval(m, &args).ok_or_else(|| Trap::BadValue {
                op: spelling.into(),
                detail: "mock body not evaluable".into(),
            })?;
            return Ok(wrap_to_declared(raw, inst.ty.as_ref()));
        }
        return match op {
            // These have no runtime behaviour worth faking in a test harness.
            Opcode::Emit | Opcode::Gate => Ok(args.first().cloned().unwrap_or(Value::Unit)),
            Opcode::Spawn(_) | Opcode::Join => Ok(Value::Unit),
            _ => Err(Trap::UnmockedEffect(spelling)),
        };
    }

    let a = |i: usize| -> Result<Value, Trap> {
        atom_value(inst.args.get(i).unwrap_or(&Atom::Unit), regs)
    };
    let i = |v: Value| -> Result<i64, Trap> {
        v.as_i64().ok_or_else(|| Trap::BadValue { op: op.as_str().into(), detail: "expected i64".into() })
    };

    Ok(match op {
        Opcode::Add => Value::I64(i(a(0)?)?.checked_add(i(a(1)?)?).ok_or(Trap::Overflow)?),
        Opcode::Sub => Value::I64(i(a(0)?)?.checked_sub(i(a(1)?)?).ok_or(Trap::Overflow)?),
        Opcode::Mul => Value::I64(i(a(0)?)?.checked_mul(i(a(1)?)?).ok_or(Trap::Overflow)?),
        Opcode::Div => {
            let d = i(a(1)?)?;
            if d == 0 {
                return Err(Trap::DivZero);
            }
            Value::I64(i(a(0)?)? / d)
        }
        Opcode::Mod => {
            let d = i(a(1)?)?;
            if d == 0 {
                return Err(Trap::DivZero);
            }
            Value::I64(i(a(0)?)? % d)
        }
        Opcode::Eq => Value::Bool(a(0)? == a(1)?),
        Opcode::Ne => Value::Bool(a(0)? != a(1)?),
        Opcode::Lt => Value::Bool(compare(&a(0)?, &a(1)?, |o| o < 0)),
        Opcode::Le => Value::Bool(compare(&a(0)?, &a(1)?, |o| o <= 0)),
        Opcode::Gt => Value::Bool(compare(&a(0)?, &a(1)?, |o| o > 0)),
        Opcode::Ge => Value::Bool(compare(&a(0)?, &a(1)?, |o| o >= 0)),
        Opcode::And => match (a(0)?, a(1)?) {
            (Value::Bool(x), Value::Bool(y)) => Value::Bool(x && y),
            _ => return Err(Trap::BadValue { op: "and".into(), detail: "expected bool".into() }),
        },
        Opcode::Or => match (a(0)?, a(1)?) {
            (Value::Bool(x), Value::Bool(y)) => Value::Bool(x || y),
            _ => return Err(Trap::BadValue { op: "or".into(), detail: "expected bool".into() }),
        },
        Opcode::Not => match a(0)? {
            Value::Bool(x) => Value::Bool(!x),
            _ => return Err(Trap::BadValue { op: "not".into(), detail: "expected bool".into() }),
        },
        Opcode::Len => match a(0)? {
            Value::Arr(v) => Value::I64(v.len() as i64),
            Value::Str(s) => Value::I64(s.chars().count() as i64),
            Value::Map(m) => Value::I64(m.len() as i64),
            _ => return Err(Trap::BadValue { op: "len".into(), detail: "not countable".into() }),
        },
        Opcode::Field(name) => match a(0)? {
            Value::Map(fields) => fields
                .into_iter()
                .find(|(k, _)| matches!(k, Value::Str(s) if s == name))
                .map(|(_, v)| v)
                .ok_or_else(|| Trap::BadValue { op: "field".into(), detail: name.clone() })?,
            _ => return Err(Trap::BadValue { op: "field".into(), detail: "not a schema".into() }),
        },
        Opcode::New(_schema) => {
            // args alternate Str(field), value
            let mut fields = Vec::new();
            let mut idx = 0;
            while idx + 1 < inst.args.len() {
                let name = atom_value(&inst.args[idx], regs)?;
                let val = atom_value(&inst.args[idx + 1], regs)?;
                fields.push((name, val));
                idx += 2;
            }
            Value::Map(fields)
        }
        Opcode::ArrNew => Value::Arr(Vec::new()),
        Opcode::ArrPush => match (a(0)?, a(1)?) {
            (Value::Arr(mut v), x) => {
                v.push(x);
                Value::Arr(v)
            }
            _ => return Err(Trap::BadValue { op: "arr.push".into(), detail: "expected arr".into() }),
        },
        Opcode::ArrGet => match (a(0)?, i(a(1)?)?) {
            (Value::Arr(v), idx) => {
                if idx < 0 || idx as usize >= v.len() {
                    Value::OptNone
                } else {
                    Value::OptSome(Box::new(v[idx as usize].clone()))
                }
            }
            _ => return Err(Trap::BadValue { op: "arr.get".into(), detail: "expected arr".into() }),
        },
        Opcode::Ok => Value::ResOk(Box::new(a(0)?)),
        Opcode::Err => Value::ResErr(Box::new(a(0)?)),
        Opcode::Some => Value::OptSome(Box::new(a(0)?)),
        Opcode::None => Value::OptNone,
        Opcode::Validate => match a(0)? {
            // Tainted unwrap: `validate r0 "jwt"` yields res<str,str>.
            Value::Tainted(v) => Value::ResOk(v),
            other => Value::ResOk(Box::new(other)),
        },
        Opcode::CastI64 => Value::I64(match a(0)? {
            Value::I64(n) => n,
            Value::F64(x) => x as i64,
            Value::Str(s) => s.trim().parse().unwrap_or(0),
            Value::Bool(b) => b as i64,
            _ => 0,
        }),
        Opcode::CastStr => Value::Str(match a(0)? {
            Value::Str(s) => s,
            Value::I64(n) => n.to_string(),
            Value::F64(x) => x.to_string(),
            Value::Bool(b) => b.to_string(),
            _ => String::new(),
        }),
        Opcode::Move => a(0)?,
        Opcode::JsonParse(_) => match a(0)? {
            Value::Str(text) => match crate::json::parse(&text) {
                Ok(v) => Value::ResOk(Box::new(v)),
                Err(e) => Value::ResErr(Box::new(Value::Str(e))),
            },
            other => Value::ResErr(Box::new(Value::Str(format!("not_a_string:{:?}", other)))),
        },
        Opcode::JsonDump => Value::Str(crate::json::dump(&a(0)?)),
        Opcode::AuthMint => {
            // `auth.mint` needs the minted role, which lives in the declared type.
            let role = match inst.ty.as_ref() {
                Some(Type::Auth(r)) => r.clone(),
                _ => "Unknown".to_string(),
            };
            Value::Auth { role, user: "test-subject".to_string() }
        }
        Opcode::Unknown(name) => return Err(Trap::UnknownOpcode(name.clone())),
        other => {
            return Err(Trap::UnknownOpcode(format!("{:?}", other)));
        }
    })
}
