//! Corrections the panel makes in the site's files: each changes only the
//! place it is about ([`typeset_typst::set_frontmatter`] and its neighbours).

use serde::Deserialize;
use typeset_typst::FrontmatterKind;

use crate::changes::{Changes, Edited};
use crate::files::{FileError, SiteFiles, SitePath};

/// One correction of one file.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Edit {
    /// Sets a field of a page's frontmatter to a text.
    Field {
        path: String,
        name: String,
        value: String,
    },
    /// Gives an image its alternative text: in the call of `image` (the file
    /// as it is written there) closest to `line` and `column` that has none,
    /// or the text `was`.
    Alt {
        path: String,
        image: String,
        line: usize,
        column: usize,
        #[serde(default)]
        was: Option<String>,
        value: String,
    },
    /// Writes `to` in place of every string `from`.
    Text {
        path: String,
        from: String,
        to: String,
    },
    /// Makes a page a draft, or not.
    Draft { path: String, value: bool },
    /// Gives a page another date: `2026-12-24` or `2026-12-24T09:30`.
    Date { path: String, value: String },
    /// Takes terms off a page and gives it others, in a taxonomy.
    Terms {
        path: String,
        taxonomy: String,
        #[serde(default)]
        add: Vec<String>,
        #[serde(default)]
        remove: Vec<String>,
    },
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum EditError {
    #[error(transparent)]
    File(#[from] FileError),
    /// The file is not what the correction was made for.
    #[error("the place to correct was not found in `{0}`")]
    NotThere(String),
}

impl Edit {
    fn path(&self) -> &str {
        match self {
            Self::Field { path, .. }
            | Self::Alt { path, .. }
            | Self::Text { path, .. }
            | Self::Draft { path, .. }
            | Self::Date { path, .. }
            | Self::Terms { path, .. } => path,
        }
    }

    /// `text` with the correction; none if its place is not there.
    fn apply(&self, text: &str) -> Option<String> {
        match self {
            Self::Field { name, value, .. } => {
                if typeset_typst::frontmatter_kind(name) != Some(FrontmatterKind::Text) {
                    return None;
                }
                let value = typeset_typst::string_literal(value);
                typeset_typst::set_frontmatter(text, name, &value)
            }
            Self::Alt {
                image,
                line,
                column,
                was,
                value,
                ..
            } => typeset_typst::set_image_alt(text, image, (*line, *column), was.as_deref(), value),
            Self::Text { path, from, to } if path.ends_with(".typ") => {
                typeset_typst::replace_strings(text, &[from], to)
            }
            // TOML: a menu's link in `site.toml`.
            Self::Text { from, to, .. } => replace_in_toml(text, from, to).map(|(text, _)| text),
            Self::Draft { value, .. } => {
                typeset_typst::set_frontmatter(text, "draft", &value.to_string())
            }
            Self::Date { value, .. } => {
                typeset_typst::set_frontmatter(text, "date", &date_in_typst(value)?)
            }
            Self::Terms {
                taxonomy,
                add,
                remove,
                ..
            } => {
                // `title` and its like are no taxonomies.
                let kind = typeset_typst::frontmatter_kind(taxonomy);
                if kind.is_some_and(|kind| kind != FrontmatterKind::TextList)
                    || !typeset_typst::is_field_name(taxonomy)
                {
                    return None;
                }
                let before = typeset_typst::frontmatter_strings(text, taxonomy)?;
                let mut terms = before.clone();
                terms.retain(|term| !remove.contains(term));
                for term in add {
                    if !term.trim().is_empty() && !terms.contains(term) {
                        terms.push(term.clone());
                    }
                }
                if terms == before {
                    Some(text.to_owned())
                } else if terms.is_empty() {
                    Some(typeset_typst::remove_frontmatter(text, taxonomy))
                } else {
                    let terms = typeset_typst::string_array(&terms);
                    typeset_typst::set_frontmatter(text, taxonomy, &terms)
                }
            }
        }
    }
}

/// `text`, in TOML, with every string `from` replaced by `to`, and how many
/// there were.
pub(crate) fn replace_in_toml(text: &str, from: &str, to: &str) -> Option<(String, usize)> {
    let quoted = [format!("\"{from}\""), format!("'{from}'")];
    let count: usize = quoted.iter().map(|it| text.matches(it).count()).sum();
    if count == 0 || to.contains(['"', '\\', '\n']) {
        return None;
    }
    let new = format!("\"{to}\"");
    let text = text.replace(&quoted[0], &new).replace(&quoted[1], &new);
    Some((text, count))
}

/// `2026-12-24` or `2026-12-24T09:30`, as browsers give them, in Typst.
pub(crate) fn date_in_typst(value: &str) -> Option<String> {
    let (day, time) = match value.split_once('T') {
        Some((day, time)) => (day, Some(time)),
        None => (value, None),
    };
    let numbers = |text: &str, mark: char, widths: &[usize]| -> Option<Vec<u32>> {
        let parts: Vec<&str> = text.split(mark).collect();
        let fits = parts.len() == widths.len()
            && parts.iter().zip(widths).all(|(part, width)| {
                part.len() == *width && part.bytes().all(|byte| byte.is_ascii_digit())
            });
        fits.then(|| parts.iter().filter_map(|part| part.parse().ok()).collect())
    };
    let day = numbers(day, '-', &[4, 2, 2])?;
    let (year, month) = (day[0], day[1]);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + u32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=days).contains(&day[2]) {
        return None;
    }
    let mut typst = format!("datetime(year: {year}, month: {month}, day: {}", day[2]);
    if let Some(time) = time {
        let time = numbers(time.get(..5)?, ':', &[2, 2])?;
        if time[0] > 23 || time[1] > 59 {
            return None;
        }
        typst += &format!(", hour: {}, minute: {}, second: 0", time[0], time[1]);
    }
    Some(typst + ")")
}

