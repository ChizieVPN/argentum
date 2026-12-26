//! The CEF side of the shell: one child-window browser per tab, the handlers
//! that keep the Slint tab strip in sync, and the geometry hand-off.
//!
//! Threading model: CEF runs with `external_message_pump`, and every CEF call
//! happens on the main (Slint) thread. CEF's UI thread *is* that thread, so no
//! posting across threads is needed. If it turns out to be a different thread,
//! `assert_ui_thread` prints a warning instead of crashing, and the fix is
//! `multi_threaded_message_loop` with marshalled calls.
//!
//! Tab model: order, the active tab and the `Ctrl+Shift+T` stack live in
//! `argentum-core`'s `TabManager`; this module only maps a tab id to the CEF
//! browser that renders it. Every browser is a child of the window and sits in
//! the same rectangle — switching tabs shows one child and hides the rest.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use argentum_core::containers::{Color, ContainerId, ContainerStore};
use argentum_core::history::History;
use argentum_core::shortcuts::{default_keymap, key_from_windows_vk, lookup, Action, Modifiers};
use argentum_core::shortcuts::{Key as ShortcutKey, KeyBinding};
use argentum_core::tabs::{TabId, TabManager};
use argentum_core::url_bar::{resolve, SearchEngine};
use argentum_ui as ui;

use crate::history_store;
use crate::paths;
use cef::*;
use raw_window_handle::HasWindowHandle;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

/// The start page ships inside the binary and is written to
/// `%LOCALAPPDATA%\Argentum\pages\start.html` on every launch, so it updates
/// together with the app. `argentum://` pages replace it later.
const START_PAGE_HTML: &str = include_str!("../pages/start.html");

/// Used when the start page cannot be written to disk.
const FALLBACK_URL: &str = "https://example.com/";

/// How many rows the omnibox drop-down shows. Chrome and Firefox settle on
/// six to eight; more than that and the list stops fitting under the toolbar.
const MAX_SUGGESTIONS: usize = 6;

/// Visits are written to disk a few seconds apart instead of on every page
/// load: browsing a site with redirects would otherwise rewrite the whole file
/// several times a second.
const HISTORY_SAVE_DELAY: Duration = Duration::from_secs(3);

/// Writes the bundled start page and returns its `file://` URL.
fn install_start_page() -> String {
    let directory = paths::pages_dir();
    let path = directory.join("start.html");
    match std::fs::create_dir_all(&directory).and_then(|()| std::fs::write(&path, START_PAGE_HTML))
    {
        Ok(()) => paths::file_url(&path),
        Err(error) => {
            eprintln!(
                "argentum: cannot write the start page to {}: {error}",
                path.display()
            );
            FALLBACK_URL.to_string()
        }
    }
}

/// Page area in physical pixels, in window-client coordinates.
type Viewport = Rect;

/// A tab whose browser has not been created yet (CEF not ready yet, or several
/// tabs opened at once).
struct PendingTab {
    id: u64,
    url: String,
    container: ContainerId,
}

/// One row of the omnibox drop-down, owned by the shell; Slint gets a copy.
struct Suggestion {
    title: String,
    url: String,
}

struct State {
    ui: Option<slint::Weak<ui::MainWindow>>,
    manager: TabManager,
    /// Named containers; the default session is implicit and has no entry.
    containers: ContainerStore,
    /// Container id (raw) -> CEF request context, created on first use. Each
    /// context has its own cookie jar and cache directory.
    contexts: BTreeMap<u64, RequestContext>,
    /// Tab id (raw) -> CEF browser.
    browsers: BTreeMap<u64, Browser>,
    pending: VecDeque<PendingTab>,
    viewport: Viewport,
    /// Set from `BrowserProcessHandler::on_context_initialized`.
    context_ready: bool,
    /// The window is going away: browsers close one by one, then Slint quits.
    shutting_down: bool,
    /// `file://` URL of the bundled start page.
    start_page: String,
    /// Visited pages, loaded at startup and saved lazily.
    history: History,
    history_path: PathBuf,
    /// Something was recorded since the last write.
    history_dirty: bool,
    /// Where the container set is written.
    containers_path: PathBuf,
    /// A container was added, renamed, recoloured or removed since the last
    /// write. Containers change rarely, so this is checked on close and after
    /// every edit instead of on a timer.
    containers_dirty: bool,
    /// Matches currently shown in the drop-down, in display order.
    suggestions: Vec<Suggestion>,
    /// Chrome's keymap from `argentum-core`; the only place a key combination
    /// is turned into an action, for both the page and the address bar.
    keymap: Vec<KeyBinding>,
}

/// Handle shared by the Slint callbacks and every CEF handler.
#[derive(Clone)]
pub struct Shell {
    state: Rc<RefCell<State>>,
}

