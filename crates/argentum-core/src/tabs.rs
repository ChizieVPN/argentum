//! Tab management: opening, closing, cycling, reordering and pinning.
//!
//! The manager is pure bookkeeping — it never talks to the renderer. The CEF
//! shell owns `BrowserView` objects and keys them by [`TabId`].
//!
//! Every tab belongs to a [`ContainerId`]: the default session unless it was
//! opened in one of the containers from [`crate::containers`].

use crate::containers::ContainerId;

/// Stable identifier of a tab.
///
/// Ids are never reused inside one [`TabManager`], so the shell can keep a map
/// from [`TabId`] to browser instances without worrying about stale entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(u64);

impl TabId {
    /// The raw numeric id.
    pub fn get(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for TabId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A single tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    id: TabId,
    url: String,
    title: String,
    pinned: bool,
    loading: bool,
    container: ContainerId,
}

impl Tab {
    /// Stable identifier of this tab.
    pub fn id(&self) -> TabId {
        self.id
    }

    /// Current URL (or the pending one, while the request is in flight).
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Page title as reported by the renderer; empty until the page sets one.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Title for the tab strip: the page title, or the URL while it is unknown.
    pub fn display_title(&self) -> &str {
        if self.title.is_empty() {
            &self.url
        } else {
            &self.title
        }
    }

    /// The session this tab belongs to (see [`crate::containers`]).
    pub fn container(&self) -> ContainerId {
        self.container
    }

    /// Moves the tab to another session. The shell recreates the browser,
    /// because cookies come from the container's request context.
    pub fn set_container(&mut self, container: ContainerId) {
        self.container = container;
    }

    /// Whether the tab is pinned to the start of the strip.
    pub fn is_pinned(&self) -> bool {
        self.pinned
    }

    /// Whether the page is still loading.
    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Replaces the URL (used both for new navigations and in-page ones).
    pub fn set_url(&mut self, url: impl Into<String>) {
        let url = url.into();
        if url != self.url {
            self.url = url;
            self.loading = true;
        }
    }

    /// Sets the page title.
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }

    /// Marks the tab as loading/loaded.
    pub fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
    }
}

/// The set of open tabs plus the stack of recently closed ones.
///
/// The active tab is always the one the shell renders; the invariant that the
/// active tab is present in the strip is maintained by every mutating method.
#[derive(Debug, Clone)]
pub struct TabManager {
    tabs: Vec<Tab>,
    active: Option<TabId>,
    closed: Vec<Tab>,
    next_id: u64,
    max_closed: usize,
}

impl Default for TabManager {
    fn default() -> Self {
        TabManager::new()
    }
}

impl TabManager {
    /// How many closed tabs are remembered for `Ctrl+Shift+T`.
    pub const DEFAULT_MAX_CLOSED: usize = 25;

    /// Creates an empty manager.
    pub fn new() -> Self {
        TabManager {
            tabs: Vec::new(),
            active: None,
            closed: Vec::new(),
            next_id: 1,
            max_closed: Self::DEFAULT_MAX_CLOSED,
        }
    }

    /// Overrides the size of the closed-tab stack.
    pub fn with_max_closed(mut self, max_closed: usize) -> Self {
        self.max_closed = max_closed;
        self.closed.truncate(max_closed);
        self
    }

    fn alloc_id(&mut self) -> TabId {
        let id = TabId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Number of open tabs.
    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    /// `true` when no tab is open.
    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// All tabs, left to right.
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    /// Iterates over the tabs, left to right.
    pub fn iter(&self) -> std::slice::Iter<'_, Tab> {
        self.tabs.iter()
    }

    /// Number of pinned tabs; they always occupy the leading positions.
    pub fn pinned_count(&self) -> usize {
        self.tabs.iter().take_while(|tab| tab.pinned).count()
    }

