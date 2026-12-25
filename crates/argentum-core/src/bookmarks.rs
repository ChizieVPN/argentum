//! Bookmarks: the star behind `Ctrl+D`, plus the folders shown in the
//! bookmarks manager.

use crate::chrome_import::ImportedBookmark;

/// Stable identifier of a bookmark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BookmarkId(u64);

impl BookmarkId {
    /// The raw numeric id.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// A single bookmark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    id: BookmarkId,
    title: String,
    url: String,
    folder: Option<String>,
    added_at: u64,
}

impl Bookmark {
    /// Identifier of this bookmark.
    pub fn id(&self) -> BookmarkId {
        self.id
    }

    /// Title shown in the manager and in omnibox suggestions.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Target URL.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Folder name, or `None` for bookmarks on the bar.
    pub fn folder(&self) -> Option<&str> {
        self.folder.as_deref()
    }

    /// Unix timestamp (seconds) of when the bookmark was created.
    pub fn added_at(&self) -> u64 {
        self.added_at
    }

    /// Title, falling back to the URL.
    pub fn display_title(&self) -> &str {
        if self.title.is_empty() {
            &self.url
        } else {
            &self.title
        }
    }
}

/// The bookmarks store.
///
/// A URL can only be bookmarked once, mirroring Chrome: starring an
/// already-bookmarked page edits the existing bookmark instead of adding a
/// duplicate.
#[derive(Debug, Clone)]
pub struct BookmarkStore {
    items: Vec<Bookmark>,
    next_id: u64,
}

impl Default for BookmarkStore {
    fn default() -> Self {
        BookmarkStore::new()
    }
}

impl BookmarkStore {
    /// Creates an empty store.
    pub fn new() -> Self {
        BookmarkStore {
            items: Vec::new(),
            next_id: 1,
        }
    }

    /// Number of bookmarks.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// `true` when there are no bookmarks.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// All bookmarks, in the order they were added.
    pub fn as_slice(&self) -> &[Bookmark] {
        &self.items
    }

