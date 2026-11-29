//! Type pass (§27.3): annotation policy now, opcode signature agreement next.
//!
//! v0.1 requires an explicit type on every assignment (FDD §3.2, §16.1.1).
//! The *grammar* accepts a missing annotation so that the later `--infer` A/B
//! mode can parse the same dossiers with the same binary (FDD §22.6). The
//! *verifier* is what makes it mandatory: in `AnnotationMode::Required` a
//! missing annotation is an error, never a silently inferred value.
//!
//! Why not infer here and now: only some opcodes determine their result type.
//! `add`, `lt`, `len` and `try`/`need` do; `net.get`, `db.query`, `json.parse`
//! and `llm.call` do not — their type comes from the schema or the remote
//! contract, which is precisely why the measured audit finds 731 of 887
//! annotation tokens on composite types at effect boundaries (FDD §31.4).

use cia_syntax::ast::File;
use cia_syntax::diag::{Diagnostic, Severity};
use cia_syntax::types::code;

/// Whether an assignment must carry its `:Type` (FDD §16.1.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationMode {
    /// v0.1 default: a missing annotation is `E|TYPE_ANNOTATION_REQUIRED`.
    Required,
    /// Experimental (`cia check --infer`): missing annotations are accepted and
    /// left to a later inference pass. Not part of v0.1 semantics, and never
    /// the default — an inferred type in v0.1 would be an unverified assumption.
    Infer,
}

pub fn check(file: &File) -> Vec<Diagnostic> {
    check_with(file, AnnotationMode::Required)
}

pub fn check_with(file: &File, mode: AnnotationMode) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if mode == AnnotationMode::Infer {
        return out;
    }
    for func in &file.functions {
        for block in &func.blocks {
            for inst in &block.instructions {
                if let cia_syntax::ast::Opcode::Unknown(name) = &inst.op {
                    out.push(
                        Diagnostic::new(Severity::Error, inst.span, code::UNKNOWN_OPCODE,
                                        vec![("op".to_string(), name.clone())])
                            .with("hint", "§16.2 lists the v0.1 opcode set; check the spelling"),
                    );
                }
                if inst.ty.is_some() {
                    continue;
                }
                out.push(
                    Diagnostic::new(
                        Severity::Error,
                        inst.span,
                        code::TYPE_ANNOTATION_REQUIRED,
                        vec![
                            ("fn".to_string(), func.name.clone()),
                            ("block".to_string(), format!("@{}", block.label)),
                        ],
                    )
                    .with("hint", "add `:TYPE` after the target, or pass --infer"),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use cia_syntax::ast::{Atom, Block, Function, Instruction, Opcode, Terminator, Type};
    use cia_syntax::span::Span;
    use cia_syntax::types::Reg;

    fn inst(ty: Option<Type>) -> Instruction {
        Instruction {
            target: Some(Reg(1)),
            ty,
            op: Opcode::Add,
            args: vec![Atom::Int(1), Atom::Int(2)],
            span: Span::new(4, 20, 7, 1),
        }
    }

    fn file_with(ty: Option<Type>) -> File {
        File {
            caps: vec![],
            secrets: vec![],
            authorities: vec![],
            exts: vec![],
            schemas: vec![],
            functions: vec![Function {
                name: "add_numbers".to_string(),
                params: vec![],
                ret: Type::I64,
                effects: vec![],
                why: None,
                blocks: vec![Block {
                    label: "0".to_string(),
                    params: vec![],
                    instructions: vec![inst(ty)],
                    terminator: Terminator::Ret(None),
                    decreases: None,
                    span: Span::new(0, 0, 6, 1),
                }],
                span: Span::new(0, 0, 6, 1),
            }],
            migrations: vec![],
            tests: vec![],
            oracles: vec![],
            span: Span::new(0, 0, 1, 1),
        }
    }

    #[test]
    fn annotated_instruction_passes() {
        let diags = check(&file_with(Some(Type::I64)));
        assert!(diags.is_empty(), "unexpected: {:?}", diags);
    }

    #[test]
    fn missing_annotation_is_an_error_in_v0_1() {
        let diags = check(&file_with(None));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, code::TYPE_ANNOTATION_REQUIRED);
        assert_eq!(diags[0].severity, Severity::Error);
        // §9.1: the line and the repair hint are the whole message.
        assert_eq!(diags[0].span.line, 7);
        assert!(diags[0].context.iter().any(|(k, _)| k == "hint"));
        assert!(diags[0].to_string().starts_with("E|L07|C01|TYPE_ANNOTATION_REQUIRED"));
    }

    #[test]
    fn infer_mode_accepts_missing_annotation() {
        let diags = check_with(&file_with(None), AnnotationMode::Infer);
        assert!(diags.is_empty(), "unexpected: {:?}", diags);
    }
}
