use std::collections::HashMap;
use std::process::{Command, Output};

use actlang_runtime::{Interpreter, Value};

use crate::{expect_string, runtime_error};

fn process_output(output: Output) -> Value {
    let mut fields = HashMap::new();
    fields.insert("success".into(), Value::Boolean(output.status.success()));
    fields.insert(
        "code".into(),
        output.status.code().map(|code| Value::Integer(i64::from(code))).unwrap_or(Value::Null),
    );
    fields.insert(
        "stdout".into(),
        Value::String(String::from_utf8_lossy(&output.stdout).into_owned()),
    );
    fields.insert(
        "stderr".into(),
        Value::String(String::from_utf8_lossy(&output.stderr).into_owned()),
    );

    Value::Struct {
        name: "ProcessOutput".into(),
        fields,
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["process".into(), "id".into()], |_| {
        Ok(Value::Integer(i64::from(std::process::id())))
    });

    interpreter.register_function(vec!["process".into(), "run".into()], |args| {
        let program = expect_string(args, 0, "program")?;
        let mut command = Command::new(program);

        if let Some(value) = args.get(1) {
            let Value::Array(values) = value else {
                return Err(runtime_error("'args' must be an array of strings"));
            };

            let mut strings = Vec::with_capacity(values.len());
            for value in values {
                let Value::String(value) = value else {
                    return Err(runtime_error("'args' must contain only strings"));
                };
                strings.push(value.as_str());
            }

            command.args(strings);
        }

        let output = command
            .output()
            .map_err(|error| runtime_error(format!("Failed to execute '{program}': {error}")))?;

        Ok(process_output(output))
    });

    interpreter.register_function(vec!["shell".into(), "run".into()], |args| {
        let command = expect_string(args, 0, "command")?;

        #[cfg(windows)]
        let output = Command::new("cmd.exe")
            .args(["/C", command])
            .output();

        #[cfg(not(windows))]
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(command)
            .output();

        let output = output.map_err(|error| {
            runtime_error(format!("Failed to execute shell command: {error}"))
        })?;

        Ok(process_output(output))
    });
}
