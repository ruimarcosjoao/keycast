use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};

use tauri_plugin_global_shortcut::Shortcut;

use crate::keyboard::History;
use crate::settings::Settings;
use crate::tray::TrayMenu;

pub struct AppState {
    pub settings: Settings,
    pub history: History,
    pub listener_error: Option<String>,
    pub password_focused: Arc<AtomicBool>,
}

pub struct Shared(Mutex<AppState>);

impl Shared {
    pub fn new(settings: Settings) -> Self {
        Self(Mutex::new(AppState {
            settings,
            history: History::default(),
            listener_error: None,
            password_focused: Arc::new(AtomicBool::new(false)),
        }))
    }

    pub fn lock(&self) -> MutexGuard<'_, AppState> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub struct TrayState(pub Mutex<Option<TrayMenu>>);

impl TrayState {
    pub fn empty() -> Self {
        Self(Mutex::new(None))
    }

    pub fn lock(&self) -> MutexGuard<'_, Option<TrayMenu>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

pub struct ShortcutState(pub Mutex<Option<Shortcut>>);

impl ShortcutState {
    pub fn empty() -> Self {
        Self(Mutex::new(None))
    }

    pub fn lock(&self) -> MutexGuard<'_, Option<Shortcut>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
