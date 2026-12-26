//! Keyboard shortcuts, mapped 1:1 to Google Chrome.
//!
//! A user switching from Chrome must not relearn anything, so the default
//! keymap below is a copy of Chrome's. The one platform-specific twist is the
//! "primary" modifier: `Ctrl` on Windows and Linux, `Cmd` (`meta`) on macOS —
//! except for tab cycling, which stays on `Ctrl` everywhere, exactly like
//! Chrome does.
//!
//! Matching is strict: a binding only fires when the modifier set matches
//! exactly, so `Ctrl+T` never fires on `Ctrl+Shift+T`.

/// Operating system the keymap is generated for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    /// Windows.
    Windows,
    /// Linux and other Unix-likes.
    Linux,
    /// macOS.
    MacOs,
}

impl Platform {
    /// The platform this binary was compiled for.
    pub const fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::MacOs
        } else if cfg!(target_os = "windows") {
            Platform::Windows
        } else {
            Platform::Linux
        }
    }
}

/// A physical key that shortcuts can be attached to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// A letter or other character key, lowercase (`'t'` for `Ctrl+T`).
    Char(char),
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// Left arrow.
    ArrowLeft,
    /// Right arrow.
    ArrowRight,
    /// Function keys, `F(12)` for F12.
    F(u8),
    /// `=` / `+`.
    Equals,
    /// `-`.
    Minus,
    /// A digit row key, `Digit(0)` for `0`.
    Digit(u8),
}

impl Key {
    /// How the key is written in a shortcut label.
    pub fn label(self) -> String {
        match self {
            Key::Char(character) => character.to_ascii_uppercase().to_string(),
            Key::Tab => "Tab".to_string(),
            Key::Escape => "Esc".to_string(),
            Key::ArrowLeft => "←".to_string(),
            Key::ArrowRight => "→".to_string(),
            Key::F(number) => format!("F{number}"),
            Key::Equals => "=".to_string(),
            Key::Minus => "-".to_string(),
            Key::Digit(number) => number.to_string(),
        }
    }
}

/// The four modifiers a shortcut can require.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Modifiers {
    /// `Ctrl`.
    pub ctrl: bool,
    /// `Shift`.
    pub shift: bool,
    /// `Alt` / `Option`.
    pub alt: bool,
    /// `Cmd` / `Super` / `Windows`.
    pub meta: bool,
}

impl Modifiers {
    /// No modifiers at all.
    pub const NONE: Modifiers = Modifiers {
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
    };

    /// Builds a modifier set.
    pub const fn new(ctrl: bool, shift: bool, alt: bool, meta: bool) -> Modifiers {
        Modifiers {
            ctrl,
            shift,
            alt,
            meta,
        }
    }

    /// `Ctrl` on Windows/Linux, `Cmd` on macOS.
    pub const fn primary(platform: Platform) -> Modifiers {
        match platform {
            Platform::MacOs => Modifiers::new(false, false, false, true),
            Platform::Windows | Platform::Linux => Modifiers::new(true, false, false, false),
        }
    }

    /// Same modifiers plus `Shift`.
    pub fn with_shift(self) -> Modifiers {
        Modifiers::new(self.ctrl, true, self.alt, self.meta)
    }

    /// Same modifiers plus `Alt`.
    pub fn with_alt(self) -> Modifiers {
        Modifiers::new(self.ctrl, self.shift, true, self.meta)
    }

    /// Same modifiers plus `Ctrl`.
    pub fn with_ctrl(self) -> Modifiers {
        Modifiers::new(true, self.shift, self.alt, self.meta)
    }

    /// How the modifiers are written in a shortcut label.
    pub fn label(self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.meta {
            parts.push("Cmd".to_string());
        }
        parts.join("+")
    }
}

/// Something the shell knows how to do when a shortcut fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Open a new tab.
    NewTab,
    /// Open a new window.
    NewWindow,
    /// Open a new incognito window.
    NewIncognitoWindow,
    /// Close the current tab.
    CloseTab,
    /// Reopen the most recently closed tab.
    ReopenClosedTab,
    /// Activate the next tab.
    NextTab,
    /// Activate the previous tab.
    PreviousTab,
    /// Focus the address bar and select its contents.
    FocusAddressBar,
    /// Reload the page.
    Reload,
    /// Reload bypassing the cache.
    HardReload,
    /// Stop loading.
    Stop,
    /// Go back in history.
    Back,
    /// Go forward in history.
    Forward,
    /// Bookmark (or un-bookmark) the current page.
    BookmarkCurrentPage,
    /// Open the history page.
    OpenHistory,
    /// Open the downloads page.
    OpenDownloads,
    /// Open the bookmarks manager.
    OpenBookmarks,
    /// Find in page.
    FindInPage,
    /// Zoom in.
    ZoomIn,
    /// Zoom out.
    ZoomOut,
    /// Reset zoom to 100 %.
    ZoomReset,
    /// Toggle the DevTools panel.
    ToggleDevTools,
    /// Toggle full screen.
    ToggleFullscreen,
    /// Duplicate the current tab.
    DuplicateTab,
    /// Open a new tab in the n-th container (1-based, in menu order).
    NewTabInContainer(u8),
    /// Quit the browser.
    Quit,
}

