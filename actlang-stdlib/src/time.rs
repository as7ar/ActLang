use actlang_runtime::{Interpreter, Value};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["time".into(), "unix".into()], |_| {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Ok(Value::Integer(seconds.min(i64::MAX as u64) as i64))
    });
    interpreter.register_function(vec!["time".into(), "unix_ms".into()], |_| {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        Ok(Value::Integer(millis.min(i64::MAX as u128) as i64))
    });
}
