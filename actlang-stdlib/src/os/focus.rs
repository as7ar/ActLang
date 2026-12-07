use crate::runtime_error;
use actlang_runtime::RuntimeError;
use std::process::Command;

#[cfg(target_os = "linux")]
pub(super) fn focus_window(predicate: impl Fn(&str, u32) -> bool) -> Result<(), RuntimeError> {
    let output = Command::new("wmctrl")
        .args(["-lp"])
        .output()
        .map_err(|error| {
            runtime_error(format!(
                "Failed to execute wmctrl. Install wmctrl to focus windows: {error}"
            ))
        })?;
    if !output.status.success() {
        return Err(runtime_error("wmctrl could not list windows"));
    }
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }
        let window_id = fields[0];
        let Some(pid) = fields[2].parse::<u32>().ok() else {
            continue;
        };
        let title = fields[4..].join(" ");
        if predicate(&title, pid) {
            let status = Command::new("wmctrl")
                .args(["-ia", window_id])
                .status()
                .map_err(|error| runtime_error(format!("Failed to focus window: {error}")))?;
            if status.success() {
                return Ok(());
            }
            return Err(runtime_error(
                "The window manager rejected the focus request",
            ));
        }
    }
    Err(runtime_error(
        "No matching window was found. Native Wayland windows may not be accessible through wmctrl",
    ))
}

#[cfg(target_os = "windows")]
pub(super) fn focus_window(selector: &str, by_process: bool) -> Result<(), RuntimeError> {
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
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
            selector,
            if by_process { "pid" } else { "title" },
        ])
        .status()
        .map_err(|error| runtime_error(format!("Failed to execute PowerShell: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(runtime_error(
            "No matching window was found or Windows denied the focus request",
        ))
    }
}

#[cfg(target_os = "macos")]
fn apple_script_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(target_os = "macos")]
pub(super) fn focus_window(selector: &str, by_process: bool) -> Result<(), RuntimeError> {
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
        .map_err(|error| runtime_error(format!("Failed to execute AppleScript: {error}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(runtime_error(
            "No matching window was found or macOS denied Accessibility access",
        ))
    }
}

#[cfg(target_os = "linux")]
pub(super) fn window_exists(title: &str) -> Result<bool, RuntimeError> {
    let output = Command::new("wmctrl").arg("-l").output().map_err(|error| {
        runtime_error(format!(
            "Failed to execute wmctrl. Install wmctrl to inspect windows: {error}"
        ))
    })?;
    if !output.status.success() {
        return Err(runtime_error("wmctrl could not list windows"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().any(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        fields.len() >= 4
            && fields[3..]
                .join(" ")
                .to_lowercase()
                .contains(&title.to_lowercase())
    }))
}

#[cfg(target_os = "windows")]
pub(super) fn window_exists(title: &str) -> Result<bool, RuntimeError> {
    let script = r#"
$selector = $args[0]
$target = Get-Process | Where-Object { $_.MainWindowTitle -and $_.MainWindowTitle.IndexOf($selector, [StringComparison]::OrdinalIgnoreCase) -ge 0 } | Select-Object -First 1
if ($target) { exit 0 } else { exit 1 }
"#;
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script, title])
        .status()
        .map_err(|error| runtime_error(format!("Failed to execute PowerShell: {error}")))?;
    Ok(status.success())
}

#[cfg(target_os = "macos")]
pub(super) fn window_exists(title: &str) -> Result<bool, RuntimeError> {
    let script = r#"tell application "System Events" to get name of every window of every process"#;
    let output = Command::new("osascript")
        .args(["-e", script])
        .output()
        .map_err(|error| runtime_error(format!("Failed to execute AppleScript: {error}")))?;
    if !output.status.success() {
        return Err(runtime_error(
            "macOS denied window inspection. Grant Accessibility permission to ActLang",
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .to_lowercase()
        .contains(&title.to_lowercase()))
}
