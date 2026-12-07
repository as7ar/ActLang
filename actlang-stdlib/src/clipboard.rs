use crate::{expect_string, runtime_error};
use actlang_runtime::{Interpreter, Value};
use arboard::Clipboard;

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["clipboard".into(), "read_text".into()], |_| {
        let mut clipboard = Clipboard::new()
            .map_err(|error| runtime_error(format!("Failed to access clipboard: {error}")))?;
        let text = clipboard
            .get_text()
            .map_err(|error| runtime_error(format!("Failed to read clipboard text: {error}")))?;
        Ok(Value::String(text))
    });

    interpreter.register_function(vec!["clipboard".into(), "write_text".into()], |arguments| {
        let text = expect_string(arguments, 0, "text")?;
        let mut clipboard = Clipboard::new()
            .map_err(|error| runtime_error(format!("Failed to access clipboard: {error}")))?;
        clipboard
            .set_text(text.to_owned())
            .map_err(|error| runtime_error(format!("Failed to write clipboard text: {error}")))?;
        Ok(Value::Null)
    });

    interpreter.register_function(vec!["clipboard".into(), "clear".into()], |_| {
        let mut clipboard = Clipboard::new()
            .map_err(|error| runtime_error(format!("Failed to access clipboard: {error}")))?;
        clipboard
            .set_text(String::new())
            .map_err(|error| runtime_error(format!("Failed to clear clipboard: {error}")))?;
        Ok(Value::Null)
    });
}
