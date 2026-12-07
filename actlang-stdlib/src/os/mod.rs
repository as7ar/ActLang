use std::process::{Command, Stdio};

use actlang_runtime::{Interpreter, RuntimeError, Value};

use crate::{expect_integer, expect_string, runtime_error};

fn command_error(operation: &str, error: impl std::fmt::Display) -> RuntimeError {
    runtime_error(format!("{operation}: {error}"))
}

fn launch(application: &str) -> Result<(), RuntimeError> {
    #[cfg(target_os = "linux")]
    {
        let desktop_id = match application {
            "texteditor" => "org.gnome.TextEditor",
            _ => application,
        };

        let desktop_launch = Command::new("gtk-launch")
            .arg(desktop_id)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();

        if matches!(desktop_launch, Ok(status) if status.success()) {
            return Ok(());
        }
    }

    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = Command::new("open");
        command.arg("-a").arg(application);
        command
    };

    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = Command::new(application);
        command
    };

    #[cfg(target_os = "linux")]
    let mut command = Command::new(match application {
        "texteditor" => "gnome-text-editor",
        _ => application,
    });

    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| command_error(&format!("Failed to open '{application}'"), error))
}

#[cfg(target_os = "linux")]
fn focus_window(predicate: impl Fn(&str, u32) -> bool) -> Result<(), RuntimeError> {
    let output = Command::new("wmctrl")
        .args(["-lp"])
        .output()
        .map_err(|error| command_error("Failed to execute wmctrl. Install wmctrl to focus windows", error))?;

    if !output.status.success() {
        return Err(runtime_error("wmctrl could not list windows"));
    }

    let windows = String::from_utf8_lossy(&output.stdout);
    for line in windows.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }

        let window_id = fields[0];
        let Some(pid) = fields[2].parse::<u32>().ok() else { continue };
        let title = fields[4..].join(" ");

        if predicate(&title, pid) {
            let status = Command::new("wmctrl")
                .args(["-ia", window_id])
                .status()
                .map_err(|error| command_error("Failed to focus window", error))?;

            if status.success() {
                return Ok(());
            }

            return Err(runtime_error("The window manager rejected the focus request"));
        }
    }

    Err(runtime_error("No matching window was found. Native Wayland windows may not be accessible through wmctrl"))
}

#[cfg(target_os = "windows")]
fn focus_window(selector: &str, by_process: bool) -> Result<(), RuntimeError> {
    let script = r#"
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class WindowFocus {
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
}
'@
$selector = $args[0]
$byProcess = $args[1] -eq "pid"
if ($byProcess) {
    $target = Get-Process -Id ([int]$selector) -ErrorAction SilentlyContinue
} else {
    $target = Get-Process | Where-Object { $_.MainWindowTitle -and $_.MainWindowTitle.IndexOf($selector, [StringComparison]::OrdinalIgnoreCase) -ge 0 } | Select-Object -First 1
}
if (-not $target -or $target.MainWindowHandle -eq 0) { exit 2 }
if (-not [WindowFocus]::SetForegroundWindow($target.MainWindowHandle)) { exit 3 }
"#;

    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script, selector, if by_process { "pid" } else { "title" }])
        .status()
        .map_err(|error| command_error("Failed to execute PowerShell", error))?;

    if status.success() {
        Ok(())
    } else {
        Err(runtime_error("No matching window was found or Windows denied the focus request"))
    }
}

#[cfg(target_os = "macos")]
fn apple_script_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(target_os = "macos")]
fn focus_window(selector: &str, by_process: bool) -> Result<(), RuntimeError> {
    let script = if by_process {
        format!(
            r#"tell application "System Events" to set frontmost of (first application process whose unix id is {}) to true"#,
            selector
        )
    } else {
        let title = apple_script_string(selector);
        format!(
            r#"tell application "System Events"
repeat with p in application processes
    repeat with w in windows of p
        if name of w contains "{title}" then
            set frontmost of p to true
            perform action "AXRaise" of w
            return
        end if
    end repeat
end repeat
error "No matching window"
end tell"#
        )
    };

    let status = Command::new("osascript")
        .args(["-e", &script])
        .status()
        .map_err(|error| command_error("Failed to execute AppleScript", error))?;

    if status.success() {
        Ok(())
    } else {
        Err(runtime_error("No matching window was found or macOS denied Accessibility access"))
    }
}

pub fn register(interpreter: &mut Interpreter) {
    interpreter.register_function(vec!["os".into(), "open".into()], |arguments| {
        let application = expect_string(arguments, 0, "application")?;
        launch(application)?;
        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus".into()], |arguments| {
        match arguments.first() {
            Some(Value::String(title)) => {
                #[cfg(target_os = "linux")]
                focus_window(|window_title, _| window_title.to_lowercase().contains(&title.to_lowercase()))?;

                #[cfg(any(target_os = "windows", target_os = "macos"))]
                focus_window(title, false)?;
            }
            Some(Value::Integer(value)) => {
                let pid = u32::try_from(*value)
                    .map_err(|_| runtime_error("'pid' must be a positive process ID"))?;

                #[cfg(target_os = "linux")]
                focus_window(|_, window_pid| window_pid == pid)?;

                #[cfg(target_os = "windows")]
                focus_window(&pid.to_string(), true)?;

                #[cfg(target_os = "macos")]
                focus_window(&pid.to_string(), true)?;
            }
            _ => return Err(runtime_error("'os.focus' expects a window title or process ID")),
        }

        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus_title".into()], |arguments| {
        let title = expect_string(arguments, 0, "title")?;

        #[cfg(target_os = "linux")]
        focus_window(|window_title, _| window_title.to_lowercase().contains(&title.to_lowercase()))?;

        #[cfg(any(target_os = "windows", target_os = "macos"))]
        focus_window(title, false)?;

        Ok(Value::Boolean(true))
    });

    interpreter.register_function(vec!["os".into(), "focus_process".into()], |arguments| {
        let pid = u32::try_from(expect_integer(arguments, 0, "pid")?)
            .map_err(|_| runtime_error("'pid' must be a positive process ID"))?;

        #[cfg(target_os = "linux")]
        focus_window(|_, window_pid| window_pid == pid)?;

        #[cfg(target_os = "windows")]
        focus_window(&pid.to_string(), true)?;

        #[cfg(target_os = "macos")]
        focus_window(&pid.to_string(), true)?;

        Ok(Value::Boolean(true))
    });
}
