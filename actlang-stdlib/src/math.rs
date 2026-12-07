use crate::runtime_error;
use actlang_runtime::{Interpreter, RuntimeError, Value};

fn number(arguments: &[Value], index: usize, name: &str) -> Result<f64, RuntimeError> {
    match arguments.get(index) {
        Some(Value::Integer(value)) => Ok(*value as f64),
        Some(Value::Float(value)) => Ok(*value),
        _ => Err(runtime_error(format!("Missing or invalid '{name}' number"))),
    }
}

pub fn register(interpreter: &mut Interpreter) {
    let unary: [(&str, fn(f64) -> f64); 10] = [
        ("abs", f64::abs),
        ("sqrt", f64::sqrt),
        ("floor", f64::floor),
        ("ceil", f64::ceil),
        ("round", f64::round),
        ("sin", f64::sin),
        ("cos", f64::cos),
        ("tan", f64::tan),
        ("ln", f64::ln),
        ("log10", f64::log10),
    ];
    for (name, operation) in unary {
        interpreter.register_function(vec!["math".into(), name.into()], move |arguments| {
            Ok(Value::Float(operation(number(arguments, 0, "value")?)))
        });
    }

    for (name, operation) in [("min", f64::min as fn(f64, f64) -> f64), ("max", f64::max)] {
        interpreter.register_function(vec!["math".into(), name.into()], move |arguments| {
            Ok(Value::Float(operation(
                number(arguments, 0, "left")?,
                number(arguments, 1, "right")?,
            )))
        });
    }

    interpreter.register_function(vec!["math".into(), "pow".into()], |arguments| {
        Ok(Value::Float(
            number(arguments, 0, "base")?.powf(number(arguments, 1, "exponent")?),
        ))
    });
    interpreter.register_function(vec!["math".into(), "atan2".into()], |arguments| {
        Ok(Value::Float(
            number(arguments, 0, "y")?.atan2(number(arguments, 1, "x")?),
        ))
    });
    interpreter.register_function(vec!["math".into(), "clamp".into()], |arguments| {
        let value = number(arguments, 0, "value")?;
        let min = number(arguments, 1, "min")?;
        let max = number(arguments, 2, "max")?;
        if min > max {
            return Err(runtime_error("'min' cannot be greater than 'max'"));
        }
        Ok(Value::Float(value.clamp(min, max)))
    });
    interpreter.register_function(vec!["math".into(), "pi".into()], |_| {
        Ok(Value::Float(std::f64::consts::PI))
    });
    interpreter.register_function(vec!["math".into(), "e".into()], |_| {
        Ok(Value::Float(std::f64::consts::E))
    });
}
