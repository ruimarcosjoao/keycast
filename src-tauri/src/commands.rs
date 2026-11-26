use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::keyboard::OverlayPayload;
use crate::permissions;
use crate::settings::{self, Settings};
use crate::state::Shared;
use crate::{shortcut, tray, windows};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureStatus {
    pub platform: String,
    pub wayland: bool,
    pub accessibility: bool,
    pub input_monitoring: bool,
    pub enabled: bool,
    pub error: Option<String>,
}

#[tauri::command]
pub fn get_settings(state: State<Shared>) -> Settings {
    state.lock().settings.clone()
}

#[tauri::command]
pub fn set_settings(app: AppHandle, next: Settings) -> Result<Settings, String> {
    let mut next = next;
    next.sanitize();
    shortcut::parse(&next.pause_shortcut)?;
    apply_settings(&app, next.clone(), true)?;
    Ok(next)
}

#[tauri::command]
pub fn capture_status(state: State<Shared>) -> CaptureStatus {
    let inner = state.lock();
    let enabled = inner.settings.enabled;
    let error = inner.listener_error.clone();
    drop(inner);
    CaptureStatus {
        platform: permissions::platform().into(),
        wayland: permissions::wayland(),
        accessibility: permissions::accessibility(),
        input_monitoring: permissions::input_monitoring(),
        enabled,
        error,
    }
}

#[tauri::command]
pub fn open_privacy(pane: String) -> Result<(), String> {
    permissions::open_privacy(&pane)
}

#[tauri::command]
pub fn open_training(app: AppHandle) -> Result<(), String> {
    windows::show_training(&app)
}

pub fn toggle(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Shared>();
    let mut next = state.lock().settings.clone();
    next.enabled = !next.enabled;
    apply_settings(app, next, true)
}

pub fn apply_settings(app: &AppHandle, next: Settings, persist: bool) -> Result<(), String> {
    let previous = app.state::<Shared>().lock().settings.clone();

    if next.autostart != previous.autostart {
        set_autostart(app, next.autostart)?;
    }
    if next.pause_shortcut != previous.pause_shortcut {
        if let Err(error) = shortcut::apply(app, &next.pause_shortcut) {
            let _ = set_autostart(app, previous.autostart);
            return Err(error);
        }
    }
    if persist {
        settings::save(app, &next)?;
    }

    {
        let state = app.state::<Shared>();
        let mut inner = state.lock();
        inner.settings = next.clone();
        if !next.enabled {
            inner.history.clear();
        }
    }

    tray::sync_current(app, &next);
    windows::place_overlay(app, &next);
    let payload = if next.enabled {
        overlay_payload(app)
    } else {
        OverlayPayload {
            items: Vec::new(),
            held: Vec::new(),
        }
    };
    let _ = app.emit("settings-changed", &next);
    let _ = app.emit_to("overlay", "overlay-state", payload);
    Ok(())
}

pub fn set_autostart(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|error| error.to_string())
}

pub fn overlay_payload(app: &AppHandle) -> OverlayPayload {
    let state = app.state::<Shared>();
    let inner = state.lock();
    let opts = inner.settings.display_opts();
    OverlayPayload {
        items: inner.history.items.clone(),
        held: inner.history.pending_held(&opts),
    }
}
