//! The log of calls a studio keeps beside its painting. It outlives a crash, so
//! a runner can tell from it how a run went.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::mixes::Recipe;

/// One call from the painter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Call {
    /// The turn it cost. A preview or a refused call costs none and repeats the
    /// last.
    pub turn: u32,
    pub tool: String,
    /// It came after the limit or after finish.
    pub refused: bool,
    /// It did nothing, because it was refused or something was wrong with it.
    pub failed: bool,
    /// Time the studio took to answer.
    pub seconds: f64,
    /// Mixes a painted passage named, as the painter wrote them, with those of
    /// the preview it took groups from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mixes: Option<BTreeMap<String, Recipe>>,
    /// Tubes the painter asked for and got.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tubes: Option<Vec<String>>,
}

/// A painting's log, held by its studio for as long as the studio runs.
pub struct Log(File);

impl Log {
    /// Starts a log beside a painting. Refuses one that exists.
    pub(crate) fn create(painting: &Path) -> io::Result<Self> {
        let file = File::create_new(path(painting))?;
        file.lock()?;
        Ok(Self(file))
    }

    pub(crate) fn add(&mut self, call: &Call) -> io::Result<()> {
        writeln!(self.0, "{}", serde_json::to_string(call)?)
    }

    /// Waits until the painting's studio has closed, then reads its log. None
    /// if no studio ever opened the painting.
    pub fn read_closed(painting: &Path) -> io::Result<Option<Vec<Call>>> {
        let file = match File::open(path(painting)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        file.lock_shared()?;
        let lines = BufReader::new(file).lines();
        lines
            .map(|line| Ok(serde_json::from_str(&line?)?))
            .collect::<io::Result<_>>()
            .map(Some)
    }
}

fn path(painting: &Path) -> PathBuf {
    painting.with_extension("calls.jsonl")
}

/// Where a painting's notes are kept.
pub fn notes_path(painting: &Path) -> PathBuf {
    painting.with_extension("notes.jsonl")
}
