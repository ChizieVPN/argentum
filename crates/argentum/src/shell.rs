//! The CEF side of the shell: the browser instance, its handlers, and the
//! geometry hand-off with Slint.
//!
//! Threading model: CEF runs with `external_message_pump`, and every CEF call
//! happens on the main (Slint) thread. CEF's UI thread *is* that thread, so no
//! posting across threads is needed while M0a boots the browser. If it turns out
//! to be a different thread, `assert_ui_thread` prints a warning instead of
//! crashing, and the fix is `multi_threaded_message_loop` with marshalled calls.

use std::cell::RefCell;
use std::rc::Rc;

use argentum_core::url_bar::{resolve, SearchEngine};
use argentum_ui as ui;
use cef::*;
use raw_window_handle::HasWindowHandle;
use slint::{ComponentHandle, SharedString};

/// Page area in physical pixels, in window-client coordinates.
type Viewport = Rect;

struct State {
    ui: Option<slint::Weak<ui::MainWindow>>,
    browser: Option<Browser>,
    viewport: Viewport,
    /// URL waiting for CEF's request context, then for the browser to be created.
    pending_url: Option<String>,
    /// Set from `BrowserProcessHandler::on_context_initialized`. It means CEF is
    /// fully initialised *and* the browser may be created on this thread.
    context_ready: bool,
}

/// Handle shared by the Slint callbacks and every CEF handler.
#[derive(Clone)]
pub struct Shell {
    state: Rc<RefCell<State>>,
}

impl Shell {
    pub fn new() -> Self {
        Shell {
            state: Rc::new(RefCell::new(State {
                ui: None,
                browser: None,
                viewport: Viewport {
                    x: 0,
                    y: 0,
                    width: 1,
                    height: 1,
                },
                pending_url: None,
                context_ready: false,
            })),
        }
    }

    pub fn attach(&self, ui: slint::Weak<ui::MainWindow>) {
        self.state.borrow_mut().ui = Some(ui);
    }

    /// The window is on screen: remember the first URL and try to create the
    /// browser. If CEF is not ready yet, `on_context_initialized` retries.
    pub fn start(&self, url: &str) {
        self.state.borrow_mut().pending_url = Some(url.to_string());
        self.sync_viewport();
        self.maybe_create_browser();
    }

    // ── geometry ──────────────────────────────────────────────────────────

    /// Recomputed from the Slint window; also called whenever the page area
    /// changes size, which is what makes resizing work.
    pub fn sync_viewport(&self) {
        let Some(ui) = self.ui() else { return };
        let window = ui.window();
        let scale = window.scale_factor();
        let size = window.size();
        let chrome = (ui.get_chrome_height() * scale).round().max(0.0) as i32;
        // `Window::size` is a physical size (u32); CEF rectangles are c_int.
        let width = size.width.max(1) as i32;
        let height = (size.height as i32 - chrome).max(1);
        let viewport = Viewport {
            x: 0,
            y: chrome,
            width,
            height,
        };
        self.state.borrow_mut().viewport = viewport;
        self.apply_viewport();
    }

    fn apply_viewport(&self) {
        let (browser, viewport) = {
            let state = self.state.borrow();
            (state.browser.clone(), state.viewport.clone())
        };
        let Some(browser) = browser else { return };
        let Some(host) = browser.host() else { return };
        let handle = host.window_handle();
        if !handle_is_null(handle) {
            resize_child_window(handle, &viewport);
        }
        // Tells CEF that the view changed; the child window itself is moved by us
        // because CEF embeds it as a plain Win32 child of the Slint window.
        host.was_resized();
    }

    // ── browser lifecycle ─────────────────────────────────────────────────

    fn maybe_create_browser(&self) {
        let (pending, context_ready, already_created) = {
            let state = self.state.borrow();
            (
                state.pending_url.clone(),
                state.context_ready,
                state.browser.is_some(),
            )
        };
        let Some(url) = pending else { return };
        if !context_ready || already_created {
            return;
        }
        let Some(ui) = self.ui() else { return };
        let Some(parent) = native_parent_handle(&ui) else {
            eprintln!(
                "argentum: this windowing backend does not expose a native window handle; \
                 embedding needs Windows (or X11) for now"
            );
            return;
        };
        assert_ui_thread("browser_host_create_browser");

        let viewport = self.state.borrow().viewport.clone();
        let mut client = ArgentumClient::new(self.clone());
        let window_info = WindowInfo {
            runtime_style: RuntimeStyle::ALLOY,
            ..Default::default()
        }
        .set_as_child(parent, &viewport);
        let cef_url = CefString::from(url.as_str());
        let browser_settings = BrowserSettings::default();
        browser_host_create_browser(
            Some(&window_info),
            Some(&mut client),
            Some(&cef_url),
            Some(&browser_settings),
            None,
            None,
        );
        self.state.borrow_mut().pending_url = None;
    }

    fn on_context_initialized(&self) {
        self.state.borrow_mut().context_ready = true;
        self.maybe_create_browser();
    }

