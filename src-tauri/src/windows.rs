use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

use crate::settings::{Monitor, Position, Settings};

pub const OVERLAY_WIDTH: f64 = 1200.0;
pub const OVERLAY_HEIGHT: f64 = 480.0;

pub fn prepare_overlay(app: &AppHandle) {
    let Some(window) = app.get_webview_window("overlay") else {
        return;
    };
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.set_focusable(false);
    let _ = window.set_always_on_top(true);
    let _ = window.set_skip_taskbar(true);
    #[cfg(target_os = "macos")]
    let _ = window.set_visible_on_all_workspaces(true);
    let _ = window.show();
}

pub fn show_settings(app: &AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    let window = app
        .get_webview_window("settings")
        .ok_or_else(|| "settings-window-missing".to_string())?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

pub fn show_training(app: &AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    let window = app
        .get_webview_window("training")
        .ok_or_else(|| "training-window-missing".to_string())?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

pub fn hide_training(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("training") {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

pub fn hide_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

pub fn place_overlay(app: &AppHandle, settings: &Settings) {
    let Some(window) = app.get_webview_window("overlay") else {
        return;
    };
    let monitors = app.available_monitors().unwrap_or_default();
    let cursor = app.cursor_position().ok();
    let monitor = match settings.monitor {
        Monitor::Primary => app.primary_monitor().ok().flatten(),
        Monitor::Cursor => cursor.and_then(|position| {
            monitors
                .iter()
                .find(|monitor| contains(monitor, position))
                .cloned()
        }),
    }
    .or_else(|| app.primary_monitor().ok().flatten())
    .or_else(|| monitors.first().cloned());

    let Some(monitor) = monitor else {
        return;
    };
    let scale = monitor.scale_factor();
    let margin = (settings.margin as f64 * scale).round() as i32;
    let area = monitor.work_area();
    let size = area.size;
    let origin = area.position;
    let width = (OVERLAY_WIDTH * scale).round() as u32;
    let height = (OVERLAY_HEIGHT * scale).round() as u32;
    let x = match settings.position {
        Position::BottomLeft => origin.x + margin,
        Position::BottomRight => origin.x + size.width as i32 - width as i32 - margin,
    };
    let y = origin.y + size.height as i32 - height as i32 - margin;
    let _ = window.set_size(PhysicalSize::new(width, height));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn contains(monitor: &tauri::Monitor, point: PhysicalPosition<f64>) -> bool {
    let origin = monitor.position();
    let size = monitor.size();
    let x = point.x as i32;
    let y = point.y as i32;
    x >= origin.x
        && x < origin.x + size.width as i32
        && y >= origin.y
        && y < origin.y + size.height as i32
}
