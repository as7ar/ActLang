use crate::{expect_string, runtime_error};
use actlang_runtime::{Interpreter, RuntimeError, Value};

fn text<'a>(arguments: &'a [Value], index: usize, name: &str) -> Result<&'a str, RuntimeError> {
    expect_string(arguments, index, name)
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["string".into(), "len".into()], |args| {
        Ok(Value::Integer(
            text(args, 0, "value")?.chars().count() as i64
        ))
    });
    interpreter.register_function(vec!["string".into(), "contains".into()], |args| {
        Ok(Value::Boolean(
            text(args, 0, "value")?.contains(text(args, 1, "pattern")?),
        ))
    });
    interpreter.register_function(vec!["string".into(), "starts_with".into()], |args| {
        Ok(Value::Boolean(
            text(args, 0, "value")?.starts_with(text(args, 1, "prefix")?),
        ))
    });
    interpreter.register_function(vec!["string".into(), "ends_with".into()], |args| {
        Ok(Value::Boolean(
            text(args, 0, "value")?.ends_with(text(args, 1, "suffix")?),
        ))
    });
    interpreter.register_function(vec!["string".into(), "trim".into()], |args| {
        Ok(Value::String(text(args, 0, "value")?.trim().to_owned()))
    });
    interpreter.register_function(vec!["string".into(), "lower".into()], |args| {
        Ok(Value::String(text(args, 0, "value")?.to_lowercase()))
    });
    interpreter.register_function(vec!["string".into(), "upper".into()], |args| {
        Ok(Value::String(text(args, 0, "value")?.to_uppercase()))
    });
    interpreter.register_function(vec!["string".into(), "replace".into()], |args| {
        Ok(Value::String(text(args, 0, "value")?.replace(
            text(args, 1, "pattern")?,
            text(args, 2, "replacement")?,
        )))
    });
    interpreter.register_function(vec!["string".into(), "split".into()], |args| {
        let value = text(args, 0, "value")?;
        let separator = text(args, 1, "separator")?;
        if separator.is_empty() {
            return Err(runtime_error("String separator cannot be empty"));
        }
        Ok(Value::Array(
            value
                .split(separator)
                .map(|part| Value::String(part.to_owned()))
                .collect(),
        ))
    });
    interpreter.register_function(vec!["string".into(), "join".into()], |args| {
        let Some(Value::Array(values)) = args.first() else {
            return Err(runtime_error("Expected an array as the first argument"));
        };
        let separator = text(args, 1, "separator")?;
        let mut parts = Vec::with_capacity(values.len());
        for value in values {
            match value {
                Value::String(value) => parts.push(value.clone()),
                _ => return Err(runtime_error("string.join only accepts arrays of strings")),
            }
        }
        Ok(Value::String(parts.join(separator)))
    });
    interpreter.register_function(vec!["string".into(), "repeat".into()], |args| {
        let value = text(args, 0, "value")?;
        let count = usize::try_from(match args.get(1) {
            Some(Value::Integer(value)) => *value,
            _ => return Err(runtime_error("Expected an integer repeat count")),
        })
        .map_err(|_| runtime_error("Repeat count cannot be negative"))?;
        Ok(Value::String(value.repeat(count)))
    });
}
