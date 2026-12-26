//! Reading and writing `%LOCALAPPDATA%\Argentum\containers.json`.
//!
//! Same rules as the history file: plain JSON, readable by a human, and an
//! unreadable file never stops the browser from starting. The difference is
//! what a broken file costs — containers carry the ids that name the cache
//! directories on disk, so losing them means the user is logged out of every
//! site. That is why ids are written down and never recomputed from order.

use std::path::Path;

use argentum_core::containers::{ContainerRecord, ContainerStore};

/// Loads the container set.
///
/// `None` means "there is no usable file": the shell then falls back to the
/// containers Argentum ships with. An *empty* file is different — it means the
/// user deleted them all, and that decision is honoured.
pub fn load(path: &Path) -> Option<ContainerStore> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str::<Vec<ContainerRecord>>(&text) {
        Ok(records) => Some(ContainerStore::from_records(records)),
        Err(error) => {
            eprintln!(
                "argentum: cannot read the containers from {}: {error}",
                path.display()
            );
            None
        }
    }
}

/// Saves the container set through a temporary file.
pub fn save(path: &Path, store: &ContainerStore) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(&store.records()).map_err(std::io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, path)
}
