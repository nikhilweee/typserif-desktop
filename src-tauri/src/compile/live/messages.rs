use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
        pages: HashMap<String, String>,
        stats: DocumentStats,
        diagnostics: Vec<Diagnostic>,
    },
    Rest {
        seq: u64,
        pages: HashMap<String, String>,
        notes: Option<Vec<Option<Note>>>,
    },
    Failed {
        seq: u64,
        diagnostics: Vec<Diagnostic>,
    },
}
