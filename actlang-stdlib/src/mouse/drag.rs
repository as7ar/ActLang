use actlang_runtime::{Interpreter, RuntimeError, Value};
use enigo::{Button, Coordinate, Direction, Mouse};

use super::{EnigoState, with_enigo};
use crate::{expect_integer, runtime_error};

fn coordinate(arguments: &[Value], index: usize, name: &str) -> Result<i32, RuntimeError> {
    i32::try_from(expect_integer(arguments, index, name)?).map_err(|_| {
        runtime_error(format!(
            "'{name}' is outside the supported coordinate range"
        ))
    })
}

pub(super) fn register(interpreter: &mut Interpreter, state: &EnigoState) {
    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "drag_to".into()], move |arguments| {
        let x = coordinate(arguments, 0, "x")?;
        let y = coordinate(arguments, 1, "y")?;
        with_enigo(&shared, |enigo| {
            enigo.button(Button::Left, Direction::Press)?;
            let movement = enigo.move_mouse(x, y, Coordinate::Abs);
            let release = enigo.button(Button::Left, Direction::Release);
            movement?;
            release
        })
    });

    let shared = state.clone();
    interpreter.register_function(vec!["mouse".into(), "drag".into()], move |arguments| {
        let start_x = coordinate(arguments, 0, "start_x")?;
        let start_y = coordinate(arguments, 1, "start_y")?;
        let end_x = coordinate(arguments, 2, "end_x")?;
        let end_y = coordinate(arguments, 3, "end_y")?;
        with_enigo(&shared, |enigo| {
            enigo.move_mouse(start_x, start_y, Coordinate::Abs)?;
            enigo.button(Button::Left, Direction::Press)?;
            let movement = enigo.move_mouse(end_x, end_y, Coordinate::Abs);
            let release = enigo.button(Button::Left, Direction::Release);
            movement?;
            release
        })
    });
}
