pub fn wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE")
        .map(|value| value.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
}

pub fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

#[cfg(target_os = "macos")]
pub fn accessibility() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
pub fn accessibility() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn input_monitoring() -> bool {
    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOHIDCheckAccess(request: u32) -> u32;
    }
    const LISTEN_EVENT_ACCESS: u32 = 1;
    const GRANTED: u32 = 0;
    unsafe { IOHIDCheckAccess(LISTEN_EVENT_ACCESS) == GRANTED }
}

#[cfg(not(target_os = "macos"))]
pub fn input_monitoring() -> bool {
    true
}

#[cfg(target_os = "macos")]
pub fn open_privacy(pane: &str) -> Result<(), String> {
    let target = match pane {
        "accessibility" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        _ => "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
    };
    std::process::Command::new("open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(not(target_os = "macos"))]
pub fn open_privacy(_pane: &str) -> Result<(), String> {
    Ok(())
}
