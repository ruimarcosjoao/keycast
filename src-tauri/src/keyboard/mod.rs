mod history;
mod listener;
mod mapping;

pub use history::{DisplayKey, DisplayOpts, History, HistoryItem, Press, apply};
pub use listener::start;
pub use mapping::current_host;

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct OverlayPayload {
    pub items: Vec<HistoryItem>,
    pub held: Vec<DisplayKey>,
}

#[cfg(test)]
mod tests {
    use super::DisplayOpts;
    use super::history::{History, Press, apply};
    use super::mapping::{Host, describe, label};
    use rdev::Key;

    fn opts(mode: &str) -> DisplayOpts {
        DisplayOpts {
            mode: mode.into(),
            hide_plain: false,
            word_mode: false,
            char: None,
            host: Host::Mac,
            max_keys: 5,
            duration_ms: 1500,
        }
    }

    #[test]
    fn meta_uses_mac_glyph_by_default_and_native_label_by_os() {
        let key = describe(Key::MetaLeft);
        assert_eq!(label(&key, Host::Windows), "Win");
        assert_eq!(label(&key, Host::Linux), "Super");
        assert_eq!(label(&key, Host::Mac), "⌘");
        assert_eq!(key.caption, Some("command"));
        assert_eq!(describe(Key::Return).caption, Some("return"));
        assert_eq!(describe(Key::Space).caption, None);
        assert!(describe(Key::UpArrow).compact);
        assert!(!describe(Key::Return).compact);
    }

    #[test]
    fn letters_are_plain_specials_are_not() {
        assert!(describe(Key::KeyA).plain);
        assert!(describe(Key::Num1).plain);
        assert!(!describe(Key::Escape).plain);
        assert!(!describe(Key::Space).plain);
        assert_eq!(describe(Key::Escape).glyph, "⎋");
        assert_eq!(describe(Key::Space).wide, 3);
        assert_eq!(describe(Key::Return).wide, 2);
    }