    fn on_browser_created(&self, browser: Option<&mut Browser>) {
        let Some(browser) = browser.cloned() else {
            return;
        };
        self.state.borrow_mut().browser = Some(browser);
        // CEF is still finishing window creation inside this callback, so the
        // child window is positioned on the next event-loop iteration instead.
        let shell = self.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || shell.sync_viewport());
    }

    fn on_browser_closed(&self) {
        self.state.borrow_mut().browser = None;
        let _ = slint::quit_event_loop();
    }

    /// Drops our reference to the browser before `cef::shutdown()`; the object
    /// itself was already released by `on_before_close`.
    pub fn forget_browser(&self) {
        self.state.borrow_mut().browser = None;
    }

    // ── navigation ────────────────────────────────────────────────────────

    pub fn navigate(&self, input: &str) {
        let Some(target) = resolve(input, SearchEngine::default()).target() else {
            return;
        };
        let Some(browser) = self.browser() else {
            return;
        };
        let Some(frame) = browser.main_frame() else {
            return;
        };
        frame.load_url(Some(&CefString::from(target.as_str())));
    }

    pub fn go_back(&self) {
        if let Some(browser) = self.browser() {
            browser.go_back();
        }
    }

    pub fn go_forward(&self) {
        if let Some(browser) = self.browser() {
            browser.go_forward();
        }
    }

    /// One button, two jobs: while a page loads it stops, otherwise it reloads.
    pub fn reload_or_stop(&self) {
        let Some(browser) = self.browser() else {
            return;
        };
        if browser.is_loading() != 0 {
            browser.stop_load();
        } else {
            browser.reload();
        }
    }

    /// Window close: let CEF tear the browser down first, then quit Slint.
    pub fn close(&self) {
        if let Some(browser) = self.browser() {
            if let Some(host) = browser.host() {
                host.close_browser(1);
            }
        } else {
            let _ = slint::quit_event_loop();
        }
    }

    fn browser(&self) -> Option<Browser> {
        self.state.borrow().browser.clone()
    }

    // ── UI updates from CEF ───────────────────────────────────────────────

    fn ui(&self) -> Option<ui::MainWindow> {
        let weak = self.state.borrow().ui.clone()?;
        weak.upgrade()
    }

    fn on_address_changed(&self, url: &str) {
        if let Some(ui) = self.ui() {
            ui.set_url_text(SharedString::from(url));
        }
    }

    fn on_title_changed(&self, title: &str) {
        if let Some(ui) = self.ui() {
            let title = if title.is_empty() { "Argentum" } else { title };
            ui.set_window_title(SharedString::from(title));
        }
    }

    fn on_loading_state(&self, is_loading: bool, can_go_back: bool, can_go_forward: bool) {
        if let Some(ui) = self.ui() {
            ui.set_is_loading(is_loading);
            ui.set_can_go_back(can_go_back);
            ui.set_can_go_forward(can_go_forward);
        }
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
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

    // SAFETY: `handle` is the child window CEF created inside our Slint window,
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

/// X11 embedding goes through the same CEF API, but the geometry plumbing is
/// only verified on Windows for now (M0 is Windows-first).
#[cfg(not(target_os = "windows"))]
fn resize_child_window(_handle: sys::cef_window_handle_t, _rect: &Viewport) {}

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
            // draws its own chrome in Slint. (Switching to Chrome style later
            // would give us CEF's own views widgets, which we do not want.)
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
            // Popups (M0b: they become tabs) get the same client.
            Some(ArgentumClient::new(self.shell.clone()))
        }
    }
}

wrap_client! {
    struct ArgentumClient {
        shell: Shell,
    }

    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(ArgentumLifeSpanHandler::new(self.shell.clone()))
        }

        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(ArgentumDisplayHandler::new(self.shell.clone()))
        }

        fn load_handler(&self) -> Option<LoadHandler> {
            Some(ArgentumLoadHandler::new(self.shell.clone()))
        }
    }
}

wrap_life_span_handler! {
    struct ArgentumLifeSpanHandler {
        shell: Shell,
    }

    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            self.shell.on_browser_created(browser);
        }

        // 0: allow the browser to close. A "close all tabs?" prompt comes with
        // tabs in M0b.
        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            0
        }

        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            self.shell.on_browser_closed();
        }
    }
}

wrap_display_handler! {
    struct ArgentumDisplayHandler {
        shell: Shell,
    }

    impl DisplayHandler {
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(|title| title.to_string()).unwrap_or_default();
            self.shell.on_title_changed(&title);
        }

        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if let Some(url) = url {
                self.shell.on_address_changed(&url.to_string());
            }
        }
    }
}

wrap_load_handler! {
    struct ArgentumLoadHandler {
        shell: Shell,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: i32,
            can_go_back: i32,
            can_go_forward: i32,
        ) {
            self.shell.on_loading_state(is_loading != 0, can_go_back != 0, can_go_forward != 0);
        }
    }
}