impl Shell {
    pub fn new() -> Self {
        let history_path = paths::history_file();
        let history = history_store::load(&history_path);
        let containers_path = paths::containers_file();
        // No file at all is the first run: start from the two shipped
        // containers and write them out, so the ids stay stable from then on.
        // An empty file means the user deleted everything — believe it.
        let (containers, containers_dirty) = match container_store::load(&containers_path) {
            Some(store) => (store, false),
            None => (ContainerStore::with_defaults(), true),
        };
        if !history.is_empty() {
            eprintln!("argentum: {} history entries loaded", history.len());
        }
        Shell {
            state: Rc::new(RefCell::new(State {
                ui: None,
                manager: TabManager::new(),
                containers: ContainerStore::with_defaults(),
                contexts: BTreeMap::new(),
                browsers: BTreeMap::new(),
                pending: VecDeque::new(),
                viewport: Viewport {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
                context_ready: false,
                shutting_down: false,
                start_page: install_start_page(),
                history,
                history_path,
                history_dirty: false,
                containers_path,
                containers_dirty,
                suggestions: Vec::new(),
                keymap: default_keymap(),
            })),
        }
    }

    pub fn attach(&self, ui: slint::Weak<ui::MainWindow>) {
        self.state.borrow_mut().ui = Some(ui);
        self.refresh_menu();
    }

    /// The window is on screen: open the first tab. Its browser is created as
    /// soon as CEF reports its request context.
    pub fn start(&self) {
        self.new_tab();
    }

    /// Opens a tab on the start page in the default session.
    pub fn new_tab(&self) {
        let url = self.start_page_url();
        self.open_tab_in(ContainerId::DEFAULT, &url);
    }

    /// `file://` URL of the start page.
    pub fn start_page_url(&self) -> String {
        self.state.borrow().start_page.clone()
    }

    // ── tabs ──────────────────────────────────────────────────────────────

    /// Opens a tab in the foreground inside `container`; a new container gets a
    /// fresh cookie jar on first use.
    pub fn open_tab_in(&self, container: ContainerId, url: &str) {
        {
            let mut state = self.state.borrow_mut();
            let id = state.manager.open_in(container, url);
            state.pending.push_back(PendingTab {
                id: id.get(),
                url: url.to_string(),
                container,
            });
        }
        self.create_pending();
        self.sync_layout();
        self.focus_active();
        self.refresh_all();
    }

    pub fn activate_tab(&self, index: usize) {
        {
            let mut state = self.state.borrow_mut();
            if !state.manager.activate_index(index) {
                return;
            }
        }
        self.sync_layout();
        self.focus_active();
        self.refresh_all();
    }

    pub fn close_tab(&self, index: usize) {
        let (browser, is_last) = {
            let mut state = self.state.borrow_mut();
            let Some(tab) = state.manager.tabs().get(index) else {
                return;
            };
            let id = tab.id();
            state.manager.close(id);
            (state.browsers.remove(&id.get()), state.manager.is_empty())
        };

        if let Some(browser) = browser {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
        }
        if is_last {
            // Nothing left to show: same as closing the window. A start page
            // instead of "no tabs" arrives with M0c.
            self.close();
            return;
        }
        self.after_tab_removed();
    }

    pub fn close_active_tab(&self) {
        if let Some(index) = self.active_index() {
            self.close_tab(index);
        }
    }

    pub fn cycle_tab(&self, forward: bool) {
        let changed = {
            let mut state = self.state.borrow_mut();
            state.manager.cycle(forward).is_some()
        };
        if changed {
            self.sync_layout();
            self.focus_active();
            self.refresh_all();
        }
    }

    /// `Ctrl+Shift+T`: reopen the most recently closed tab.
    pub fn reopen_closed_tab(&self) {
        {
            let mut state = self.state.borrow_mut();
            let Some(id) = state.manager.reopen_closed() else {
                return;
            };
            let tab = state.manager.get(id);
            let url = tab.map(|tab| tab.url().to_string()).unwrap_or_default();
            let container = tab
                .map(|tab| tab.container())
                .unwrap_or(ContainerId::DEFAULT);
            state.pending.push_back(PendingTab {
                id: id.get(),
                url,
                container,
            });
        }
        self.create_pending();
        self.sync_layout();
        self.focus_active();
        self.refresh_all();
    }

    fn active_index(&self) -> Option<usize> {
        self.state.borrow().manager.active_index()
    }

    /// Shared tail of "a tab disappeared": show the new active tab or quit.
    fn after_tab_removed(&self) {
        if self.state.borrow().manager.is_empty() {
            self.close();
            return;
        }
        self.sync_layout();
        self.focus_active();
        self.refresh_all();
    }

    // ── browser lifecycle ─────────────────────────────────────────────────

    /// Creates browsers for every queued tab, as far as CEF allows.
    fn create_pending(&self) {
        loop {
            let chosen = {
                let mut state = self.state.borrow_mut();
                if !state.context_ready {
                    return;
                }
                state.pending.pop_front()
            };
            let Some(next) = chosen else {
                return;
            };
            let Some(ui) = self.ui() else {
                return;
            };
            let Some(parent) = native_parent_handle(&ui) else {
                eprintln!(
                    "argentum: this windowing backend does not expose a native window handle; \
                     embedding needs Windows (or X11) for now"
                );
                return;
            };
            assert_ui_thread("browser_host_create_browser");

            let viewport = self.state.borrow().viewport.clone();
            let mut request_context = self.request_context_for(next.container);
            let mut client = ArgentumClient::new(self.clone(), next.id);
            let window_info = WindowInfo {
                runtime_style: RuntimeStyle::ALLOY,
                ..Default::default()
            }
            .set_as_child(parent, &viewport);
            let cef_url = CefString::from(next.url.as_str());
            let browser_settings = BrowserSettings::default();
            browser_host_create_browser(
                Some(&window_info),
                Some(&mut client),
                Some(&cef_url),
                Some(&browser_settings),
                None,
                request_context.as_mut(),
            );
        }
    }

    /// The request context for a container, created on first use.
    ///
    /// `None` means "the browser-wide default context", which is exactly the
    /// unnamed session. Every named container gets its own `cache_path`, so
    /// cookies, localStorage and the HTTP cache never mix.
    fn request_context_for(&self, container: ContainerId) -> Option<RequestContext> {
        if container.is_default() {
            return None;
        }
        if let Some(context) = self.state.borrow().contexts.get(&container.get()) {
            return Some(context.clone());
        }

        let storage_key = self.state.borrow().containers.storage_key(container);
        let cache_path = paths::container_cache(&storage_key);
        let settings = RequestContextSettings {
            cache_path: CefString::from(cache_path.to_string_lossy().as_ref()),
            persist_session_cookies: 1,
            ..Default::default()
        };
        let created = request_context_create_context(Some(&settings), None);
        if let Some(context) = &created {
            self.state
                .borrow_mut()
                .contexts
                .insert(container.get(), context.clone());
        } else {
            eprintln!(
                "argentum: cannot create a request context for container {container}; \
                 the tab falls back to the default session"
            );
        }
        created
    }

    // ── menu ──────────────────────────────────────────────────────────────

    /// Menu entries: "new tab" plus one row per container. Rebuilt when the
    /// container set changes.
    fn refresh_menu(&self) {
        let entries: Vec<ui::MenuEntry> = {
            let state = self.state.borrow();
            let mut entries = vec![ui::MenuEntry {
                label: SharedString::from("Новая вкладка"),
                marked: false,
                accent: transparent(),
            }];
            for container in state.containers.all() {
                entries.push(ui::MenuEntry {
                    label: SharedString::from(format!("Новая вкладка: {}", container.name())),
                    marked: true,
                    accent: to_slint_color(container.color()),
                });
            }
            entries
        };
        if let Some(ui) = self.ui() {
            let model: ModelRc<ui::MenuEntry> = ModelRc::new(VecModel::from(entries));
            ui.set_menu_entries(model);
        }
    }

    pub fn toggle_menu(&self) {
        let Some(ui) = self.ui() else { return };
        ui.set_menu_open(!ui.get_menu_open());
    }

    pub fn close_menu(&self) {
        if let Some(ui) = self.ui() {
            if ui.get_menu_open() {
                ui.set_menu_open(false);
            }
        }
        // Clicking the page dismisses the omnibox drop-down as well.
        self.close_suggestions();
    }

    /// Index 0 is the unnamed session; the rest follow `ContainerStore::all`.
    pub fn select_menu_entry(&self, index: usize) {
        let container = {
            let state = self.state.borrow();
            if index == 0 {
                ContainerId::DEFAULT
            } else {
                match state.containers.all().get(index - 1) {
                    Some(container) => container.id(),
                    None => return,
                }
            }
        };
        let url = self.start_page_url();
        self.open_tab_in(container, &url);
    }

    fn on_context_initialized(&self) {
        self.state.borrow_mut().context_ready = true;
        self.create_pending();
        self.sync_layout();
        self.focus_active();
    }

    fn on_browser_created(&self, tab_id: u64, browser: Option<&mut Browser>) {
        let Some(browser) = browser.cloned() else {
            return;
        };
        self.state.borrow_mut().browsers.insert(tab_id, browser);
        // CEF is still finishing window creation inside this callback, so the
        // child window is positioned on the next event-loop iteration instead.
        let shell = self.clone();
        slint::Timer::single_shot(Duration::ZERO, move || {
            shell.sync_layout();
            shell.focus_active();
        });
    }

    fn on_browser_closed(&self, tab_id: u64) {
        let remaining = {
            let mut state = self.state.borrow_mut();
            state.browsers.remove(&tab_id);
            if state.shutting_down {
                Some(state.browsers.len())
            } else {
                None
            }
        };
        if remaining == Some(0) {
            let _ = slint::quit_event_loop();
        }
    }

    /// A page asked to close itself (`window.close()`): drop its tab too.
    fn on_page_asked_to_close(&self, tab_id: u64) {
        let removed = {
            let mut state = self.state.borrow_mut();
            if state.shutting_down {
                return;
            }
            let Some(id) = state
                .manager
                .tabs()
                .iter()
                .find(|tab| tab.id().get() == tab_id)
                .map(|tab| tab.id())
            else {
                return;
            };
            state.browsers.remove(&tab_id);
            state.manager.close(id);
            true
        };
        if removed {
            self.after_tab_removed();
        }
    }

    /// Drops our references before `cef::shutdown()`; the objects themselves are
    /// released by CEF's `on_before_close`.
    pub fn forget_browsers(&self) {
        let mut state = self.state.borrow_mut();
        state.browsers.clear();
        state.pending.clear();
        // Request contexts must be released before `cef::shutdown()` as well.
        state.contexts.clear();
    }

    // ── geometry ──────────────────────────────────────────────────────────

    /// Puts the active tab's browser into the page area and hides the others.
    /// Called on resize and on every tab switch.
    pub fn sync_layout(&self) {
        let Some(ui) = self.ui() else {
            return;
        };
        let window = ui.window();
        let scale = window.scale_factor();
        let size = window.size();
        let chrome = ((ui.get_chrome_height() + ui.get_popup_height()) * scale)
            .round()
            .max(0.0) as i32;
        // `Window::size` is a physical size (u32); CEF rectangles are c_int.
        let viewport = Viewport {
            x: 0,
            y: chrome,
            width: size.width.max(1) as i32,
            height: (size.height as i32 - chrome).max(1),
        };
        let (active, browsers) = {
            let mut state = self.state.borrow_mut();
            state.viewport = viewport.clone();
            let active = state.manager.active_id().map(TabId::get);
            let browsers: Vec<(u64, Browser)> = state
                .browsers
                .iter()
                .map(|(id, browser)| (*id, browser.clone()))
                .collect();
            (active, browsers)
        };

        for (id, browser) in browsers {
            let Some(host) = browser.host() else { continue };
            let handle = host.window_handle();
            if Some(id) == active {
                if !handle_is_null(handle) {
                    resize_child_window(handle, &viewport);
                }
                set_child_visible(handle, true);
                host.was_resized();
            } else {
                set_child_visible(handle, false);
            }
        }
    }

    /// Gives keyboard focus to the visible page.
    pub fn focus_active(&self) {
        let browser = self.active_browser();
        if let Some(host) = browser.and_then(|browser| browser.host()) {
            host.set_focus(1);
        }
    }

    // ── omnibox suggestions ───────────────────────────────────────────────

    /// The user typed in the address bar: rank the history and show the
    /// drop-down. The ranking (host before URL before title, then frecency and
    /// recency) lives in `argentum-core::history`.
    pub fn omnibox_edited(&self, text: &str) {
        let now = unix_now();
        let suggestions: Vec<Suggestion> = {
            let state = self.state.borrow();
            state
                .history
                .search(text, now, MAX_SUGGESTIONS)
                .into_iter()
                .map(|entry| {
                    let title = if entry.title().is_empty() {
                        entry.url()
                    } else {
                        entry.title()
                    };
                    Suggestion {
                        title: title.to_string(),
                        url: entry.url().to_string(),
                    }
                })
                .collect()
        };

        let rows: Vec<ui::SuggestionItem> = suggestions
            .iter()
            .map(|suggestion| ui::SuggestionItem {
                title: SharedString::from(suggestion.title.as_str()),
                url: SharedString::from(suggestion.url.as_str()),
            })
            .collect();
        let open = !rows.is_empty();
        self.state.borrow_mut().suggestions = suggestions;

        if let Some(ui) = self.ui() {
            let model: ModelRc<ui::SuggestionItem> = ModelRc::new(VecModel::from(rows));
            ui.set_suggestions(model);
            ui.set_suggestion_selected(-1);
            // Changing this resizes the page area, which fires `viewport-changed`.
            ui.set_suggestions_open(open);
        }
    }

    /// Up/Down: walk the drop-down and fill the address bar with the highlighted
    /// URL, so Enter then needs no special case.
    pub fn move_suggestion(&self, delta: i32) {
        let count = self.state.borrow().suggestions.len();
        if count == 0 {
            return;
        }
        let Some(ui) = self.ui() else { return };
        let current = ui.get_suggestion_selected();
        let next = if current < 0 {
            if delta >= 0 {
                0
            } else {
                count as i32 - 1
            }
        } else {
            (current + delta).rem_euclid(count as i32)
        };
        let url = self.state.borrow().suggestions[next as usize].url.clone();
        ui.set_suggestion_selected(next);
        ui.set_url_text(SharedString::from(url));
    }

    /// A row was clicked: load it in the active tab.
    pub fn choose_suggestion(&self, index: usize) {
        let Some(url) = self
            .state
            .borrow()
            .suggestions
            .get(index)
            .map(|suggestion| suggestion.url.clone())
        else {
            return;
        };
        self.navigate(&url);
    }

    /// Hides the drop-down and drops the matches. Called from Escape, from a
    /// navigation, and whenever the page takes focus.
    pub fn close_suggestions(&self) {
        {
            let mut state = self.state.borrow_mut();
            if state.suggestions.is_empty() {
                return;
            }
            state.suggestions.clear();
        }
        if let Some(ui) = self.ui() {
            ui.set_suggestions_open(false);
            ui.set_suggestion_selected(-1);
            let empty: ModelRc<ui::SuggestionItem> =
                ModelRc::new(VecModel::from(Vec::<ui::SuggestionItem>::new()));
            ui.set_suggestions(empty);
        }
    }

    // ── history ───────────────────────────────────────────────────────────

    /// A page finished loading: remember it. Only `http(s)` is stored, so the
    /// bundled `file://` start page never pollutes the ranking.
    fn record_visit(&self, tab_id: u64) {
        let (url, title) = {
            let state = self.state.borrow();
            match state
                .manager
                .tabs()
                .iter()
                .find(|tab| tab.id().get() == tab_id)
            {
                Some(tab) => (tab.url().to_string(), tab.title().to_string()),
                None => return,
            }
        };
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return;
        }
        {
            let mut state = self.state.borrow_mut();
            state.history.record(&url, &title, unix_now());
            state.history_dirty = true;
        }
        self.schedule_history_save();
    }

