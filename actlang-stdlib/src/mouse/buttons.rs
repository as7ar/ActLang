use crate::runtime_error;
use actlang_runtime::RuntimeError;
use enigo::Button;

pub(super) fn from_name(name: &str) -> Result<Button, RuntimeError> {
    match name.to_ascii_lowercase().as_str() {
        "left" => Ok(Button::Left),
        "right" => Ok(Button::Right),
        "middle" => Ok(Button::Middle),
        "back" => Ok(Button::Back),
        "forward" => Ok(Button::Forward),
        _ => Err(runtime_error(format!("Unsupported mouse button: {name}"))),
    }
}