    #[test]
    fn shift_plus_key_is_a_combo_and_a_lone_key_is_not() {
        let mut history = History::default();
        apply(&mut history, Press::Down(Key::ShiftLeft), 0, &opts("both"));
        apply(&mut history, Press::Down(Key::KeyP), 10, &opts("both"));
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].kind, "combo");
        assert_eq!(
            history.items[0]
                .keys
                .iter()
                .map(|k| k.text.as_str())
                .collect::<Vec<_>>(),
            vec!["⇧", "P"]
        );

        let mut alone = History::default();
        apply(&mut alone, Press::Down(Key::KeyA), 0, &opts("both"));
        assert_eq!(alone.items[0].kind, "single");
        assert_eq!(alone.items[0].keys[0].text, "A");
    }

    #[test]
    fn rapid_taps_group_and_auto_repeat_does_not() {
        let mut history = History::default();
        let o = opts("keys");
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        apply(&mut history, Press::Up(Key::KeyA), 40, &o);
        apply(&mut history, Press::Down(Key::KeyA), 80, &o);
        apply(&mut history, Press::Up(Key::KeyA), 100, &o);
        apply(&mut history, Press::Down(Key::KeyA), 140, &o);
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].count, 3);

        apply(&mut history, Press::Down(Key::KeyA), 160, &o);
        assert_eq!(history.items[0].count, 3);
    }

    #[test]
    fn expired_key_does_not_group_and_history_drops_the_oldest() {
        let mut history = History::default();
        let o = opts("keys");
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        apply(&mut history, Press::Up(Key::KeyA), 20, &o);
        apply(&mut history, Press::Down(Key::KeyA), 2_000, &o);
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].count, 1);

        let mut many = History::default();
        let mut limited = opts("keys");
        limited.max_keys = 2;
        for (i, key) in [Key::KeyA, Key::KeyB, Key::KeyC].into_iter().enumerate() {
            let t = (i as u64) * 10;
            apply(&mut many, Press::Down(key), t, &limited);
            apply(&mut many, Press::Up(key), t + 1, &limited);
        }
        assert_eq!(many.items.len(), 2);
        assert_eq!(many.items[0].keys[0].text, "B");
        assert_eq!(many.items[1].keys[0].text, "C");
    }

    #[test]
    fn modes_and_hide_plain_filter_what_is_shown() {
        let mut combos = History::default();
        apply(&mut combos, Press::Down(Key::KeyA), 0, &opts("combos"));
        apply(&mut combos, Press::Up(Key::KeyA), 10, &opts("combos"));
        assert!(combos.items.is_empty());

        apply(&mut combos, Press::Down(Key::MetaLeft), 20, &opts("combos"));
        apply(&mut combos, Press::Down(Key::KeyP), 30, &opts("combos"));
        assert_eq!(combos.items.len(), 1);
        assert_eq!(combos.items[0].keys[0].text, "⌘");

        let mut hidden = History::default();
        let mut o = opts("both");
        o.hide_plain = true;
        apply(&mut hidden, Press::Down(Key::KeyA), 0, &o);
        apply(&mut hidden, Press::Up(Key::KeyA), 10, &o);
        apply(&mut hidden, Press::Down(Key::Escape), 20, &o);
        assert_eq!(hidden.items.len(), 1);
        assert_eq!(hidden.items[0].keys[0].text, "⎋");
    }

    #[test]
    fn held_key_does_not_expire_and_release_starts_the_timer() {
        let mut history = History::default();
        let o = opts("keys");
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        apply(&mut history, Press::Down(Key::KeyB), 5_000, &o);
        assert_eq!(history.items.len(), 2);
        assert!(history.items[0].keys[0].held);
        apply(&mut history, Press::Up(Key::KeyA), 5_010, &o);
        apply(&mut history, Press::Down(Key::KeyC), 7_000, &o);
        assert_eq!(history.items[0].keys[0].text, "B");
    }

    #[test]
    fn fast_typing_forms_words_when_enabled() {
        let mut history = History::default();
        let mut o = opts("both");
        o.word_mode = true;
        for (index, (key, ch)) in [(Key::KeyK, "k"), (Key::KeyE, "e"), (Key::KeyY, "y")]
            .into_iter()
            .enumerate()
        {
            let at = index as u64 * 50;
            o.char = Some(ch.into());
            apply(&mut history, Press::Down(key), at, &o);
            apply(&mut history, Press::Up(key), at + 10, &o);
        }
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].kind, "word");
        assert_eq!(history.items[0].word.as_deref(), Some("key"));

        o.char = Some("a".into());
        apply(&mut history, Press::Down(Key::KeyA), 1_000, &o);
        assert_eq!(history.items.len(), 2);
        assert_eq!(history.items[1].word.as_deref(), Some("a"));
    }

    #[test]
    fn words_are_off_when_the_option_is_off() {
        let mut history = History::default();
        let mut o = opts("both");
        o.char = Some("a".into());
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        assert_eq!(history.items[0].kind, "single");
        assert!(history.items[0].word.is_none());
    }

    #[test]
    fn word_mode_shows_words_even_in_combos_mode() {
        let mut history = History::default();
        let mut o = opts("combos");
        o.word_mode = true;
        o.char = Some("a".into());
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        assert_eq!(history.items.len(), 1);
        assert_eq!(history.items[0].kind, "word");
        assert_eq!(history.items[0].word.as_deref(), Some("a"));
    }

    #[test]
    fn space_breaks_the_word_in_word_mode() {
        let mut history = History::default();
        let mut o = opts("both");
        o.word_mode = true;
        o.char = Some("a".into());
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        apply(&mut history, Press::Up(Key::KeyA), 10, &o);
        o.char = None;
        apply(&mut history, Press::Down(Key::Space), 50, &o);
        apply(&mut history, Press::Up(Key::Space), 60, &o);
        o.char = Some("b".into());
        apply(&mut history, Press::Down(Key::KeyB), 100, &o);
        assert_eq!(history.items.len(), 2);
        assert_eq!(history.items[0].word.as_deref(), Some("a"));
        assert_eq!(history.items[1].word.as_deref(), Some("b"));
    }

    #[test]
    fn clearing_keeps_ids_unique() {
        let mut history = History::default();
        let o = opts("keys");
        apply(&mut history, Press::Down(Key::KeyA), 0, &o);
        let first = history.items[0].id;
        history.clear();
        assert!(history.items.is_empty());
        apply(&mut history, Press::Down(Key::KeyB), 10, &o);
        assert!(history.items[0].id > first);
    }

    #[test]
    fn held_modifiers_are_surfaced_until_a_combo_absorbs_them() {
        let mut history = History::default();
        let both = opts("both");
        apply(&mut history, Press::Down(Key::MetaLeft), 0, &both);
        assert_eq!(history.pending_held(&both)[0].text, "⌘");
        apply(&mut history, Press::Down(Key::ShiftLeft), 5, &both);
        assert_eq!(history.pending_held(&both).len(), 2);
        apply(&mut history, Press::Down(Key::KeyP), 10, &both);
        assert!(history.pending_held(&both).is_empty());
    }
}