    fn schedule_history_save(&self) {
        let shell = self.clone();
        slint::Timer::single_shot(HISTORY_SAVE_DELAY, move || shell.save_history());
    }

    /// Writes the history if anything was recorded since the last write.
    fn save_history(&self) {
        let (path, history) = {
            let mut state = self.state.borrow_mut();
            if !state.history_dirty {
                return;
            }
            state.history_dirty = false;
            (state.history_path.clone(), state.history.clone())
        };
        if let Err(error) = history_store::save(&path, &history) {
            eprintln!(
                "argentum: cannot save the history to {}: {error}",
                path.display()
            );
        }
    }

    /// Writes the container set if anything changed.
    fn save_containers(&self) {
        let (path, store) = {
            let mut state = self.state.borrow_mut();
            if !state.containers_dirty {
                return;
            }
            state.containers_dirty = false;
            (state.containers_path.clone(), state.containers.clone())
        };
        if let Err(error) = container_store::save(&path, &store) {
            eprintln!(
                "argentum: cannot save the containers to {}: {error}",
                path.display()
            );
        }
    }

    /// Creates a container and returns its id, or `None` when the name is
    /// blank or already taken. The colour is picked from the palette so the
    /// marker dots stay distinguishable without a colour picker.
    pub fn create_container(&self, name: &str) -> Option<ContainerId> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let id = {
            let mut state = self.state.borrow_mut();
            if state.containers.find_by_name(name).is_some() {
                return None;
            }
            let color = next_container_color(&state.containers);
            let id = state.containers.create(name, color);
            state.containers_dirty = true;
            id
        };
        self.refresh_menu();
        self.save_containers();
        Some(id)
    }

    /// Renames a container; `false` means the name is blank or taken.
    pub fn rename_container(&self, id: ContainerId, name: &str) -> bool {
        let renamed = {
            let mut state = self.state.borrow_mut();
            let renamed = state.containers.rename(id, name);
            if renamed {
                state.containers_dirty = true;
            }
            renamed
        };
        if renamed {
            self.refresh_menu();
            self.save_containers();
        }
        renamed
    }

    /// Removes a container. Tabs that were using it keep running but lose their
    /// marker; their cache directory is already in the uninstaller's list and is
    /// left on disk until then, so an accidental delete is recoverable by
    /// re-creating a container with the same name and id.
    pub fn remove_container(&self, id: ContainerId) -> bool {
        let removed = {
            let mut state = self.state.borrow_mut();
            let removed = state.containers.remove(id);
            if removed {
                state.containers_dirty = true;
            }
            removed
        };
        if removed {
            self.refresh_menu();
            self.save_containers();
        }
        removed
    }

    // ── navigation (always on the active tab) ─────────────────────────────

    pub fn navigate(&self, input: &str) {
        // Enter with the drop-down open must not leave a stale list behind.
        self.close_suggestions();
        let Some(target) = resolve(input, SearchEngine::default()).target() else {
            return;
        };
        let Some(browser) = self.active_browser() else {
            return;
        };
        let Some(frame) = browser.main_frame() else {
            return;
        };
        frame.load_url(Some(&CefString::from(target.as_str())));
    }

    pub fn go_back(&self) {
        if let Some(browser) = self.active_browser() {
            browser.go_back();
        }
    }

    pub fn go_forward(&self) {
        if let Some(browser) = self.active_browser() {
            browser.go_forward();
        }
    }

    /// One button, two jobs: while a page loads it stops, otherwise it reloads.
    pub fn reload_or_stop(&self) {
        let Some(browser) = self.active_browser() else {
            return;
        };
        if browser.is_loading() != 0 {
            browser.stop_load();
        } else {
            browser.reload();
        }
    }

    fn active_browser(&self) -> Option<Browser> {
        let state = self.state.borrow();
        state
            .manager
            .active_id()
            .and_then(|id| state.browsers.get(&id.get()).cloned())
    }

    /// Window close: let CEF tear the browsers down first, then quit Slint.
    pub fn close(&self) {
        self.save_history();
        self.save_containers();
        let browsers: Vec<Browser> = {
            let mut state = self.state.borrow_mut();
            state.shutting_down = true;
            state.pending.clear();
            state.browsers.values().cloned().collect()
        };
        if browsers.is_empty() {
            let _ = slint::quit_event_loop();
            return;
        }
        for browser in browsers {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
        }
    }

    // ── window state ──────────────────────────────────────────────────────

    /// F11: full screen with no chrome at all, the way a browser does it.
    ///
    /// The page is a child window of CEF, so "hide the chrome" needs no window
    /// juggling: Slint reports `chrome-height = 0`, the page area becomes the
    /// whole window, and `sync_layout` moves the web view to y = 0.
    pub fn toggle_fullscreen(&self) {
        let Some(ui) = self.ui() else { return };
        let window = ui.window();
        let fullscreen = !window.is_fullscreen();
        // A menu or a drop-down would be stranded in a chromeless window.
        self.close_menu();
        ui.set_chromeless(fullscreen);
        window.set_fullscreen(fullscreen);
        // The window manager applies the state asynchronously, so one more
        // layout pass after it settles keeps the page glued to the edges.
        self.sync_layout_soon();
    }

    /// Re-runs the layout once the window manager has finished a state change
    /// (maximise, full screen, restore). The event-driven path handles the size
    /// change itself; this is the safety net for the state that lands later.
    fn sync_layout_soon(&self) {
        let shell = self.clone();
        slint::Timer::single_shot(Duration::from_millis(120), move || shell.sync_layout());
    }

    // ── keyboard shortcuts ────────────────────────────────────────────────
    //
    // Two inputs, one keymap:
    //   * over a page  — CEF's `on_pre_key_event` reports a virtual-key code;
    //   * in the chrome — Slint's `capture-key-pressed` on the root scope runs
    //     before the focused widget, so `Ctrl+T` also works from the address
    //     bar and nothing has to guess where the caret is.
    // Both convert to `Key` + `Modifiers` and ask `argentum-core` what to do.

    /// A key pressed over the page, as CEF reports it (virtual-key code).
    /// Returns true when the shortcut was consumed.
    pub fn handle_shortcut(&self, vk: i32, ctrl: bool, shift: bool, alt: bool) -> bool {
        let Some(key) = key_from_windows_vk(vk) else {
            return false;
        };
        self.shortcut(key, Modifiers::new(ctrl, shift, alt, false))
    }

    /// A key pressed while the chrome has focus. Slint captures these before
    /// the focused widget (address bar, tab strip, buttons), so it hands every
    /// combination to the shell: the same keymap answers, and `false` sends the
    /// key back to the widget that expects it.
    pub fn shortcut_from_ui(&self, text: &str, ctrl: bool, shift: bool, alt: bool) -> bool {
        let Some(key) = ui::shortcut_key(text) else {
            return false;
        };
        self.shortcut(key, Modifiers::new(ctrl, shift, alt, false))
    }

    /// Runs the action bound to `key` + `mods`; `false` means "not a browser
    /// shortcut", so the caller must let the key through.
    pub fn shortcut(&self, key: ShortcutKey, mods: Modifiers) -> bool {
        let action = {
            let state = self.state.borrow();
            lookup(&state.keymap, key, mods)
        };
        match action {
            Some(action) => self.perform(action),
            None => false,
        }
    }

    /// One action, one place: every input path ends up here.
    ///
    /// Returning `false` means "not built yet", and the key is then *not*
    /// swallowed — better than silently eating `Ctrl+H` and doing nothing.
    fn perform(&self, action: Action) -> bool {
        match action {
            Action::NewTab => {
                self.new_tab();
            }
            Action::CloseTab => {
                self.close_active_tab();
            }
            Action::ReopenClosedTab => {
                self.reopen_closed_tab();
            }
            Action::NextTab => {
                self.cycle_tab(true);
            }
            Action::PreviousTab => {
                self.cycle_tab(false);
            }
            Action::FocusAddressBar => {
                let Some(ui) = self.ui() else {
                    return false;
                };
                ui.invoke_focus_address();
            }
            // Both go through the same call: `reload_ignore_cache` is not wired
            // yet, and a plain reload beats a shortcut that does nothing.
            Action::Reload | Action::HardReload => {
                self.reload_or_stop();
            }
            Action::Stop => {
                let Some(browser) = self.active_browser() else {
                    return false;
                };
                browser.stop_load();
            }
            Action::Back => {
                self.go_back();
            }
            Action::Forward => {
                self.go_forward();
            }
            Action::ToggleFullscreen => {
                self.toggle_fullscreen();
            }
            Action::DuplicateTab => {
                let tab = {
                    let state = self.state.borrow();
                    let active = state.manager.active_tab();
                    active.map(|tab| (tab.url().to_string(), tab.container()))
                };
                let Some((url, container)) = tab else {
                    return false;
                };
                self.open_tab_in(container, &url);
            }
            Action::NewTabInContainer(number) => {
                // 1-based in the keymap, in the same order as the "new tab"
                // menu; a number past the last container is simply ignored.
                let container = {
                    let state = self.state.borrow();
                    match state.containers.all().get(usize::from(number) - 1) {
                        Some(container) => container.id(),
                        None => return false,
                    }
                };
                let url = self.start_page_url();
                self.open_tab_in(container, &url);
            }
            Action::Quit => {
                self.close();
            }
            // Not built yet: windows, bookmarks, the history/downloads pages,
            // find-in-page, zoom and DevTools.
            Action::NewWindow
            | Action::NewIncognitoWindow
            | Action::BookmarkCurrentPage
            | Action::OpenHistory
            | Action::OpenDownloads
            | Action::OpenBookmarks
            | Action::FindInPage
            | Action::ZoomIn
            | Action::ZoomOut
            | Action::ZoomReset
            | Action::ToggleDevTools => return false,
        }
        true
    }

    // ── UI updates from CEF ───────────────────────────────────────────────

    fn ui(&self) -> Option<ui::MainWindow> {
        let weak = self.state.borrow().ui.clone()?;
        weak.upgrade()
    }

    fn find_tab(&self, raw_id: u64) -> Option<TabId> {
        let state = self.state.borrow();
        state
            .manager
            .tabs()
            .iter()
            .find(|tab| tab.id().get() == raw_id)
            .map(|tab| tab.id())
    }

    fn is_active(&self, raw_id: u64) -> bool {
        self.state
            .borrow()
            .manager
            .active_id()
            .is_some_and(|id| id.get() == raw_id)
    }

    fn on_address_changed(&self, tab_id: u64, url: &str) {
        let Some(id) = self.find_tab(tab_id) else {
            return;
        };
        {
            let mut state = self.state.borrow_mut();
            state.manager.set_url(id, url);
        }
        if self.is_active(tab_id) {
            if let Some(ui) = self.ui() {
                ui.set_url_text(SharedString::from(url));
            }
        }
        self.refresh_ui();
    }

    fn on_title_changed(&self, tab_id: u64, title: &str) {
        let Some(id) = self.find_tab(tab_id) else {
            return;
        };
        {
            let mut state = self.state.borrow_mut();
            state.manager.set_title(id, title);
        }
        if self.is_active(tab_id) {
            self.refresh_window_title();
        }
        self.refresh_ui();
    }

    fn on_loading_state(
        &self,
        tab_id: u64,
        is_loading: bool,
        can_go_back: bool,
        can_go_forward: bool,
    ) {
        if !is_loading {
            // The address and title have both arrived by now, which is exactly
            // what the history needs.
            self.record_visit(tab_id);
        }
        if let Some(id) = self.find_tab(tab_id) {
            let mut state = self.state.borrow_mut();
            if let Some(tab) = state.manager.get_mut(id) {
                tab.set_loading(is_loading);
            }
        }
        if self.is_active(tab_id) {
            if let Some(ui) = self.ui() {
                ui.set_is_loading(is_loading);
                ui.set_can_go_back(can_go_back);
                ui.set_can_go_forward(can_go_forward);
            }
        }
        self.refresh_ui();
    }

    fn refresh_window_title(&self) {
        let title = {
            let state = self.state.borrow();
            state
                .manager
                .active_tab()
                .map(|tab| tab.display_title().to_string())
                .unwrap_or_default()
        };
        if let Some(ui) = self.ui() {
            let title = if title.is_empty() {
                "Argentum"
            } else {
                title.as_str()
            };
            ui.set_window_title(SharedString::from(title));
        }
    }

    /// Address bar, nav buttons and the window title describe the *active* tab,
    /// so they are refreshed on every switch, not only on CEF events.
    fn refresh_chrome_state(&self) {
        let (url, browser) = {
            let state = self.state.borrow();
            let url = state
                .manager
                .active_tab()
                .map(|tab| tab.url().to_string())
                .unwrap_or_default();
            let browser = state
                .manager
                .active_id()
                .and_then(|id| state.browsers.get(&id.get()).cloned());
            (url, browser)
        };
        let (loading, can_back, can_forward) = match &browser {
            Some(browser) => (
                browser.is_loading() != 0,
                browser.can_go_back() != 0,
                browser.can_go_forward() != 0,
            ),
            None => (false, false, false),
        };
        if let Some(ui) = self.ui() {
            ui.set_url_text(SharedString::from(url));
            ui.set_is_loading(loading);
            ui.set_can_go_back(can_back);
            ui.set_can_go_forward(can_forward);
        }
        self.refresh_window_title();
    }

    /// Everything the chrome shows for the current tab set.
    fn refresh_all(&self) {
        self.refresh_ui();
        self.refresh_chrome_state();
    }

    /// Rebuilds the whole tab-strip model. Cheap for a handful of tabs and much
    /// harder to get out of sync than tracking individual updates.
    fn refresh_ui(&self) {
        let items: Vec<ui::TabItem> = {
            let state = self.state.borrow();
            let active = state.manager.active_id();
            state
                .manager
                .tabs()
                .iter()
                .map(|tab| {
                    let (marked, color) = match state.containers.color_for(tab.container()) {
                        Some(color) => (true, to_slint_color(color)),
                        None => (false, transparent()),
                    };
                    ui::TabItem {
                        title: SharedString::from(tab.display_title()),
                        active: Some(tab.id()) == active,
                        loading: tab.is_loading(),
                        container_marked: marked,
                        container_color: color,
                    }
                })
                .collect()
        };
        let Some(ui) = self.ui() else {
            return;
        };
        let model: ModelRc<ui::TabItem> = ModelRc::new(VecModel::from(items));
        ui.set_tabs(model);
    }
}

