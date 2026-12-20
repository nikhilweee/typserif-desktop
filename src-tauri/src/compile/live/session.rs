use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use typst::diag::Warned;
use typst_layout::PagedDocument;

use super::drawing;
use super::files::ReusedFiles;
use super::messages::{LiveMessage, LiveRequest, WorkerRequest};
use super::saved::{self, SavedPreview};
use super::view::View;
use crate::compile::compiler::{extract_stats, svg_options, DocumentStats};
use crate::db::Store;
use crate::compile::diagnostics::{self, Diagnostic};
use crate::compile::world::{ProjectWorld, SourceCache};
use crate::{compile::latex, compile::speaker_notes, compile::tectonic, drive::workspace};

const STACK_BYTES: usize = 64 * 1024 * 1024;
const SAVE_DELAY: Duration = Duration::from_secs(5);
const PAGES_PER_BATCH: usize = 20;

pub struct Compiled {
    pub seq: u64,
    pub world: ProjectWorld,
    pub document: PagedDocument,
}

type LatestCompiled = Arc<Mutex<Option<Arc<Compiled>>>>;

pub struct Session {
    requests: Sender<WorkerRequest>,
    latest: LatestCompiled,
}

impl Session {
    pub fn start(app: AppHandle, path: String, channel: Channel<LiveMessage>) -> std::io::Result<Self> {
        let (requests, receiver) = mpsc::channel();
        let latest = LatestCompiled::default();
        let worker = Worker {
            app,
            path,
            channel,
            requests: receiver,
            next_request: None,
            latest: latest.clone(),
            files: ReusedFiles::default(),
            sources: SourceCache::default(),
            held: HashSet::new(),
            view: View::default(),
            view_changed: false,
            shown: None,
            started: false,
            unsaved: None,
        };
        std::thread::Builder::new()
            .name("live-preview".to_string())
            .stack_size(STACK_BYTES)
            .spawn(move || worker.run())?;
        Ok(Self { requests, latest })
    }

    pub fn request(&self, request: WorkerRequest) -> Result<(), String> {
        self.requests.send(request).map_err(|_| "The preview has stopped".to_string())
    }

    pub fn compiled(&self, seq: u64) -> Option<Arc<Compiled>> {
        let latest = self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        latest.clone().filter(|compiled| compiled.seq == seq)
    }
}

#[derive(Clone)]
struct Shown {
    compiled: Arc<Compiled>,
    hashes: Arc<Vec<String>>,
}

struct Worker {
    app: AppHandle,
    path: String,
    channel: Channel<LiveMessage>,
    requests: Receiver<WorkerRequest>,
    next_request: Option<LiveRequest>,
    latest: LatestCompiled,
    files: ReusedFiles,
    sources: SourceCache,
    held: HashSet<String>,
    view: View,
    view_changed: bool,
    shown: Option<Shown>,
    started: bool,
    unsaved: Option<(String, Arc<Compiled>)>,
}

impl Worker {
    fn run(mut self) {
        while let Some(request) = self.newest_request() {
            let seq = request.seq;
            if catch_unwind(AssertUnwindSafe(|| self.compile(request))).is_err() {
                self.sources = SourceCache::default();
                self.held.clear();
                self.shown = None;
                self.fail(seq, vec![Diagnostic::error("The compiler stopped unexpectedly".to_string())]);
            }
        }
    }

    fn newest_request(&mut self) -> Option<LiveRequest> {
        loop {
            if self.superseded() {
                return self.next_request.take();
            }
            if !std::mem::take(&mut self.view_changed) {
                let request = self.wait_for_request()?;
                self.accept(request);
            } else if catch_unwind(AssertUnwindSafe(|| self.draw_wanted())).is_err() {
                self.shown = None;
            }
        }
    }

    fn accept(&mut self, request: WorkerRequest) {
        match request {
            WorkerRequest::Compile(request) => {
                self.view.look_at(&request.visible);
                self.next_request = Some(request);
            }
            WorkerRequest::View { visible, whole } => {
                self.view.look_at(&visible);
                self.view.want_whole(whole);
                self.view_changed = true;
            }
        }
    }

    fn wait_for_request(&mut self) -> Option<WorkerRequest> {
        if self.unsaved.is_some() {
            match self.requests.recv_timeout(SAVE_DELAY) {
                Ok(request) => return Some(request),
                Err(RecvTimeoutError::Timeout) => self.save_preview(),
                Err(RecvTimeoutError::Disconnected) => {
                    self.save_preview();
                    return None;
                }
            }
        }
        self.requests.recv().ok()
    }