    /// Position of `id` in the strip.
    pub fn index_of(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    /// Looks a tab up by id.
    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    /// Looks a tab up by id, mutably.
    pub fn get_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// The active tab, if any.
    pub fn active_tab(&self) -> Option<&Tab> {
        self.active.and_then(|id| self.get(id))
    }

    /// Id of the active tab, if any.
    pub fn active_id(&self) -> Option<TabId> {
        self.active
    }

    /// Position of the active tab in the strip.
    pub fn active_index(&self) -> Option<usize> {
        self.active.and_then(|id| self.index_of(id))
    }

    /// Opens a tab in the foreground and returns its id.
    pub fn open(&mut self, url: impl Into<String>) -> TabId {
        self.open_in(ContainerId::DEFAULT, url)
    }

    /// Opens a tab in the foreground inside `container`.
    pub fn open_in(&mut self, container: ContainerId, url: impl Into<String>) -> TabId {
        let id = self.open_background_in(container, url);
        self.active = Some(id);
        id
    }

    /// Opens a tab in the background (right after the active one, like Chrome).
    pub fn open_background(&mut self, url: impl Into<String>) -> TabId {
        self.open_background_in(ContainerId::DEFAULT, url)
    }

    /// Opens a tab in the background inside `container`.
    pub fn open_background_in(&mut self, container: ContainerId, url: impl Into<String>) -> TabId {
        let id = self.alloc_id();
        let tab = Tab {
            id,
            url: url.into(),
            title: String::new(),
            pinned: false,
            loading: false,
            container,
        };
        let index = match self.active_index() {
            Some(active) => (active + 1).max(self.pinned_count()),
            None => self.tabs.len(),
        };
        self.tabs.insert(index, tab);
        if self.active.is_none() {
            self.active = Some(id);
        }
        id
    }

    /// Duplicates a tab (same URL, same pinned state) in the background.
    pub fn duplicate(&mut self, id: TabId) -> Option<TabId> {
        let index = self.index_of(id)?;
        let mut copy = self.tabs[index].clone();
        copy.id = self.alloc_id();
        copy.loading = false;
        let new_id = copy.id;
        self.tabs.insert(index + 1, copy);
        Some(new_id)
    }

    /// Makes `id` the active tab. Returns `false` for unknown ids.
    pub fn activate(&mut self, id: TabId) -> bool {
        if self.index_of(id).is_none() {
            return false;
        }
        self.active = Some(id);
        true
    }

    /// Makes the tab at `index` active (used by `Ctrl+1..8`).
    pub fn activate_index(&mut self, index: usize) -> bool {
        match self.tabs.get(index) {
            Some(tab) => {
                self.active = Some(tab.id);
                true
            }
            None => false,
        }
    }

    /// Cycles to the next/previous tab, wrapping around. `Ctrl+Tab` / `Ctrl+Shift+Tab`.
    pub fn cycle(&mut self, forward: bool) -> Option<TabId> {
        if self.tabs.is_empty() {
            return None;
        }
        let current = self.active_index().unwrap_or(0);
        let len = self.tabs.len();
        let next = if forward {
            (current + 1) % len
        } else {
            (current + len - 1) % len
        };
        let id = self.tabs[next].id;
        self.active = Some(id);
        Some(id)
    }

    /// Closes `id` and remembers it for `Ctrl+Shift+T`.
    ///
    /// If the closed tab was active, the tab that slid into its place (the one
    /// to the right, or to the left when it was the last) becomes active.
    pub fn close(&mut self, id: TabId) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        let tab = self.tabs.remove(index);
        let was_active = self.active == Some(id);
        self.closed.push(tab);
        if self.closed.len() > self.max_closed {
            self.closed.remove(0);
        }
        if was_active {
            self.active = if self.tabs.is_empty() {
                None
            } else {
                Some(self.tabs[index.min(self.tabs.len() - 1)].id)
            };
        }
        true
    }

    /// Closes the active tab.
    pub fn close_active(&mut self) -> bool {
        match self.active {
            Some(id) => self.close(id),
            None => false,
        }
    }

    /// Reopens the most recently closed tab (`Ctrl+Shift+T`).
    pub fn reopen_closed(&mut self) -> Option<TabId> {
        let mut tab = self.closed.pop()?;
        tab.id = self.alloc_id();
        tab.loading = false;
        let id = tab.id;
        self.insert_ordered(tab);
        self.active = Some(id);
        Some(id)
    }

    /// Number of tabs available for `Ctrl+Shift+T`.
    pub fn closed_count(&self) -> usize {
        self.closed.len()
    }

    fn insert_ordered(&mut self, tab: Tab) {
        let index = if tab.pinned {
            self.pinned_count()
        } else {
            self.tabs.len()
        };
        self.tabs.insert(index, tab);
    }

