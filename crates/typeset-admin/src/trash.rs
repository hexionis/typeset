//! Deleted pages and pictures, kept until they are thrown away: each a JSON
//! file in `.typeset/admin/trash/`, which `typeset clean` leaves alone. A
//! picture itself is beside it (`.bin`).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::access::random_hex;
use crate::changes::Changes;
use crate::files::{FileError, SiteFiles, SitePath};
use crate::media::MAX_PICTURE;

/// A page or a picture in the trash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Deleted {
    /// Names it here.
    #[serde(default)]
    pub(crate) id: String,
    pub(crate) path: String,
    pub(crate) title: Option<String>,
    /// When it was deleted, in milliseconds since 1970.
    pub(crate) at: u64,
    pub(crate) text: String,
    #[serde(default)]
    pub(crate) is_picture: bool,
}

pub(crate) struct Trash {
    folder: PathBuf,
}

impl Trash {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            folder: root.join(".typeset/admin/trash"),
        }
    }

    /// The deleted pages, the last one first.
    pub(crate) fn list(&self) -> Vec<Deleted> {
        let entries = fs::read_dir(&self.folder).into_iter().flatten();
        let mut found: Vec<Deleted> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                self.read(name.strip_suffix(".json")?)
            })
            .collect();
        found.sort_by(|a, b| (b.at, &a.path).cmp(&(a.at, &b.path)));
        found
    }

    fn read(&self, id: &str) -> Option<Deleted> {
        let deleted = fs::read(self.file(id)?).ok()?;
        let deleted: Deleted = serde_json::from_slice(&deleted).ok()?;
        Some(Deleted {
            id: id.to_owned(),
            ..deleted
        })
    }

    /// The file of the page `id`; none if that is no name of one.
    fn file(&self, id: &str) -> Option<PathBuf> {
        let plain = !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_hexdigit());
        plain.then(|| self.folder.join(format!("{id}.json")))
    }

    /// Deletes a picture; what it is comes back without its contents.
    pub(crate) fn put_picture(
        &self,
        files: &SiteFiles,
        path: &str,
        at: u64,
    ) -> Result<Deleted, FileError> {
        let at_path = SitePath::new(path)?;
        let data = files.read(&at_path, MAX_PICTURE)?;
        let deleted = Deleted {
            id: random_hex::<8>(),
            path: path.to_owned(),
            title: None,
            at,
            text: String::new(),
            is_picture: true,
        };
        let done = fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.folder.join(format!("{}.bin", deleted.id)), data))
            .map_err(|source| FileError::Io {
                what: "keep",
                path: path.to_owned(),
                source,
            })
            .and_then(|()| self.keep(&deleted))
            .and_then(|()| files.remove(&at_path));
        if let Err(err) = done {
            self.forget(&deleted.id);
            return Err(err);
        }
        Ok(deleted)
    }

    /// Deletes pages, all or none: they are here before they are gone there.
    pub(crate) fn put(
        &self,
        files: &SiteFiles,
        pages: &[(String, Option<String>)],
        at: u64,
    ) -> Result<Vec<Deleted>, FileError> {
        let mut changes = Changes::new(files);
        let mut kept = Vec::new();
        for (path, title) in pages {
            let at_path = SitePath::new(path)?;
            kept.push(Deleted {
                id: random_hex::<8>(),
                path: path.clone(),
                title: title.clone(),
                at,
                text: changes.expect(&at_path)?,
                is_picture: false,
            });
            changes.set(&at_path, None)?;
        }
        let done = kept
            .iter()
            .try_for_each(|deleted| self.keep(deleted))
            .and_then(|()| changes.make().map(|_| ()));
        if let Err(err) = done {
            for deleted in &kept {
                self.forget(&deleted.id);
            }
            return Err(err);
        }
        Ok(kept)
    }

    fn keep(&self, deleted: &Deleted) -> Result<(), FileError> {
        let write = || {
            fs::create_dir_all(&self.folder)?;
            let json = serde_json::to_vec(deleted)?;
            let file = self.folder.join(format!("{}.json", deleted.id));
            fs::write(file, json)
        };
        write().map_err(|source| FileError::Io {
            what: "keep",
            path: deleted.path.clone(),
            source,
        })
    }

    fn forget(&self, id: &str) {
        if let Some(file) = self.file(id) {
            let _ = fs::remove_file(file.with_extension("bin"));
            let _ = fs::remove_file(file);
        }
    }

    /// Puts them back where they were, the pages all or none. A file that is there
    /// now is not written over.
    pub(crate) fn restore(&self, files: &SiteFiles, ids: &[String]) -> Result<(), FileError> {
        let mut changes = Changes::new(files);
        let mut pictures = Vec::new();
        for id in ids {
            let deleted = self
                .read(id)
                .ok_or_else(|| FileError::Missing(id.clone()))?;
            let path = SitePath::new(&deleted.path)?;
            if deleted.is_picture {
                pictures.push((id, path));
                continue;
            }
            if changes.text(&path)?.is_some() {
                let current = files.read_text(&path).ok();
                return Err(FileError::Conflict { current });
            }
            changes.set(&path, Some(deleted.text))?;
        }
        for (id, path) in pictures {
            let data = fs::read(self.folder.join(format!("{id}.bin")))
                .map_err(|_| FileError::Missing(id.clone()))?;
            files.create(&path, &data)?;
        }
        changes.make()?;
        for id in ids {
            self.forget(id);
        }
        Ok(())
    }

    /// Deletes them for good.
    /// Returns the pages that are nowhere now.
    pub(crate) fn empty(&self, files: &SiteFiles, ids: &[String]) -> Vec<String> {
        let mut gone: Vec<String> = ids
            .iter()
            .filter_map(|id| self.read(id))
            .map(|it| it.path)
            .collect();
        for id in ids {
            self.forget(id);
        }
        let left = self.list();
        gone.retain(|path| {
            let there = SitePath::new(path).and_then(|path| files.read_text(&path));
            matches!(there, Err(FileError::Missing(_))) && left.iter().all(|it| it.path != *path)
        });
        gone
    }
}
