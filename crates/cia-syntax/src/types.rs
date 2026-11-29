// cia-syntax — types shared across all crates.
// In the MVP, these live here to avoid a separate types crate.
// After the MVP stabilizes, extract to cia-types.

use std::fmt;

/// A register handle: `r0`, `r14`, `r209`. Immutable, gaps allowed (§3.2, §25.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Reg(pub u32);

impl fmt::Display for Reg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "r{}", self.0)
    }
}

/// A label / block identifier: `@0`, `@loop`, `@err`. Names are unique per function.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockId(pub String);

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.0)
    }
}

// ---------------------------------------------------------------------------
// Diagnostic codes (FDD §9.5). Stable across minor versions.
// ---------------------------------------------------------------------------

pub mod code {
    pub const TYPE_MISMATCH: &str = "TYPE_MISMATCH";
    pub const UNKNOWN_OPCODE: &str = "UNKNOWN_OPCODE";
    pub const UNKNOWN_TYPE: &str = "UNKNOWN_TYPE";
    /// v0.1 requires an explicit type on every assignment (FDD §16.1.1).
    pub const TYPE_ANNOTATION_REQUIRED: &str = "TYPE_ANNOTATION_REQUIRED";
    pub const SSA_VIOLATION: &str = "SSA_VIOLATION";
    pub const USE_BEFORE_DEF: &str = "USE_BEFORE_DEF";
    pub const LABEL_ARITY: &str = "LABEL_ARITY";
    pub const TRY_ARITY: &str = "TRY_ARITY";
    pub const MOCK_IN_PROD: &str = "MOCK_IN_PROD";
    pub const CAP_UNDECLARED: &str = "CAP_UNDECLARED";
    pub const EFFECT_UNDECLARED: &str = "EFFECT_UNDECLARED";
    pub const DEAD_EFFECT: &str = "DEAD_EFFECT";
    pub const CONST_RETURN: &str = "CONST_RETURN";
    pub const UNHANDLED_ERR: &str = "UNHANDLED_ERR";
    pub const TAINT_VIOLATION: &str = "TAINT_VIOLATION";
    pub const SECRET_LEAK: &str = "SECRET_LEAK";
    pub const AUTH_MISSING: &str = "AUTH_MISSING";
    pub const AUTH_MINTER: &str = "AUTH_MINTER";
    pub const WHY_TOO_LONG: &str = "WHY_TOO_LONG";
    pub const WHY_IN_BLOCK: &str = "WHY_IN_BLOCK";
    pub const SCOPE_VIOLATION: &str = "SCOPE_VIOLATION";
    pub const VACUOUS_TEST: &str = "VACUOUS_TEST";
    pub const FALSE_GREEN_TEST: &str = "FALSE_GREEN_TEST";
    pub const UNCOVERED_ERR_PATH: &str = "UNCOVERED_ERR_PATH";
    pub const SECRET_LITERAL_DETECTED: &str = "SECRET_LITERAL_DETECTED";
    pub const MIGRATION_MISSING: &str = "MIGRATION_MISSING";
    pub const LIMIT_OPS: &str = "LIMIT_OPS";
    pub const LIMIT_MEM: &str = "LIMIT_MEM";
    pub const LIMIT_TIME: &str = "LIMIT_TIME";
    pub const UNUSED_REG: &str = "UNUSED_REG";
    pub const UNUSED_PARAM: &str = "UNUSED_PARAM";
    pub const CAP_UNUSED: &str = "CAP_UNUSED";
    pub const INFEASIBLE_ERR: &str = "INFEASIBLE_ERR";
    pub const MOCK_ESCAPE: &str = "MOCK_ESCAPE";
    pub const DANGLING_LABEL: &str = "DANGLING_LABEL";
    pub const BAD_CHECK_PARAM: &str = "BAD_CHECK_PARAM";
    pub const STREAM_ESCAPE: &str = "STREAM_ESCAPE";
    pub const RESERVED_NAME: &str = "RESERVED_NAME";
    pub const SCHEMA_NAME_SHORT: &str = "SCHEMA_NAME_SHORT";
    pub const PATCH_COLLISION: &str = "PATCH_COLLISION";
    pub const ORACLE_HASH_MISMATCH: &str = "ORACLE_HASH_MISMATCH";
    pub const INVARIANT: &str = "INVARIANT";
    pub const ARITH_OVERFLOW: &str = "ARITH_OVERFLOW";
    pub const BAD_UTF8: &str = "BAD_UTF8";
    pub const MEM_LIMIT: &str = "MEM_LIMIT";
    pub const TOKEN_LIMIT: &str = "TOKEN_LIMIT";
    pub const CALL_DEPTH: &str = "CALL_DEPTH";
    pub const FD_LIMIT: &str = "FD_LIMIT";
    pub const PARSE_ERROR: &str = "PARSE_ERROR";
    pub const UNEXPECTED_TOKEN: &str = "UNEXPECTED_TOKEN";
    pub const SCHEMA_UNKNOWN: &str = "SCHEMA_UNKNOWN";
    pub const AUTH_UNKNOWN: &str = "AUTH_UNKNOWN";
    pub const SECRET_UNKNOWN: &str = "SECRET_UNKNOWN";
}