/// Seconds since the Unix epoch, as the history's ranking wants it.
fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Fully transparent, used for "no container marker".
fn transparent() -> slint::Color {
    slint::Color::from_argb_u8(0, 0, 0, 0)
}

/// `argentum_core` colours are plain RGB; Slint wants its own type.
fn to_slint_color(color: Color) -> slint::Color {
    slint::Color::from_rgb_u8(color.r, color.g, color.b)
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
}

/// The colour for a new container: Firefox's container palette, in order, so
/// neighbours in the menu never share a dot colour.
fn next_container_color(store: &ContainerStore) -> Color {
    const PALETTE: [Color; 8] = [
        Color::new(0x37, 0xad, 0xff),
        Color::new(0xff, 0x9a, 0x4d),
        Color::new(0x81, 0x6e, 0xff),
        Color::new(0x60, 0xca, 0x7a),
        Color::new(0xff, 0x4a, 0x75),
        Color::new(0x4b, 0xc4, 0xc4),
        Color::new(0xc7, 0x6f, 0xf0),
        Color::new(0xd7, 0xb5, 0x00),
    ];
    PALETTE[store.len() % PALETTE.len()]
}

// ── platform glue ─────────────────────────────────────────────────────────

/// The native parent window of the Slint window, in the shape CEF wants:
/// an `HWND` on Windows, an X11 window id on Linux.
fn native_parent_handle(ui: &ui::MainWindow) -> Option<sys::cef_window_handle_t> {
    let handle = ui.window().window_handle();
    let raw = handle.window_handle().ok()?.as_raw();
    match raw {
        #[cfg(target_os = "windows")]
        raw_window_handle::RawWindowHandle::Win32(win32) => {
            // `cef-dll-sys` declares its own opaque `HWND`, hence the cast.
            Some(sys::HWND(win32.hwnd.get() as *mut sys::HWND__))
        }
        #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd"))]
        raw_window_handle::RawWindowHandle::Xlib(xlib) => {
            Some(xlib.window as sys::cef_window_handle_t)
        }
        _ => None,
    }
}

