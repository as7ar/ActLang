use crate::runtime_error;
use actlang_runtime::{Interpreter, RuntimeError, Value};
use std::io::{self, Write};

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["io".into(), "read_line".into()], |_| {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .map_err(|error| runtime_error(format!("Failed to read standard input: {error}")))?;
        if input.ends_with('\n') {
            input.pop();
        }
        if input.ends_with('\r') {
            input.pop();
        }
        Ok(Value::String(input))
    });
    interpreter.register_function(vec!["io".into(), "write".into()], |args| {
        for value in args {
            print!("{value}");
        }
        io::stdout()
            .flush()
            .map_err(|error| runtime_error(format!("Failed to flush standard output: {error}")))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["io".into(), "eprintln".into()], |args| {
        for value in args {
            eprint!("{value}");
        }
        eprintln!();
        Ok(Value::Null)
    });
}