/// Makes all of `edits`, or none of them.
pub(crate) fn make(files: &SiteFiles, edits: &[Edit]) -> Result<Vec<Edited>, EditError> {
    let mut changes = Changes::new(files);
    for edit in edits {
        let path = SitePath::new(edit.path())?;
        let text = edit
            .apply(&changes.expect(&path)?)
            .ok_or_else(|| EditError::NotThere(edit.path().to_owned()))?;
        changes.set(&path, Some(text))?;
    }
    Ok(changes.make()?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn edits(json: serde_json::Value) -> Vec<Edit> {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn all_or_none() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| fs::write(dir.path().join(path), text).unwrap();
        let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap();
        write("a.typ", "#link(\"/old/\")[x] #image(\"a.png\")");
        write("site.toml", "[[menus.main]]\nurl = '/old/'\n");
        let files = SiteFiles::open(dir.path()).unwrap();

        let done = make(
            &files,
            &edits(serde_json::json!([
                { "kind": "text", "path": "a.typ", "from": "/old/", "to": "/new/" },
                { "kind": "text", "path": "site.toml", "from": "/old/", "to": "/new/" },
                { "kind": "alt", "path": "a.typ", "image": "a.png", "line": 1, "column": 20,
                  "value": "Bir \"a\"" },
                { "kind": "field", "path": "a.typ", "name": "summary", "value": "S" },
            ])),
        )
        .unwrap();
        assert_eq!(
            read("a.typ"),
            "#metadata((\n  summary: \"S\",\n))<frontmatter>\n\n\
             #link(\"/new/\")[x] #image(\"a.png\", alt: \"Bir \\\"a\\\"\")"
        );
        assert_eq!(read("site.toml"), "[[menus.main]]\nurl = \"/new/\"\n");
        let paths: Vec<&str> = done.iter().map(|edited| edited.path.as_str()).collect();
        assert_eq!(paths, ["a.typ", "site.toml"]);
        assert_eq!(
            done[0].before.as_deref(),
            Some("#link(\"/old/\")[x] #image(\"a.png\")")
        );

        // One that cannot be made leaves the others out too.
        let before = read("a.typ");
        for bad in [
            serde_json::json!({ "kind": "text", "path": "site.toml", "from": "/no/", "to": "/b/" }),
            serde_json::json!({ "kind": "field", "path": "a.typ", "name": "x: 1, y", "value": "" }),
            serde_json::json!({ "kind": "alt", "path": "a.typ", "image": "b.png", "line": 0,
                                "column": 0, "value": "" }),
        ] {
            let good = serde_json::json!({ "kind": "text", "path": "a.typ", "from": "/new/",
                                           "to": "/b/" });
            let made = make(&files, &edits(serde_json::json!([good, bad])));
            assert!(matches!(made, Err(EditError::NotThere(_))), "{made:?}");
            assert_eq!(read("a.typ"), before);
        }
    }

    #[test]
    fn drafts_dates_and_terms() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.typ");
        let files = SiteFiles::open(dir.path()).unwrap();
        let start = "#metadata((title: \"A\", tags: \"x\"))<frontmatter>";
        let after = |edit: serde_json::Value| {
            fs::write(&file, start).unwrap();
            let mut edit = edit;
            edit["path"] = "a.typ".into();
            make(&files, &edits(serde_json::json!([edit])))
                .ok()
                .map(|_| fs::read_to_string(&file).unwrap())
        };
        let page = |fields: &str| Some(format!("#metadata((title: \"A\", {fields}))<frontmatter>"));
        assert_eq!(
            after(serde_json::json!({ "kind": "draft", "value": true })),
            page("tags: \"x\", draft: true")
        );
        assert_eq!(
            after(serde_json::json!({ "kind": "date", "value": "2026-02-08" })),
            page("tags: \"x\", date: datetime(year: 2026, month: 2, day: 8)")
        );
        assert_eq!(
            after(serde_json::json!({ "kind": "date", "value": "2028-02-29T09:30" })),
            page(
                "tags: \"x\", date: datetime(year: 2028, month: 2, day: 29, hour: 9, \
                 minute: 30, second: 0)"
            )
        );
        for bad in [
            "2026-02-29",
            "2026-13-01",
            "26-1-1",
            "x",
            "2026-01-01T25:00",
            "",
        ] {
            let edit = serde_json::json!({ "kind": "date", "value": bad });
            assert_eq!(after(edit), None, "{bad}");
        }
        let terms = |taxonomy: &str, add: &[&str], remove: &[&str]| {
            after(
                serde_json::json!({ "kind": "terms", "taxonomy": taxonomy, "add": add,
                                      "remove": remove }),
            )
        };
        assert_eq!(
            terms("tags", &["y", "x"], &[]),
            page("tags: (\"x\", \"y\")")
        );
        assert_eq!(terms("tags", &["y"], &["x"]), page("tags: (\"y\",)"));
        assert_eq!(terms("tags", &[], &["x"]), page(""));
        assert_eq!(terms("tags", &["x"], &["z"]).as_deref(), Some(start));
        assert_eq!(
            terms("topics", &["y"], &[]),
            page("tags: \"x\", topics: (\"y\",)")
        );
        assert_eq!(terms("title", &["y"], &[]), None);
        assert_eq!(terms("a: 1, b", &["y"], &[]), None);
    }
}
