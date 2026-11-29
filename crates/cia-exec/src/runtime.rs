//! WASI 0.3 runtime bindings for v0.1 effects (§27.4).
//!
//! In the MVP, effect opcodes dispatch here. `!db` and `!llm` are
//! `#ext wasm` calls to pre-built modules; the CIA runtime does not
//! implement SQL or HTTP itself.

use crate::value::Value;

pub trait Runtime {
    fn net_get(&mut self, url: &str) -> Result<Value, String>;
    fn net_post(&mut self, url: &str, body: &str) -> Result<Value, String>;
    fn fs_read(&mut self, path: &str) -> Result<Value, String>;
    fn fs_write(&mut self, path: &str, contents: &str) -> Result<(), String>;
}

/// Null runtime for `cia check` — no effects are executed.
pub struct NullRuntime;

impl Runtime for NullRuntime {
    fn net_get(&mut self, _url: &str) -> Result<Value, String> {
        Err("null_runtime".into())
    }
    fn net_post(&mut self, _url: &str, _body: &str) -> Result<Value, String> {
        Err("null_runtime".into())
    }
    fn fs_read(&mut self, _path: &str) -> Result<Value, String> {
        Err("null_runtime".into())
    }
    fn fs_write(&mut self, _path: &str, _contents: &str) -> Result<(), String> {
        Err("null_runtime".into())
    }
}
