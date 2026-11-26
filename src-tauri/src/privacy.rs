use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};

use crate::keyboard::OverlayPayload;
use crate::state::Shared;

fn on_enter_password(app: &AppHandle) {
    let state = app.state::<Shared>();
    if !state.lock().settings.password_guard {
        return;
    }
    state.lock().history.clear();
    let empty = OverlayPayload {
        items: Vec::new(),
        held: Vec::new(),
    };
    let _ = app.emit_to("overlay", "overlay-state", empty);
}

#[cfg(target_os = "linux")]
pub fn start_watch(app: AppHandle, guard: Arc<AtomicBool>) {
    let spawn = std::thread::Builder::new()
        .name("keycast-password".into())
        .spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            runtime.block_on(async move {
                use atspi::events::object::StateChangedEvent;
                use atspi_connection::AccessibilityConnection;
                use atspi::proxy::accessible::ObjectRefExt;
                use atspi::{Role, State};
                use futures_lite::StreamExt;

                let Ok(atspi) = AccessibilityConnection::new().await else {
                    return;
                };
                if atspi.register_event::<StateChangedEvent>().await.is_err() {
                    return;
                }
                let connection = atspi.connection().clone();
                let mut events = std::pin::pin!(atspi.event_stream());
                while let Some(Ok(event)) = events.next().await {
                    let Ok(changed) = StateChangedEvent::try_from(event) else {
                        continue;
                    };
                    if changed.state != State::Focused {
                        continue;
                    }
                    let Ok(proxy) = changed.item.into_accessible_proxy(&connection).await else {
                        continue;
                    };
                    let role = proxy.get_role().await.unwrap_or(Role::Unknown);
                    let focused = role == Role::PasswordText;
                    if focused != guard.load(Ordering::Relaxed) {
                        guard.store(focused, Ordering::Relaxed);
                        if focused {
                            on_enter_password(&app);
                        }
                    }
                }
            });
        });
    let _ = spawn;
}

#[cfg(not(target_os = "linux"))]
pub fn start_watch(app: AppHandle, guard: Arc<AtomicBool>) {
    let spawn = std::thread::Builder::new()
        .name("keycast-password".into())
        .spawn(move || {
            loop {
                let focused = query_password();
                if focused != guard.load(Ordering::Relaxed) {
                    guard.store(focused, Ordering::Relaxed);
                    if focused {
                        on_enter_password(&app);
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
        });
    let _ = spawn;
}

#[cfg(target_os = "macos")]
fn query_password() -> bool {
    use core_foundation::base::{CFTypeRef, TCFType};
    use core_foundation::string::{CFString, CFStringRef};

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXUIElementCreateSystemWide() -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(
            element: CFTypeRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(value: CFTypeRef);
    }

    unsafe {
        let focused_attribute = CFString::from_static_string("AXFocusedUIElement");
        let subrole_attribute = CFString::from_static_string("AXSubrole");
        let system = AXUIElementCreateSystemWide();
        if system.is_null() {
            return false;
        }
        let mut focused: CFTypeRef = std::ptr::null();
        let status = AXUIElementCopyAttributeValue(
            system,
            focused_attribute.as_concrete_TypeRef(),
            &mut focused,
        );
        CFRelease(system);
        if status != 0 || focused.is_null() {
            return false;
        }
        let mut subrole: CFTypeRef = std::ptr::null();
        let status = AXUIElementCopyAttributeValue(
            focused,
            subrole_attribute.as_concrete_TypeRef(),
            &mut subrole,
        );
        CFRelease(focused);
        if status != 0 || subrole.is_null() {
            return false;
        }
        let value = CFString::wrap_under_get_rule(subrole as CFStringRef);
        let result = value.to_string() == "AXSecureTextField";
        CFRelease(subrole);
        result
    }
}

#[cfg(windows)]
fn query_password() -> bool {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(automation) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        else {
            return false;
        };
        let Ok(focused) = automation.GetFocusedElement() else {
            return false;
        };
        focused
            .CurrentIsPassword()
            .map(|value| value.as_bool())
            .unwrap_or(false)
    }
}
