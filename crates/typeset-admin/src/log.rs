//! What happened in the panel on a server, for its owner: who came in and
//! who tried to, which files were written, what was published. One JSON
//! object per line in `log.jsonl`, beside the login. No passwords, no codes,
//! nothing of what the files hold.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::login::now;

/// When the log is so large, a new one begins; the one before is kept.
const LARGE: u64 = 1024 * 1024;

/// How many lines the panel shows.
const SHOWN: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum What {
    Entered,
    /// A wrong password or code.
    Refused,
    Left,
    /// Sessions were ended by the one that did it.
    Ended,
    Wrote,
    Deleted,
    Published,
    /// What others published was taken in.
    Pulled,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Line {
    at: u64,
    what: What,
    /// The browser, the file or the note of the release.
    about: String,
}

pub(crate) struct Log {
    file: PathBuf,
    writing: Mutex<()>,
}

impl Log {
    pub(crate) fn new(folder: &std::path::Path) -> Self {
        Self {
            file: folder.join("log.jsonl"),
            writing: Mutex::default(),
        }
    }

    /// Adds a line. What happened has happened: that it cannot be written
    /// down is said on the terminal only.
    pub(crate) fn note(&self, what: What, about: &str) {
        let line = Line {
            at: now(),
            what,
            about: about.chars().take(300).collect(),
        };
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(err) = self.add(&line) {
            let file = self.file.display();
            let _ = writeln!(std::io::stderr(), "cannot write `{file}`: {err}");
        }
    }

    fn add(&self, line: &Line) -> std::io::Result<()> {
        if fs::metadata(&self.file).is_ok_and(|it| it.len() > LARGE) {
            fs::rename(&self.file, self.file.with_extension("old.jsonl"))?;
        }
        let mut line = serde_json::to_vec(line)?;
        line.push(b'\n');
        OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(&self.file)?
            .write_all(&line)
    }

    /// The last lines, the newest first.
    pub(crate) fn last(&self) -> Vec<Line> {
        let text = fs::read_to_string(&self.file).unwrap_or_default();
        let lines = text.lines().rev().take(SHOWN);
        lines
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }
}
