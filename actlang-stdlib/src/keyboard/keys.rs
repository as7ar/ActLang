use crate::runtime_error;
use actlang_runtime::RuntimeError;
use enigo::Key;

pub(super) fn from_name(name: &str) -> Result<Key, RuntimeError> {
    let key = match name.to_ascii_lowercase().as_str() {
        "enter" | "return" => Key::Return,
        "escape" | "esc" => Key::Escape,
        "space" => Key::Space,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "insert" => Key::Insert,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "control" | "ctrl" => Key::Control,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "meta" | "super" | "command" => Key::Meta,
        "capslock" => Key::CapsLock,
        "printscreen" => Key::PrintScr,
        "numlock" => Key::Numlock,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f4" => Key::F4,
        "f5" => Key::F5,
        "f6" => Key::F6,
        "f7" => Key::F7,
        "f8" => Key::F8,
        "f9" => Key::F9,
        "f10" => Key::F10,
        "f11" => Key::F11,
        "f12" => Key::F12,
        value if value.chars().count() == 1 => Key::Unicode(value.chars().next().unwrap()),
        _ => return Err(runtime_error(format!("Unsupported key: {name}"))),
    };
    Ok(key)
}
