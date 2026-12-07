mod keys;

use std::{cell::RefCell, rc::Rc};
use enigo::{Direction, Enigo, Keyboard, Settings};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use crate::{expect_string, runtime_error};

type EnigoState = Rc<RefCell<Option<Enigo>>>;

fn with_enigo(state: &EnigoState, operation: impl FnOnce(&mut Enigo) -> Result<(), enigo::InputError>) -> Result<Value, RuntimeError> {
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

    interpreter.register_function(vec!["keyboard".into(), "click".into()], move |args| {
        let key = keys::from_name(expect_string(args, 0, "key")?)?;
        with_enigo(&state, |enigo| enigo.key(key, Direction::Click))
    });
}
