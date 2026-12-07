use crate::runtime_error;
use actlang_runtime::{Interpreter, RuntimeError, Value};

fn values(arguments: &[Value]) -> Result<&[Value], RuntimeError> {
    match arguments.first() {
        Some(Value::Array(values)) => Ok(values),
        _ => Err(runtime_error("Expected an array as the first argument")),
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["array".into(), "len".into()], |args| {
        Ok(Value::Integer(values(args)?.len() as i64))
    });
    interpreter.register_function(vec!["array".into(), "is_empty".into()], |args| {
        Ok(Value::Boolean(values(args)?.is_empty()))
    });
    interpreter.register_function(vec!["array".into(), "contains".into()], |args| {
        let values = values(args)?;
        let target = args
            .get(1)
            .ok_or_else(|| runtime_error("Missing array search value"))?;
        Ok(Value::Boolean(values.contains(target)))
    });
    interpreter.register_function(vec!["array".into(), "first".into()], |args| {
        Ok(values(args)?.first().cloned().unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["array".into(), "last".into()], |args| {
        Ok(values(args)?.last().cloned().unwrap_or(Value::Null))
    });
    interpreter.register_function(vec!["array".into(), "get".into()], |args| {
        let values = values(args)?;
        let index = match args.get(1) {
            Some(Value::Integer(index)) => usize::try_from(*index).ok(),
            _ => return Err(runtime_error("Expected an integer array index")),
        };
        Ok(index
            .and_then(|index| values.get(index))
            .cloned()
            .unwrap_or(Value::Null))
    });
}