#[cfg(target_os = "windows")]
fn handle_is_null(handle: sys::cef_window_handle_t) -> bool {
    handle.0.is_null()
}

#[cfg(not(target_os = "windows"))]
fn handle_is_null(handle: sys::cef_window_handle_t) -> bool {
    handle == 0
}

/// Moves and resizes the CEF child window to match the page area of the Slint
/// window. CEF learns about the new size through `was_resized`; the window
/// itself has to be repositioned by the embedder.
#[cfg(target_os = "windows")]
fn resize_child_window(handle: sys::cef_window_handle_t, rect: &Viewport) {
    use std::ffi::c_void;

    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

    // SAFETY: `handle` is a child window CEF created inside our Slint window,
    // and it stays alive for as long as the browser does.
    unsafe {
        SetWindowPos(
            handle.0.cast::<c_void>(),
            std::ptr::null_mut(),
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn resize_child_window(_handle: sys::cef_window_handle_t, _rect: &Viewport) {}

/// Background tabs are kept alive but hidden: one visible child window at a
/// time, which is how windowed CEF tabs are usually done.
#[cfg(target_os = "windows")]
fn set_child_visible(handle: sys::cef_window_handle_t, visible: bool) {
    use std::ffi::c_void;

    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOW};

    if handle_is_null(handle) {
        return;
    }
    // SAFETY: same guarantee as in `resize_child_window`.
    unsafe {
        ShowWindow(
            handle.0.cast::<c_void>(),
            if visible { SW_SHOW } else { SW_HIDE },
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn set_child_visible(_handle: sys::cef_window_handle_t, _visible: bool) {}

fn assert_ui_thread(what: &str) {
    if currently_on(ThreadId::UI) == 0 {
        eprintln!("argentum: warning: {what} is not running on CEF's UI thread");
    }
}

// ── CEF handlers ──────────────────────────────────────────────────────────
//
// The `wrap_*` macros generate the raw CEF wrapper plus an `impl` block for the
// trait, so the bodies below are plain Rust closures over `self.shell`.

wrap_app! {
    pub struct ArgentumApp {
        shell: Shell,
    }

    impl App {
        fn on_before_command_line_processing(
            &self,
            _process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            // Alloy runtime style: CEF provides the web view only, Argentum
            // draws its own chrome in Slint.
            if let Some(command_line) = command_line {
                command_line.append_switch(Some(&CefString::from("use-alloy-style")));
            }
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(ArgentumBrowserProcessHandler::new(self.shell.clone()))
        }
    }
}

wrap_browser_process_handler! {
    struct ArgentumBrowserProcessHandler {
        shell: Shell,
    }

    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            self.shell.on_context_initialized();
        }

        fn default_client(&self) -> Option<Client> {
            // Popups get a client of their own; they are not tabs yet, so they
            // are mapped to tab id 0 and never touch the tab strip.
            Some(ArgentumClient::new(self.shell.clone(), 0))
        }
    }
}

wrap_client! {
    struct ArgentumClient {
        shell: Shell,
        tab_id: u64,
    }

    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(ArgentumLifeSpanHandler::new(self.shell.clone(), self.tab_id))
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(ArgentumDisplayHandler::new(self.shell.clone(), self.tab_id))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(ArgentumLoadHandler::new(self.shell.clone(), self.tab_id))
        }

        fn focus_handler(&self) -> Option<FocusHandler> {
            Some(ArgentumFocusHandler::new(self.shell.clone()))
        }

        #[cfg(target_os = "windows")]
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(ArgentumKeyboardHandler::new(self.shell.clone()))
        }
    }
}

