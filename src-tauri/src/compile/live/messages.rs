use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::drawing::PageSize;
use crate::compile::compiler::DocumentStats;
use crate::compile::diagnostics::Diagnostic;
use crate::compile::speaker_notes::Note;

#[derive(Deserialize)]
pub struct LiveRequest {
    pub seq: u64,
    pub entrypoint: Option<String>,
    pub overrides: Option<HashMap<String, String>>,
    pub visible: Vec<usize>,
}

pub enum WorkerRequest {
    Compile(LiveRequest),
    View { visible: Vec<usize>, whole: bool },
}

#[derive(Serialize, Clone)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum LiveMessage {
    Cached {
        pages: Vec<String>,
        stats: DocumentStats,
    },
    Update {
        seq: u64,
        hashes: Vec<String>,
        sizes: Vec<PageSize>,
        pages: HashMap<String, String>,
        stats: DocumentStats,
        diagnostics: Vec<Diagnostic>,
    },
    More {
        pages: HashMap<String, String>,
    },
    Notes {
        seq: u64,
        notes: Option<Vec<Option<Note>>>,
    },
    Failed {
        seq: u64,
        diagnostics: Vec<Diagnostic>,
    },
}
