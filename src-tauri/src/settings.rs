use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

use crate::keyboard::{DisplayOpts, current_host};

pub const STORE_FILE: &str = "settings.json";
pub const STORE_KEY: &str = "settings";
pub const DEFAULT_SHORTCUT: &str = "Ctrl+Alt+K";

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    #[default]
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Keys,
    Combos,
    #[default]
    Both,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Keys => "keys",
            Mode::Combos => "combos",
            Mode::Both => "both",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Monitor {
    #[default]
    Cursor,
    Primary,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub enabled: bool,
    pub position: Position,
    pub mode: Mode,
    pub hide_plain: bool,
    pub word_mode: bool,
    pub password_guard: bool,
    pub duration_ms: u64,
    pub max_keys: usize,
    pub scale: u32,
    pub opacity: f32,
    pub theme: Theme,
    pub margin: u32,
    pub autostart: bool,
    pub pause_shortcut: String,
    pub monitor: Monitor,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            position: Position::BottomLeft,
            mode: Mode::Both,
            hide_plain: false,
            word_mode: true,
            password_guard: true,
            duration_ms: 1500,
            max_keys: 5,
            scale: 100,
            opacity: 0.92,
            theme: Theme::System,
            margin: 24,
            autostart: false,
            pause_shortcut: DEFAULT_SHORTCUT.into(),
            monitor: Monitor::Cursor,
        }
    }
}

impl Settings {
    pub fn sanitize(&mut self) {
        self.duration_ms = self.duration_ms.clamp(300, 5000);
        self.max_keys = self.max_keys.clamp(1, 12);
        self.scale = self.scale.clamp(80, 160);
        self.opacity = self.opacity.clamp(0.35, 1.0);
        self.margin = self.margin.min(200);
        if self.pause_shortcut.trim().is_empty() {
            self.pause_shortcut = DEFAULT_SHORTCUT.into();
        }
    }

    pub fn display_opts(&self) -> DisplayOpts {
        DisplayOpts {
            mode: self.mode.as_str().into(),
            hide_plain: self.hide_plain,
            word_mode: self.word_mode,
            char: None,
            host: current_host(),
            max_keys: self.max_keys,
            duration_ms: self.duration_ms,
        }
    }
}

pub fn load<R: Runtime>(app: &AppHandle<R>) -> Settings {
    let Ok(store) = app.store(STORE_FILE) else {
        return Settings::default();
    };
    let Some(value) = store.get(STORE_KEY) else {
        return Settings::default();
    };
    let mut settings = serde_json::from_value::<Settings>(value).unwrap_or_default();
    settings.sanitize();
    if crate::shortcut::parse(&settings.pause_shortcut).is_err() {
        settings.pause_shortcut = DEFAULT_SHORTCUT.into();
    }
    settings
}

pub fn save<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Result<(), String> {
    let store = app.store(STORE_FILE).map_err(|error| error.to_string())?;
    let value = serde_json::to_value(settings).map_err(|error| error.to_string())?;
    store.set(STORE_KEY, value);
    store.save().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_out_of_range_values() {
        let mut settings = Settings {
            duration_ms: 10,
            max_keys: 0,
            scale: 400,
            opacity: 0.0,
            margin: 9999,
            ..Settings::default()
        };
        settings.sanitize();
        assert!(settings.password_guard);
        assert_eq!(settings.duration_ms, 300);
        assert_eq!(settings.max_keys, 1);
        assert_eq!(settings.scale, 160);
        assert_eq!(settings.opacity, 0.35);
        assert_eq!(settings.margin, 200);
    }

    #[test]
    fn roundtrips_through_json() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();
        let parsed: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings, parsed);
        assert!(json.contains("\"position\":\"bottom-left\""));
        assert!(json.contains("\"pauseShortcut\":\"Ctrl+Alt+K\""));
    }

    #[test]
    fn settings_saved_before_word_mode_enable_it() {
        let old = r#"{"enabled":true,"mode":"combos","durationMs":1500}"#;
        let settings: Settings = serde_json::from_str(old).unwrap();
        assert!(settings.word_mode);
        assert!(settings.password_guard);
    }
}