wrap_life_span_handler! {
    struct ArgentumLifeSpanHandler {
        shell: Shell,
        tab_id: u64,
    }

    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            self.shell.on_browser_created(self.tab_id, browser);
        }

        // 0: allow the browser to close. A "close all tabs?" prompt comes later.
        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            self.shell.on_page_asked_to_close(self.tab_id);
            0
        }

        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            self.shell.on_browser_closed(self.tab_id);
        }
    }
}

wrap_display_handler! {
    struct ArgentumDisplayHandler {
        shell: Shell,
        tab_id: u64,
    }

    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(|title| title.to_string()).unwrap_or_default();
            self.shell.on_title_changed(self.tab_id, &title);
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if let Some(url) = url {
                self.shell.on_address_changed(self.tab_id, &url.to_string());
            }
        }
    }
}

wrap_load_handler! {
    struct ArgentumLoadHandler {
        shell: Shell,
        tab_id: u64,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: i32,
            can_go_back: i32,
            can_go_forward: i32,
        ) {
            self.shell.on_loading_state(
                self.tab_id,
                is_loading != 0,
                can_go_back != 0,
                can_go_forward != 0,
            );
        }
    }
}

wrap_focus_handler! {
    struct ArgentumFocusHandler {
        shell: Shell,
    }

    impl FocusHandler {
        /// Clicking the page means the menu was dismissed the way a user
        /// expects; the child window cannot be painted over, so Slint cannot
        /// close it from a click of its own.
        fn on_got_focus(&self, _browser: Option<&mut Browser>) {
            self.shell.close_menu();
        }
    }
}

