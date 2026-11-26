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
    pub caption: Option<&'static str>,
    pub wide: u8,
    pub plain: bool,
    pub text: bool,
    pub modifier: Option<Mod>,
    pub compact: bool,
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

pub fn label(key: &KeyInfo, host: Host) -> String {
    match host {
        Host::Mac => key.glyph.to_string(),
        Host::Windows if key.id == "meta" => "Win".into(),
        Host::Linux if key.id == "meta" => "Super".into(),
        _ => key.native.to_string(),
    }
}

pub fn describe(key: Key) -> KeyInfo {
    match key {
        Key::ControlLeft | Key::ControlRight => mod_key("ctrl", "⌃", "Ctrl", "control", Mod::Ctrl),
        Key::ShiftLeft | Key::ShiftRight => mod_key("shift", "⇧", "Shift", "shift", Mod::Shift),
        Key::Alt | Key::AltGr => mod_key("alt", "⌥", "Alt", "option", Mod::Alt),
        Key::MetaLeft | Key::MetaRight => mod_key("meta", "⌘", "Cmd", "command", Mod::Meta),
        Key::CapsLock => named("caps", "⇪", "Caps", 2, "caps lock"),
        Key::Escape => named("escape", "⎋", "Esc", 1, "esc"),
        Key::Backspace => named("backspace", "⌫", "Backspace", 2, "delete"),
        Key::Delete | Key::KpDelete => named("delete", "⌦", "Del", 1, "delete"),
        Key::Return | Key::KpReturn => named("return", "↩", "Enter", 2, "return"),
        Key::Tab => named("tab", "⇥", "Tab", 2, "tab"),
        Key::Space => special("space", "␣", "Space", 3),
        Key::LeftArrow => arrow("left", "←", "Left"),
        Key::UpArrow => arrow("up", "↑", "Up"),
        Key::RightArrow => arrow("right", "→", "Right"),
        Key::DownArrow => arrow("down", "↓", "Down"),
        Key::PageUp => named("pageup", "⇞", "PgUp", 1, "page up"),
        Key::PageDown => named("pagedown", "⇟", "PgDn", 1, "page down"),
        Key::Home => named("home", "↖", "Home", 1, "home"),
        Key::End => named("end", "↘", "End", 1, "end"),
        Key::Insert => named("insert", "Ins", "Ins", 1, "insert"),
        Key::PrintScreen => named("print", "Prt", "PrtSc", 1, "print"),
        Key::ScrollLock => named("scroll", "Scr", "ScrLk", 1, "scroll"),
        Key::Pause => named("pause", "Pause", "Pause", 1, "pause"),
        Key::NumLock => named("numlock", "Num", "Num", 1, "num lock"),
        Key::Function => special("fn", "fn", "Fn", 1),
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
        Key::F1 => function_key("F1"),
        Key::F2 => function_key("F2"),
        Key::F3 => function_key("F3"),
        Key::F4 => function_key("F4"),
        Key::F5 => function_key("F5"),
        Key::F6 => function_key("F6"),
        Key::F7 => function_key("F7"),
        Key::F8 => function_key("F8"),
        Key::F9 => function_key("F9"),
        Key::F10 => function_key("F10"),
        Key::F11 => function_key("F11"),
        Key::F12 => function_key("F12"),
        Key::Unknown(_) => special("unknown", "?", "?", 1),
    }
}

fn base(id: &'static str, glyph: &'static str, native: &'static str) -> KeyInfo {
    KeyInfo {
        id,
        glyph,
        native,
        caption: None,
        wide: 1,
        plain: false,
        text: false,
        modifier: None,
        compact: false,
    }
}

fn letter(id: &'static str, glyph: &'static str) -> KeyInfo {
    KeyInfo {
        plain: true,
        text: true,
        ..base(id, glyph, glyph)
    }
}

fn symbol(id: &'static str, glyph: &'static str) -> KeyInfo {
    KeyInfo {
        text: true,
        ..base(id, glyph, glyph)
    }
}

fn function_key(id: &'static str) -> KeyInfo {
    base(id, id, id)
}

fn special(id: &'static str, glyph: &'static str, native: &'static str, wide: u8) -> KeyInfo {
    KeyInfo {
        wide,
        ..base(id, glyph, native)
    }
}

fn named(
    id: &'static str,
    glyph: &'static str,
    native: &'static str,
    wide: u8,
    caption: &'static str,
) -> KeyInfo {
    KeyInfo {
        caption: Some(caption),
        wide,
        ..base(id, glyph, native)
    }
}

fn arrow(id: &'static str, glyph: &'static str, native: &'static str) -> KeyInfo {
    KeyInfo {
        compact: true,
        ..base(id, glyph, native)
    }
}

fn mod_key(
    id: &'static str,
    glyph: &'static str,
    native: &'static str,
    caption: &'static str,
    modifier: Mod,
) -> KeyInfo {
    KeyInfo {
        caption: Some(caption),
        modifier: Some(modifier),
        ..base(id, glyph, native)
    }
}
