use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};
use typst::diag::Warned;
use typst::format::Complete;
use typst_layout::PagedDocument;
use typst_svg::SvgOptions;

use super::drawing;
use super::files::ReusedFiles;
use super::messages::{LiveMessage, LiveRequest};
use super::saved::{self, SavedPreview};
use crate::compile::compiler::{extract_stats, svg_options, DocumentStats};
use crate::db::Store;
use crate::compile::diagnostics::{self, Diagnostic};
use crate::compile::world::{ProjectWorld, SourceCache};
use crate::{compile::latex, compile::speaker_notes, compile::tectonic, drive::workspace};

const STACK_BYTES: usize = 64 * 1024 * 1024;
const SAVE_DELAY: Duration = Duration::from_secs(5);

pub struct Compiled {
    pub seq: u64,
    pub world: ProjectWorld,
    pub document: PagedDocument,
}

type LatestCompiled = Arc<Mutex<Option<Arc<Compiled>>>>;

pub struct Session {
    requests: Sender<LiveRequest>,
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
            started: false,
            unsaved: None,
        };
        std::thread::Builder::new()
            .name("live-preview".to_string())
            .stack_size(STACK_BYTES)
            .spawn(move || worker.run())?;
        Ok(Self { requests, latest })
    }

    pub fn request(&self, request: LiveRequest) -> Result<(), String> {
        self.requests.send(request).map_err(|_| "The preview has stopped".to_string())
    }

    pub fn compiled(&self, seq: u64) -> Option<Arc<Compiled>> {
        let latest = self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        latest.clone().filter(|compiled| compiled.seq == seq)
    }
}

struct Worker {
    app: AppHandle,
    path: String,
    channel: Channel<LiveMessage>,
    requests: Receiver<LiveRequest>,
    next_request: Option<LiveRequest>,
    latest: LatestCompiled,
    files: ReusedFiles,
    sources: SourceCache,
    held: HashSet<String>,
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
                self.fail(seq, vec![Diagnostic::error("The compiler stopped unexpectedly".to_string())]);
            }
        }
    }

    fn newest_request(&mut self) -> Option<LiveRequest> {
        let mut request = match self.next_request.take() {
            Some(request) => request,
            None => self.wait_for_request()?,
        };
        while let Ok(newer) = self.requests.try_recv() {
            request = newer;
        }
        Some(request)
    }

    fn wait_for_request(&mut self) -> Option<LiveRequest> {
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
        if self.next_request.is_none() {
            self.next_request = self.requests.try_recv().ok();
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
        self.deliver(request.visible, locatable, warnings, stats, compiled);
    }

    fn deliver(&mut self, visible_pages: Vec<usize>, locatable: bool, diagnostics: Vec<Diagnostic>, stats: DocumentStats, compiled: Arc<Compiled>) {
        let Compiled { seq, world, document } = &*compiled;
        let options = svg_options(document);
        let hashes = drawing::page_hashes(document, &options);
        let current: HashSet<&String> = hashes.iter().collect();
        self.held.retain(|hash| current.contains(hash));
        let order = drawing::drawing_order(&hashes, &self.held, &visible_pages);

        let pages = self.draw(document, &options, &hashes, &order.visible);
        let latest = locatable.then(|| compiled.clone());
        *self.latest.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = latest;
        let _ = self.channel.send(LiveMessage::Update { seq: *seq, hashes: hashes.clone(), pages, stats, diagnostics });

        if self.superseded() {
            return;
        }
        let pages = self.draw(document, &options, &hashes, &order.remaining);
        let notes = speaker_notes::page_notes(world, document);
        let _ = self.channel.send(LiveMessage::Rest { seq: *seq, pages, notes });
    }

    fn draw(&mut self, document: &PagedDocument, options: &SvgOptions<Complete>, hashes: &[String], indices: &[usize]) -> HashMap<String, String> {
        let pages: HashMap<String, String> = drawing::draw(document, options, indices)
            .into_iter()
            .map(|(index, svg)| (hashes[index].clone(), svg))
            .collect();
        self.held.extend(pages.keys().cloned());
        pages
    }
}
