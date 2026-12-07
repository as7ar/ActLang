use crate::runtime_error;
use actlang_runtime::RuntimeError;
use std::process::{Command, Stdio};

pub(super) fn launch(application: &str) -> Result<(), RuntimeError> {
    #[cfg(target_os = "linux")]
    {
        let desktop_id = match application {
            "texteditor" => "org.gnome.TextEditor",
            _ => application,
        };
        let status = Command::new("gtk-launch")
            .arg(desktop_id)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if matches!(status, Ok(status) if status.success()) {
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
    let mut command = Command::new(application);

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
        .map_err(|error| runtime_error(format!("Failed to open '{application}': {error}")))
}
