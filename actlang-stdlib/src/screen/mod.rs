mod display;

use actlang_runtime::{Interpreter, Value};

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["screen".into(), "count".into()], |_| {
        Ok(Value::Integer(display::all()?.len() as i64))
    });
    interpreter.register_function(vec!["screen".into(), "displays".into()], |_| {
        Ok(Value::Array(
            display::all()?.iter().map(display::to_value).collect(),
        ))
    });
    interpreter.register_function(vec!["screen".into(), "primary".into()], |_| {
        Ok(display::to_value(&display::primary()?))
    });
    interpreter.register_function(vec!["screen".into(), "width".into()], |_| {
        Ok(Value::Integer(i64::from(display::primary()?.width)))
    });
    interpreter.register_function(vec!["screen".into(), "height".into()], |_| {
        Ok(Value::Integer(i64::from(display::primary()?.height)))
    });
}
