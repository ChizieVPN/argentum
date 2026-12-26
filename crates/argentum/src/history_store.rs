//! Reading and writing `%LOCALAPPDATA%\Argentum\history.json`.
//!
//! The format is a plain JSON array of `HistoryRecord`s: no schema version, no
//! binary blob. A browser profile is user data, and a file a human can read (and
//! delete) is worth more than a few saved kilobytes. Anything unreadable is
//! treated as "no history" rather than as a reason not to start.

use std::path::Path;

use argentum_core::history::{History, HistoryRecord};

/// Loads the history, falling back to an empty one.
pub fn load(path: &Path) -> History {
    let Ok(text) = std::fs::read_to_string(path) else {
        // A missing file is the normal first-run case, not an error.
        return History::new();
    };
    match serde_json::from_str::<Vec<HistoryRecord>>(&text) {
        Ok(records) => History::from_records(records),
        Err(error) => {
            eprintln!(
                "argentum: cannot read the history from {}: {error}",
                path.display()
            );
            History::new()
        }
    }
}

/// Saves the history through a temporary file, so a crash mid-write cannot
/// leave a truncated file behind.
pub fn save(path: &Path, history: &History) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let records = history.records();
    let text = serde_json::to_string(&records).map_err(std::io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, path)
}
