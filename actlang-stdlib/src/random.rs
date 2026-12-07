use crate::runtime_error;
use actlang_runtime::{Interpreter, RuntimeError, Value};

fn integer(arguments: &[Value], index: usize, name: &str) -> Result<i64, RuntimeError> {
    match arguments.get(index) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(runtime_error(format!("Expected integer '{name}'"))),
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["random".into(), "int".into()], |args| {
        let min = integer(args, 0, "min")?;
        let max = integer(args, 1, "max")?;
        if min > max {
            return Err(runtime_error("'min' cannot be greater than 'max'"));
        }
        Ok(Value::Integer(fastrand::i64(min..=max)))
    });
    interpreter.register_function(vec!["random".into(), "float".into()], |_| {
        Ok(Value::Float(fastrand::f64()))
    });
    interpreter.register_function(vec!["random".into(), "bool".into()], |_| {
        Ok(Value::Boolean(fastrand::bool()))
    });
}
