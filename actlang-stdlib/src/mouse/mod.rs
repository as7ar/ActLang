mod buttons;
mod drag;

use crate::{expect_integer, expect_string, runtime_error};
use actlang_runtime::{Interpreter, RuntimeError, Value};
use enigo::{Axis, Coordinate, Direction, Enigo, Mouse, Settings};
use std::{cell::RefCell, rc::Rc};

type EnigoState = Rc<RefCell<Option<Enigo>>>;

fn with_enigo(
    state: &EnigoState,
    operation: impl FnOnce(&mut Enigo) -> Result<(), enigo::InputError>,
) -> Result<Value, RuntimeError> {
    let mut state = state.borrow_mut();
    if state.is_none() {
        *state = Some(Enigo::new(&Settings::default()).map_err(|error| {
            runtime_error(format!("Failed to initialize mouse input: {error}"))
        })?);
    }
    operation(state.as_mut().unwrap())
        .map_err(|error| runtime_error(format!("Mouse input failed: {error}")))?;
    Ok(Value::Null)
}

pub fn register(interpreter: &mut Interpreter) {
    let state = Rc::new(RefCell::new(None));

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "move_to".into()], move |args| {
        let x = i32::try_from(expect_integer(args, 0, "x")?)
            .map_err(|_| runtime_error("'x' is outside the supported coordinate range"))?;
        let y = i32::try_from(expect_integer(args, 1, "y")?)
            .map_err(|_| runtime_error("'y' is outside the supported coordinate range"))?;
        with_enigo(&shared, |enigo| enigo.move_mouse(x, y, Coordinate::Abs))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "move_by".into()], move |args| {
        let x = i32::try_from(expect_integer(args, 0, "x")?)
            .map_err(|_| runtime_error("'x' is outside the supported coordinate range"))?;
        let y = i32::try_from(expect_integer(args, 1, "y")?)
            .map_err(|_| runtime_error("'y' is outside the supported coordinate range"))?;
        with_enigo(&shared, |enigo| enigo.move_mouse(x, y, Coordinate::Rel))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "click".into()], move |args| {
        let button = buttons::from_name(expect_string(args, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Click))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "click_at".into()], move |args| {
        let x = i32::try_from(expect_integer(args, 0, "x")?)
            .map_err(|_| runtime_error("'x' is outside the supported coordinate range"))?;
        let y = i32::try_from(expect_integer(args, 1, "y")?)
            .map_err(|_| runtime_error("'y' is outside the supported coordinate range"))?;
        let button = buttons::from_name(expect_string(args, 2, "button")?)?;
        with_enigo(&shared, |enigo| {
            enigo.move_mouse(x, y, Coordinate::Abs)?;
            enigo.button(button, Direction::Click)
        })
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "press".into()], move |args| {
        let button = buttons::from_name(expect_string(args, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Press))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "release".into()], move |args| {
        let button = buttons::from_name(expect_string(args, 0, "button")?)?;
        with_enigo(&shared, |enigo| enigo.button(button, Direction::Release))
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "scroll".into()], move |args| {
        let amount = i32::try_from(expect_integer(args, 0, "amount")?)
            .map_err(|_| runtime_error("'amount' is outside the supported scroll range"))?;
        with_enigo(&shared, |enigo| enigo.scroll(amount, Axis::Vertical))
    });

    let shared = state.clone();
    interpreter.register_function(
        vec!["mouse".into(), "scroll_horizontal".into()],
        move |args| {
            let amount = i32::try_from(expect_integer(args, 0, "amount")?)
                .map_err(|_| runtime_error("'amount' is outside the supported scroll range"))?;
            with_enigo(&shared, |enigo| enigo.scroll(amount, Axis::Horizontal))
        },
    );

    drag::register(interpreter, &state);
}
