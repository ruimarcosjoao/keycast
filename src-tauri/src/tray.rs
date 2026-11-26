use serde::Deserialize;
use tauri::{
    AppHandle, Manager, Wry,
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, Submenu},
    tray::TrayIconBuilder,
};

use crate::commands;
use crate::settings::{Position, Settings};
use crate::state::TrayState;

pub struct TrayMenu {
    toggle: MenuItem<Wry>,
    bottom_left: CheckMenuItem<Wry>,
    bottom_right: CheckMenuItem<Wry>,
    mode_keys: CheckMenuItem<Wry>,
    mode_combos: CheckMenuItem<Wry>,
    mode_both: CheckMenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
}

#[derive(Deserialize)]
struct Root {
    tray: TrayStrings,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrayStrings {
    tooltip: String,
    pause: String,
    resume: String,
    position: String,
    bottom_left: String,
    bottom_right: String,
    mode: String,
    mode_keys: String,
    mode_combos: String,
    mode_both: String,
    settings: String,
    autostart: String,
    quit: String,
}

fn strings() -> TrayStrings {
    serde_json::from_str::<Root>(include_str!("../../src/strings/pt-PT.json"))
        .expect("tray strings")
        .tray
}

pub fn create(app: &AppHandle) -> tauri::Result<TrayMenu> {
    let text = strings();
    let toggle = MenuItem::with_id(app, "toggle", &text.pause, true, None::<&str>)?;
    let bottom_left = CheckMenuItem::with_id(
        app,
        "position-bottom-left",
        &text.bottom_left,
        true,
        true,
        None::<&str>,
    )?;
    let bottom_right = CheckMenuItem::with_id(
        app,
        "position-bottom-right",
        &text.bottom_right,
        true,
        false,
        None::<&str>,
    )?;
    let mode_keys =
        CheckMenuItem::with_id(app, "mode-keys", &text.mode_keys, true, false, None::<&str>)?;
    let mode_combos = CheckMenuItem::with_id(
        app,
        "mode-combos",
        &text.mode_combos,
        true,
        false,
        None::<&str>,
    )?;
    let mode_both =
        CheckMenuItem::with_id(app, "mode-both", &text.mode_both, true, true, None::<&str>)?;
    let open = MenuItem::with_id(app, "settings", &text.settings, true, None::<&str>)?;
    let autostart =
        CheckMenuItem::with_id(app, "autostart", &text.autostart, true, false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", &text.quit, true, None::<&str>)?;

    let position = Submenu::with_id_and_items(
        app,
        "position",
        &text.position,
        true,
        &[&bottom_left as &dyn IsMenuItem<Wry>, &bottom_right],
    )?;
    let mode = Submenu::with_id_and_items(
        app,
        "mode",
        &text.mode,
        true,
        &[&mode_keys as &dyn IsMenuItem<Wry>, &mode_combos, &mode_both],
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &toggle as &dyn IsMenuItem<Wry>,
            &position,
            &mode,
            &open,
            &autostart,
            &quit,
        ],
    )?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip(&text.tooltip)
        .on_menu_event(on_menu_event);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;

    Ok(TrayMenu {
        toggle,
        bottom_left,
        bottom_right,
        mode_keys,
        mode_combos,
        mode_both,
        autostart,
    })
}

pub fn sync(_app: &AppHandle, menu: &TrayMenu, settings: &Settings) {
    let text = strings();
    let _ = menu.toggle.set_text(if settings.enabled {
        &text.pause
    } else {
        &text.resume
    });
    let _ = menu
        .bottom_left
        .set_checked(settings.position == Position::BottomLeft);
    let _ = menu
        .bottom_right
        .set_checked(settings.position == Position::BottomRight);
    let _ = menu
        .mode_keys
        .set_checked(settings.mode == crate::settings::Mode::Keys);
    let _ = menu
        .mode_combos
        .set_checked(settings.mode == crate::settings::Mode::Combos);
    let _ = menu
        .mode_both
        .set_checked(settings.mode == crate::settings::Mode::Both);
    let _ = menu.autostart.set_checked(settings.autostart);
}

pub fn sync_current(app: &AppHandle, settings: &Settings) {
    let state = app.state::<TrayState>();
    let menu = state.lock();
    if let Some(menu) = menu.as_ref() {
        sync(app, menu, settings);
    }
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id.as_ref() {
        "toggle" => {
            let _ = commands::toggle(app);
        }
        "position-bottom-left" => update(app, |settings| {
            settings.position = Position::BottomLeft;
        }),
        "position-bottom-right" => update(app, |settings| {
            settings.position = Position::BottomRight;
        }),
        "mode-keys" => update(app, |settings| {
            settings.mode = crate::settings::Mode::Keys;
        }),
        "mode-combos" => update(app, |settings| {
            settings.mode = crate::settings::Mode::Combos;
        }),
        "mode-both" => update(app, |settings| {
            settings.mode = crate::settings::Mode::Both;
        }),
        "autostart" => {
            let state = app.state::<crate::state::Shared>();
            let enabled = !state.lock().settings.autostart;
            update(app, |settings| {
                settings.autostart = enabled;
            });
        }
        "settings" => {
            let _ = crate::windows::show_settings(app);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let state = app.state::<crate::state::Shared>();
    let mut next = state.lock().settings.clone();
    change(&mut next);
    if let Err(error) = commands::apply_settings(app, next, true) {
        eprintln!("keycast: settings update failed: {error}");
    }
}
