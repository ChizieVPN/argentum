//! Engine-independent logic for the Argentum browser.
//!
//! Everything interesting that a browser does *except* rendering lives here, so
//! that it can be unit-tested in milliseconds without a display, a GPU or the
//! ~400 MB CEF binary distribution:
//!
//! * [`url_bar`] — turns address-bar input into a navigation decision;
//! * [`tabs`] — the tab strip: open/close/reorder/pin, plus the `Ctrl+Shift+T`
//!   stack;
//! * [`containers`] — isolated cookie jars inside one window, so the same site
//!   can be logged in twice without a second profile;
//! * [`history`] — visited pages with frecency ranking for omnibox suggestions;
//! * [`bookmarks`] — the star behind `Ctrl+D` and the bookmarks manager;
//! * [`chrome_import`] — reads bookmarks out of a Google Chrome profile or HTML
//!   export, which is what makes "switch from Chrome" a one-click operation;
//! * [`shortcuts`] — Chrome's keyboard map, per platform.
//!
//! The CEF shell (`crates/argentum`) owns windows, `BrowserView`s and IPC. It
//! should stay thin: render, navigate, and ask this crate for decisions.
//!
//! ```
//! use argentum_core::{resolve, Navigation, SearchEngine};
//!
//! match resolve("localhost:3000", SearchEngine::Google) {
//!     Navigation::Url(url) => assert_eq!(url, "http://localhost:3000/"),
//!     other => panic!("expected a URL, got {other:?}"),
//! }
//! assert_eq!(
//!     resolve("rust browser", SearchEngine::Google).query(),
//!     Some("rust browser")
//! );
//! ```

pub mod bookmarks;
pub mod chrome_import;
pub mod containers;
pub mod history;
pub mod shortcuts;
pub mod tabs;
pub mod url_bar;

pub use bookmarks::{Bookmark, BookmarkId, BookmarkStore};
pub use chrome_import::{
    chrome_time_to_unix, parse_bookmarks_html, parse_bookmarks_json, ImportError, ImportedBookmark,
};
pub use containers::{Color, Container, ContainerId, ContainerRecord, ContainerStore};
pub use history::{History, HistoryEntry, HistoryRecord};
pub use shortcuts::{
    binding_for, chrome_keymap, default_keymap, key_from_windows_vk, lookup, Action, Key,
    KeyBinding, Modifiers, Platform,
};
pub use tabs::{Tab, TabId, TabManager};
pub use url_bar::{resolve, Navigation, SearchEngine};