    /// Moves a tab from one position to another (drag and drop).
    ///
    /// Pinned and unpinned tabs live in two separate blocks, so the target
    /// index is clamped into the block the tab belongs to.
    pub fn move_tab(&mut self, from: usize, to: usize) -> bool {
        if from >= self.tabs.len() {
            return false;
        }
        let pinned = self.tabs[from].pinned;
        let pinned_count = self.pinned_count();
        let (low, high) = if pinned {
            (0, pinned_count)
        } else {
            (pinned_count, self.tabs.len())
        };
        if high <= low {
            return false;
        }
        let to = to.clamp(low, high - 1);
        if to == from {
            return false;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        true
    }

    /// Pins or unpins a tab. Pinned tabs move to the start of the strip.
    pub fn set_pinned(&mut self, id: TabId, pinned: bool) -> bool {
        let Some(index) = self.index_of(id) else {
            return false;
        };
        if self.tabs[index].pinned == pinned {
            return false;
        }
        self.tabs[index].pinned = pinned;
        let tab = self.tabs.remove(index);
        let target = self.pinned_count();
        self.tabs.insert(target, tab);
        true
    }

    /// Sets the URL of a tab (renderer told us about a navigation).
    pub fn set_url(&mut self, id: TabId, url: impl Into<String>) -> bool {
        match self.get_mut(id) {
            Some(tab) => {
                tab.set_url(url);
                true
            }
            None => false,
        }
    }

    /// Sets the title of a tab.
    pub fn set_title(&mut self, id: TabId, title: impl Into<String>) -> bool {
        match self.get_mut(id) {
            Some(tab) => {
                tab.set_title(title);
                true
            }
            None => false,
        }
    }
}

impl<'a> IntoIterator for &'a TabManager {
    type Item = &'a Tab;
    type IntoIter = std::slice::Iter<'a, Tab>;

    fn into_iter(self) -> Self::IntoIter {
        self.tabs.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn urls(manager: &TabManager) -> Vec<String> {
        manager
            .tabs()
            .iter()
            .map(|tab| tab.url().to_string())
            .collect()
    }

    #[test]
    fn new_manager_is_empty() {
        let mut manager = TabManager::new();
        assert!(manager.is_empty());
        assert_eq!(manager.len(), 0);
        assert_eq!(manager.active_id(), None);
        assert_eq!(manager.active_tab(), None);
        assert_eq!(manager.cycle(true), None);
    }

    #[test]
    fn open_activates_the_new_tab() {
        let mut manager = TabManager::new();
        let first = manager.open("https://example.com");
        let second = manager.open("https://rust-lang.org");
        assert_eq!(manager.len(), 2);
        assert_eq!(manager.active_id(), Some(second));
        assert_eq!(manager.index_of(first), Some(0));
        assert_ne!(first, second);
    }

    #[test]
    fn background_tab_keeps_the_current_one_active() {
        let mut manager = TabManager::new();
        let first = manager.open("https://example.com");
        let background = manager.open_background("https://rust-lang.org");
        assert_eq!(manager.active_id(), Some(first));
        // Chrome inserts background tabs right after the active one.
        assert_eq!(manager.index_of(background), Some(1));
    }

    #[test]
    fn background_tab_becomes_active_when_strip_is_empty() {
        let mut manager = TabManager::new();
        let id = manager.open_background("https://example.com");
        assert_eq!(manager.active_id(), Some(id));
    }

    #[test]
    fn closing_the_active_tab_focuses_the_right_neighbour() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        let b = manager.open("https://b.test");
        let c = manager.open("https://c.test");
        assert_eq!(manager.active_id(), Some(c));
        assert!(manager.activate(b));
        assert!(manager.close(b));
        assert_eq!(manager.active_id(), Some(c));
        assert_eq!(urls(&manager), vec!["https://a.test", "https://c.test"]);
        assert!(manager.activate(a));
        assert!(manager.close(a));
        assert_eq!(manager.active_id(), Some(c));
    }

    #[test]
    fn closing_the_last_tab_focuses_the_left_neighbour() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        let b = manager.open("https://b.test");
        assert_eq!(manager.active_id(), Some(b));
        assert!(manager.close(b));
        assert_eq!(manager.active_id(), Some(a));
    }

