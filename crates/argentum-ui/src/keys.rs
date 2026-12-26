//! Bridge from Slint's key text to the shortcut keymap in `argentum-core`.
//!
//! Slint sees keys first when the chrome has focus; CEF sees them when the page
//! has focus. Both paths have to end in the same keymap, otherwise `Ctrl+T`
//! behaves differently depending on where the caret happens to be — which is
//! exactly the bug this module fixes.
//!
//! Slint hands the key over as text: `KeyEvent.text` is the unicode
//! representation of the key (`"t"`, `"\u{0009}"` for Tab, `"\u{F70E}"` for
//! F11 — the mapping is `i_slint_core::input::key_codes`). That string is all
//! this module needs, which keeps it a pure function that CI can test without
//! a window or a backend.

use argentum_core::shortcuts::Key;

/// The keymap key for a Slint key text, or `None` when no shortcut uses it.
///
/// Returning `None` is what keeps typing out of the shortcut path: a letter with
/// no modifier is still `Some(Key::Char)` here, but the keymap only binds it
/// with `Ctrl`, so `lookup` answers `None` and the widget keeps the key.
pub fn shortcut_key(text: &str) -> Option<Key> {
    let mut chars = text.chars();
    let character = chars.next()?;
    // Anything longer than one character is not a key (`Enter`, paste, IME).
    if chars.next().is_some() {
        return None;
    }
    match character {
        // Everything below 0x20: Tab, or a Ctrl+letter reported as its control
        // character instead of the letter. Both spellings are one key.
        '\u{0001}'..='\u{001a}' => control_letter(character),
        '\u{001b}' => Some(Key::Escape),
        'a'..='z' => Some(Key::Char(character)),
        'A'..='Z' => Some(Key::Char(character.to_ascii_lowercase())),
        '0'..='9' => Some(Key::Digit(character as u8 - b'0')),
        '=' => Some(Key::Equals),
        '-' => Some(Key::Minus),
        // Private use area: Slint's spelling of the non-printable keys.
        '\u{F702}' => Some(Key::ArrowLeft),
        '\u{F703}' => Some(Key::ArrowRight),
        '\u{F704}'..='\u{F70F}' => {
            let number = u8::try_from(character as u32 - 0xF704).ok()? + 1;
            Some(Key::F(number))
        }
        _ => None,
    }
}

/// `\u{0009}` is Tab, not `'i'`: the control range is not all letters.
fn control_letter(character: char) -> Option<Key> {
    match character {
        '\u{0009}' => Some(Key::Tab),
        // Return and line feed are not shortcuts, and at this level they are
        // indistinguishable from Ctrl+M / Ctrl+J — claiming them would eat Enter.
        '\u{000a}' | '\u{000d}' => None,
        '\u{0001}'..='\u{001a}' => {
            let letter = char::from(b'a' + (character as u8 - 1));
            Some(Key::Char(letter))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use argentum_core::shortcuts::{chrome_keymap, lookup, Action, Modifiers, Platform};

    const CTRL: Modifiers = Modifiers::new(true, false, false, false);
    const ALT: Modifiers = Modifiers::new(false, false, true, false);

    /// What Windows Chrome would do for this key text plus modifiers.
    fn action(text: &str, mods: Modifiers) -> Option<Action> {
        let map = chrome_keymap(Platform::Windows);
        let key = shortcut_key(text)?;
        lookup(&map, key, mods)
    }

    #[test]
    fn letters_reach_their_shortcuts() {
        assert_eq!(action("t", CTRL), Some(Action::NewTab));
        assert_eq!(action("w", CTRL), Some(Action::CloseTab));
        let address = action("l", CTRL);
        assert_eq!(address, Some(Action::FocusAddressBar));
        // Ctrl+Shift+T must not collapse into Ctrl+T.
        let reopen = action("t", CTRL.with_shift());
        assert_eq!(reopen, Some(Action::ReopenClosedTab));
        // Shift must not turn the key into something else.
        assert_eq!(action("T", CTRL), Some(Action::NewTab));
        // Some platforms report Ctrl+T as the control character.
        assert_eq!(action("\u{0014}", CTRL), Some(Action::NewTab));
    }

    #[test]
    fn function_and_navigation_keys_are_mapped() {
        let fullscreen = action("\u{F70E}", Modifiers::NONE);
        assert_eq!(fullscreen, Some(Action::ToggleFullscreen));
        let reload = action("\u{F708}", Modifiers::NONE);
        assert_eq!(reload, Some(Action::Reload));
        let next = action("\u{0009}", CTRL);
        assert_eq!(next, Some(Action::NextTab));
        let back = action("\u{F702}", ALT);
        assert_eq!(back, Some(Action::Back));
    }

    #[test]
    fn keys_without_a_binding_are_not_claimed() {
        // Typing must never be swallowed by the shortcut path.
        assert_eq!(shortcut_key(" "), None);
        assert_eq!(shortcut_key("\u{000d}"), None);
        assert_eq!(shortcut_key("\u{007f}"), None);
        assert_eq!(shortcut_key("ab"), None);
        // Ctrl+C belongs to the text field, not to the browser.
        assert_eq!(action("c", CTRL), None);
        assert_eq!(action("c", CTRL.with_shift()), None);
    }
}
