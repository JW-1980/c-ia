//! Mock dispatch — `#mock` bodies evaluated in place of effect opcodes (§27.4).

use crate::value::Value;

/// Look up a mock for the given opcode. Mock bodies are pure functions
/// over the current register state — they cannot call effect opcodes.
pub fn lookup(opcode: &str, args: &[Value]) -> Option<Value> {
    // TODO: implement
    let _ = (opcode, args);
    None
}
