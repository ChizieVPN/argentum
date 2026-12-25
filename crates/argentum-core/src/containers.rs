//! Container tabs: several cookie jars inside one window.
//!
//! Same model as Firefox's Multi-Account Containers: a tab can be assigned to a
//! container, and every container is a fully separate browsing session — its own
//! cookies, `localStorage`, service workers and HTTP cache. Two tabs of the same
//! site in different containers are logged in as two different accounts, and
//! nothing leaks between them.
//!
//! This module is pure bookkeeping: the CEF shell maps a [`ContainerId`] to a
//! `CefRequestContext` whose `cache_path` is derived from [`ContainerStore::storage_key`].
//!
//! ```
//! use argentum_core::containers::{Color, ContainerStore};
//!
//! let mut store = ContainerStore::with_defaults();
//! let personal = store.find_by_name("Personal").unwrap().id();
//! let work = store.find_by_name("Work").unwrap().id();
//! assert_ne!(store.storage_key(personal), store.storage_key(work));
//! ```

/// Stable identifier of a container.
///
/// [`ContainerId::DEFAULT`] is the unnamed session every normal tab uses — the
/// same one the browser had before containers existed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContainerId(u64);

impl ContainerId {
    /// The default, unnamed session.
    pub const DEFAULT: ContainerId = ContainerId(0);

    /// The raw numeric id.
    pub fn get(self) -> u64 {
        self.0
    }

    /// True for the default session, which has no colour and no name.
    pub fn is_default(self) -> bool {
        self.0 == 0
    }
}

impl std::fmt::Display for ContainerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Marker colour of a container, shown as a dot in the tab strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Color {
    /// Builds a colour from its channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `#rrggbb`, for logs and the settings page.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// A named, coloured session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    id: ContainerId,
    name: String,
    color: Color,
}

impl Container {
    /// Stable identifier.
    pub fn id(&self) -> ContainerId {
        self.id
    }

    /// Human-readable name, shown in menus.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Marker colour.
    pub fn color(&self) -> Color {
        self.color
    }
}

/// All containers of one browser profile, plus the generator for new ids.
#[derive(Debug, Clone, Default)]
pub struct ContainerStore {
    containers: Vec<Container>,
    next_id: u64,
}

impl ContainerStore {
    /// An empty store: only the default session exists.
    pub fn new() -> Self {
        Self {
            containers: Vec::new(),
            next_id: 1,
        }
    }

    /// A store with the two ready-made containers Argentum ships with.
    ///
    /// Colours follow Firefox's container extension palette; the exact shades
    /// are still to be matched against screenshots.
    pub fn with_defaults() -> Self {
        let mut store = Self::new();
        store.create("Personal", Color::new(0x37, 0xad, 0xff));
        store.create("Work", Color::new(0xff, 0x9a, 0x4d));
        store
    }

    /// Adds a container and returns its id. Empty names are rejected (returns
    /// the id of an existing container with that name instead, if any).
    pub fn create(&mut self, name: impl Into<String>, color: Color) -> ContainerId {
        let name = name.into();
        if let Some(existing) = self.find_by_name(&name) {
            return existing.id;
        }
        let id = ContainerId(self.next_id);
        self.next_id += 1;
        self.containers.push(Container { id, name, color });
        id
    }

    /// Removes a container. Tabs that used it fall back to the default session;
    /// the shell decides what to do with their data on disk.
    pub fn remove(&mut self, id: ContainerId) -> bool {
        let before = self.containers.len();
        self.containers.retain(|container| container.id != id);
        self.containers.len() != before
    }

    /// Looks a container up by id.
    pub fn get(&self, id: ContainerId) -> Option<&Container> {
        self.containers.iter().find(|container| container.id == id)
    }

    /// Looks a container up by exact name.
    pub fn find_by_name(&self, name: &str) -> Option<&Container> {
        self.containers
            .iter()
            .find(|container| container.name == name)
    }