#[cfg(target_os = "windows")]
fn event_flag(flag: sys::cef_event_flags_t) -> u32 {
    flag.0 as u32
}

#[cfg(target_os = "windows")]
wrap_keyboard_handler! {
    struct ArgentumKeyboardHandler {
        shell: Shell,
    }

    impl KeyboardHandler {
        fn on_pre_key_event(
            &self,
            _browser: Option<&mut Browser>,
            event: Option<&KeyEvent>,
            _os_event: Option<&mut sys::MSG>,
            is_keyboard_shortcut: Option<&mut i32>,
        ) -> i32 {
            let Some(event) = event else { return 0 };
            if event.type_ != KeyEventType::KEYDOWN {
                return 0;
            }
            // The flags live as associated constants of the newtype; the
            // bindings only export the legacy `EVENTFLAG_*` names.
            let ctrl = event.modifiers & event_flag(sys::cef_event_flags_t::EVENTFLAG_CONTROL_DOWN) != 0;
            let shift = event.modifiers & event_flag(sys::cef_event_flags_t::EVENTFLAG_SHIFT_DOWN) != 0;
            let alt = event.modifiers & event_flag(sys::cef_event_flags_t::EVENTFLAG_ALT_DOWN) != 0;
            if !self.shell.handle_shortcut(event.windows_key_code, ctrl, shift, alt) {
                return 0;
            }
            if let Some(flag) = is_keyboard_shortcut {
                *flag = 1;
            }
            1
        }
    }
}
