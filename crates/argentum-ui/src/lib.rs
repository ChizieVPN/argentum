//! Native browser chrome for Argentum, written in Slint.
//!
//! The chrome lives in its own crate on purpose: it depends on Slint only, so CI
//! can compile and type-check the whole user interface in seconds, without
//! downloading the CEF binary distribution. The CEF shell (`crates/argentum`)
//! owns the window and the web view, and drives the properties and callbacks
//! declared in `ui/main.slint`.

pub mod keys;

pub use keys::shortcut_key;

slint::include_modules!();