impl Action {
    /// Every action, for settings screens and tests.
    pub const ALL: [Action; 34] = [
        Action::NewTab,
        Action::NewWindow,
        Action::NewIncognitoWindow,
        Action::CloseTab,
        Action::ReopenClosedTab,
        Action::NextTab,
        Action::PreviousTab,
        Action::FocusAddressBar,
        Action::Reload,
        Action::HardReload,
        Action::Stop,
        Action::Back,
        Action::Forward,
        Action::BookmarkCurrentPage,
        Action::OpenHistory,
        Action::OpenDownloads,
        Action::OpenBookmarks,
        Action::FindInPage,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ZoomReset,
        Action::ToggleDevTools,
        Action::ToggleFullscreen,
        Action::DuplicateTab,
        Action::NewTabInContainer(1),
        Action::NewTabInContainer(2),
        Action::NewTabInContainer(3),
        Action::NewTabInContainer(4),
        Action::NewTabInContainer(5),
        Action::NewTabInContainer(6),
        Action::NewTabInContainer(7),
        Action::NewTabInContainer(8),
        Action::NewTabInContainer(9),
        Action::Quit,
    ];

    /// Stable identifier, used as a key when saving custom keymaps.
    pub fn name(self) -> String {
        match self {
            Action::NewTab => "new-tab".to_string(),
            Action::NewWindow => "new-window".to_string(),
            Action::NewIncognitoWindow => "new-incognito-window".to_string(),
            Action::CloseTab => "close-tab".to_string(),
            Action::ReopenClosedTab => "reopen-closed-tab".to_string(),
            Action::NextTab => "next-tab".to_string(),
            Action::PreviousTab => "previous-tab".to_string(),
            Action::FocusAddressBar => "focus-address-bar".to_string(),
            Action::Reload => "reload".to_string(),
            Action::HardReload => "hard-reload".to_string(),
            Action::Stop => "stop".to_string(),
            Action::Back => "back".to_string(),
            Action::Forward => "forward".to_string(),
            Action::BookmarkCurrentPage => "bookmark-current-page".to_string(),
            Action::OpenHistory => "open-history".to_string(),
            Action::OpenDownloads => "open-downloads".to_string(),
            Action::OpenBookmarks => "open-bookmarks".to_string(),
            Action::FindInPage => "find-in-page".to_string(),
            Action::ZoomIn => "zoom-in".to_string(),
            Action::ZoomOut => "zoom-out".to_string(),
            Action::ZoomReset => "zoom-reset".to_string(),
            Action::ToggleDevTools => "toggle-devtools".to_string(),
            Action::ToggleFullscreen => "toggle-fullscreen".to_string(),
            Action::DuplicateTab => "duplicate-tab".to_string(),
            Action::NewTabInContainer(number) => format!("new-container-tab-{number}"),
            Action::Quit => "quit".to_string(),
        }
    }
}

/// One shortcut: an action plus the key combination that triggers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyBinding {
    /// What happens when the shortcut fires.
    pub action: Action,
    /// Which key.
    pub key: Key,
    /// Which modifiers, matched exactly.
    pub mods: Modifiers,
}

impl KeyBinding {
    /// Creates a binding.
    pub const fn new(action: Action, key: Key, mods: Modifiers) -> KeyBinding {
        KeyBinding { action, key, mods }
    }

    /// Human-readable shortcut, e.g. `Ctrl+Shift+T` or `Cmd+T`.
    pub fn display(&self) -> String {
        let modifiers = self.mods.label();
        let key = self.key.label();
        if modifiers.is_empty() {
            key
        } else {
            format!("{modifiers}+{key}")
        }
    }
}

