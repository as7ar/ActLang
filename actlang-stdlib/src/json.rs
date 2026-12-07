use crate::{expect_string, runtime_error};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use std::collections::HashMap;

fn to_json(value: &Value) -> Result<serde_json::Value, RuntimeError> {
    match value {
        Value::Integer(value) => Ok(serde_json::Value::from(*value)),
        Value::Float(value) => serde_json::Number::from_f64(*value)
            .map(serde_json::Value::Number)
            .ok_or_else(|| runtime_error("JSON cannot represent NaN or infinity")),
        Value::Boolean(value) => Ok(serde_json::Value::from(*value)),
        Value::String(value) => Ok(serde_json::Value::from(value.clone())),
        Value::Character(value) => Ok(serde_json::Value::from(value.to_string())),
        Value::Null => Ok(serde_json::Value::Null),
        Value::Array(values) => values
            .iter()
            .map(to_json)
            .collect::<Result<Vec<_>, _>>()
            .map(serde_json::Value::Array),
        Value::Struct { fields, .. } => {
            let mut object = serde_json::Map::new();
            for (key, value) in fields {
                object.insert(key.clone(), to_json(value)?);
            }
            Ok(serde_json::Value::Object(object))
        }
    }
}

fn from_json(value: serde_json::Value) -> Value {
    match value {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(value) => Value::Boolean(value),
        serde_json::Value::Number(value) => {
            if let Some(integer) = value.as_i64() {
                Value::Integer(integer)
            } else {
                Value::Float(value.as_f64().unwrap_or_default())
            }
        }
        serde_json::Value::String(value) => Value::String(value),
        serde_json::Value::Array(values) => {
            Value::Array(values.into_iter().map(from_json).collect())
        }
        serde_json::Value::Object(values) => {
            let fields: HashMap<String, Value> = values
                .into_iter()
                .map(|(key, value)| (key, from_json(value)))
                .collect();
            Value::Struct {
                name: "JsonObject".into(),
                fields,
            }
        }
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["json".into(), "parse".into()], |args| {
        let source = expect_string(args, 0, "source")?;
        let value = serde_json::from_str(source)
            .map_err(|error| runtime_error(format!("Invalid JSON: {error}")))?;
        Ok(from_json(value))
    });
    interpreter.register_function(vec!["json".into(), "stringify".into()], |args| {
        let value = args
            .first()
            .ok_or_else(|| runtime_error("Missing JSON value"))?;
        let json = to_json(value)?;
        let source = serde_json::to_string(&json)
            .map_err(|error| runtime_error(format!("Failed to serialize JSON: {error}")))?;
        Ok(Value::String(source))
    });
    interpreter.register_function(vec!["json".into(), "pretty".into()], |args| {
        let value = args
            .first()
            .ok_or_else(|| runtime_error("Missing JSON value"))?;
        let json = to_json(value)?;
        let source = serde_json::to_string_pretty(&json)
            .map_err(|error| runtime_error(format!("Failed to serialize JSON: {error}")))?;
        Ok(Value::String(source))
    });
}
