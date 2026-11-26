use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use rdev::EventType;
use tauri::{AppHandle, Emitter, Manager};

use crate::permissions;
use crate::state::Shared;
use crate::windows;

use super::{OverlayPayload, Press, apply};

pub fn start(app: AppHandle) {
    if permissions::wayland() {
        let shared = app.state::<Shared>();
        shared.lock().listener_error = Some("wayland".into());
        return;
    }

    let listener_app = app.clone();
    let spawn = std::thread::Builder::new()
        .name("keycast-keys".into())
        .spawn(move || {
            let listen_app = listener_app.clone();
            let result = rdev::listen(move |event| {
                let name = event.name.clone();
                let press = match event.event_type {
                    EventType::KeyPress(key) => Press::Down(key),
                    EventType::KeyRelease(key) => Press::Up(key),
                    _ => return,
                };
                let shared = listen_app.state::<Shared>();
                let mut inner = shared.lock();
                let enabled = inner.settings.enabled;
                let in_password =
                    inner.settings.password_guard && inner.password_focused.load(Ordering::Relaxed);
                let mut opts = inner.settings.display_opts();
                opts.char = name;
                apply(&mut inner.history, press, now_ms(), &opts);
                if !enabled || in_password {
                    inner.history.clear();
                    return;
                }
                let settings = inner.settings.clone();
                let payload = OverlayPayload {
                    items: inner.history.items.clone(),
                    held: inner.history.pending_held(&opts),
                };
                drop(inner);

                windows::place_overlay(&listen_app, &settings);
                let _ = listen_app.emit_to("overlay", "overlay-state", payload);
            });

            if result.is_err() {
                let shared = listener_app.state::<Shared>();
                shared.lock().listener_error = Some("listen-failed".into());
            }
        });

    if spawn.is_err() {
        app.state::<Shared>().lock().listener_error = Some("thread-failed".into());
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}