/// Translates a Windows virtual-key code into a shortcut key.
///
/// CEF reports `windows_key_code` for every key pressed over the page, so this
/// is the bridge between the engine and the keymap above. `None` means "not a
/// key any shortcut is bound to" — the caller must then let the key through.
///
/// The codes are from `WinUser.h` (`VK_*`); they are spelled out here instead of
/// pulling in a Win32 feature for nine constants, and the table is unit-tested
/// because a wrong code silently breaks a shortcut.
pub fn key_from_windows_vk(code: i32) -> Option<Key> {
    match code {
        // '0'-'9'
        0x30..=0x39 => u8::try_from(code - 0x30).ok().map(Key::Digit),
        // 'A'-'Z': CEF reports the key, not the character, so it is always the
        // unshifted uppercase letter.
        0x41..=0x5A => letter_from_vk(code),
        0x09 => Some(Key::Tab),
        0x1B => Some(Key::Escape),
        0x25 => Some(Key::ArrowLeft),
        0x27 => Some(Key::ArrowRight),
        // VK_F1 = 0x70 … VK_F24 = 0x87
        0x70..=0x87 => u8::try_from(code - 0x6f).ok().map(Key::F),
        0xBB => Some(Key::Equals),
        0xBD => Some(Key::Minus),
        _ => None,
    }
}

/// `VK_A`..`VK_Z` to the lowercase key the keymap binds.
fn letter_from_vk(code: i32) -> Option<Key> {
    let byte = u8::try_from(code).ok()?;
    Some(Key::Char(byte.to_ascii_lowercase() as char))
}

/// The Chrome-compatible default keymap for `platform`.
pub fn chrome_keymap(platform: Platform) -> Vec<KeyBinding> {
    let primary = Modifiers::primary(platform);
    let shift_primary = primary.with_shift();
    let ctrl = Modifiers::new(true, false, false, false);
    let alt = Modifiers::new(false, false, true, false);

    let mut map = vec![
        KeyBinding::new(Action::NewTab, Key::Char('t'), primary),
        KeyBinding::new(Action::NewWindow, Key::Char('n'), primary),
        KeyBinding::new(Action::NewIncognitoWindow, Key::Char('n'), shift_primary),
        KeyBinding::new(Action::CloseTab, Key::Char('w'), primary),
        KeyBinding::new(Action::ReopenClosedTab, Key::Char('t'), shift_primary),
        // Tab cycling keeps Ctrl on every platform, macOS included.
        KeyBinding::new(Action::NextTab, Key::Tab, ctrl),
        KeyBinding::new(Action::PreviousTab, Key::Tab, ctrl.with_shift()),
        KeyBinding::new(Action::FocusAddressBar, Key::Char('l'), primary),
        KeyBinding::new(Action::FocusAddressBar, Key::Char('k'), primary),
        KeyBinding::new(Action::Reload, Key::Char('r'), primary),
        KeyBinding::new(Action::Reload, Key::F(5), Modifiers::NONE),
        KeyBinding::new(Action::HardReload, Key::Char('r'), shift_primary),
        KeyBinding::new(Action::HardReload, Key::F(5), ctrl),
        KeyBinding::new(Action::HardReload, Key::F(5), Modifiers::NONE.with_shift()),
        KeyBinding::new(Action::Stop, Key::Escape, Modifiers::NONE),
        KeyBinding::new(Action::Back, Key::ArrowLeft, alt),
        KeyBinding::new(Action::Forward, Key::ArrowRight, alt),
        KeyBinding::new(Action::BookmarkCurrentPage, Key::Char('d'), primary),
        KeyBinding::new(Action::OpenHistory, Key::Char('h'), primary),
        KeyBinding::new(Action::OpenDownloads, Key::Char('j'), primary),
        KeyBinding::new(Action::OpenBookmarks, Key::Char('b'), shift_primary),
        KeyBinding::new(Action::FindInPage, Key::Char('f'), primary),
        KeyBinding::new(Action::ZoomIn, Key::Equals, primary),
        KeyBinding::new(Action::ZoomIn, Key::Equals, shift_primary),
        KeyBinding::new(Action::ZoomOut, Key::Minus, primary),
        KeyBinding::new(Action::ZoomReset, Key::Digit(0), primary),
        KeyBinding::new(Action::ToggleDevTools, Key::F(12), Modifiers::NONE),
        KeyBinding::new(Action::ToggleDevTools, Key::Char('i'), shift_primary),
        KeyBinding::new(Action::ToggleFullscreen, Key::F(11), Modifiers::NONE),
        // Argentum addition: Chrome leaves tab duplication unbound.
        KeyBinding::new(Action::DuplicateTab, Key::Char('k'), shift_primary),
        KeyBinding::new(Action::Quit, Key::Char('q'), primary),
    ];

    // Container tabs: Ctrl+Shift+1 … Ctrl+Shift+9, in menu order. Chrome owns
    // the unshifted digits for tab selection, and the containers extension has
    // no shortcuts of its own, so this range is both free and memorable: the
    // number is the container's place in the "new tab" menu.
    for number in 1..=9u8 {
        map.push(KeyBinding::new(
            Action::NewTabInContainer(number),
            Key::Digit(number),
            shift_primary,
        ));
    }

    match platform {
        Platform::Windows => {
            map.push(KeyBinding::new(Action::Quit, Key::F(4), alt));
        }
        Platform::Linux => {
            map.push(KeyBinding::new(Action::Quit, Key::F(4), alt));
        }
        Platform::MacOs => {
            map.push(KeyBinding::new(
                Action::ToggleDevTools,
                Key::Char('i'),
                primary.with_alt(),
            ));
            map.push(KeyBinding::new(
                Action::ToggleFullscreen,
                Key::Char('f'),
                primary.with_ctrl(),
            ));
        }
    }
    map
}

