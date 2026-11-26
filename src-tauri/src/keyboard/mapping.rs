use rdev::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Mac,
    Windows,
    Linux,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mod {
    Ctrl,
    Shift,
    Alt,
    Meta,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyInfo {
    pub id: &'static str,
    pub glyph: &'static str,
    pub native: &'static str,
    pub wide: u8,
    pub plain: bool,
    pub modifier: Option<Mod>,
}

pub fn current_host() -> Host {
    if cfg!(target_os = "macos") {
        Host::Mac
    } else if cfg!(target_os = "windows") {
        Host::Windows
    } else {
        Host::Linux
    }
}

pub fn label(key: &KeyInfo, native: bool, host: Host) -> String {
    if !native {
        return key.glyph.to_string();
    }
    if key.id == "meta" {
        return match host {
            Host::Windows => "⊞".into(),
            Host::Linux => "Super".into(),
            Host::Mac => "Cmd".into(),
        };
    }
    key.native.to_string()
}

pub fn describe(key: Key) -> KeyInfo {
    match key {
        Key::ControlLeft | Key::ControlRight => mod_key("ctrl", "⌃", "Ctrl", Mod::Ctrl),
        Key::ShiftLeft | Key::ShiftRight => mod_key("shift", "⇧", "Shift", Mod::Shift),
        Key::Alt | Key::AltGr => mod_key("alt", "⌥", "Alt", Mod::Alt),
        Key::MetaLeft | Key::MetaRight => mod_key("meta", "⌘", "Cmd", Mod::Meta),
        Key::CapsLock => special("caps", "⇪", "Caps", 1),
        Key::Escape => special("escape", "⎋", "Esc", 1),
        Key::Backspace => special("backspace", "⌫", "Backspace", 2),
        Key::Delete | Key::KpDelete => special("delete", "⌦", "Del", 1),
        Key::Return | Key::KpReturn => special("return", "↩", "Enter", 2),
        Key::Tab => special("tab", "⇥", "Tab", 2),
        Key::Space => special("space", "␣", "Space", 3),
        Key::LeftArrow => special("left", "←", "Left", 1),
        Key::UpArrow => special("up", "↑", "Up", 1),
        Key::RightArrow => special("right", "→", "Right", 1),
        Key::DownArrow => special("down", "↓", "Down", 1),
        Key::PageUp => special("pageup", "⇞", "PgUp", 1),
        Key::PageDown => special("pagedown", "⇟", "PgDn", 1),
        Key::Home => special("home", "↖", "Home", 1),
        Key::End => special("end", "↘", "End", 1),
        Key::Insert => special("insert", "Ins", "Ins", 1),
        Key::PrintScreen => special("print", "Prt", "PrtSc", 1),
        Key::ScrollLock => special("scroll", "Scr", "ScrLk", 1),
        Key::Pause => special("pause", "Pause", "Pause", 1),
        Key::NumLock => special("numlock", "Num", "Num", 1),
        Key::Function => special("fn", "Fn", "Fn", 1),
        Key::BackQuote => symbol("backquote", "`"),
        Key::Minus | Key::KpMinus => symbol("minus", "-"),
        Key::Equal => symbol("equal", "="),
        Key::LeftBracket => symbol("bracket-l", "["),
        Key::RightBracket => symbol("bracket-r", "]"),
        Key::SemiColon => symbol("semicolon", ";"),
        Key::Quote => symbol("quote", "'"),
        Key::BackSlash | Key::IntlBackslash => symbol("backslash", "\\"),
        Key::Comma => symbol("comma", ","),
        Key::Dot => symbol("dot", "."),
        Key::Slash | Key::KpDivide => symbol("slash", "/"),
        Key::KpPlus => symbol("kp-plus", "+"),
        Key::KpMultiply => symbol("kp-mul", "*"),
        Key::KeyA => letter("KeyA", "A"),
        Key::KeyB => letter("KeyB", "B"),
        Key::KeyC => letter("KeyC", "C"),
        Key::KeyD => letter("KeyD", "D"),
        Key::KeyE => letter("KeyE", "E"),
        Key::KeyF => letter("KeyF", "F"),
        Key::KeyG => letter("KeyG", "G"),
        Key::KeyH => letter("KeyH", "H"),
        Key::KeyI => letter("KeyI", "I"),
        Key::KeyJ => letter("KeyJ", "J"),
        Key::KeyK => letter("KeyK", "K"),
        Key::KeyL => letter("KeyL", "L"),
        Key::KeyM => letter("KeyM", "M"),
        Key::KeyN => letter("KeyN", "N"),
        Key::KeyO => letter("KeyO", "O"),
        Key::KeyP => letter("KeyP", "P"),
        Key::KeyQ => letter("KeyQ", "Q"),
        Key::KeyR => letter("KeyR", "R"),
        Key::KeyS => letter("KeyS", "S"),
        Key::KeyT => letter("KeyT", "T"),
        Key::KeyU => letter("KeyU", "U"),
        Key::KeyV => letter("KeyV", "V"),
        Key::KeyW => letter("KeyW", "W"),
        Key::KeyX => letter("KeyX", "X"),
        Key::KeyY => letter("KeyY", "Y"),
        Key::KeyZ => letter("KeyZ", "Z"),
        Key::Num1 | Key::Kp1 => letter("1", "1"),
        Key::Num2 | Key::Kp2 => letter("2", "2"),
        Key::Num3 | Key::Kp3 => letter("3", "3"),
        Key::Num4 | Key::Kp4 => letter("4", "4"),
        Key::Num5 | Key::Kp5 => letter("5", "5"),
        Key::Num6 | Key::Kp6 => letter("6", "6"),
        Key::Num7 | Key::Kp7 => letter("7", "7"),
        Key::Num8 | Key::Kp8 => letter("8", "8"),
        Key::Num9 | Key::Kp9 => letter("9", "9"),
        Key::Num0 | Key::Kp0 => letter("0", "0"),
        Key::F1 => symbol("F1", "F1"),
        Key::F2 => symbol("F2", "F2"),
        Key::F3 => symbol("F3", "F3"),
        Key::F4 => symbol("F4", "F4"),
        Key::F5 => symbol("F5", "F5"),
        Key::F6 => symbol("F6", "F6"),
        Key::F7 => symbol("F7", "F7"),
        Key::F8 => symbol("F8", "F8"),
        Key::F9 => symbol("F9", "F9"),
        Key::F10 => symbol("F10", "F10"),
        Key::F11 => symbol("F11", "F11"),
        Key::F12 => symbol("F12", "F12"),
        Key::Unknown(_) => special("unknown", "?", "?", 1),
    }
}

fn letter(id: &'static str, glyph: &'static str) -> KeyInfo {
    KeyInfo {
        id,
        glyph,
        native: glyph,
        wide: 1,
        plain: true,
        modifier: None,
    }
}

fn symbol(id: &'static str, glyph: &'static str) -> KeyInfo {
    special(id, glyph, glyph, 1)
}

fn special(id: &'static str, glyph: &'static str, native: &'static str, wide: u8) -> KeyInfo {
    KeyInfo {
        id,
        glyph,
        native,
        wide,
        plain: false,
        modifier: None,
    }
}

fn mod_key(id: &'static str, glyph: &'static str, native: &'static str, modifier: Mod) -> KeyInfo {
    KeyInfo {
        id,
        glyph,
        native,
        wide: if modifier == Mod::Shift { 2 } else { 1 },
        plain: false,
        modifier: Some(modifier),
    }
}
