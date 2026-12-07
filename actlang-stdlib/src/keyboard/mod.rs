mod keys;

use crate::{expect_string, runtime_error};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use std::{cell::RefCell, rc::Rc};

type EnigoState = Rc<RefCell<Option<Enigo>>>;

fn with_enigo(
    state: &EnigoState,
    operation: impl FnOnce(&mut Enigo) -> Result<(), enigo::InputError>,
) -> Result<Value, RuntimeError> {
    let mut state = state.borrow_mut();
    if state.is_none() {
        *state = Some(Enigo::new(&Settings::default()).map_err(|error| {
            runtime_error(format!("Failed to initialize keyboard input: {error}"))
        })?);
    }
    operation(state.as_mut().unwrap())
        .map_err(|error| runtime_error(format!("Keyboard input failed: {error}")))?;
    Ok(Value::Null)
}

pub fn register(interpreter: &mut Interpreter) {
    let state = Rc::new(RefCell::new(None));

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "type_text".into()], move |args| {
        let text = expect_string(args, 0, "text")?;
        with_enigo(&shared, |enigo| enigo.text(text))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "press".into()], move |args| {
        let key = keys::from_name(expect_string(args, 0, "key")?)?;
        with_enigo(&shared, |enigo| enigo.key(key, Direction::Press))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "release".into()], move |args| {
        let key = keys::from_name(expect_string(args, 0, "key")?)?;
        with_enigo(&shared, |enigo| enigo.key(key, Direction::Release))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["keyboard".into(), "click".into()], move |args| {
        let key = keys::from_name(expect_string(args, 0, "key")?)?;
        with_enigo(&shared, |enigo| enigo.key(key, Direction::Click))
    });

    interpreter.register_function(vec!["keyboard".into(), "hotkey".into()], move |args| {
        let Some(Value::Array(values)) = args.first() else {
            return Err(runtime_error("'keys' must be an array of key names"));
        };
        if values.is_empty() {
            return Err(runtime_error("'keys' must contain at least one key"));
        }
        let keys = values
            .iter()
            .map(|value| match value {
                Value::String(name) => keys::from_name(name),
                _ => Err(runtime_error("'keys' must contain only strings")),
            })
            .collect::<Result<Vec<Key>, RuntimeError>>()?;

        with_enigo(&state, |enigo| {
            let mut pressed = Vec::with_capacity(keys.len());
            for key in keys.iter().copied() {
                if let Err(error) = enigo.key(key, Direction::Press) {
                    for pressed_key in pressed.iter().rev().copied() {
                        let _ = enigo.key(pressed_key, Direction::Release);
                    }
                    return Err(error);
                }
                pressed.push(key);
            }

            let mut first_error = None;
            for key in pressed.into_iter().rev() {
                if let Err(error) = enigo.key(key, Direction::Release) {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
            }
            match first_error {
                Some(error) => Err(error),
                None => Ok(()),
            }
        })
    });
}
