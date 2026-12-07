use crate::expect_string;
use actlang_runtime::{Interpreter, Value};
use std::env;

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["env".into(), "get".into()], |args| {
        let name = expect_string(args, 0, "name")?;
        Ok(env::var(name).map(Value::String).unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["env".into(), "set".into()], |args| {
        let name = expect_string(args, 0, "name")?;
        let value = expect_string(args, 1, "value")?;
        unsafe {
            env::set_var(name, value);
        }
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["env".into(), "remove".into()], |args| {
        let name = expect_string(args, 0, "name")?;
        unsafe {
            env::remove_var(name);
        }
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["env".into(), "current_dir".into()], |_| {
        let path = env::current_dir().map_err(|error| {
            crate::runtime_error(format!("Failed to get current directory: {error}"))
        })?;
        Ok(Value::String(path.to_string_lossy().into_owned()))
    });
    interpreter.register_function(vec!["env".into(), "set_current_dir".into()], |args| {
        env::set_current_dir(expect_string(args, 0, "path")?).map_err(|error| {
            crate::runtime_error(format!("Failed to change current directory: {error}"))
        })?;
        Ok(Value::Null)
    });
}
