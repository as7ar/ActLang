use std::collections::HashMap;

use actlang_runtime::{Interpreter, RuntimeError, Value};
use display_info::DisplayInfo;
use crate::runtime_error;

fn displays() -> Result<Vec<DisplayInfo>, RuntimeError> {
    DisplayInfo::all().map_err(|error| runtime_error(format!("Failed to retrieve display information: {error}")))
}

fn primary_display() -> Result<DisplayInfo, RuntimeError> {
    let displays = displays()?;
    displays.iter().find(|display| display.is_primary).cloned()
        .or_else(|| displays.into_iter().next())
        .ok_or_else(|| runtime_error("No displays are available"))
}

fn display_value(display: &DisplayInfo) -> Value {
    let mut fields = HashMap::new();
    fields.insert("id".into(), Value::Integer(i64::from(display.id)));
    fields.insert("name".into(), Value::String(display.name.clone()));
    fields.insert("x".into(), Value::Integer(i64::from(display.x)));
    fields.insert("y".into(), Value::Integer(i64::from(display.y)));
    fields.insert("width".into(), Value::Integer(i64::from(display.width)));
    fields.insert("height".into(), Value::Integer(i64::from(display.height)));
    fields.insert("scale_factor".into(), Value::Float(f64::from(display.scale_factor)));
    fields.insert("refresh_rate".into(), Value::Float(f64::from(display.frequency)));
    fields.insert("is_primary".into(), Value::Boolean(display.is_primary));
    Value::Struct { name: "Display".into(), fields }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["screen".into(), "count".into()], |_| {
        Ok(Value::Integer(displays()?.len() as i64))
    });
    interpreter.register_function(vec!["screen".into(), "displays".into()], |_| {
        Ok(Value::Array(displays()?.iter().map(display_value).collect()))
    });
    interpreter.register_function(vec!["screen".into(), "primary".into()], |_| {
        Ok(display_value(&primary_display()?))
    });
    interpreter.register_function(vec!["screen".into(), "width".into()], |_| {
        Ok(Value::Integer(i64::from(primary_display()?.width)))
    });
    interpreter.register_function(vec!["screen".into(), "height".into()], |_| {
        Ok(Value::Integer(i64::from(primary_display()?.height)))
    });
}
