use std::{cell::RefCell, rc::Rc};

use enigo::{Axis, Button, Coordinate, Direction, Enigo, Mouse, Settings};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use crate::{expect_integer, expect_string, runtime_error};

type EnigoState = Rc<RefCell<Option<Enigo>>>;

fn button_from_name(name: &str) -> Result<Button, RuntimeError> {
    match name.to_ascii_lowercase().as_str() {
        "left" => Ok(Button::Left),
        "right" => Ok(Button::Right),
        "middle" => Ok(Button::Middle),
        "back" => Ok(Button::Back),
        "forward" => Ok(Button::Forward),
        _ => Err(runtime_error(format!("Unsupported mouse button: {name}"))),
    }
}

fn with_enigo(
    state: &EnigoState,
    operation: impl FnOnce(&mut Enigo) -> Result<(), enigo::InputError>,
) -> Result<Value, RuntimeError> {
    let mut state = state.borrow_mut();
    if state.is_none() {
        *state = Some(Enigo::new(&Settings::default())
            .map_err(|error| runtime_error(format!("Failed to initialize mouse input: {error}")))?);
    }
    operation(state.as_mut().unwrap())
        .map_err(|error| runtime_error(format!("Mouse input failed: {error}")))?;
    Ok(Value::Null)
}

pub fn register(interpreter: &mut Interpreter) {
    let state = Rc::new(RefCell::new(None));

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "move_to".into()], move |arguments| {
        let x = i32::try_from(expect_integer(arguments, 0, "x")?)
            .map_err(|_| runtime_error("'x' is outside the supported coordinate range"))?;
        let y = i32::try_from(expect_integer(arguments, 1, "y")?)
            .map_err(|_| runtime_error("'y' is outside the supported coordinate range"))?;
        with_enigo(&shared, |enigo| enigo.move_mouse(x, y, Coordinate::Abs))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "move_by".into()], move |arguments| {
        let x = i32::try_from(expect_integer(arguments, 0, "x")?)
            .map_err(|_| runtime_error("'x' is outside the supported coordinate range"))?;
        let y = i32::try_from(expect_integer(arguments, 1, "y")?)
            .map_err(|_| runtime_error("'y' is outside the supported coordinate range"))?;
        with_enigo(&shared, |enigo| enigo.move_mouse(x, y, Coordinate::Rel))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "click".into()], move |arguments| {
        let button = button_from_name(expect_string(arguments, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Click))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "press".into()], move |arguments| {
        let button = button_from_name(expect_string(arguments, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Press))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "release".into()], move |arguments| {
        let button = button_from_name(expect_string(arguments, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Release))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "scroll".into()], move |arguments| {
        let amount = i32::try_from(expect_integer(arguments, 0, "amount")?)
            .map_err(|_| runtime_error("'amount' is outside the supported scroll range"))?;
        with_enigo(&shared, |enigo| enigo.scroll(amount, Axis::Vertical))
    });

    interpreter.register_function(vec!["mouse".into(), "scroll_horizontal".into()], move |arguments| {
        let amount = i32::try_from(expect_integer(arguments, 0, "amount")?)
            .map_err(|_| runtime_error("'amount' is outside the supported scroll range"))?;
        with_enigo(&state, |enigo| enigo.scroll(amount, Axis::Horizontal))
    });
}
