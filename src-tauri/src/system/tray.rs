use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::db::Store;
use crate::drive::workspace::{load_settings, save_settings};

pub const HIDDEN_ARGUMENT: &str = "--hidden";

const TRAY_ID: &str = "main";
const OPEN_ITEM: &str = "open";
const QUICK_NOTE_ITEM: &str = "quick-note";
const QUIT_ITEM: &str = "quit";

#[derive(Default)]
pub struct TrayState {
    quitting: AtomicBool,
    minimize_on_close: AtomicBool,
}

#[derive(Serialize)]
pub struct SystemOptions {
    keep_in_tray: bool,
    minimize_on_close: bool,
    launch_at_login: bool,
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn hides_on_close(app: &AppHandle) -> bool {
    let keeps_running = cfg!(target_os = "macos") || app.tray_by_id(TRAY_ID).is_some();
    keeps_running && !app.state::<TrayState>().quitting.load(Ordering::SeqCst)
}

pub fn minimizes_on_close(window: &tauri::Window) -> bool {
    let state = window.app_handle().state::<TrayState>();
    let enabled = state.minimize_on_close.load(Ordering::SeqCst) && !state.quitting.load(Ordering::SeqCst);
    enabled && !window.is_minimized().unwrap_or(false)
}

fn quit(app: &AppHandle) {
    app.state::<TrayState>().quitting.store(true, Ordering::SeqCst);
    match app.get_webview_window("main") {
        Some(window) => {
            let _ = window.close();
        }
        None => app.exit(0),
    }
}

fn build_icon(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN_ITEM, "Open Typserif Desktop", true, None::<&str>)?;
    let quick_note = MenuItem::with_id(app, QUICK_NOTE_ITEM, "Quick note", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, QUIT_ITEM, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quick_note, &quit_item])?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("Typserif Desktop")
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN_ITEM => show_main_window(app),
            QUICK_NOTE_ITEM => crate::system::quick_capture::open_window(app),
            QUIT_ITEM => quit(app),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app).map(|_| ())
}

fn add_icon(app: &AppHandle) -> Result<(), String> {
    if app.tray_by_id(TRAY_ID).is_some() {
        return Ok(());
    }
    match catch_unwind(AssertUnwindSafe(|| build_icon(app))) {
        Ok(result) => result.map_err(|error| format!("The tray icon could not be added: {error}")),
        Err(_) => Err("The tray icon needs the libayatana-appindicator library. Install it and try again.".to_string()),
    }
}

pub fn start(app: &AppHandle, keep_in_tray: bool, minimize_on_close: bool, may_start_hidden: bool) {
    app.state::<TrayState>().minimize_on_close.store(minimize_on_close, Ordering::SeqCst);
    if !keep_in_tray {
        return;
    }
    if let Err(problem) = add_icon(app) {
        eprintln!("{problem}");
        return;
    }
    if may_start_hidden && std::env::args().any(|argument| argument == HIDDEN_ARGUMENT) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }
}

#[tauri::command]
pub fn system_options(app: AppHandle, store: State<'_, Store>) -> Result<SystemOptions, String> {
    let settings = load_settings(&app, &store)?;
    Ok(SystemOptions {
        keep_in_tray: settings.keep_in_tray,
        minimize_on_close: settings.minimize_on_close,
        launch_at_login: app.autolaunch().is_enabled().unwrap_or(false),
    })
}

#[tauri::command]
pub fn set_keep_in_tray(app: AppHandle, store: State<'_, Store>, enabled: bool) -> Result<(), String> {
    if enabled {
        add_icon(&app)?;
    } else {
        app.remove_tray_by_id(TRAY_ID);
    }
    let mut settings = load_settings(&app, &store)?;
    settings.keep_in_tray = enabled;
    save_settings(&store, &settings)
}

#[tauri::command]
pub fn set_minimize_on_close(app: AppHandle, store: State<'_, Store>, enabled: bool) -> Result<(), String> {
    app.state::<TrayState>().minimize_on_close.store(enabled, Ordering::SeqCst);
    let mut settings = load_settings(&app, &store)?;
    settings.minimize_on_close = enabled;
    save_settings(&store, &settings)
}

#[tauri::command]
pub fn set_launch_at_login(app: AppHandle, enabled: bool) -> Result<(), String> {
    let autolaunch = app.autolaunch();
    let result = if enabled { autolaunch.enable() } else { autolaunch.disable() };
    result.map_err(|error| format!("Launch at login could not be changed: {error}"))
}
