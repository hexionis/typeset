//! What the editor asks for while somebody writes: the page as it will look,
//! its form, and its frontmatter with another value. Nothing is saved.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::{Map, Value};
use typeset_server::{DevServer, Drafts, Shown};
use typeset_site::form::FormField;
use typeset_site::preview::{Preview, PreviewKind};
use typeset_site::{Site, SiteOptions};
use typeset_typst::Diagnostic;
use typeset_typst::writing::{self, Block, Change, Edit, Refused};

use crate::edits::date_in_typst;

/// The site as the editor needs it, read again when its files change.
pub(crate) struct Desk {
    root: PathBuf,
    options: SiteOptions,
    /// How often the site's files changed.
    changes: AtomicU64,
    /// The site after so many changes.
    site: Mutex<Option<(u64, Site)>>,
    /// The same with settings that are not saved, and those.
    other: Mutex<Option<(u64, String, Site)>>,
    drafts: Drafts,
}

/// What the page is like with the text that is not saved.
#[derive(Debug, Serialize)]
pub(crate) struct Proof {
    /// Where it is shown, at the site's address; none if it cannot be.
    shown: Option<String>,
    /// The page's own URL.
    url: String,
    errors: Vec<Diagnostic>,
    warnings: Vec<Diagnostic>,
    frontmatter: Option<Map<String, Value>>,
    words: usize,
    minutes: usize,
    /// Where the text can be written in on the page; none for a PDF.
    blocks: Vec<Block>,
}

/// What something done on the page changes in its text.
#[derive(Debug, Serialize)]
pub(crate) struct Written {
    #[serde(skip_serializing_if = "Option::is_none")]
    change: Option<Change>,
    /// Why nothing changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    refused: Option<Refused>,
    /// The blocks of the text after it.
    blocks: Vec<Block>,
}

/// `edit` in `text`, without looking at the page.
pub(crate) fn write(text: &str, edit: Option<&Edit>) -> Written {
    match edit.map(|edit| writing::change(text, edit)) {
        None => Written {
            blocks: writing::blocks(text),
            change: None,
            refused: None,
        },
        Some(Ok(change)) => Written {
            blocks: writing::blocks(&change.apply(text)),
            change: Some(change),
            refused: None,
        },
        Some(Err(refused)) => Written {
            blocks: writing::blocks(text),
            change: None,
            refused: Some(refused),
        },
    }
}

impl Desk {
    pub(crate) fn new(server: &DevServer) -> Self {
        Self {
            root: server.root().to_owned(),
            options: SiteOptions {
                hooks: false,
                ..server.site_options().clone()
            },
            changes: AtomicU64::new(0),
            site: Mutex::new(None),
            other: Mutex::new(None),
            drafts: server.drafts(),
        }
    }

    /// The site's files changed.
    pub(crate) fn changed(&self) {
        self.changes.fetch_add(1, Ordering::Relaxed);
    }

    fn with_site<T>(&self, f: impl FnOnce(&mut Site) -> T) -> Result<T, Vec<Diagnostic>> {
        let mut site = self.site.lock().unwrap_or_else(PoisonError::into_inner);
        let changes = self.changes.load(Ordering::Relaxed);
        let mut loaded = match site.take() {
            Some((seen, site)) if seen == changes => site,
            _ => {
                Site::load(&self.root, &self.options).map_err(|err| err.diagnostics(&self.root))?
            }
        };
        let result = typeset_typst::catch_panic("while previewing the page", || f(&mut loaded));
        let result = result.map_err(|crash| vec![*crash])?;
        *site = Some((changes, loaded));
        Ok(result)
    }

    /// `f` with the site, or without it if it cannot be read.
    pub(crate) fn with_or_without_site<T>(&self, f: impl Fn(Option<&Site>) -> T) -> T {
        self.with_site(|site| f(Some(site)))
            .unwrap_or_else(|_| f(None))
    }

    /// The page at `path` with `text`, shown as the draft `name`. `None` if
    /// there is no such page.
    pub(crate) fn proof(
        &self,
        path: &str,
        text: String,
        kind: PreviewKind,
        name: &str,
    ) -> Option<Proof> {
        let blocks = match kind {
            PreviewKind::Page => writing::blocks(&text),
            PreviewKind::Pdf => Vec::new(),
        };
        let made = self.with_site(|site| site.preview(Path::new(path), text, kind));
        let proof = self.shown(made, kind, name)?;
        Some(Proof { blocks, ..proof })
    }

    /// The page at `path` as it is, with `settings` for `site.toml`.
    pub(crate) fn look(&self, path: &str, settings: String, name: &str) -> Option<Proof> {
        let text = std::fs::read_to_string(self.root.join(path)).ok()?;
        let made = self.with_settings(settings, |site| {
            site.preview(Path::new(path), text, PreviewKind::Page)
        });
        self.shown(made, PreviewKind::Page, name)
    }

