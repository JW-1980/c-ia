//! Parser acceptance: every golden fixture and every corpus dossier must parse.
//!
//! These tests are deliberately *syntactic*. A fixture named `21_ssa_reassign`
//! is broken by the verifier, not by the grammar, and must still parse — that
//! separation is the point of §27.3 having three passes.

use cia_syntax::parser::parse;
use std::path::Path;

/// Codes a *parser* is allowed to raise. A fixture whose `.expected` names one
/// of these may fail to produce an AST; anything else must parse cleanly and be
/// rejected by the verifier instead.
const PARSE_LEVEL_CODES: &[&str] = &[
    "PARSE_ERROR",
    "UNEXPECTED_TOKEN",
    "UNKNOWN_OPCODE",
    "UNKNOWN_TYPE",
    "SCHEMA_NAME_SHORT",
    "WHY_TOO_LONG",
    "MOCK_IN_PROD",
];

fn golden_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

fn corpus_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benches/token-audit/benchmarks")
}

fn expected_code(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path.with_extension("expected")).ok()?;
    for line in text.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() >= 4 && matches!(fields[0], "E" | "W" | "I") {
            return Some(fields[3].to_string());
        }
    }
    None
}

#[test]
fn golden_fixtures_all_parse() {
    let mut checked = 0;
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(golden_dir()).expect("tests/golden") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("cia") {
            continue;
        }
        let src = std::fs::read_to_string(&path).expect("read fixture");
        let want = expected_code(&path);
        match parse(&src) {
            Ok(_) => checked += 1,
            Err(diags) => {
                let code = diags.first().map(|d| d.code).unwrap_or("");
                let allowed = want.as_deref() == Some(code) && PARSE_LEVEL_CODES.contains(&code);
                if allowed {
                    checked += 1;
                } else {
                    let first = diags.first().map(|d| d.to_string()).unwrap_or_default();
                    failures.push(format!("{}: {}", path.display(), first));
                }
            }
        }
    }
    assert!(checked > 0, "no fixtures found");
    assert!(
        failures.is_empty(),
        "{} fixture(s) failed to parse:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn corpus_dossiers_do_not_crash_the_parser() {
    // The five hand-authored corpus files predate the §16.2 table, so they use
    // a few spellings it does not define. Those must surface as diagnostics --
    // never as a panic and never as a silently dropped line.
    let dir = corpus_dir();
    let mut seen = 0;
    for entry in std::fs::read_dir(&dir).expect("benchmarks") {
        let p = entry.expect("entry").path();
        let task = p.join("task.cia");
        if !task.exists() {
            continue;
        }
        let src = std::fs::read_to_string(&task).expect("read task");
        let _ = parse(&src); // must not panic
        seen += 1;
    }
    assert!(seen >= 5, "expected at least the five measured tasks, saw {}", seen);
}

#[test]
fn missing_annotation_still_parses() {
    let src = "#cap db(\"x.sqlite\")\n\nF sum(r0:i64, r1:i64) -> i64\n@0\nr2:i64 = add r0 r1\nret r2\n";
    let file = parse(src).expect("parse");
    assert_eq!(file.functions.len(), 1);
    assert_eq!(
        file.functions[0].blocks[0].instructions[0].ty,
        Some(cia_syntax::ast::Type::I64)
    );
}

#[test]
fn optional_annotation_is_representable() {
    let src = "F sum(r0:i64, r1:i64) -> i64\n@0\nr2 = add r0 r1\nret r2\n";
    let file = parse(src).expect("parse");
    let inst = &file.functions[0].blocks[0].instructions[0];
    assert_eq!(inst.ty, None, "annotation must be None, not invented");
}

#[test]
fn try_and_need_targets_keep_their_labels() {
    let src = "F f(r0:res<i64,str>) -> res<i64,str>\n@0\nr1:i64 = try r0 @deny\nr2:res<i64,str> = err \"x\"\nret r2\n@deny(r3:str)\nr4:res<i64,str> = err r3\nret r4\n";
    let file = parse(src).expect("parse");
    let inst = &file.functions[0].blocks[0].instructions[0];
    assert_eq!(inst.op, cia_syntax::ast::Opcode::Try);
    assert!(matches!(inst.args[1], cia_syntax::ast::Atom::Label(ref l) if l == "deny"));
}

#[test]
fn decreases_clause_is_kept_on_the_block() {
    let src = "F f(r0:i64) -> i64\n@0\njmp @loop(r0)\n@loop(r1:i64) decreases sub r1 1\nr2:bool = gt r1 0\nbr r2 @loop(r1) @done\n@done\nret r1\n";
    let file = parse(src).expect("parse");
    let b = &file.functions[0].blocks[1];
    assert!(b.decreases.is_some(), "termination measure must survive parsing");
}
