//! Diagnostic emission — `SEV|Lnn|Cnn|CODE|k=v|...` format (FDD §9.1).
//!
//! One versioned format per output kind. Stable across minor versions.
//! Line and column are 1-based, zero-padded to two digits (L04, C01).

use crate::span::Span;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Error => write!(f, "E"),
            Severity::Warning => write!(f, "W"),
            Severity::Info => write!(f, "I"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub span: Span,
    pub code: &'static str,
    pub context: Vec<(String, String)>,
}

impl Diagnostic {
    pub fn new(severity: Severity, span: Span, code: &'static str, context: Vec<(String, String)>) -> Self {
        Self { severity, span, code, context }
    }

    pub fn error(line: u32, col: u32, code: &'static str, context: Vec<(String, String)>) -> Self {
        Self::new(Severity::Error, Span::new(0, 0, line, col), code, context)
    }

    pub fn warn(line: u32, col: u32, code: &'static str, context: Vec<(String, String)>) -> Self {
        Self::new(Severity::Warning, Span::new(0, 0, line, col), code, context)
    }

    pub fn info(line: u32, col: u32, code: &'static str, context: Vec<(String, String)>) -> Self {
        Self::new(Severity::Info, Span::new(0, 0, line, col), code, context)
    }

    /// Attach a `k=v` pair and return self, for builder-style construction.
    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.context.push((key.to_string(), value.into()));
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}|L{:02}|C{:02}|{}", self.severity, self.span.line, self.span.col, self.code)?;
        for (k, v) in &self.context {
            write!(f, "|{}={}", k, v)?;
        }
        Ok(())
    }
}

/// Sort diagnostics by source position so output is deterministic.
pub fn sort(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| (a.span.line, a.span.col).cmp(&(b.span.line, b.span.col)));
}
