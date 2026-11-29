//! Diagnostic emission — `SEV|Lnn|Cnn|CODE|k=v|...` format (§9.1).
//!
//! One versioned format per output kind. Stable across minor versions.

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

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}|L{:02}|C{:02}|{}",
            self.severity,
            self.span.line,
            self.span.col,
            self.code
        )?;
        for (k, v) in &self.context {
            write!(f, "|{}={}", k, v)?;
        }
        Ok(())
    }
}
