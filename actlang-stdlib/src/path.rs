use crate::expect_string;
use actlang_runtime::{Interpreter, Value};
use std::path::Path;

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["path".into(), "join".into()], |args| {
        let left = expect_string(args, 0, "base")?;
        let right = expect_string(args, 1, "path")?;
        Ok(Value::String(
            Path::new(left).join(right).to_string_lossy().into_owned(),
        ))
    });
    interpreter.register_function(vec!["path".into(), "parent".into()], |args| {
        let path = Path::new(expect_string(args, 0, "path")?);
        Ok(path
            .parent()
            .map(|value| Value::String(value.to_string_lossy().into_owned()))
            .unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["path".into(), "file_name".into()], |args| {
        let path = Path::new(expect_string(args, 0, "path")?);
        Ok(path
            .file_name()
            .map(|value| Value::String(value.to_string_lossy().into_owned()))
            .unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["path".into(), "extension".into()], |args| {
        let path = Path::new(expect_string(args, 0, "path")?);
        Ok(path
            .extension()
            .map(|value| Value::String(value.to_string_lossy().into_owned()))
            .unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["path".into(), "exists".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).exists(),
        ))
    });
    interpreter.register_function(vec!["path".into(), "is_absolute".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).is_absolute(),
        ))
    });
    interpreter.register_function(vec!["path".into(), "is_relative".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).is_relative(),
        ))
    });
}
