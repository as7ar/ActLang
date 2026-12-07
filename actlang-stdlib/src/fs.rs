use crate::{expect_string, runtime_error};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use std::{fs, path::Path};

fn io_error(operation: &str, error: impl std::fmt::Display) -> RuntimeError {
    runtime_error(format!("{operation}: {error}"))
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["fs".into(), "read".into()], |args| {
        let path = expect_string(args, 0, "path")?;
        fs::read_to_string(path)
            .map(Value::String)
            .map_err(|error| io_error("Failed to read file", error))
    });
    interpreter.register_function(vec!["fs".into(), "write".into()], |args| {
        let path = expect_string(args, 0, "path")?;
        let content = expect_string(args, 1, "content")?;
        fs::write(path, content).map_err(|error| io_error("Failed to write file", error))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "append".into()], |args| {
        use std::io::Write;
        let path = expect_string(args, 0, "path")?;
        let content = expect_string(args, 1, "content")?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|error| io_error("Failed to open file for appending", error))?;
        file.write_all(content.as_bytes())
            .map_err(|error| io_error("Failed to append to file", error))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "exists".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).exists(),
        ))
    });
    interpreter.register_function(vec!["fs".into(), "is_file".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).is_file(),
        ))
    });
    interpreter.register_function(vec!["fs".into(), "is_dir".into()], |args| {
        Ok(Value::Boolean(
            Path::new(expect_string(args, 0, "path")?).is_dir(),
        ))
    });
    interpreter.register_function(vec!["fs".into(), "create_dir".into()], |args| {
        fs::create_dir_all(expect_string(args, 0, "path")?)
            .map_err(|error| io_error("Failed to create directory", error))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "remove".into()], |args| {
        let path = expect_string(args, 0, "path")?;
        let path_ref = Path::new(path);
        if path_ref.is_dir() {
            fs::remove_dir_all(path_ref)
                .map_err(|error| io_error("Failed to remove directory", error))?;
        } else {
            fs::remove_file(path_ref).map_err(|error| io_error("Failed to remove file", error))?;
        }
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "copy".into()], |args| {
        let from = expect_string(args, 0, "source")?;
        let to = expect_string(args, 1, "destination")?;
        fs::copy(from, to).map_err(|error| io_error("Failed to copy file", error))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "rename".into()], |args| {
        let from = expect_string(args, 0, "source")?;
        let to = expect_string(args, 1, "destination")?;
        fs::rename(from, to).map_err(|error| io_error("Failed to rename path", error))?;
        Ok(Value::Null)
    });
    interpreter.register_function(vec!["fs".into(), "list".into()], |args| {
        let path = expect_string(args, 0, "path")?;
        let entries =
            fs::read_dir(path).map_err(|error| io_error("Failed to read directory", error))?;
        let mut values = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| io_error("Failed to read directory entry", error))?;
            values.push(Value::String(
                entry.file_name().to_string_lossy().into_owned(),
            ));
        }
        Ok(Value::Array(values))
    });
}
