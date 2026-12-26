//! Argentum — M0a shell: a Slint window with Chromium (via CEF) embedded below
//! the toolbar as a native child window.
//!
//! Threading model: Slint owns the main thread and its event loop; CEF runs with
//! `external_message_pump` and is pumped from a Slint timer on that same thread.
//! Every CEF call therefore happens on CEF's UI thread, which is the main thread,
//! so no message posting is needed. The cost is a polling pump; it becomes an
//! idle callback once M1 measures the CPU it burns.

#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod container_store;
mod history_store;
mod paths;
mod shell;
mod theme;

use std::time::Duration;

use argentum_ui as ui;
use cef::*;
use shell::{ArgentumApp, Shell};
use slint::{CloseRequestResponse, ComponentHandle};

/// How often CEF's message loop is pumped from the Slint event loop.
const PUMP_INTERVAL: Duration = Duration::from_millis(8);

/// Wait for the window manager to actually map the window before asking for its
/// native handle: the handle is not guaranteed to exist before that.
const FIRST_FRAME_DELAY: Duration = Duration::from_millis(50);

fn main() {
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let args = args::Args::new();
    let Some(cmd_line) = args.as_cmd_line() else {
        eprintln!("argentum: failed to parse the command line");
        return;
    };
    let switch = CefString::from("type");
    let is_browser_process = cmd_line.has_switch(Some(&switch)) != 1;

    // Renderer, GPU and utility processes are this same executable re-launched
    // with `--type=...`; they run the CEF subprocess loop and exit.
    let ret = execute_process(Some(args.as_main_args()), None, std::ptr::null_mut());
    if !is_browser_process {
        if ret < 0 {
            eprintln!("argentum: failed to launch a CEF subprocess");
        }
        return;
    }
    if ret != -1 {
        eprintln!("argentum: cannot run as the browser process");
        return;
    }

    let shell = Shell::new();
    let mut app = ArgentumApp::new(shell.clone());

    let settings = Settings {
        // The Chromium sandbox needs the `bootstrap.exe` helper shipped with the
        // release build (M3); M0a runs without it on purpose.
        no_sandbox: 1,
        // Slint owns the main-thread loop; we pump CEF from a timer instead.
        external_message_pump: 1,
        // Keep the cache under the user profile so logins survive restarts.
        cache_path: CefString::from(paths::default_cache().to_string_lossy().as_ref()),
        log_severity: LogSeverity::INFO,
        ..Default::default()
    };

    if initialize(
        Some(args.as_main_args()),
        Some(&settings),
        Some(&mut app),
        std::ptr::null_mut(),
    ) != 1
    {
        eprintln!("argentum: CEF failed to initialise");
        return;
    }

    if let Err(error) = run(&shell) {
        eprintln!("argentum: {error}");
    }

    // Our references must be gone before CEF shuts its global objects down.
    shell.forget_browsers();
    shutdown();
}

fn run(shell: &Shell) -> Result<(), slint::PlatformError> {
    let ui = ui::MainWindow::new()?;
    shell.attach(ui.as_weak());

    ui.on_navigate({
        let shell = shell.clone();
        move |text| shell.navigate(text.as_str())
    });
    ui.on_go_back({
        let shell = shell.clone();
        move || shell.go_back()
    });
    ui.on_go_forward({
        let shell = shell.clone();
        move || shell.go_forward()
    });
    ui.on_reload_or_stop({
        let shell = shell.clone();
        move || shell.reload_or_stop()
    });
    ui.on_viewport_changed({
        let shell = shell.clone();
        move || shell.sync_layout()
    });
    ui.on_activate_tab({
        let shell = shell.clone();
        move |index| shell.activate_tab(index.max(0) as usize)
    });
    ui.on_close_tab({
        let shell = shell.clone();
        move |index| shell.close_tab(index.max(0) as usize)
    });
    ui.on_toggle_menu({
        let shell = shell.clone();
        move || shell.toggle_menu()
    });
    ui.on_menu_selected({
        let shell = shell.clone();
        move |index| shell.select_menu_entry(index.max(0) as usize)
    });
    ui.on_omnibox_edited({
        let shell = shell.clone();
        move |text| shell.omnibox_edited(text.as_str())
    });
    ui.on_suggestion_chosen({
        let shell = shell.clone();
        move |index| shell.choose_suggestion(index.max(0) as usize)
    });
    ui.on_suggestion_move({
        let shell = shell.clone();
        move |delta| shell.move_suggestion(delta)
    });
    ui.on_suggestions_dismissed({
        let shell = shell.clone();
        move || shell.close_suggestions()
    });
    // Keys the chrome sees before the focused widget does: the same keymap
    // that answers CEF's key events answers these, so a shortcut no longer
    // depends on where the caret is.
    ui.on_shortcut({
        let shell = shell.clone();
        move |text, ctrl, shift, alt| shell.shortcut_from_ui(text.as_str(), ctrl, shift, alt)
    });

    // The chrome follows the system colour scheme, read once at startup.
    ui.set_dark(theme::is_dark());

    // Closing the window must close the browser first; Slint stays quiet until
    // CEF has released it (`on_before_close` quits the event loop).
    ui.window().on_close_requested({
        let shell = shell.clone();
        move || {
            shell.close();
            CloseRequestResponse::HideWindow
        }
    });

    // The initial size is asked for here, not with `width`/`height` in Slint: a
    // fixed size gives the layout `min == max`, and Slint then hands winit a
    // window with `set_resizable(false)` — maximise and edge dragging die with
    // it. A `set_size` is just a resize, so the window stays resizable.
    ui.window().set_size(slint::LogicalSize::new(1200.0, 800.0));

    ui.show()?;

    slint::Timer::single_shot(FIRST_FRAME_DELAY, {
        let shell = shell.clone();
        move || shell.start()
    });

    let pump = slint::Timer::default();
    pump.start(
        slint::TimerMode::Repeated,
        PUMP_INTERVAL,
        do_message_loop_work,
    );

    ui.run()
}
