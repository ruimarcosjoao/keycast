use std::collections::HashSet;

use rdev::Key;
use serde::Serialize;

use super::mapping::{Host, KeyInfo, Mod, describe, label};

#[derive(Clone, Debug)]
pub struct DisplayOpts {
    pub mode: String,
    pub hide_plain: bool,
    pub word_mode: bool,
    pub char: Option<String>,
    pub host: Host,
    pub max_keys: usize,
    pub duration_ms: u64,
}

const WORD_GAP_MS: u64 = 400;

pub enum Press {
    Down(Key),
    Up(Key),
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DisplayKey {
    pub id: String,
    pub text: String,
    pub caption: Option<String>,
    pub wide: u8,
    pub held: bool,
    pub compact: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: u64,
    pub keys: Vec<DisplayKey>,
    pub count: u32,
    pub kind: String,
    pub timestamp: u64,
    pub word: Option<String>,
    #[serde(skip)]
    identity: String,
}

#[derive(Default)]
struct Mods {
    ctrl_l: bool,
    ctrl_r: bool,
    shift_l: bool,
    shift_r: bool,
    alt: bool,
    alt_gr: bool,
    meta_l: bool,
    meta_r: bool,
}

#[derive(Default)]
pub struct History {
    pub items: Vec<HistoryItem>,
    mods: Mods,
    down: HashSet<Key>,
    used: HashSet<Mod>,
    word_open: bool,
    next_id: u64,
}

pub fn apply(history: &mut History, press: Press, now: u64, opts: &DisplayOpts) {
    history.expire(now, opts.duration_ms);
    match press {
        Press::Up(key) => history.release(key, now, opts),
        Press::Down(key) => history.press(key, now, opts),
    }
    history.refresh_held();
}

impl History {
    pub fn clear(&mut self) {
        self.items.clear();
        self.mods = Mods::default();
        self.down.clear();
        self.used.clear();
        self.word_open = false;
    }

    pub fn pending_held(&self, opts: &DisplayOpts) -> Vec<DisplayKey> {
        let shown: HashSet<_> = self
            .items
            .iter()
            .flat_map(|item| {
                item.keys
                    .iter()
                    .filter(|key| key.held)
                    .map(|key| key.id.clone())
            })
            .collect();
        self.active_modifiers()
            .into_iter()
            .filter(|key| !shown.contains(key.id))
            .map(|key| display_of(&key, true, opts))
            .collect()
    }

    fn press(&mut self, key: Key, now: u64, opts: &DisplayOpts) {
        if !self.down.insert(key) {
            return;
        }
        self.note(key, true);
        let info = describe(key);
        if info.modifier.is_some() && opts.mode != "keys" {
            return;
        }
        if opts.word_mode && info.text && !self.non_shift_modifier() {
            for modifier in self.active_modifiers() {
                if let Some(kind) = modifier.modifier {
                    self.used.insert(kind);
                }
            }
            self.push_word(word_char(&info, self.mod_down(Mod::Shift), opts), now, opts);
            return;
        }
        if opts.word_mode && key == Key::Space {
            self.word_open = false;
            return;
        }
        self.push_current(key, now, opts);
    }

    fn release(&mut self, key: Key, now: u64, opts: &DisplayOpts) {
        self.down.remove(&key);
        let info = describe(key);
        self.note(key, false);
        self.stamp_release(&info, now);
        if opts.mode == "keys" {
            return;
        }
        let Some(kind) = info.modifier else { return };
        if self.mod_down(kind) || self.used.remove(&kind) || opts.mode != "both" {
            return;
        }
        if opts.hide_plain && info.plain {
            return;
        }
        self.upsert(
            info.id.to_string(),
            vec![display_of(&info, false, opts)],
            "single",
            now,
            opts,
        );
    }

    fn push_current(&mut self, key: Key, now: u64, opts: &DisplayOpts) {
        self.word_open = false;
        let info = describe(key);
        let modifiers = self.active_modifiers();
        let combo = !modifiers.is_empty() && opts.mode != "keys" && info.modifier.is_none();
        if combo {
            for modifier in &modifiers {
                if let Some(kind) = modifier.modifier {
                    self.used.insert(kind);
                }
            }
            let mut keys = modifiers
                .iter()
                .map(|m| display_of(m, true, opts))
                .collect::<Vec<_>>();
            keys.push(display_of(&info, true, opts));
            let identity = keys
                .iter()
                .map(|k| k.id.clone())
                .collect::<Vec<_>>()
                .join("+");
            self.upsert(identity, keys, "combo", now, opts);
            return;
        }
        if opts.mode == "combos" || (opts.hide_plain && info.plain) {
            return;
        }
        self.upsert(
            info.id.to_string(),
            vec![display_of(&info, true, opts)],
            "single",
            now,
            opts,
        );
    }

