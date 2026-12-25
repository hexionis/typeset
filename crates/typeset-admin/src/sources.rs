//! The sources the site's pages cite, for the editor. Those that are written
//! here are in one file for the whole site.

use serde::{Deserialize, Serialize};
use typeset_typst::sources::{Source, sources, with_source};
use typeset_typst::writing::bibliography;

use crate::changes::Changes;
use crate::data::DataError;
use crate::files::{FileError, SiteFiles, SitePath};

/// Where the sources are that are written in the panel.
const FILE: &str = "data/sources.yml";

/// A file with sources.
#[derive(Debug, Serialize)]
pub(crate) struct SourceFile {
    /// As a page names it: from the root of the site.
    path: String,
    /// The page reads its sources from it.
    is_read: bool,
    /// It is the one that sources are written into here.
    is_own: bool,
    sources: Vec<Source>,
    /// Why there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ToList {
    /// The page, and its text.
    path: String,
    text: String,
}

/// A source with a key takes the place of the one that has it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewSource {
    source: Source,
    /// Keys that the page knows from elsewhere.
    #[serde(default)]
    taken: Vec<String>,
}

/// The files the page reads its sources from, and the one of the site.
pub(crate) fn list(files: &SiteFiles, page: &ToList) -> Result<Vec<SourceFile>, DataError> {
    let mut found = Vec::new();
    for name in bibliography(&page.text) {
        let file = if let Some(path) = name.strip_prefix('/') {
            path.to_owned()
        } else {
            within(&page.path, &name)
        };
        found.push(read(files, &file, true)?);
    }
    if !found.iter().any(|it| it.is_own) {
        found.push(read(files, FILE, false)?);
    }
    Ok(found)
}

/// The path that `name` means in the page `page`.
fn within(page: &str, name: &str) -> String {
    let mut parts: Vec<&str> = page.split('/').collect();
    parts.pop();
    for part in name.split('/') {
        match part {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

fn read(files: &SiteFiles, path: &str, is_read: bool) -> Result<SourceFile, DataError> {
    let is_own = path == FILE;
    let text = SitePath::new(path).and_then(|path| files.read_text(&path));
    let found = match text {
        Ok(file) => {
            let extension = path.rsplit('.').next().unwrap_or_default();
            sources(&file.text, extension.eq_ignore_ascii_case("bib"))
        }
        Err(FileError::Missing(_)) if is_own => Ok(Vec::new()),
        Err(err @ FileError::Io { .. }) => return Err(err.into()),
        Err(err) => Err(err.to_string()),
    };
    let (sources, error) = match found {
        Ok(sources) => (sources, None),
        Err(error) => (Vec::new(), Some(error)),
    };
    Ok(SourceFile {
        path: format!("/{path}"),
        is_read,
        is_own,
        sources,
        error,
    })
}

/// Writes `new` into the site's file. Returns what it is cited by.
pub(crate) fn save(files: &SiteFiles, new: &NewSource) -> Result<String, DataError> {
    let path = SitePath::new(FILE)?;
    let mut changes = Changes::new(files);
    let text = changes.text(&path)?.unwrap_or_default();
    let (text, key) = with_source(&text, &new.source, &new.taken).map_err(DataError::Unwritable)?;
    changes.set(&path, Some(text))?;
    changes.make()?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_those_of_the_page() {
        assert_eq!(within("content/a/b.typ", "refs.bib"), "content/a/refs.bib");
        assert_eq!(within("content/a/b.typ", "../../data/x.yml"), "data/x.yml");
    }
}