    fn with_settings<T>(
        &self,
        settings: String,
        f: impl FnOnce(&mut Site) -> T,
    ) -> Result<T, Vec<Diagnostic>> {
        let mut other = self.other.lock().unwrap_or_else(PoisonError::into_inner);
        let changes = self.changes.load(Ordering::Relaxed);
        let mut loaded = match other.take() {
            Some((seen, text, site)) if seen == changes && text == settings => site,
            _ => {
                let mut options = self.options.clone();
                options.config.unsaved = Some(settings.clone());
                Site::load(&self.root, &options).map_err(|err| err.diagnostics(&self.root))?
            }
        };
        let result = typeset_typst::catch_panic("while previewing the page", || f(&mut loaded));
        let result = result.map_err(|crash| vec![*crash])?;
        *other = Some((changes, settings, loaded));
        Ok(result)
    }

    fn shown(
        &self,
        made: Result<Option<Preview>, Vec<Diagnostic>>,
        kind: PreviewKind,
        name: &str,
    ) -> Option<Proof> {
        let preview = match made {
            Ok(preview) => preview?,
            Err(errors) => {
                return Some(Proof {
                    shown: None,
                    url: String::new(),
                    errors,
                    warnings: Vec::new(),
                    frontmatter: None,
                    words: 0,
                    minutes: 0,
                    blocks: Vec::new(),
                });
            }
        };
        let page = match kind {
            PreviewKind::Page => preview.html.map(Shown::Page),
            PreviewKind::Pdf => preview.pdf.map(Shown::Pdf),
        };
        Some(Proof {
            shown: page.map(|page| self.drafts.show(name, page, preview.files)),
            url: preview.url,
            errors: preview.errors,
            warnings: preview.warnings,
            frontmatter: preview.frontmatter,
            words: preview.words,
            minutes: preview.minutes,
            blocks: Vec::new(),
        })
    }

    pub(crate) fn form(&self, path: &str) -> Result<Option<Vec<FormField>>, Vec<Diagnostic>> {
        self.with_site(|site| site.form(Path::new(path)))
    }

    pub(crate) fn snippet(&self, markup: &str) -> Result<String, Vec<Diagnostic>> {
        self.with_site(|site| site.snippet(markup))?
    }
}

/// `text` with `value` as the field `name` of its frontmatter, or without the
/// field if it is `null`. `None` if that cannot be written there.
pub(crate) fn with_field(text: &str, name: &str, value: &Value) -> Option<String> {
    if !typeset_typst::is_field_name(name) {
        return None;
    }
    if value.is_null() {
        return Some(typeset_typst::remove_frontmatter(text, name));
    }
    typeset_typst::set_frontmatter(text, name, &in_typst(value)?)
}

/// A value of a form in Typst. A date is `{"$date": "2026-12-24"}`.
fn in_typst(value: &Value) -> Option<String> {
    Some(match value {
        Value::Null => "none".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(text) => typeset_typst::string_literal(text),
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(in_typst).collect::<Option<_>>()?;
            match &*items {
                [only] => format!("({only},)"),
                _ => format!("({})", items.join(", ")),
            }
        }
        Value::Object(fields) => {
            if let (1, Some(date)) = (fields.len(), fields.get(DATE)) {
                return date_in_typst(date.as_str()?);
            }
            if fields.is_empty() {
                return Some("(:)".to_owned());
            }
            let field = |(name, value): (&String, &Value)| {
                let name = if typeset_typst::is_field_name(name) {
                    name.clone()
                } else {
                    typeset_typst::string_literal(name)
                };
                Some(format!("{name}: {}", in_typst(value)?))
            };
            let fields: Vec<String> = fields.iter().map(field).collect::<Option<_>>()?;
            format!("({})", fields.join(", "))
        }
    })
}

const DATE: &str = "$date";

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn values_of_a_form_are_written_in_typst() {
        let text = "#metadata((\n  title: \"A\", // the title\n))<frontmatter>\n\nText\n";
        let set = |name: &str, value: Value| with_field(text, name, &value).unwrap();
        assert!(set("stars", json!(3)).contains("stars: 3"));
        assert!(set("date", json!({ "$date": "2026-12-24" })).contains("datetime("));
        assert!(set("tags", json!(["a\"b"])).contains(r#"tags: ("a\"b",)"#));
        assert!(
            set("cook", json!({ "name": "Ada", "at home": true }))
                .contains(r#"cook: (name: "Ada", "at home": true)"#)
        );
        assert!(set("empty", json!({})).contains("empty: (:)"));
        assert!(!set("title", Value::Null).contains("title:"));
        assert!(set("title", json!("B")).ends_with("// the title\n))<frontmatter>\n\nText\n"));
        assert_eq!(with_field(text, "a b", &json!(1)), None);
        assert_eq!(
            with_field("#metadata(x)<frontmatter>", "a", &json!(1)),
            None
        );
    }
}
