mod commands;
mod keyboard;
mod permissions;
mod privacy;
mod settings;
mod shortcut;
mod state;
mod tray;
mod windows;

use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::ShortcutState as PluginShortcutState;

use state::{Shared, ShortcutState, TrayState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == PluginShortcutState::Pressed {
                        let _ = commands::toggle(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            #[cfg(target_os = "macos")]
            let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let loaded = settings::load(app.handle());
            app.manage(Shared::new(loaded.clone()));
            app.manage(TrayState::empty());
            app.manage(ShortcutState::empty());

            let menu = tray::create(app.handle())?;
            tray::sync(app.handle(), &menu, &loaded);
            *app.state::<TrayState>().lock() = Some(menu);

            windows::prepare_overlay(app.handle());
            windows::place_overlay(app.handle(), &loaded);
            let _ = commands::set_autostart(app.handle(), loaded.autostart);
            let _ = shortcut::apply(app.handle(), &loaded.pause_shortcut);

            if let Some(window) = app.get_webview_window("settings") {
                let handle = app.handle().clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        windows::hide_settings(&handle);
                    }
                });
            }

            if let Some(window) = app.get_webview_window("training") {
                let handle = app.handle().clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        windows::hide_training(&handle);
                    }
                });
            }

            let password_guard = app.state::<Shared>().lock().password_focused.clone();
            privacy::start_watch(app.handle().clone(), password_guard);
            keyboard::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::set_settings,
            commands::capture_status,
            commands::open_privacy,
            commands::open_training
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
