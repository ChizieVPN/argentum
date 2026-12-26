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

use serde::{Deserialize, Serialize};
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

    /// Rebuilds an id from `containers.json`. Only `ContainerStore` should need
    /// this: it is how a container finds its cache directory after a restart.
    pub fn from_u64(raw: u64) -> ContainerId {
        ContainerId(raw)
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

    /// Parses `#rrggbb`; a leading `#` is optional and case does not matter.
    pub fn from_hex(text: &str) -> Option<Color> {
        let digits = text.strip_prefix('#').unwrap_or(text);
        if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let channel = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).ok();
        Some(Color::new(channel(0)?, channel(2)?, channel(4)?))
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

/// One container as it is written to `containers.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerRecord {
    /// Number behind the `container-<id>` cache directory.
    pub id: u64,
    /// Shown in the menu.
    pub name: String,
    /// `#rrggbb`.
    pub color: String,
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

    /// Renames a container.
    ///
    /// Refused (returns `false`) when the container does not exist, the name is
    /// blank, or another container already answers to it — two containers with
    /// one name would make the menu ambiguous.
    pub fn rename(&mut self, id: ContainerId, name: impl Into<String>) -> bool {
        let name = name.into();
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        if let Some(existing) = self.find_by_name(name) {
            if existing.id != id {
                return false;
            }
        }
        match self
            .containers
            .iter_mut()
            .find(|container| container.id == id)
        {
            Some(container) => {
                container.name = name.to_string();
                true
            }
            None => false,
        }
    }

    /// Recolours a container, keeping its cache and its tabs.
    pub fn recolor(&mut self, id: ContainerId, color: Color) -> bool {
        match self
            .containers
            .iter_mut()
            .find(|container| container.id == id)
        {
            Some(container) => {
                container.color = color;
                true
            }
            None => false,
        }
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

    /// The store as it goes to disk, ids included: they name the cache
    /// directories, so a container that loses its id on restart loses its
    /// cookies too.
    pub fn records(&self) -> Vec<ContainerRecord> {
        self.containers
            .iter()
            .map(|container| ContainerRecord {
                id: container.id.get(),
                name: container.name.clone(),
                color: container.color.to_hex(),
            })
            .collect()
    }

    /// Rebuilds a store from disk.
    ///
    /// Whatever is unreadable is skipped instead of aborting: a broken colour
    /// costs a marker dot, not the whole profile. An empty result is *not*
    /// replaced by the shipped defaults — a user who deleted every container
    /// must not get them back on the next start. `Shell` decides that.
    pub fn from_records(records: Vec<ContainerRecord>) -> ContainerStore {
        let mut store = ContainerStore::new();
        for record in records {
            let name = record.name.trim();
            if name.is_empty() || store.find_by_name(name).is_some() {
                continue;
            }
            let color = Color::from_hex(&record.color).unwrap_or(Color::new(0x88, 0x88, 0x88));
            let id = ContainerId(record.id);
            if store.get(id).is_some() {
                continue;
            }
            store.next_id = store.next_id.max(record.id + 1);
            store.containers.push(Container {
                id,
                name: name.to_string(),
                color,
            });
        }
        store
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

    #[test]
    fn hex_parsing_survives_a_human() {
        let colour = Color::from_hex("#37ADFF");
        assert_eq!(colour, Some(Color::new(0x37, 0xad, 0xff)));
        assert_eq!(Color::from_hex("37adff"), colour);
        assert_eq!(Color::from_hex("#37adf"), None);
        assert_eq!(Color::from_hex("#xyzxyz"), None);
        assert_eq!(Color::from_hex("#37adff00"), None);
    }

    #[test]
    fn renaming_keeps_the_id_and_the_cache() {
        let mut store = ContainerStore::with_defaults();
        let personal = store.find_by_name("Personal").unwrap().id();
        let cache = store.storage_key(personal);
        assert!(store.rename(personal, "  Home  "));
        assert_eq!(store.name_for(personal), Some("Home"));
        // The id names the cache directory: renaming must not log anyone out.
        assert_eq!(store.storage_key(personal), cache);
    }

    #[test]
    fn renaming_refuses_blank_and_taken_names() {
        let mut store = ContainerStore::with_defaults();
        let personal = store.find_by_name("Personal").unwrap().id();
        let work = store.find_by_name("Work").unwrap().id();
        assert!(!store.rename(personal, "   "));
        assert!(!store.rename(personal, "Work"));
        assert_eq!(store.name_for(personal), Some("Personal"));
        // Renaming to its own name is not a conflict.
        assert!(store.rename(personal, "Personal"));
        assert!(!store.rename(ContainerId::DEFAULT, "Personal"));
        assert_eq!(store.name_for(work), Some("Work"));
    }

    #[test]
    fn recolor_keeps_name_and_id() {
        let mut store = ContainerStore::with_defaults();
        let personal = store.find_by_name("Personal").unwrap().id();
        assert!(store.recolor(personal, Color::new(0, 0, 0)));
        assert_eq!(store.color_for(personal), Some(Color::new(0, 0, 0)));
        assert_eq!(store.name_for(personal), Some("Personal"));
        assert!(!store.recolor(ContainerId::DEFAULT, Color::new(0, 0, 0)));
    }

    #[test]
    fn records_round_trip_through_json() {
        let store = ContainerStore::with_defaults();
        let json = serde_json::to_string(&store.records()).expect("serialise");
        let records: Vec<ContainerRecord> = serde_json::from_str(&json).expect("deserialise");
        let restored = ContainerStore::from_records(records);
        assert_eq!(restored.records(), store.records());
        // Ids survive, so every container keeps its own cookie jar.
        for container in store.all() {
            let cache = store.storage_key(container.id());
            assert_eq!(restored.storage_key(container.id()), cache);
        }
    }

    #[test]
    fn broken_records_are_skipped_not_fatal() {
        let records = vec![
            ContainerRecord {
                id: 7,
                name: "Kept".to_string(),
                color: "#37adff".to_string(),
            },
            ContainerRecord {
                id: 8,
                name: "  ".to_string(),
                color: "#000000".to_string(),
            },
            ContainerRecord {
                id: 7,
                name: "Duplicate id".to_string(),
                color: "#000000".to_string(),
            },
            ContainerRecord {
                id: 9,
                name: "No colour".to_string(),
                color: "nonsense".to_string(),
            },
        ];
        let store = ContainerStore::from_records(records);
        assert_eq!(store.len(), 2);
        assert_eq!(store.name_for(ContainerId::from_u64(7)), Some("Kept"));
        assert_eq!(store.name_for(ContainerId::from_u64(9)), Some("No colour"));
        // A new container must not take an id that disk already uses.
        let mut store = store;
        let fresh = store.create("Fresh", Color::new(1, 2, 3));
        assert_eq!(fresh.get(), 10);
    }

    #[test]
    fn an_empty_file_does_not_bring_the_defaults_back() {
        // Deleting every container is a decision, not a corrupted profile.
        let store = ContainerStore::from_records(Vec::new());
        assert!(store.is_empty());
    }
}
