//! Top-level verification driver — runs the three passes in order (§27.3).
//!
//! `cia check` calls this; it never silently accepts input. Parse errors
//! short-circuit (there is no AST to verify), otherwise SSA runs first,
//! then types, then capabilities. Diagnostics from all three passes are
//! merged and sorted by source position so output is deterministic.

pub mod caps;
pub mod ssa;
pub mod types;

use cia_syntax::ast::File;
use cia_syntax::diag::{self, Diagnostic};

pub fn verify(file: &File) -> Vec<Diagnostic> {
    verify_with(file, types::AnnotationMode::Required)
}

/// Same as [`verify`], with the assignment-annotation policy exposed so the
/// `--infer` A/B mode (§16.1.1, §22.6) can reuse one binary and one verifier.
pub fn verify_with(file: &File, mode: types::AnnotationMode) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    out.extend(ssa::check(file));
    out.extend(types::check_with(file, mode));
    out.extend(caps::check(file));
    diag::sort(&mut out);
    out
}

/// Parse and verify a source string in one call.
pub fn check_source(source: &str) -> Result<File, Vec<Diagnostic>> {
    check_source_with(source, false)
}

/// Parse and verify in one call, with the annotation policy from `--infer`.
pub fn check_source_with(source: &str, infer: bool) -> Result<File, Vec<Diagnostic>> {
    let mode = if infer {
        types::AnnotationMode::Infer
    } else {
        types::AnnotationMode::Required
    };
    match cia_syntax::parser::parse(source) {
        Ok(file) => {
            let diags = verify_with(&file, mode);
            let has_error = diags.iter().any(|d| d.severity == cia_syntax::diag::Severity::Error);
            if has_error { Err(diags) } else { Ok(file) }
        }
        Err(diags) => Err(diags),
    }
}