    fn save_preview(&mut self) {
        if let Some((entrypoint, compiled)) = self.unsaved.take() {
            let _ = catch_unwind(AssertUnwindSafe(|| saved::save(&self.app, &self.path, &entrypoint, &compiled.document)));
        }
    }

    fn show_saved_preview(&mut self, entrypoint: &str) {
        if std::mem::replace(&mut self.started, true) {
            return;
        }
        if let Some(SavedPreview { pages, stats }) = saved::load(&self.app, &self.path, entrypoint) {
            let _ = self.channel.send(LiveMessage::Cached { pages, stats });
        }
    }

    fn superseded(&mut self) -> bool {
        while let Ok(request) = self.requests.try_recv() {
            self.accept(request);
        }
        self.next_request.is_some()
    }

    fn fail(&self, seq: u64, diagnostics: Vec<Diagnostic>) {
        let _ = self.channel.send(LiveMessage::Failed { seq, diagnostics });
    }

    fn compile(&mut self, request: LiveRequest) {
        let seq = request.seq;
        let store = self.app.state::<Store>();
        let input = workspace::target_compile_input(&self.app, &store, &self.path, request.entrypoint, request.overrides);
        let (entrypoint, files) = match input {
            Ok(input) => input,
            Err(message) => return self.fail(seq, vec![Diagnostic::error(message)]),
        };

        self.show_saved_preview(&entrypoint);
        let opened_file = entrypoint.clone();
        let locatable = !latex::is_latex_file(&entrypoint);
        let latex_stats = tectonic::source_stats(&entrypoint, &files);
        let (entrypoint, files) = match tectonic::typst_input(entrypoint, files) {
            Ok(input) => input,
            Err(problems) => return self.fail(seq, problems),
        };
        let world = ProjectWorld::with_sources(entrypoint, self.files.refresh(files), false, self.sources.clone());
        let Warned { output, warnings } = typst::compile::<PagedDocument>(&world);
        let document = match output {
            Ok(document) => document,
            Err(errors) => return self.fail(seq, diagnostics::collect(&world, locatable, errors)),
        };
        let warnings = diagnostics::collect(&world, locatable, warnings);
        let compiled = Arc::new(Compiled { seq, world, document });
        self.unsaved = Some((opened_file, compiled.clone()));
        let page_count = compiled.document.pages().len();
        let stats = match latex_stats {
            Some(stats) => DocumentStats { pages: page_count, ..stats },
            None => extract_stats(&compiled.document),
        };
        self.deliver(locatable, warnings, stats, compiled);
    }

    fn deliver(&mut self, locatable: bool, diagnostics: Vec<Diagnostic>, stats: DocumentStats, compiled: Arc<Compiled>) {
        let Compiled { seq, world, document } = &*compiled;
        let hashes = drawing::page_hashes(document, &svg_options(document));
        let current: HashSet<&String> = hashes.iter().collect();
        self.held.retain(|hash| current.contains(hash));
        let visible = drawing::missing(&hashes, &self.held, &self.view.visible(hashes.len()));

        let pages = self.draw(document, &hashes, &visible);
        let latest = locatable.then(|| compiled.clone());
        *self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = latest;
        let sizes = drawing::page_sizes(document);
        let _ = self.channel.send(LiveMessage::Update { seq: *seq, hashes: hashes.clone(), sizes, pages, stats, diagnostics });
        self.shown = Some(Shown { compiled: compiled.clone(), hashes: Arc::new(hashes) });

        self.draw_wanted();
        if self.superseded() {
            return;
        }
        let notes = speaker_notes::page_notes(world, document);
        let _ = self.channel.send(LiveMessage::Notes { seq: *seq, notes });
    }

    fn draw_wanted(&mut self) {
        while !self.superseded() {
            let Some(Shown { compiled, hashes }) = self.shown.clone() else {
                return;
            };
            let mut missing = drawing::missing(&hashes, &self.held, &self.view.wanted(hashes.len()));
            if missing.is_empty() {
                return;
            }
            missing.truncate(PAGES_PER_BATCH);
            let pages = self.draw(&compiled.document, &hashes, &missing);
            let _ = self.channel.send(LiveMessage::More { pages });
        }
    }

    fn draw(&mut self, document: &PagedDocument, hashes: &[String], indices: &[usize]) -> HashMap<String, String> {
        let pages: HashMap<String, String> = drawing::draw(document, &svg_options(document), indices)
            .into_iter()
            .map(|(index, svg)| (hashes[index].clone(), svg))
            .collect();
        self.held.extend(pages.keys().cloned());
        pages
    }
}
