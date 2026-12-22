//! The site's settings, `site.toml`, as a form and as the file it is.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use typeset_site::config::CONFIG_FILE;
use typeset_site::data_form::DataProblem;
use typeset_site::form::FormField;
use typeset_site::rewrite::{read_toml, rewrite_toml};
use typeset_site::settings_form;

use crate::changes::Changes;
use crate::data::{DataError, Written, expect};
use crate::files::{FileError, SitePath};
use crate::panel::Panel;

#[derive(Debug, Serialize)]
pub(crate) struct Settings {
    text: String,
    hash: String,
    /// What is in it; none if it cannot be read.
    value: Option<Value>,
    fields: Vec<FormField>,
    problems: Vec<DataProblem>,
}

pub(crate) fn open(panel: &Panel) -> Result<Settings, FileError> {
    let file = panel.files.read_text(&SitePath::new(CONFIG_FILE)?)?;
    let value = read_toml(&file.text);
    Ok(Settings {
        fields: value
            .as_ref()
            .map(settings_form::fields)
            .unwrap_or_default(),
        value,
        problems: panel.problems_of(&file.text),
        text: file.text,
        hash: file.hash,
    })
}

/// What `site.toml` is to become.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewSettings {
    /// The version `value` was made from.
    base: String,
    /// All of its values, or its text.
    value: Option<Value>,
    text: Option<String>,
    /// Only says what would be written.
    #[serde(default)]
    dry: bool,
}

impl NewSettings {
    pub(crate) fn text(&self, panel: &Panel) -> Result<String, DataError> {
        let file = expect(&panel.files, &SitePath::new(CONFIG_FILE)?, &self.base)?;
        match (&self.value, &self.text) {
            (Some(value), None) => rewrite_toml(&file, &[], value).map_err(DataError::Unwritable),
            (None, Some(text)) => Ok(text.clone()),
            _ => Err(DataError::Unwritable("either `value` or `text`".into())),
        }
    }
}

pub(crate) fn write(panel: &Panel, new: &NewSettings) -> Result<Written, DataError> {
    let text = new.text(panel)?;
    let problems = panel.problems_of(&text);
    let files = if new.dry || !problems.is_empty() {
        None
    } else {
        let mut changes = Changes::new(&panel.files);
        changes.set(&SitePath::new(CONFIG_FILE)?, Some(text.clone()))?;
        Some(changes.make()?)
    };
    Ok(Written {
        text,
        problems,
        files,
    })
}
