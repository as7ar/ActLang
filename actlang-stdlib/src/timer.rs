use crate::runtime_error;
use actlang_runtime::{Interpreter, RuntimeError, Value};
use std::{rc::Rc, thread, time::Instant};

fn milliseconds(arguments: &[Value]) -> Result<u64, RuntimeError> {
    match arguments.first() {
        Some(Value::Integer(value)) => {
            u64::try_from(*value).map_err(|_| runtime_error("Duration cannot be negative"))
        }
        _ => Err(runtime_error(
            "Expected duration in milliseconds as an integer",
        )),
    }
}

pub fn register(interpreter: &mut Interpreter) {
    let started = Rc::new(Instant::now());
    let now_started = started.clone();
    let elapsed_started = started.clone();
    interpreter.register_function(vec!["timer".into(), "sleep".into()], |args| {
        thread::sleep(std::time::Duration::from_millis(milliseconds(args)?));
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["timer".into(), "now".into()], move |_| {
        Ok(Value::Integer(
            now_started.elapsed().as_millis().min(i64::MAX as u128) as i64,
        ))
    });
    interpreter.register_function(vec!["timer".into(), "elapsed".into()], move |args| {
        let start = match args.first() {
            Some(Value::Integer(value)) => u128::try_from(*value)
                .map_err(|_| runtime_error("Start time cannot be negative"))?,
            _ => {
                return Err(runtime_error(
                    "Expected a start value returned by timer.now()",
                ));
            }
        };
        let now = elapsed_started.elapsed().as_millis();
        Ok(Value::Integer(
            now.saturating_sub(start).min(i64::MAX as u128) as i64,
        ))
    });
}
