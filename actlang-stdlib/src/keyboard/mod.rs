use std::{cell::RefCell, rc::Rc};

use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use crate::{expect_string, runtime_error};

type EnigoState = Rc<RefCell<Option<Enigo>>>;

fn key_from_name(name: &str) -> Result<Key, RuntimeError> {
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

fn with_enigo(
    state: &EnigoState,
    operation: impl FnOnce(&mut Enigo) -> Result<(), enigo::InputError>,
) -> Result<Value, RuntimeError> {
    let mut state = state.borrow_mut();
    if state.is_none() {
        *state = Some(Enigo::new(&Settings::default())
            .map_err(|error| runtime_error(format!("Failed to initialize keyboard input: {error}")))?);
    }
    operation(state.as_mut().unwrap())
        .map_err(|error| runtime_error(format!("Keyboard input failed: {error}")))?;
    Ok(Value::Null)
}

pub fn register(interpreter: &mut Interpreter) {
    let state = Rc::new(RefCell::new(None));

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "type_text".into()], move |arguments| {
        let text = expect_string(arguments, 0, "text")?;
        with_enigo(&shared, |enigo| enigo.text(text))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "press".into()], move |arguments| {
        let key = key_from_name(expect_string(arguments, 0, "key")?)?;
        with_enigo(&shared, |enigo| enigo.key(key, Direction::Press))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "release".into()], move |arguments| {
        let key = key_from_name(expect_string(arguments, 0, "key")?)?;
        with_enigo(&shared, |enigo| enigo.key(key, Direction::Release))
    });

    interpreter.register_function(vec!["keyboard".into(), "click".into()], move |arguments| {
        let key = key_from_name(expect_string(arguments, 0, "key")?)?;
        with_enigo(&state, |enigo| enigo.key(key, Direction::Click))
    });
}
