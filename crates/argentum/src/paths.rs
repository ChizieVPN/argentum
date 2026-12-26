//! Where Argentum keeps its data on disk.
//!
//! One root for the browser, one sub-directory per container: a container is a
//! separate cookie jar, and CEF separates sessions by `cache_path`.

use std::path::{Path, PathBuf};

/// `%LOCALAPPDATA%\Argentum` on Windows, `~/.cache/Argentum` elsewhere.
pub fn data_root() -> PathBuf {
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("Argentum")
}

/// Cache directory of the default session.
pub fn default_cache() -> PathBuf {
    data_root().join("cache")
}

/// Directory for the built-in pages (`start.html` today).
pub fn pages_dir() -> PathBuf {
    data_root().join("pages")
}

/// `.../history.json` — the omnibox ranking is useless if it forgets.
pub fn history_file() -> PathBuf {
    data_root().join("history.json")
}

/// `.../containers.json` — names, colours and ids of the containers.
pub fn containers_file() -> PathBuf {
    data_root().join("containers.json")
}

/// Cache directory of one container: `.../containers/<storage key>`.
pub fn container_cache(storage_key: &str) -> PathBuf {
    data_root().join("containers").join(storage_key)
}

/// `file://` URL for a local path, as CEF wants it. Windows paths need the
/// backslashes turned into slashes and the extra leading slash.
pub fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    if text.starts_with('/') {
        format!("file://{text}")
    } else {
        format!("file:///{text}")
    }
}
