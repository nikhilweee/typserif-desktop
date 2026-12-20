use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::db::Store;
use crate::drive::workspace::{load_settings, save_settings, Settings};
use crate::editor::lsp::LspState;
use crate::system::quick_capture;

const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const PROGRESS_EVENT: &str = "update://progress";
const RELEASES_PAGE: &str = "https://github.com/sudotea/typserif-desktop/releases/tag";

#[derive(Default)]
struct Pending {
    update: Option<Update>,
    package: Option<Arc<Vec<u8>>>,
}

#[derive(Default)]
pub struct PendingUpdate(Mutex<Pending>);

#[derive(Serialize)]
pub struct AvailableUpdate {
    version: String,
    page: String,
    can_install: bool,
}

impl PendingUpdate {
    fn lock(&self) -> MutexGuard<'_, Pending> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn found(&self, update: Option<Update>) {
        let mut pending = self.lock();
        let is_same = pending.update.as_ref().map(|known| &known.version) == update.as_ref().map(|found| &found.version);
        if !is_same {
            pending.package = None;
        }
        pending.update = update;
    }

    fn update(&self) -> Result<Update, String> {
        self.lock().update.clone().ok_or_else(|| "Check for updates first".to_string())
    }

    fn package(&self) -> Option<Arc<Vec<u8>>> {
        self.lock().package.clone()
    }
}

fn can_install() -> bool {
    tauri::utils::platform::bundle_type().is_some()
}

fn set_restart_marker(app: &AppHandle, store: &Store, restarting: bool) -> Result<(), String> {
    let mut settings = load_settings(app, store)?;
    settings.restarted_by_update = restarting;
    save_settings(store, &settings)
}

pub fn take_restart_marker(store: &Store, settings: &mut Settings) -> Result<bool, String> {
    if !settings.restarted_by_update {
        return Ok(false);
    }
    settings.restarted_by_update = false;
    save_settings(store, settings)?;
    Ok(true)
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<Option<AvailableUpdate>, String> {
    let handle = app.clone();
    let updater = app
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .on_before_exit(move || {
            handle.state::<LspState>().stop();
            handle.cleanup_before_exit();
        })
        .build()
        .map_err(|error| error.to_string())?;
    let update = updater.check().await.map_err(|error| format!("Could not check for updates: {error}"))?;
    let available = update.as_ref().map(|update| AvailableUpdate {
        version: update.version.clone(),
        page: format!("{RELEASES_PAGE}/v{}", update.version),
        can_install: can_install(),
    });
    pending.found(update);
    Ok(available)
}

#[tauri::command]
pub async fn download_update(app: AppHandle, pending: State<'_, PendingUpdate>) -> Result<(), String> {
    if !can_install() {
        return Err("This package cannot update itself. Download the new version instead".to_string());
    }
    if pending.package().is_some() {
        return Ok(());
    }
    let update = pending.update()?;
    let mut received = 0;
    let mut shown_percent = 0;
    let show_progress = |length: usize, total: Option<u64>| {
        received += length as u64;
        let percent = total.filter(|total| *total > 0).map_or(0, |total| (received * 100 / total).min(100));
        if percent > shown_percent {
            shown_percent = percent;
            let _ = app.emit(PROGRESS_EVENT, percent);
        }
    };
    let package = update.download(show_progress, || {}).await.map_err(|error| format!("The update could not be downloaded: {error}"))?;
    let mut waiting = pending.lock();
    if waiting.update.as_ref().is_some_and(|known| known.version == update.version) {
        waiting.package = Some(Arc::new(package));
    }
    Ok(())
}

#[tauri::command]
pub async fn install_update(app: AppHandle, store: State<'_, Store>, pending: State<'_, PendingUpdate>) -> Result<(), String> {
    if quick_capture::is_open(&app) {
        return Err("Save or close your quick note first".to_string());
    }
    let update = pending.update()?;
    let package = pending.package().ok_or("Download the update first")?;
    set_restart_marker(&app, &store, true)?;
    let installed = tauri::async_runtime::spawn_blocking(move || update.install(package.as_slice()))
        .await
        .map_err(|error| error.to_string())
        .and_then(|result| result.map_err(|error| error.to_string()));
    if let Err(problem) = installed {
        set_restart_marker(&app, &store, false)?;
        return Err(format!("The update could not be installed: {problem}"));
    }
    app.state::<LspState>().stop();
    app.request_restart();
    Ok(())
}

#[tauri::command]
pub fn automatic_update_checks(app: AppHandle, store: State<'_, Store>) -> Result<bool, String> {
    Ok(load_settings(&app, &store)?.check_for_updates)
}

#[tauri::command]
pub fn set_automatic_update_checks(app: AppHandle, store: State<'_, Store>, enabled: bool) -> Result<(), String> {
    let mut settings = load_settings(&app, &store)?;
    settings.check_for_updates = enabled;
    save_settings(&store, &settings)
}
