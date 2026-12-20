use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::db::Store;
use crate::drive::workspace::{load_settings, save_settings, workspace_path};

const WINDOW_LABEL: &str = "capture";
const SHORTCUT: &str = "CommandOrControl+Alt+N";
const NOTES_FOLDER: &str = "Quick notes";

pub fn open_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW_LABEL) {
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let built = WebviewWindowBuilder::new(app, WINDOW_LABEL, WebviewUrl::App("capture".into()))
        .title("Quick note")
        .inner_size(520.0, 380.0)
        .min_inner_size(360.0, 260.0)
        .always_on_top(true)
        .center()
        .build();
    if let Err(error) = built {
        eprintln!("The quick note window could not open: {error}");
    }
}

pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(WINDOW_LABEL).is_some_and(|window| window.is_visible().unwrap_or(false))
}

pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                open_window(app);
            }
        })
        .build()
}

pub fn apply_shortcut(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    let registered = shortcuts.is_registered(SHORTCUT);
    if enabled && !registered {
        shortcuts.register(SHORTCUT).map_err(|error| format!("{SHORTCUT} could not be used, another program may have it: {error}"))?;
    } else if !enabled && registered {
        shortcuts.unregister(SHORTCUT).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn start(app: &AppHandle, enabled: bool) {
    if let Err(problem) = apply_shortcut(app, enabled) {
        eprintln!("{problem}");
    }
}

#[tauri::command]
pub fn set_quick_capture(app: AppHandle, store: State<'_, Store>, enabled: bool) -> Result<(), String> {
    apply_shortcut(&app, enabled)?;
    let mut settings = load_settings(&app, &store)?;
    settings.quick_capture = enabled;
    save_settings(&store, &settings)
}

#[tauri::command]
pub fn quick_capture_enabled(app: AppHandle, store: State<'_, Store>) -> Result<bool, String> {
    Ok(load_settings(&app, &store)?.quick_capture)
}

fn safe_title(title: &str) -> String {
    let cleaned: String = title
        .trim()
        .chars()
        .map(|character| if matches!(character, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '-' } else { character })
        .take(80)
        .collect();
    if cleaned.trim().is_empty() {
        chrono::Local::now().format("Note %Y-%m-%d %H-%M").to_string()
    } else {
        cleaned.trim().to_string()
    }
}

#[tauri::command(async)]
pub fn save_quick_note(app: AppHandle, store: State<'_, Store>, title: String, text: String) -> Result<String, String> {
    let title = safe_title(&title);
    let mut name = format!("{title}.typ");
    let mut copy = 2;
    while workspace_path(&app, &store, &format!("{NOTES_FOLDER}/{name}"))?.exists() {
        name = format!("{title} ({copy}).typ");
        copy += 1;
    }
    let path = format!("{NOTES_FOLDER}/{name}");
    let full = workspace_path(&app, &store, &path)?;
    if let Some(folder) = full.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    let content = format!("= {title}\n\n{}\n", text.trim_end());
    std::fs::write(&full, content).map_err(|error| error.to_string())?;
    Ok(path)
}
