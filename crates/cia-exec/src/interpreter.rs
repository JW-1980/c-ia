//! Tree-walk interpreter — recursive eval over the typed AST (§27.4).

use crate::runtime::Runtime;
use crate::value::Value;
use cia_syntax::ast::File;

pub fn eval(file: &File, runtime: &mut dyn Runtime) -> Result<Value, String> {
    // TODO: implement (§27.7 step 3)
    let _ = (file, runtime);
    Err("not_implemented".into())
}
