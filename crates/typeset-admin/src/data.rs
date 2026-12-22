//! The site's data files (`data/`) as tables and forms.
//!
//! - What the interface sends is the whole contents ([`rewrite`]); only what
//!   changed is written, comments and order stay.
//! - A text the site could not be built with is not saved: its schema is
//!   checked first. What the file refers to is checked by the build.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use typeset_site::Site;
use typeset_site::data_form::{DataProblem, DataSource};
use typeset_site::form::Input;
use typeset_site::rewrite::{self, WRITABLE};
use typeset_site::site::slash_path;

use crate::changes::{Changes, Edited};
use crate::files::{FileError, SiteFiles, SitePath};
use crate::media::site_texts;
use crate::panel::Panel;

/// A data file in the list.
#[derive(Debug, Serialize)]
pub(crate) struct DataFile {
    name: String,
    path: String,
    /// How many items it has: in the file itself, or its only list.
    count: Option<usize>,
    /// It cannot be read.
    broken: bool,
    /// The files that read it, as far as they name it.
    used_in: Vec<String>,
}

pub(crate) fn list(root: &Path) -> Vec<DataFile> {
    let sources = DataSource::all(root);
    let names: Vec<[String; 4]> = sources.iter().map(|it| namings(&it.name)).collect();
    let mut used: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    if !sources.is_empty() {
        site_texts(root, &mut |path, text| {
            if path.starts_with("data/") || !text.contains("data") {
                return;
            }
            for (i, names) in names.iter().enumerate() {
                if names.iter().any(|name| is_named(text, name)) {
                    used.entry(i).or_default().push(path.to_owned());
                }
            }
        });
    }
    let file = |(i, source): (usize, DataSource)| {
        let text = fs::read_to_string(root.join(&source.path)).unwrap_or_default();
        let value = source.read(None, &text);
        DataFile {
            path: slash_path(&source.path),
            count: value.as_ref().and_then(count),
            broken: value.is_none(),
            used_in: used.remove(&i).unwrap_or_default(),
            name: source.name,
        }
    };
    sources.into_iter().enumerate().map(file).collect()
}

/// How pages and scripts, templates and `_from_data.toml` name a data file.
fn namings(name: &str) -> [String; 4] {
    [
        format!("data-file(\"{name}\""),
        format!("typeset/data/{name}"),
        format!("data.{}", name.replace('/', ".")),
        format!("data = \"{name}"),
    ]
}

/// Whether `name` is in `text`, not as the start of a longer one.
fn is_named(text: &str, name: &str) -> bool {
    let continues = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/');
    text.match_indices(name)
        .any(|(at, _)| !text[at + name.len()..].starts_with(continues))
}

fn count(value: &Value) -> Option<usize> {
    if let Some(items) = value.as_array() {
        return Some(items.len());
    }
    let mut lists = value.as_object()?.values().filter_map(Value::as_array);
    let first = lists.next()?;
    lists.next().is_none().then_some(first.len())
}

/// A data file as it was opened.
#[derive(Debug, Serialize)]
pub(crate) struct Opened {
    path: String,
    text: String,
    hash: String,
    /// Its values can be written; else only its text.
    writable: bool,
    /// What is in it; none if it cannot be read.
    value: Option<Value>,
    /// What can be in it; none if the site cannot be read.
    input: Option<Input>,
    problems: Vec<DataProblem>,
}

fn source(root: &Path, path: &str) -> Result<DataSource, FileError> {
    DataSource::all(root)
        .into_iter()
        .find(|source| slash_path(&source.path) == path)
        .ok_or_else(|| FileError::Missing(path.to_owned()))
}

pub(crate) fn open(panel: &Panel, path: &str) -> Result<Opened, FileError> {
    let source = source(&panel.root, path)?;
    let file = panel.files.read_text(&SitePath::new(path)?)?;
    let opened = |site: Option<&Site>| {
        let value = source.read(site, &file.text);
        Opened {
            path: file.path.clone(),
            writable: WRITABLE.contains(&source.extension.as_str()),
            input: site
                .zip(value.as_ref())
                .map(|(site, value)| source.input(site, value)),
            value,
            problems: source.check(site, &file.text),
            text: file.text.clone(),
            hash: file.hash.clone(),
        }
    };
    Ok(panel.desk.with_or_without_site(opened))
}

/// What a data file is to become.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewData {
    path: String,
    /// The version `value` was made from.
    base: String,
    /// All of its values, or its text.
    value: Option<Value>,
    text: Option<String>,
    /// Only says what would be written.
    #[serde(default)]
    dry: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct Written {
    pub(crate) text: String,
    /// With one of these, nothing is saved.
    pub(crate) problems: Vec<DataProblem>,
    pub(crate) files: Option<Vec<Edited>>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum DataError {
    #[error(transparent)]
    File(#[from] FileError),
    #[error("{0}")]
    Unwritable(String),
}

pub(crate) fn write(panel: &Panel, new: &NewData) -> Result<Written, DataError> {
    let source = source(&panel.root, &new.path)?;
    let path = SitePath::new(&new.path)?;
    let file = expect(&panel.files, &path, &new.base)?;
    let text = match (&new.value, &new.text) {
        (Some(value), None) => {
            rewrite::rewrite(&source.extension, &file, value).map_err(DataError::Unwritable)?
        }
        (None, Some(text)) => text.clone(),
        _ => return Err(DataError::Unwritable("either `value` or `text`".into())),
    };
    let problems = panel
        .desk
        .with_or_without_site(|site| source.check(site, &text));
    let files = if new.dry || !problems.is_empty() {
        None
    } else {
        let mut changes = Changes::new(&panel.files);
        changes.set(&path, Some(text.clone()))?;
        Some(changes.make()?)
    };
    Ok(Written {
        text,
        problems,
        files,
    })
}

/// The text of a file that is still the version `base`.
pub(crate) fn expect(files: &SiteFiles, path: &SitePath, base: &str) -> Result<String, FileError> {
    let file = files.read_text(path)?;
    if file.hash == base {
        Ok(file.text)
    } else {
        Err(FileError::Conflict {
            current: Some(file),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_named_by_its_whole_name() {
        assert!(is_named("{% for x in data.team.members %}", "data.team"));
        assert!(!is_named("data.teams", "data.team"));
        assert!(!is_named("#data-file(\"org/team\")", &namings("team")[0]));
        assert!(is_named("#data-file(\"team\")", &namings("team")[0]));
        assert_eq!(count(&serde_json::json!({ "a": 1, "b": [1, 2] })), Some(2));
        assert_eq!(count(&serde_json::json!({ "a": [], "b": [1] })), None);
    }
}
