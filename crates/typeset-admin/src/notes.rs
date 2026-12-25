//! What the author tells themselves about a page. It is no part of the site:
//! a JSON file for each page in `.typeset/admin/notes/`, which neither git nor
//! `typeset clean` touches.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::files::FileError;
use crate::history::{name_of, write};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Note {
    id: String,
    text: String,
    /// When it was written, in milliseconds since 1970.
    at: u64,
    /// Where the part is that it is about, in UTF-16 units, and how that
    /// begins: it finds the part again if the page was changed elsewhere.
    start: usize,
    near: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Notes {
    /// For whoever looks into the file.
    path: String,
    notes: Vec<Note>,
}

pub(crate) struct NoteFiles {
    folder: PathBuf,
}

impl NoteFiles {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            folder: root.join(".typeset/admin/notes"),
        }
    }

    fn file(&self, path: &str) -> PathBuf {
        self.folder.join(format!("{}.json", name_of(path)))
    }

    pub(crate) fn read(&self, path: &str) -> Vec<Note> {
        let notes = fs::read(self.file(path)).ok();
        let notes = notes.and_then(|it| serde_json::from_slice::<Notes>(&it).ok());
        notes.unwrap_or_default().notes
    }

    pub(crate) fn save(&self, path: &str, notes: Vec<Note>) -> Result<(), FileError> {
        let file = self.file(path);
        let write = || {
            if notes.is_empty() {
                return match fs::remove_file(&file) {
                    Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
                    _ => Ok(()),
                };
            }
            fs::create_dir_all(&self.folder)?;
            let notes = Notes {
                path: path.to_owned(),
                notes,
            };
            write(&file, &serde_json::to_vec_pretty(&notes)?)
        };
        write().map_err(|source| FileError::Io {
            what: "keep the notes of",
            path: path.to_owned(),
            source,
        })
    }

    /// The page is somewhere else now, and its notes with it.
    pub(crate) fn moved(&self, from: &str, to: &str) {
        let mut notes = self.read(from);
        if notes.is_empty() {
            return;
        }
        notes.extend(self.read(to));
        if self.save(to, notes).is_ok() {
            self.forget(from);
        }
    }

    /// The page is gone for good.
    pub(crate) fn forget(&self, path: &str) {
        let _ = fs::remove_file(self.file(path));
    }
}
