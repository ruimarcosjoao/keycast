use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::state::ShortcutState;

pub fn parse(text: &str) -> Result<Shortcut, String> {
    let shortcut: Shortcut = text
        .trim()
        .parse()
        .map_err(|_| "invalid-shortcut".to_string())?;
    if shortcut.mods.is_empty() {
        return Err("shortcut-needs-modifier".into());
    }
    Ok(shortcut)
}

pub fn apply(app: &AppHandle, text: &str) -> Result<(), String> {
    let next = parse(text)?;
    let state = app.state::<ShortcutState>();
    let mut current = state.lock();
    if current.as_ref() == Some(&next) {
        return Ok(());
    }
    app.global_shortcut()
        .register(next)
        .map_err(|error| error.to_string())?;
    if let Some(previous) = current.take() {
        let _ = app.global_shortcut().unregister(previous);
    }
    *current = Some(next);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn accepts_chords_with_a_modifier() {
        assert!(parse("Ctrl+Alt+K").is_ok());
        assert!(parse("CmdOrCtrl+Shift+P").is_ok());
    }

    #[test]
    fn rejects_bare_keys_and_garbage() {
        assert!(parse("K").is_err());
        assert!(parse("Ctrl+").is_err());
        assert!(parse("Ctrl+NotAKey").is_err());
        assert!(parse("").is_err());
    }
}
