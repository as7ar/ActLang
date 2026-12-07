pub mod array;
pub mod clipboard;
pub mod env;
pub mod fs;
pub mod io;
pub mod json;
pub mod keyboard;
pub mod math;
pub mod mouse;
pub mod os;
pub mod path;
pub mod process;
pub mod random;
pub mod screen;
pub mod string;
pub mod time;
pub mod timer;

use actlang_core::Span;
use actlang_runtime::{Interpreter, RuntimeError, Value};

fn runtime_error(message: impl Into<String>) -> RuntimeError {
    RuntimeError::new(message, Span::new(0, 0))
}

fn expect_string<'a>(
    arguments: &'a [Value],
    index: usize,
    name: &str,
) -> Result<&'a str, RuntimeError> {
    match arguments.get(index) {
        Some(Value::String(value)) => Ok(value),
        _ => Err(runtime_error(format!(
            "Missing or invalid '{name}' argument"
        ))),
    }
}

fn expect_integer(arguments: &[Value], index: usize, name: &str) -> Result<i64, RuntimeError> {
    match arguments.get(index) {
        Some(Value::Integer(value)) => Ok(*value),
        _ => Err(runtime_error(format!(
            "Missing or invalid '{name}' argument"
        ))),
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["stdlib".into(), "print".into()], |arguments| {
        for value in arguments {
            print!("{value}");
        }
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["stdlib".into(), "println".into()], |arguments| {
        for value in arguments {
            println!("{value}");
        }
        Ok(Value::Null)
    });

    array::register(interpreter);
    clipboard::register(interpreter);
    env::register(interpreter);
    fs::register(interpreter);
    io::register(interpreter);
    json::register(interpreter);
    keyboard::register(interpreter);
    math::register(interpreter);
    mouse::register(interpreter);
    os::register(interpreter);
    path::register(interpreter);
    process::register(interpreter);
    random::register(interpreter);
    screen::register(interpreter);
    string::register(interpreter);
    time::register(interpreter);
    timer::register(interpreter);
}
