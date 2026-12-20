use std::sync::{Arc, Mutex, MutexGuard};

use tauri::ipc::Channel;
use tauri::{AppHandle, State};

use super::messages::{LiveMessage, LiveRequest, WorkerRequest};
use super::session::{Compiled, Session};
use crate::compile::page_marks::{self, MarkPosition, MarkRequest};
use crate::compile::page_text::ClickSearch;
use crate::compile::preview_caret::{self, Caret};
use crate::compile::preview_sync::{self, ClickTarget, PagePoint};

#[derive(Default)]
pub struct LiveState(Mutex<Option<Session>>);

impl LiveState {
    fn session(&self) -> MutexGuard<'_, Option<Session>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn compiled(&self, seq: u64) -> Option<Arc<Compiled>> {
        self.session().as_ref()?.compiled(seq)
    }
}

#[tauri::command]
pub fn live_open(app: AppHandle, state: State<'_, LiveState>, path: String, channel: Channel<LiveMessage>) -> Result<(), String> {
    let session = Session::start(app, path, channel).map_err(|error| error.to_string())?;
    *state.session() = Some(session);
    Ok(())
}

#[tauri::command]
pub fn live_compile(state: State<'_, LiveState>, request: LiveRequest) -> Result<(), String> {
    match state.session().as_ref() {
        Some(session) => session.request(WorkerRequest::Compile(request)),
        None => Err("The preview is not open".to_string()),
    }
}

#[tauri::command]
pub fn live_view(state: State<'_, LiveState>, visible: Vec<usize>, whole: bool) -> Result<(), String> {
    match state.session().as_ref() {
        Some(session) => session.request(WorkerRequest::View { visible, whole }),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn live_close(state: State<'_, LiveState>) {
    *state.session() = None;
}

#[tauri::command(async)]
pub fn live_cursor(state: State<'_, LiveState>, seq: u64, file: String, offset: usize) -> Vec<PagePoint> {
    state
        .compiled(seq)
        .map(|compiled| preview_sync::cursor_positions(&compiled.world, &compiled.document, &file, offset))
        .unwrap_or_default()
}

#[tauri::command(async)]
pub fn live_caret(state: State<'_, LiveState>, seq: u64, file: String, offset: usize) -> Option<Caret> {
    let compiled = state.compiled(seq)?;
    preview_caret::caret(&compiled.world, &compiled.document, &file, offset)
}

#[tauri::command(async)]
pub fn live_click(state: State<'_, LiveState>, seq: u64, page: usize, x: f64, y: f64, search: Option<ClickSearch>) -> Option<ClickTarget> {
    let compiled = state.compiled(seq)?;
    match search {
        Some(search) => preview_sync::click_target_near(&compiled.world, &compiled.document, page, x, y, search),
        None => preview_sync::click_target(&compiled.world, &compiled.document, page, x, y),
    }
}

#[tauri::command(async)]
pub fn live_marks(state: State<'_, LiveState>, seq: u64, file: String, marks: Vec<MarkRequest>) -> Vec<MarkPosition> {
    state
        .compiled(seq)
        .map(|compiled| page_marks::mark_positions(&compiled.world, &compiled.document, &file, marks))
        .unwrap_or_default()
}
