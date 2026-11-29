//! WASI 0.3 runtime bindings for v0.1 effects (§27.4).
//!
//! One trait per effect surface. `!db` and `!llm` are `#ext wasm` calls to
//! pre-built modules in v0.1; the CIA runtime does not implement SQL or HTTP
//! itself. Every method returns `Result<Value, String>` where the `Err` side
//! becomes the `Err` of a CIA `res<T,str>` — resource exhaustion (§28.4) is
//! reported through the same channel, never as a panic.

use crate::value::Value;

/// The complete v0.1 effect surface. Any opcode with an effect in §16.2 has
/// a method here; nothing is dispatched through a catch-all.
pub trait Runtime {
    // !net — wasi:http/types
    fn net_get(&mut self, url: &str, secret: Option<&str>) -> Result<Value, String>;
    fn net_post(&mut self, url: &str, body: &Value, secret: Option<&str>) -> Result<Value, String>;
    fn net_req(&mut self, url: &str, timeout_ms: u64, retries: u32) -> Result<Value, String>;

    // !fs — wasi:filesystem preopens (path-jailed)
    fn fs_read(&mut self, path: &str) -> Result<Value, String>;
    fn fs_write(&mut self, path: &str, contents: &Value) -> Result<Value, String>;
    fn fs_list(&mut self, path: &str) -> Result<Value, String>;
    fn fs_exists(&mut self, path: &str) -> Result<Value, String>;
    fn fs_read_stream(&mut self, path: &str) -> Result<Value, String>;

    // !db — #ext wasm (SQLite module); parameterized SQL only
    fn db_query(&mut self, sql: &str, params: &[Value]) -> Result<Value, String>;
    fn db_exec(&mut self, sql: &str, params: &[Value]) -> Result<Value, String>;

    // !env — wasi:cli/env
    fn sys_secret(&mut self, name: &str) -> Result<Value, String>;
    fn sys_env(&mut self, name: &str) -> Result<Value, String>;
    fn sys_time(&mut self) -> Result<Value, String>;
    fn sys_exit(&mut self, code: i64) -> Result<Value, String>;

    // !llm — #ext wasm (LLM client module)
    fn llm_call(&mut self, model: &str, prompt: &str, input: &Value) -> Result<Value, String>;
    fn llm_call_stream(&mut self, model: &str, prompt: &str) -> Result<Value, String>;

    // !sup — Supervisor Protocol (§10)
    fn gate(&mut self, id: &str, value: &Value) -> Result<Value, String>;
    fn ask(&mut self, question: &str, opts: &[String]) -> Result<Value, String>;
    fn emit(&mut self, kind: &str, value: &Value) -> Result<Value, String>;
}

/// Null runtime for `cia check` — no effects are executed. Every method
/// returns an error rather than panicking, so a mistaken effect call during
/// verification produces a diagnostic instead of a crash.
pub struct NullRuntime;

macro_rules! unavail {
    () => {
        Err("null_runtime: effect not available during cia check".into())
    };
}

impl Runtime for NullRuntime {
    fn net_get(&mut self, _: &str, _: Option<&str>) -> Result<Value, String> { unavail!() }
    fn net_post(&mut self, _: &str, _: &Value, _: Option<&str>) -> Result<Value, String> { unavail!() }
    fn net_req(&mut self, _: &str, _: u64, _: u32) -> Result<Value, String> { unavail!() }
    fn fs_read(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn fs_write(&mut self, _: &str, _: &Value) -> Result<Value, String> { unavail!() }
    fn fs_list(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn fs_exists(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn fs_read_stream(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn db_query(&mut self, _: &str, _: &[Value]) -> Result<Value, String> { unavail!() }
    fn db_exec(&mut self, _: &str, _: &[Value]) -> Result<Value, String> { unavail!() }
    fn sys_secret(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn sys_env(&mut self, _: &str) -> Result<Value, String> { unavail!() }
    fn sys_time(&mut self) -> Result<Value, String> { unavail!() }
    fn sys_exit(&mut self, _: i64) -> Result<Value, String> { unavail!() }
    fn llm_call(&mut self, _: &str, _: &str, _: &Value) -> Result<Value, String> { unavail!() }
    fn llm_call_stream(&mut self, _: &str, _: &str) -> Result<Value, String> { unavail!() }
    fn gate(&mut self, _: &str, _: &Value) -> Result<Value, String> { unavail!() }
    fn ask(&mut self, _: &str, _: &[String]) -> Result<Value, String> { unavail!() }
    fn emit(&mut self, _: &str, _: &Value) -> Result<Value, String> { unavail!() }
}