/// The default keymap for the current platform.
pub fn default_keymap() -> Vec<KeyBinding> {
    chrome_keymap(Platform::current())
}

/// Finds the action bound to exactly `key` + `mods`.
pub fn lookup(map: &[KeyBinding], key: Key, mods: Modifiers) -> Option<Action> {
    map.iter()
        .find(|binding| binding.key == key && binding.mods == mods)
        .map(|binding| binding.action)
}

/// Finds the first binding for `action`, if the keymap has one.
pub fn binding_for(map: &[KeyBinding], action: Action) -> Option<&KeyBinding> {
    map.iter().find(|binding| binding.action == action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_virtual_keys_map_to_the_keymap() {
        // The codes CEF actually reports for the shortcuts we bind.
        assert_eq!(key_from_windows_vk(0x54), Some(Key::Char('t')), "VK_T");
        assert_eq!(key_from_windows_vk(0x4C), Some(Key::Char('l')), "VK_L");
        assert_eq!(key_from_windows_vk(0x09), Some(Key::Tab));
        assert_eq!(key_from_windows_vk(0x1B), Some(Key::Escape));
        assert_eq!(key_from_windows_vk(0x25), Some(Key::ArrowLeft));
        assert_eq!(key_from_windows_vk(0x27), Some(Key::ArrowRight));
        assert_eq!(key_from_windows_vk(0x74), Some(Key::F(5)), "VK_F5");
        assert_eq!(key_from_windows_vk(0x7A), Some(Key::F(11)), "VK_F11");
        assert_eq!(key_from_windows_vk(0x7B), Some(Key::F(12)), "VK_F12");
        assert_eq!(key_from_windows_vk(0x30), Some(Key::Digit(0)));
        assert_eq!(key_from_windows_vk(0xBB), Some(Key::Equals));
        assert_eq!(key_from_windows_vk(0xBD), Some(Key::Minus));
        // Keys nothing is bound to: the shell must let them through.
        assert_eq!(key_from_windows_vk(0x20), None, "space");
        assert_eq!(key_from_windows_vk(0x0D), None, "enter");
        assert_eq!(key_from_windows_vk(0x31), Some(Key::Digit(1)));
    }

    #[test]
    fn windows_virtual_keys_reach_the_bindings() {
        let map = chrome_keymap(Platform::Windows);
        let ctrl = Modifiers::new(true, false, false, false);
        let key = key_from_windows_vk(0x54).expect("VK_T");
        assert_eq!(lookup(&map, key, ctrl), Some(Action::NewTab));
        let f11 = key_from_windows_vk(0x7A).expect("VK_F11");
        let fullscreen = lookup(&map, f11, Modifiers::NONE);
        assert_eq!(fullscreen, Some(Action::ToggleFullscreen));
    }

    #[test]
    fn ctrl_t_opens_a_tab_on_windows_and_linux() {
        for platform in [Platform::Windows, Platform::Linux] {
            let map = chrome_keymap(platform);
            let ctrl = Modifiers::new(true, false, false, false);
            assert_eq!(lookup(&map, Key::Char('t'), ctrl), Some(Action::NewTab));
            assert_eq!(
                lookup(&map, Key::Char('t'), ctrl.with_shift()),
                Some(Action::ReopenClosedTab),
                "Ctrl+Shift+T must not collide with Ctrl+T"
            );
            assert_eq!(lookup(&map, Key::Char('w'), ctrl), Some(Action::CloseTab));
            assert_eq!(
                lookup(&map, Key::Char('l'), ctrl),
                Some(Action::FocusAddressBar)
            );
        }
    }

    #[test]
    fn mac_uses_cmd_instead_of_ctrl() {
        let map = chrome_keymap(Platform::MacOs);
        let cmd = Modifiers::new(false, false, false, true);
        let ctrl = Modifiers::new(true, false, false, false);
        assert_eq!(lookup(&map, Key::Char('t'), cmd), Some(Action::NewTab));
        assert_eq!(lookup(&map, Key::Char('t'), ctrl), None);
        let display = binding_for(&map, Action::NewTab)
            .expect("binding")
            .display();
        assert_eq!(display.to_lowercase(), "cmd+t");
        assert!(!display.to_lowercase().contains("ctrl"));
    }

    #[test]
    fn mac_keeps_ctrl_tab_for_tab_cycling() {
        let map = chrome_keymap(Platform::MacOs);
        let ctrl = Modifiers::new(true, false, false, false);
        let cmd = Modifiers::new(false, false, false, true);
        assert_eq!(lookup(&map, Key::Tab, ctrl), Some(Action::NextTab));
        assert_eq!(
            lookup(&map, Key::Tab, ctrl.with_shift()),
            Some(Action::PreviousTab)
        );
        assert_eq!(lookup(&map, Key::Tab, cmd), None);
    }

    #[test]
    fn modifiers_match_exactly() {
        let map = chrome_keymap(Platform::Linux);
        let ctrl = Modifiers::new(true, false, false, false);
        assert_eq!(lookup(&map, Key::Char('r'), ctrl), Some(Action::Reload));
        assert_eq!(
            lookup(&map, Key::Char('r'), ctrl.with_shift()),
            Some(Action::HardReload)
        );
        assert_eq!(lookup(&map, Key::Char('t'), ctrl.with_alt()), None);
        assert_eq!(lookup(&map, Key::Char('t'), Modifiers::NONE), None);
        assert_eq!(
            lookup(&map, Key::Escape, Modifiers::NONE),
            Some(Action::Stop)
        );
        assert_eq!(
            lookup(
                &map,
                Key::ArrowLeft,
                Modifiers::new(false, false, true, false)
            ),
            Some(Action::Back)
        );
    }

    #[test]
    fn every_action_has_a_shortcut_on_every_platform() {
        for platform in [Platform::Windows, Platform::Linux, Platform::MacOs] {
            let map = chrome_keymap(platform);
            for action in Action::ALL {
                assert!(
                    binding_for(&map, action).is_some(),
                    "{} is unbound on {platform:?}",
                    action.name()
                );
            }
        }
    }

    #[test]
    fn container_tabs_sit_on_ctrl_shift_digits() {
        let map = chrome_keymap(Platform::Windows);
        let ctrl_shift = Modifiers::new(true, true, false, false);
        let first = lookup(&map, Key::Digit(1), ctrl_shift);
        assert_eq!(first, Some(Action::NewTabInContainer(1)));
        let ninth = lookup(&map, Key::Digit(9), ctrl_shift);
        assert_eq!(ninth, Some(Action::NewTabInContainer(9)));
        // 0 is the tenth digit row key and stays free.
        assert_eq!(lookup(&map, Key::Digit(0), ctrl_shift), None);
        // Unshifted digits belong to tab selection, not to containers.
        let ctrl = Modifiers::new(true, false, false, false);
        assert_eq!(lookup(&map, Key::Digit(1), ctrl), None);
        assert!(Action::NewTabInContainer(9).name().ends_with("-9"));
    }

    #[test]
    fn display_reads_like_chrome() {
        let map = chrome_keymap(Platform::Linux);
        let reopen = binding_for(&map, Action::ReopenClosedTab).expect("binding");
        assert_eq!(reopen.display(), "Ctrl+Shift+T");
        let devtools = binding_for(&map, Action::ToggleDevTools).expect("binding");
        assert_eq!(devtools.display(), "F12");
        assert_eq!(Key::F(12).label(), "F12");
        assert_eq!(Key::Char('0').label(), "0");
        assert_eq!(Modifiers::NONE.label(), "");
    }

    #[test]
    fn platform_detection_returns_a_real_platform() {
        let current = Platform::current();
        assert!(matches!(
            current,
            Platform::Windows | Platform::Linux | Platform::MacOs
        ));
        assert_eq!(default_keymap().len(), chrome_keymap(current).len());
    }
}