    /// Iterates over all bookmarks.
    pub fn iter(&self) -> std::slice::Iter<'_, Bookmark> {
        self.items.iter()
    }

    /// Adds a bookmark and returns its id.
    pub fn add(
        &mut self,
        title: impl Into<String>,
        url: impl Into<String>,
        folder: Option<&str>,
        added_at: u64,
    ) -> BookmarkId {
        let id = BookmarkId(self.next_id);
        self.next_id += 1;
        self.items.push(Bookmark {
            id,
            title: title.into(),
            url: url.into(),
            folder: folder.map(str::to_string).filter(|name| !name.is_empty()),
            added_at,
        });
        id
    }

    /// Removes a bookmark by id.
    pub fn remove(&mut self, id: BookmarkId) -> bool {
        let before = self.items.len();
        self.items.retain(|bookmark| bookmark.id != id);
        self.items.len() != before
    }

    /// Removes the bookmark pointing at `url`, if any.
    pub fn remove_by_url(&mut self, url: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|bookmark| bookmark.url != url);
        self.items.len() != before
    }

    /// `true` when `url` is bookmarked (drives the filled/hollow star).
    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.items.iter().any(|bookmark| bookmark.url == url)
    }

    /// Looks a bookmark up by id.
    pub fn get(&self, id: BookmarkId) -> Option<&Bookmark> {
        self.items.iter().find(|bookmark| bookmark.id == id)
    }

    /// Looks a bookmark up by URL.
    pub fn find_by_url(&self, url: &str) -> Option<&Bookmark> {
        self.items.iter().find(|bookmark| bookmark.url == url)
    }

    /// `Ctrl+D`: adds the page if it is not bookmarked, removes it otherwise.
    ///
    /// Returns the new state: `true` when the page is now bookmarked.
    pub fn toggle(
        &mut self,
        title: impl Into<String>,
        url: impl Into<String>,
        folder: Option<&str>,
        added_at: u64,
    ) -> bool {
        let url = url.into();
        if self.remove_by_url(&url) {
            false
        } else {
            self.add(title, url, folder, added_at);
            true
        }
    }

    /// Case-insensitive search over titles, URLs and folder names.
    ///
    /// Title prefix matches come first (that is what the user is typing), then
    /// everything else alphabetically.
    pub fn search(&self, query: &str) -> Vec<&Bookmark> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let mut matches: Vec<(u8, &Bookmark)> = self
            .items
            .iter()
            .filter_map(|bookmark| {
                let title = bookmark.title.to_lowercase();
                let url = bookmark.url.to_lowercase();
                let folder = bookmark.folder.as_deref().unwrap_or("").to_lowercase();
                if title.starts_with(&needle) {
                    Some((0, bookmark))
                } else if url.contains(&needle) {
                    Some((1, bookmark))
                } else if title.contains(&needle) {
                    Some((2, bookmark))
                } else if folder.contains(&needle) {
                    Some((3, bookmark))
                } else {
                    None
                }
            })
            .collect();
        matches.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| left.1.title.cmp(&right.1.title))
                .then_with(|| left.1.url.cmp(&right.1.url))
        });
        matches.into_iter().map(|(_, bookmark)| bookmark).collect()
    }

    /// Unique folder names, in the order they first appear.
    pub fn folders(&self) -> Vec<&str> {
        let mut folders: Vec<&str> = Vec::new();
        for bookmark in &self.items {
            if let Some(folder) = bookmark.folder() {
                if !folders.contains(&folder) {
                    folders.push(folder);
                }
            }
        }
        folders
    }

    /// Bookmarks inside `folder`.
    pub fn in_folder(&self, folder: &str) -> Vec<&Bookmark> {
        self.items
            .iter()
            .filter(|bookmark| bookmark.folder() == Some(folder))
            .collect()
    }

    /// Bulk import with de-duplication by URL. Returns how many were added.
    pub fn import_chrome(&mut self, imported: &[ImportedBookmark]) -> usize {
        let mut added = 0;
        for item in imported {
            if item.url.trim().is_empty() || self.is_bookmarked(&item.url) {
                continue;
            }
            self.add(
                item.title.clone(),
                item.url.clone(),
                item.folder.as_deref(),
                item.added_at.unwrap_or(0),
            );
            added += 1;
        }
        added
    }
}

impl<'a> IntoIterator for &'a BookmarkStore {
    type Item = &'a Bookmark;
    type IntoIter = std::slice::Iter<'a, Bookmark>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_700_000_000;

    fn titles(bookmarks: &[&Bookmark]) -> Vec<String> {
        bookmarks.iter().map(|b| b.title.clone()).collect()
    }

    #[test]
    fn adding_and_removing_bookmarks() {
        let mut store = BookmarkStore::new();
        assert!(store.is_empty());
        let id = store.add("Rust", "https://rust-lang.org", Some("Dev"), NOW);
        assert_eq!(store.len(), 1);
        assert!(store.is_bookmarked("https://rust-lang.org"));
        let bookmark = store.get(id).expect("bookmark");
        assert_eq!(bookmark.title(), "Rust");
        assert_eq!(bookmark.folder(), Some("Dev"));
        assert_eq!(bookmark.added_at(), NOW);
        assert!(store.remove(id));
        assert!(!store.remove(id));
        assert!(store.is_empty());
    }

    #[test]
    fn empty_folder_names_are_dropped() {
        let mut store = BookmarkStore::new();
        let id = store.add("Rust", "https://rust-lang.org", Some(""), NOW);
        assert_eq!(store.get(id).and_then(Bookmark::folder), None);
        assert!(store.folders().is_empty());
    }

