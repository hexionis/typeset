//! Changes to several files of the site at once: all are made, or none.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::files::{FileError, SiteFiles, SitePath, TextFile};

/// A file that was changed, for undoing it: `before` in place of `hash`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edited {
    pub(crate) path: String,
    /// The version it is now; none if it is gone.
    pub(crate) hash: Option<String>,
    /// What it was; none if it is new.
    pub(crate) before: Option<String>,
}

/// The site's text files as they are to become. Nothing is written before
/// [`Changes::make`].
pub(crate) struct Changes<'a> {
    files: &'a SiteFiles,
    /// By path; in the order of the paths.
    changed: BTreeMap<String, Change>,
}

struct Change {
    path: SitePath,
    /// The file as it was opened; none if there was none.
    before: Option<TextFile>,
    after: Option<String>,
}

impl<'a> Changes<'a> {
    pub(crate) fn new(files: &'a SiteFiles) -> Self {
        Self {
            files,
            changed: BTreeMap::new(),
        }
    }

    /// The text of a file with the changes so far; none if there is no such
    /// file.
    pub(crate) fn text(&self, path: &SitePath) -> Result<Option<String>, FileError> {
        match self.changed.get(path.as_str()) {
            Some(change) => Ok(change.after.clone()),
            None => Ok(self.read(path)?.map(|file| file.text)),
        }
    }

    /// The text of a file that has to be there.
    pub(crate) fn expect(&self, path: &SitePath) -> Result<String, FileError> {
        self.text(path)?
            .ok_or_else(|| FileError::Missing(path.as_str().to_owned()))
    }

    /// Gives a file another text; none deletes it.
    pub(crate) fn set(&mut self, path: &SitePath, text: Option<String>) -> Result<(), FileError> {
        if let Some(change) = self.changed.get_mut(path.as_str()) {
            change.after = text;
            return Ok(());
        }
        let change = Change {
            path: path.clone(),
            before: self.read(path)?,
            after: text,
        };
        self.changed.insert(path.as_str().to_owned(), change);
        Ok(())
    }

    fn read(&self, path: &SitePath) -> Result<Option<TextFile>, FileError> {
        match self.files.read_text(path) {
            Ok(file) => Ok(Some(file)),
            Err(FileError::Missing(_)) => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Writes the files, new and changed ones before the others are deleted:
    /// whatever happens, no text is lost.
    pub(crate) fn make(self) -> Result<Vec<Edited>, FileError> {
        let (writes, deletes): (Vec<_>, Vec<_>) = self
            .changed
            .into_values()
            .filter(|change| change.before.as_ref().map(|it| &it.text) != change.after.as_ref())
            .partition(|change| change.after.is_some());
        let mut done: Vec<(SitePath, Edited)> = Vec::new();
        for change in writes.into_iter().chain(deletes) {
            let base = change.before.as_ref().map(|file| file.hash.as_str());
            match replace(self.files, &change.path, base, change.after.as_deref()) {
                Ok(hash) => {
                    let edited = Edited {
                        path: change.path.as_str().to_owned(),
                        hash,
                        before: change.before.map(|file| file.text),
                    };
                    done.push((change.path, edited));
                }
                Err(err) => {
                    for (path, edited) in done.iter().rev() {
                        let before = edited.before.as_deref();
                        let _ = replace(self.files, path, edited.hash.as_deref(), before);
                    }
                    return Err(err);
                }
            }
        }
        Ok(done.into_iter().map(|(_, edited)| edited).collect())
    }
}

/// Puts `text` in place of the version `base`; the new version.
fn replace(
    files: &SiteFiles,
    path: &SitePath,
    base: Option<&str>,
    text: Option<&str>,
) -> Result<Option<String>, FileError> {
    match (base, text) {
        (_, Some(text)) => files.save_text(path, text, base).map(Some),
        (Some(base), None) => files.delete(path, base).map(|()| None),
        (None, None) => Ok(None),
    }
}

/// Takes `edited` back, if none of the files changed since. What it returns
/// takes that back.
pub(crate) fn undo(files: &SiteFiles, edited: &[Edited]) -> Result<Vec<Edited>, FileError> {
    let mut changes = Changes::new(files);
    for edited in edited {
        let path = SitePath::new(&edited.path)?;
        let current = changes.read(&path)?;
        if current.as_ref().map(|file| &file.hash) != edited.hash.as_ref() {
            return Err(FileError::Conflict { current });
        }
        changes.set(&path, edited.before.clone())?;
    }
    changes.make()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn made_and_undone_together() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let files = SiteFiles::open(root).unwrap();
        let at = |path: &str| SitePath::new(path).unwrap();
        let read = |path: &str| fs::read_to_string(root.join(path)).ok();
        fs::write(root.join("a.typ"), "A").unwrap();
        fs::write(root.join("b.typ"), "B").unwrap();

        let mut changes = Changes::new(&files);
        changes.set(&at("a.typ"), None).unwrap();
        changes.set(&at("b.typ"), Some("B2".into())).unwrap();
        changes.set(&at("new/a.typ"), Some("A".into())).unwrap();
        assert_eq!(changes.text(&at("a.typ")).unwrap(), None);
        let done = changes.make().unwrap();
        assert_eq!(done.len(), 3);
        assert_eq!(read("a.typ"), None);
        assert_eq!(read("b.typ").as_deref(), Some("B2"));
        assert_eq!(read("new/a.typ").as_deref(), Some("A"));

        let redo = undo(&files, &done).unwrap();
        assert_eq!(read("a.typ").as_deref(), Some("A"));
        assert_eq!(read("b.typ").as_deref(), Some("B"));
        assert_eq!(read("new/a.typ"), None);

        // Not over what somebody wrote since: then nothing is taken back.
        let done = undo(&files, &redo).unwrap();
        fs::write(root.join("b.typ"), "Mine").unwrap();
        assert!(matches!(
            undo(&files, &done),
            Err(FileError::Conflict { .. })
        ));
        assert_eq!(read("a.typ"), None);
        assert_eq!(read("b.typ").as_deref(), Some("Mine"));
    }

    #[test]
    fn a_failure_leaves_everything() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let files = SiteFiles::open(root).unwrap();
        fs::write(root.join("a.typ"), "A").unwrap();
        fs::write(root.join("b.typ"), "B").unwrap();
        let mut changes = Changes::new(&files);
        for path in ["a.typ", "b.typ"] {
            let path = SitePath::new(path).unwrap();
            changes.set(&path, Some("X".into())).unwrap();
        }
        fs::write(root.join("b.typ"), "Mine").unwrap();
        assert!(changes.make().is_err());
        assert_eq!(fs::read_to_string(root.join("a.typ")).unwrap(), "A");
        assert_eq!(fs::read_to_string(root.join("b.typ")).unwrap(), "Mine");
    }
}