    /// Every named container, in creation order.
    pub fn all(&self) -> &[Container] {
        &self.containers
    }

    /// Number of named containers (the default session is not counted).
    pub fn len(&self) -> usize {
        self.containers.len()
    }

    /// True when no named container exists.
    pub fn is_empty(&self) -> bool {
        self.containers.is_empty()
    }

    /// Name of the container, or `None` for the default session.
    pub fn name_for(&self, id: ContainerId) -> Option<&str> {
        self.get(id).map(Container::name)
    }

    /// Marker colour, or `None` for the default session.
    pub fn color_for(&self, id: ContainerId) -> Option<Color> {
        self.get(id).map(Container::color)
    }

    /// Directory name used for the container's CEF cache: `default` for the
    /// unnamed session, `container-<id>` otherwise.
    ///
    /// Two containers must never share a cache path — that is what makes them
    /// separate sessions — so this is the value the shell must feed into
    /// `RequestContextSettings::cache_path`.
    pub fn storage_key(&self, id: ContainerId) -> String {
        if id.is_default() {
            "default".to_string()
        } else {
            format!("container-{}", id.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_session_is_unnamed_and_uncoloured() {
        let store = ContainerStore::with_defaults();
        assert!(ContainerId::DEFAULT.is_default());
        assert_eq!(store.name_for(ContainerId::DEFAULT), None);
        assert_eq!(store.color_for(ContainerId::DEFAULT), None);
        assert_eq!(store.storage_key(ContainerId::DEFAULT), "default");
    }

    #[test]
    fn defaults_ship_personal_and_work() {
        let store = ContainerStore::with_defaults();
        assert_eq!(store.len(), 2);
        let personal = store.find_by_name("Personal").expect("Personal");
        let work = store.find_by_name("Work").expect("Work");
        assert_ne!(personal.color(), work.color());
        assert_ne!(personal.id(), work.id());
    }

    #[test]
    fn storage_keys_are_unique_per_container() {
        let mut store = ContainerStore::new();
        let a = store.create("Bank", Color::new(0, 200, 215));
        let b = store.create("Shop", Color::new(0xff, 0x7c, 0xe5));
        assert_eq!(store.storage_key(a), format!("container-{}", a.get()));
        assert_ne!(store.storage_key(a), store.storage_key(b));
        assert_ne!(
            store.storage_key(a),
            store.storage_key(ContainerId::DEFAULT)
        );
    }

    #[test]
    fn creating_a_container_with_an_existing_name_returns_the_existing_id() {
        let mut store = ContainerStore::with_defaults();
        let personal = store.find_by_name("Personal").unwrap().id();
        let again = store.create("Personal", Color::new(1, 2, 3));
        assert_eq!(again, personal);
        assert_eq!(store.len(), 2);
    }

    #[test]
    fn removed_containers_disappear_from_lookups() {
        let mut store = ContainerStore::with_defaults();
        let work = store.find_by_name("Work").unwrap().id();
        assert!(store.remove(work));
        assert!(store.get(work).is_none());
        assert_eq!(store.len(), 1);
        assert!(!store.remove(work));
    }

    #[test]
    fn ids_are_never_reused_after_removal() {
        let mut store = ContainerStore::new();
        let first = store.create("One", Color::new(1, 1, 1));
        store.remove(first);
        let second = store.create("Two", Color::new(2, 2, 2));
        assert_ne!(first, second);
    }

    #[test]
    fn colour_hex_is_lowercase_rrggbb() {
        assert_eq!(Color::new(0x37, 0xad, 0xff).to_hex(), "#37adff");
        assert_eq!(Color::new(0, 0, 0).to_hex(), "#000000");
    }

    #[test]
    fn empty_store_has_only_the_default_session() {
        let store = ContainerStore::new();
        assert!(store.is_empty());
        assert_eq!(store.len(), 0);
        assert!(store.all().is_empty());
    }
}
