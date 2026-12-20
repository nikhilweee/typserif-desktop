use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter};

const ACTION_EVENT: &str = "app-menu://action";
const ACTION_PREFIX: &str = "app-menu-";

fn action(app: &AppHandle, id: &str, label: &str, accelerator: Option<&str>) -> tauri::Result<MenuItem<tauri::Wry>> {
    MenuItem::with_id(app, format!("{ACTION_PREFIX}{id}"), label, true, accelerator)
}

fn app_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(
        app,
        "Typserif Desktop",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About Typserif Desktop"), None)?,
            &action(app, "check-for-updates", "Check for Updates...", None)?,
            &PredefinedMenuItem::separator(app)?,
            &action(app, "settings", "Settings...", Some("CmdOrCtrl+,"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )
}

fn file_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(
        app,
        "File",
        true,
        &[
            &action(app, "save", "Save and Compile", None)?,
            &action(app, "export-pdf", "Export as PDF...", None)?,
            &PredefinedMenuItem::separator(app)?,
            &action(app, "go-to-file", "Go to File...", None)?,
            &action(app, "find-in-files", "Find in Files...", None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )
}

fn edit_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )
}

fn view_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(
        app,
        "View",
        true,
        &[&action(app, "toggle-sidebar", "Toggle File Sidebar", None)?, &PredefinedMenuItem::separator(app)?, &PredefinedMenuItem::fullscreen(app, None)?],
    )
}

fn window_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(app, "Window", true, &[&PredefinedMenuItem::minimize(app, None)?, &PredefinedMenuItem::maximize(app, None)?])
}

fn help_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    Submenu::with_items(app, "Help", true, &[&action(app, "show-shortcuts", "Keyboard Shortcuts", None)?])
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::with_items(
        app,
        &[&app_submenu(app)?, &file_submenu(app)?, &edit_submenu(app)?, &view_submenu(app)?, &window_submenu(app)?, &help_submenu(app)?],
    )?;
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| {
        if let Some(id) = event.id().as_ref().strip_prefix(ACTION_PREFIX) {
            let _ = app.emit(ACTION_EVENT, id);
        }
    });
    Ok(())
}
