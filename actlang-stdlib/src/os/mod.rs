mod focus;
mod launch;

use self::{
    focus::{focus_window, window_exists},
    launch::launch,
};
use crate::{expect_integer, expect_string, runtime_error};
use actlang_runtime::{Interpreter, Value};
use std::{
    thread,
    time::{Duration, Instant},
};

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["os".into(), "open".into()], |arguments| {
        launch(expect_string(arguments, 0, "application")?)?;
        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus".into()], |arguments| {
        match arguments.first() {
            Some(Value::String(title)) => {
                #[cfg(target_os = "linux")]
                focus_window(|window_title, _| {
                    window_title.to_lowercase().contains(&title.to_lowercase())
                })?;
                #[cfg(any(target_os = "windows", target_os = "macos"))]
                focus_window(title, false)?;
            }
            Some(Value::Integer(value)) => {
                let pid = u32::try_from(*value)
                    .map_err(|_| runtime_error("'pid' must be a positive process ID"))?;
                #[cfg(target_os = "linux")]
                focus_window(|_, window_pid| window_pid == pid)?;
                #[cfg(any(target_os = "windows", target_os = "macos"))]
                focus_window(&pid.to_string(), true)?;
            }
            _ => {
                return Err(runtime_error(
                    "'os.focus' expects a window title or process ID",
                ));
            }
        }
        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus_title".into()], |arguments| {
        let title = expect_string(arguments, 0, "title")?;
        #[cfg(target_os = "linux")]
        focus_window(|window_title, _| {
            window_title.to_lowercase().contains(&title.to_lowercase())
        })?;
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        focus_window(title, false)?;
        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus_process".into()], |arguments| {
        let pid = u32::try_from(expect_integer(arguments, 0, "pid")?)
            .map_err(|_| runtime_error("'pid' must be a positive process ID"))?;
        #[cfg(target_os = "linux")]
        focus_window(|_, window_pid| window_pid == pid)?;
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        focus_window(&pid.to_string(), true)?;
        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "wait_for_window".into()], |arguments| {
        let title = expect_string(arguments, 0, "title")?;
        let timeout_ms = u64::try_from(expect_integer(arguments, 1, "timeout_ms")?)
            .map_err(|_| runtime_error("'timeout_ms' cannot be negative"))?;
        let timeout = Duration::from_millis(timeout_ms);
        let started = Instant::now();

        loop {
            if window_exists(title)? {
                return Ok(Value::Boolean(true));
            }

            let elapsed = started.elapsed();
            if elapsed >= timeout {
                return Ok(Value::Boolean(false));
            }

            thread::sleep(Duration::from_millis(50).min(timeout - elapsed));
        }
    });
}