    fn push_word(&mut self, text: String, now: u64, opts: &DisplayOpts) {
        if self.word_open {
            if let Some(item) = self.items.last_mut() {
                if item.kind == "word" && now.saturating_sub(item.timestamp) <= WORD_GAP_MS {
                    if let Some(word) = item.word.as_mut() {
                        word.push_str(&text);
                    }
                    item.timestamp = now;
                    return;
                }
            }
        }
        self.word_open = true;
        self.next_id += 1;
        self.items.push(HistoryItem {
            id: self.next_id,
            keys: Vec::new(),
            count: 1,
            kind: "word".into(),
            timestamp: now,
            word: Some(text),
            identity: String::new(),
        });
        self.trim(opts.max_keys);
    }

    fn upsert(
        &mut self,
        identity: String,
        keys: Vec<DisplayKey>,
        kind: &str,
        now: u64,
        opts: &DisplayOpts,
    ) {
        if let Some(item) = self.items.last_mut() {
            if item.identity == identity {
                item.count += 1;
                item.timestamp = now;
                item.keys = keys;
                return;
            }
        }
        self.next_id += 1;
        self.items.push(HistoryItem {
            id: self.next_id,
            keys,
            count: 1,
            kind: kind.to_string(),
            timestamp: now,
            word: None,
            identity,
        });
        self.trim(opts.max_keys);
    }

    fn stamp_release(&mut self, info: &KeyInfo, now: u64) {
        for item in &mut self.items {
            let touched = item.keys.iter_mut().any(|key| {
                if key.id == info.id && key.held {
                    key.held = false;
                    true
                } else {
                    false
                }
            });
            if touched && !item.keys.iter().any(|key| key.held) {
                item.timestamp = now;
            }
        }
    }

    fn expire(&mut self, now: u64, duration_ms: u64) {
        self.items.retain(|item| {
            item.keys.iter().any(|key| key.held) || now.saturating_sub(item.timestamp) < duration_ms
        });
    }

    fn trim(&mut self, max: usize) {
        let max = max.max(1);
        while self.items.len() > max {
            if let Some(index) = self
                .items
                .iter()
                .position(|item| !item.keys.iter().any(|key| key.held))
            {
                self.items.remove(index);
            } else {
                self.items.remove(0);
            }
        }
    }

    fn refresh_held(&mut self) {
        let down: HashSet<_> = self.down.iter().map(|key| describe(*key).id).collect();
        for item in &mut self.items {
            for key in &mut item.keys {
                key.held = down.contains(key.id.as_str());
            }
        }
    }

    fn note(&mut self, key: Key, down: bool) {
        match key {
            Key::ControlLeft => self.mods.ctrl_l = down,
            Key::ControlRight => self.mods.ctrl_r = down,
            Key::ShiftLeft => self.mods.shift_l = down,
            Key::ShiftRight => self.mods.shift_r = down,
            Key::Alt => self.mods.alt = down,
            Key::AltGr => self.mods.alt_gr = down,
            Key::MetaLeft => self.mods.meta_l = down,
            Key::MetaRight => self.mods.meta_r = down,
            _ => {}
        }
    }

    fn non_shift_modifier(&self) -> bool {
        self.mods.ctrl_l
            || self.mods.ctrl_r
            || self.mods.alt
            || self.mods.alt_gr
            || self.mods.meta_l
            || self.mods.meta_r
    }

    fn mod_down(&self, kind: Mod) -> bool {
        match kind {
            Mod::Ctrl => self.mods.ctrl_l || self.mods.ctrl_r,
            Mod::Shift => self.mods.shift_l || self.mods.shift_r,
            Mod::Alt => self.mods.alt || self.mods.alt_gr,
            Mod::Meta => self.mods.meta_l || self.mods.meta_r,
        }
    }

    fn active_modifiers(&self) -> Vec<KeyInfo> {
        let mut out = Vec::new();
        if self.mods.meta_l || self.mods.meta_r {
            out.push(describe(if self.mods.meta_l {
                Key::MetaLeft
            } else {
                Key::MetaRight
            }));
        }
        if self.mods.alt || self.mods.alt_gr {
            out.push(describe(if self.mods.alt { Key::Alt } else { Key::AltGr }));
        }
        if self.mods.shift_l || self.mods.shift_r {
            out.push(describe(if self.mods.shift_l {
                Key::ShiftLeft
            } else {
                Key::ShiftRight
            }));
        }
        if self.mods.ctrl_l || self.mods.ctrl_r {
            out.push(describe(if self.mods.ctrl_l {
                Key::ControlLeft
            } else {
                Key::ControlRight
            }));
        }
        out
    }
}

fn word_char(info: &KeyInfo, shift: bool, opts: &DisplayOpts) -> String {
    if let Some(input) = opts.char.as_deref() {
        if !input.is_empty() && !input.chars().any(char::is_control) {
            return input.to_string();
        }
    }
    if shift {
        info.glyph.to_string()
    } else {
        info.glyph.to_lowercase()
    }
}

fn display_of(info: &KeyInfo, held: bool, opts: &DisplayOpts) -> DisplayKey {
    DisplayKey {
        id: info.id.to_string(),
        text: label(info, opts.host),
        caption: if opts.host == Host::Mac {
            info.caption.map(str::to_string)
        } else {
            None
        },
        wide: info.wide,
        held,
        compact: info.compact,
    }
}