    #[test]
    fn closing_the_only_tab_leaves_no_active_tab() {
        let mut manager = TabManager::new();
        let only = manager.open("https://a.test");
        assert!(manager.close(only));
        assert!(manager.is_empty());
        assert_eq!(manager.active_id(), None);
        assert!(manager.active_tab().is_none());
        assert!(!manager.close(only));
    }

    #[test]
    fn closed_tabs_can_be_reopened() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        manager.set_title(a, "A");
        let b = manager.open("https://b.test");
        assert!(manager.close(b));
        assert!(manager.close(a));
        assert_eq!(manager.closed_count(), 2);

        let reopened = manager.reopen_closed().expect("a tab to reopen");
        assert_eq!(manager.get(reopened).map(Tab::title), Some("A"));
        assert_eq!(manager.active_id(), Some(reopened));
        assert_ne!(reopened, a, "reopened tabs get a fresh id");

        let reopened_b = manager.reopen_closed().expect("a tab to reopen");
        assert_eq!(
            manager.get(reopened_b).map(Tab::url),
            Some("https://b.test")
        );
        assert_eq!(manager.reopen_closed(), None);
    }

    #[test]
    fn closed_stack_is_capped() {
        let mut manager = TabManager::new();
        for index in 0..30 {
            manager.open(format!("https://example.com/{index}"));
        }
        while manager.close_active() {}
        assert_eq!(manager.closed_count(), TabManager::DEFAULT_MAX_CLOSED);

        let mut capped = TabManager::new().with_max_closed(3);
        for index in 0..5 {
            let id = capped.open(format!("https://example.com/{index}"));
            capped.close(id);
        }
        assert_eq!(capped.closed_count(), 3);
        let last = capped.reopen_closed().expect("a tab to reopen");
        assert_eq!(
            capped.get(last).map(Tab::url),
            Some("https://example.com/4")
        );
    }

    #[test]
    fn cycling_wraps_around_in_both_directions() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        let b = manager.open("https://b.test");
        let c = manager.open("https://c.test");
        assert_eq!(manager.active_id(), Some(c));
        assert_eq!(manager.cycle(true), Some(a));
        assert_eq!(manager.cycle(true), Some(b));
        assert_eq!(manager.cycle(false), Some(a));
        assert_eq!(manager.cycle(false), Some(c));
        assert_eq!(manager.active_id(), Some(c));
    }

    #[test]
    fn tabs_can_be_reordered() {
        let mut manager = TabManager::new();
        manager.open("https://a.test");
        manager.open("https://b.test");
        let c = manager.open("https://c.test");
        assert!(manager.move_tab(2, 0));
        assert_eq!(
            urls(&manager),
            vec!["https://c.test", "https://a.test", "https://b.test"]
        );
        assert_eq!(
            manager.active_id(),
            Some(c),
            "active tab survives reordering"
        );
        assert!(!manager.move_tab(0, 0));
        assert!(!manager.move_tab(9, 0));
    }

    #[test]
    fn pinned_tabs_move_to_the_start() {
        let mut manager = TabManager::new();
        manager.open("https://a.test");
        let b = manager.open("https://b.test");
        manager.open("https://c.test");
        assert!(manager.set_pinned(b, true));
        assert_eq!(
            urls(&manager),
            vec!["https://b.test", "https://a.test", "https://c.test"]
        );
        assert_eq!(manager.pinned_count(), 1);
        assert!(manager.set_pinned(b, false));
        // Unpinning leaves the tab where it is (Chrome behaves the same way).
        assert_eq!(
            urls(&manager),
            vec!["https://b.test", "https://a.test", "https://c.test"]
        );
        assert_eq!(manager.pinned_count(), 0);
        assert!(!manager.set_pinned(b, false), "already unpinned");
    }

    #[test]
    fn new_tabs_never_land_between_pinned_tabs() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        manager.set_pinned(a, true);
        manager.open("https://b.test");
        assert!(manager.activate(a));
        let fresh = manager.open("https://c.test");
        assert_eq!(manager.index_of(fresh), Some(1));
        assert_eq!(
            urls(&manager),
            vec!["https://a.test", "https://c.test", "https://b.test"]
        );
    }

    #[test]
    fn pinned_and_unpinned_blocks_do_not_mix_when_dragging() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        manager.set_pinned(a, true);
        let b = manager.open("https://b.test");
        manager.open("https://c.test");
        // Dragging an unpinned tab above the pinned block is clamped to the
        // first unpinned slot instead of being dropped.
        assert!(!manager.move_tab(1, 0));
        assert_eq!(
            urls(&manager),
            vec!["https://a.test", "https://b.test", "https://c.test"]
        );
        assert!(manager.move_tab(2, 0));
        assert_eq!(
            urls(&manager),
            vec!["https://a.test", "https://c.test", "https://b.test"]
        );
        assert_eq!(manager.index_of(b), Some(2));
        // Pinned tabs cannot be dragged into the unpinned block.
        assert!(!manager.move_tab(0, 2));
    }

    #[test]
    fn duplicate_copies_the_url_in_the_background() {
        let mut manager = TabManager::new();
        let a = manager.open("https://a.test");
        manager.set_title(a, "A");
        let copy = manager.duplicate(a).expect("duplicate");
        assert_eq!(manager.index_of(copy), Some(1));
        assert_eq!(manager.get(copy).map(Tab::url), Some("https://a.test"));
        assert_eq!(
            manager.active_id(),
            Some(a),
            "duplicate stays in the background"
        );
        assert_eq!(manager.duplicate(TabId(999)), None);
    }

    #[test]
    fn unknown_ids_are_rejected() {
        let mut manager = TabManager::new();
        let ghost = TabId(404);
        assert!(manager.get(ghost).is_none());
        assert!(!manager.activate(ghost));
        assert!(!manager.activate_index(3));
        assert!(!manager.set_url(ghost, "https://x.test"));
        assert!(!manager.set_title(ghost, "x"));
        assert!(manager.get_mut(ghost).is_none());
    }

    #[test]
    fn tabs_default_to_the_unnamed_session() {
        let mut manager = TabManager::new();
        let id = manager.open("https://a.test");
        assert_eq!(
            manager.get(id).map(Tab::container),
            Some(ContainerId::DEFAULT)
        );
    }

    #[test]
    fn tabs_can_be_opened_in_a_container() {
        let mut manager = TabManager::new();
        let personal = ContainerId::DEFAULT;
        let work = {
            let mut store = crate::containers::ContainerStore::with_defaults();
            store.find_by_name("Work").unwrap().id()
        };

        let first = manager.open_in(personal, "https://mail.test");
        let second = manager.open_in(work, "https://mail.test");
        assert_eq!(manager.active_id(), Some(second));
        assert_eq!(manager.get(first).map(Tab::container), Some(personal));
        assert_eq!(manager.get(second).map(Tab::container), Some(work));
        assert_ne!(personal, work, "two sessions, one site");
    }

    #[test]
    fn background_tabs_keep_their_container() {
        let mut manager = TabManager::new();
        let work = {
            let mut store = crate::containers::ContainerStore::with_defaults();
            store.find_by_name("Work").unwrap().id()
        };
        manager.open("https://a.test");
        let background = manager.open_background_in(work, "https://b.test");
        assert_eq!(
            manager.active_id().map(|id| id.get() != background.get()),
            Some(true)
        );
        assert_eq!(manager.get(background).map(Tab::container), Some(work));
    }

    #[test]
    fn a_tab_can_move_to_another_container() {
        let mut manager = TabManager::new();
        let id = manager.open("https://a.test");
        let work = crate::containers::ContainerStore::with_defaults()
            .find_by_name("Work")
            .unwrap()
            .id();
        manager.get_mut(id).expect("tab").set_container(work);
        assert_eq!(manager.get(id).map(Tab::container), Some(work));
    }

    #[test]
    fn titles_fall_back_to_the_url() {
        let mut manager = TabManager::new();
        let id = manager.open("https://a.test");
        {
            let tab = manager.get(id).expect("tab");
            assert_eq!(tab.display_title(), "https://a.test");
            assert!(!tab.is_pinned());
            assert!(!tab.is_loading());
        }
        assert!(manager.set_title(id, "A"));
        assert_eq!(manager.get(id).map(Tab::display_title), Some("A"));
        assert!(manager.set_url(id, "https://a.test/next"));
        assert!(manager.get(id).expect("tab").is_loading());
        assert_eq!(
            manager.get(id).map(|tab| tab.id().get()),
            Some(id.get()),
            "TabId::get is stable"
        );
    }
}