    #[test]
    fn toggle_stars_and_unstars_the_current_page() {
        let mut store = BookmarkStore::new();
        assert!(store.toggle("Example", "https://example.com", None, NOW));
        assert!(store.is_bookmarked("https://example.com"));
        assert!(!store.toggle("Example", "https://example.com", None, NOW));
        assert!(!store.is_bookmarked("https://example.com"));
        assert!(store.is_empty());
    }

    #[test]
    fn urls_are_unique() {
        let mut store = BookmarkStore::new();
        store.add("Example", "https://example.com", None, NOW);
        let imported = vec![
            ImportedBookmark {
                title: "Example again".to_string(),
                url: "https://example.com".to_string(),
                folder: None,
                added_at: None,
            },
            ImportedBookmark {
                title: "Rust".to_string(),
                url: "https://rust-lang.org".to_string(),
                folder: Some("Dev".to_string()),
                added_at: Some(NOW),
            },
            ImportedBookmark {
                title: "Blank".to_string(),
                url: "  ".to_string(),
                folder: None,
                added_at: None,
            },
        ];
        assert_eq!(store.import_chrome(&imported), 1);
        assert_eq!(store.len(), 2);
        assert!(store.is_bookmarked("https://rust-lang.org"));
    }

    #[test]
    fn search_prefers_title_prefix_matches() {
        let mut store = BookmarkStore::new();
        store.add("Docs of Rust", "https://docs.rs", None, NOW);
        store.add("Rust", "https://rust-lang.org", None, NOW);
        store.add("Unrelated", "https://example.com/rust", None, NOW);
        let found = store.search("rust");
        assert_eq!(
            titles(&found),
            vec![
                "Rust".to_string(),
                "Unrelated".to_string(),
                "Docs of Rust".to_string()
            ]
        );
        assert!(store.search("   ").is_empty());
        assert!(store.search("no-such-thing").is_empty());
    }

    #[test]
    fn search_also_matches_folder_names() {
        let mut store = BookmarkStore::new();
        store.add("Rust", "https://rust-lang.org", Some("Dev tools"), NOW);
        store.add("Example", "https://example.com", Some("Fun"), NOW);
        let found = store.search("dev");
        assert_eq!(titles(&found), vec!["Rust".to_string()]);
    }

    #[test]
    fn folders_are_listed_once_and_can_be_filtered() {
        let mut store = BookmarkStore::new();
        store.add("Rust", "https://rust-lang.org", Some("Dev"), NOW);
        store.add("Tokio", "https://tokio.rs", Some("Dev"), NOW);
        store.add("News", "https://example.com", Some("Fun"), NOW);
        store.add("Loose", "https://loose.test", None, NOW);
        assert_eq!(store.folders(), vec!["Dev", "Fun"]);
        assert_eq!(store.in_folder("Dev").len(), 2);
        assert!(store.in_folder("Nope").is_empty());
    }

    #[test]
    fn removing_by_url_and_lookups() {
        let mut store = BookmarkStore::new();
        let id = store.add("", "https://example.com", None, NOW);
        assert_eq!(
            store.find_by_url("https://example.com").map(Bookmark::id),
            Some(id)
        );
        assert_eq!(
            store
                .find_by_url("https://example.com")
                .map(Bookmark::display_title),
            Some("https://example.com")
        );
        assert!(store.find_by_url("https://nope.test").is_none());
        assert!(store.remove_by_url("https://example.com"));
        assert!(!store.remove_by_url("https://example.com"));
        assert_eq!(store.as_slice().len(), 0);
        assert_eq!(store.iter().count(), 0);
    }

    #[test]
    fn ids_are_unique_and_exposed() {
        let mut store = BookmarkStore::new();
        let first = store.add("A", "https://a.test", None, NOW);
        let second = store.add("B", "https://b.test", None, NOW);
        assert_ne!(first, second);
        assert_eq!(first.get(), 1);
        assert_eq!(second.get(), 2);
        assert_eq!(store.iter().count(), 2);
    }
}
