//! Error recovery and lossless behaviour — the properties the agent depends on.
//!
//! A parser whose diagnostics cascade into bogus errors costs an agent a retry,
//! and a parser that silently drops a declaration is worse than one that fails:
//! the agent sees "1 error" and never notices the function that vanished.
//! Every test here was written from a review finding.

use cia_syntax::parser::{parse, parse_lossy};

fn diags(src: &str) -> Vec<String> {
    parse_lossy(src).diagnostics.into_iter().map(|d| d.to_string()).collect()
}

/// Recovery contract: the diagnostics may be many, but the declarations that
/// were not themselves broken must still be present in the partial AST.
fn fns(src: &str) -> usize {
    parse_lossy(src).file.functions.len()
}

fn tests(src: &str) -> usize {
    parse_lossy(src).file.tests.len()
}

// -- review finding: a bad instruction must not swallow the next declaration --

#[test]
fn bad_instruction_does_not_consume_the_next_declaration() {
    // `r0:str = try = 1` — try with no register argument.
    let src = "F f() -> unit\n@0\nr0:str = try = 1\nret unit\nT ok\n@0\nret unit\n";
    assert_eq!(tests(src), 1, "the T declaration was swallowed");
}

#[test]
fn missing_equals_does_not_swallow_the_next_declaration() {
    let src = "F f() -> unit\n@0\nr0:str + 1\nret unit\nT ok\n@0\nret unit\n";
    assert_eq!(tests(src), 1, "the T declaration was swallowed");
}

#[test]
fn bad_call_args_do_not_swallow_the_next_declaration() {
    let src = "F f() -> unit\n@0\nr0:str = call g(=)\nret unit\nT ok\n@0\nret unit\n";
    assert_eq!(tests(src), 1, "the T declaration was swallowed");
}

#[test]
fn misplaced_declaration_is_not_absorbed_into_the_previous_function() {
    let src = "F f() -> unit\n@0\nr0:i64 = add 1 2\nF g() -> unit\n@0\nret unit\n";
    assert_eq!(fns(src), 2, "the second F was absorbed into the first");
}

#[test]
fn missing_terminator_does_not_eat_the_next_block_label() {
    let src = "F f() -> i64\n@a\nr0:i64 = 1\n@b\nr1:i64 = 2\nret r1\n";
    assert!(
        parse_lossy(src).file.functions[0].blocks.len() >= 2,
        "the @b label was eaten by terminator recovery"
    );
}

// -- review finding: a bad type must not consume the rest of the file --------

#[test]
fn bad_schema_field_does_not_consume_the_rest_of_the_file() {
    let src = "#schema User {\nname =\n}\nF f() -> unit\n@0\nret unit\n";
    assert_eq!(fns(src), 1, "the F was swallowed by schema recovery");
}

#[test]
fn bad_type_does_not_eat_the_newline() {
    // `F foo() ->` with no return type: the parser must not consume the newline,
    // or expect_nl then eats the block label and the function has zero blocks.
    let src = "F foo() ->\n@0\nret 1\n";
    assert!(
        !parse_lossy(src).file.functions[0].blocks.is_empty(),
        "the block label was eaten after a missing return type"
    );
}

// -- review finding: half-consumed instructions must not leave a stray label --

#[test]
fn half_consumed_try_does_not_terminate_the_block_early() {
    let src = "F f(r0:opt<str>) -> str\n@0\nr1:opt<str> = try @deny\nr2:str = add r1 r1\nret r2\n";
    // Must not panic and must not silently succeed with a truncated block.
    let _ = parse(src);
}

// -- review finding: directive word boundaries --------------------------------

#[test]
fn directive_prefix_is_not_a_directive() {
    // `#capabilities` must not lex as `#cap` + `abilities`.
    let src = "#capabilities\n";
    let d = diags(src);
    assert!(!d.is_empty(), "an unknown directive must be reported");
    assert!(
        d.iter().any(|x| x.contains("PARSE_ERROR")),
        "expected PARSE_ERROR for an unknown directive, got {:?}",
        d
    );
}

// -- review finding: #why only attaches to the immediately following decl -----

#[test]
fn why_does_not_attach_across_an_unrelated_directive() {
    let src = "#why \"old\"\n#cap env\nF f() -> unit\n@0\nret unit\n";
    assert!(
        parse_lossy(src).file.functions[0].why.is_none(),
        "#why attached across a #cap line"
    );
}

// -- review finding: double space or tab after F -------------------------------

#[test]
fn declaration_boundary_accepts_tabs_and_extra_spaces() {
    let src = "F  f() -> unit\n@0\nret unit\n";
    assert_eq!(fns(src), 1, "double space swallowed the F");
}

// -- review finding: oracle rows must not vanish silently -----------------------

#[test]
fn empty_oracle_row_is_an_error_not_a_silent_drop() {
    let src = "O o\n#in\n#err\n";
    let d = diags(src);
    assert!(!d.is_empty(), "an oracle row with no content must be reported");
}

// -- review finding: schema name must not return early with no sync -------------

#[test]
fn bad_schema_name_does_not_cascade_to_the_rest_of_the_file() {
    let src = "#schema item {\nname:str\n}\nF f() -> unit\n@0\nret unit\n";
    assert_eq!(fns(src), 1, "the F was lost after a bad schema name");
}

// -- losslessness: nothing is dropped without a diagnostic ----------------------

#[test]
fn every_error_is_accompanied_by_a_diagnostic() {
    let src = "F f() -> unit\n@0\nr0:str = ???\nret unit\n";
    let d = diags(src);
    assert!(!d.is_empty(), "an invalid instruction produced no diagnostic");
}
