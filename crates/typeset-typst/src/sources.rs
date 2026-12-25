//! The sources a page can cite, as a form shows them: read from the files that
//! `#bibliography` takes, written into one of Hayagriva's (`.yml`).

use std::ops::Range;

use hayagriva::io::{from_biblatex_str, from_yaml_str, to_yaml_str};
use hayagriva::types::{EntryType, FormatString, Person, Publisher};
use hayagriva::{Entry, Library};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// A source. What it does not say is empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Source {
    /// What it is cited by: `@key`.
    pub key: String,
    /// `book`, `article`, `web`, or `other`: one that is only read.
    pub kind: String,
    pub title: String,
    /// `Sagan, Carl`; a name without a comma is that of an organisation.
    pub authors: Vec<String>,
    /// `1980` or `1980-09-28`.
    pub date: String,
    pub publisher: String,
    /// The journal of an article, the site of a web page.
    pub container: String,
    pub volume: String,
    pub issue: String,
    pub pages: String,
    pub url: String,
    /// The day the address was looked at.
    pub visited: String,
    /// There is nothing more in the file about it.
    #[serde(skip_deserializing)]
    pub is_whole: bool,
}

fn library(text: &str, is_bibtex: bool) -> Result<Library, String> {
    if is_bibtex {
        return from_biblatex_str(text).map_err(|errors| {
            let errors: Vec<_> = errors.iter().map(ToString::to_string).collect();
            errors.join("; ")
        });
    }
    // Only comments, or nothing.
    if text
        .lines()
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
    {
        return Ok(Library::new());
    }
    from_yaml_str(text).map_err(|err| err.to_string())
}

/// The sources in the text of a `.bib` or a `.yml` file.
pub fn sources(text: &str, is_bibtex: bool) -> Result<Vec<Source>, String> {
    Ok(library(text, is_bibtex)?.iter().map(read).collect())
}

fn read(entry: &Entry) -> Source {
    let text = |it: Option<&FormatString>| it.map(ToString::to_string).unwrap_or_default();
    let parent = entry.parents().first();
    let volume = entry.volume().or_else(|| parent.and_then(Entry::volume));
    let issue = entry.issue().or_else(|| parent.and_then(Entry::issue));
    let publisher = entry
        .publisher()
        .or_else(|| parent.and_then(Entry::publisher));
    let mut source = Source {
        key: entry.key().to_owned(),
        kind: kind(entry.entry_type()).to_owned(),
        title: text(entry.title()),
        authors: entry.authors().into_iter().flatten().map(name).collect(),
        date: entry.date().map(ToString::to_string).unwrap_or_default(),
        publisher: text(publisher.and_then(Publisher::name)),
        container: text(parent.and_then(Entry::title)),
        volume: volume.map(ToString::to_string).unwrap_or_default(),
        issue: issue.map(ToString::to_string).unwrap_or_default(),
        pages: entry
            .page_range()
            .map(ToString::to_string)
            .unwrap_or_default(),
        url: entry
            .url()
            .map(|it| it.value.to_string())
            .unwrap_or_default(),
        visited: String::new(),
        is_whole: false,
    };
    let visited = entry.url().and_then(|it| it.visit_date.as_ref());
    source.visited = visited.map(ToString::to_string).unwrap_or_default();
    source.is_whole = written(&source).is_ok_and(|it| it.0 == *entry);
    source
}

fn kind(of: &EntryType) -> &'static str {
    match of {
        EntryType::Book => "book",
        EntryType::Article => "article",
        EntryType::Web => "web",
        _ => "other",
    }
}

fn name(person: &Person) -> String {
    let prefix = person.prefix.as_ref().map(|it| format!("{it} "));
    let given = person.given_name.as_ref().map(|it| format!(", {it}"));
    [
        prefix.as_deref().unwrap_or(""),
        &person.name,
        given.as_deref().unwrap_or(""),
    ]
    .concat()
}

/// `source` as an entry, and as the text of one.
fn written(source: &Source) -> Result<(Entry, String), String> {
    let mut fields = Map::new();
    let mut put = |name: &str, value: &str| {
        if !value.is_empty() {
            fields.insert(name.to_owned(), json!(value));
        }
    };
    put("type", &source.kind);
    put("date", &source.date);
    put("page-range", &source.pages);
    let parent = match source.kind.as_str() {
        "book" => None,
        "article" => Some("periodical"),
        "web" => Some("web"),
        _ => return Err(format!("a source of the kind \"{}\"", source.kind)),
    };
    let authors: Vec<_> = source.authors.iter().filter(|it| !it.is_empty()).collect();
    if !authors.is_empty() {
        fields.insert("author".to_owned(), json!(authors));
    }
    if !source.url.is_empty() {
        let url = if source.visited.is_empty() {
            json!(source.url)
        } else {
            json!({ "value": source.url, "date": source.visited })
        };
        fields.insert("url".to_owned(), url);
    }
    let mut within = Map::new();
    let target = if parent.is_some() {
        &mut within
    } else {
        &mut fields
    };
    for (name, value) in [("volume", &source.volume), ("issue", &source.issue)] {
        if !value.is_empty() {
            target.insert(name.to_owned(), json!(value));
        }
    }
    let has_parent = !within.is_empty() || !source.container.is_empty();
    if let (Some(parent), true) = (parent, has_parent) {
        within.insert("type".to_owned(), json!(parent));
        fields.insert("parent".to_owned(), Value::Object(within));
    }

    let text = json!({ &source.key: fields }).to_string();
    let library = library(&text, false)?;
    let mut entry = library.iter().next().ok_or("there is no source")?.clone();
    // Whatever signs are in these, they are only words.
    let words = |text: &str| FormatString::from(text.to_owned());
    if !source.title.is_empty() {
        entry.set_title(words(&source.title));
    }
    if !source.publisher.is_empty() {
        entry.set_publisher(Publisher::new(Some(words(&source.publisher)), None));
    }
    if has_parent && !source.container.is_empty() {
        let mut parents = entry.parents().to_vec();
        for parent in &mut parents {
            parent.set_title(words(&source.container));
        }
        entry.set_parents(parents);
    }
    let text =
        to_yaml_str(&std::iter::once(entry.clone()).collect()).map_err(|err| err.to_string())?;
    Ok((entry, text.trim().to_owned()))
}

/// `text`, a `.yml` file, with `source` in it: in the place of the one with
/// its key, or as a new one with a key that is none of `taken`. Everything
/// else stays as it is written. Returns the key too.
pub fn with_source(
    text: &str,
    source: &Source,
    taken: &[String],
) -> Result<(String, String), String> {
    if source.title.trim().is_empty() {
        return Err("a source needs a title".to_owned());
    }
    let before = library(text, false)?;
    let mut source = source.clone();
    if source.key.is_empty() {
        // Whoever did not hear that it is written sends it again.
        let same = before.iter().find(|entry| {
            source.key = entry.key().to_owned();
            written(&source).is_ok_and(|(new, _)| new == **entry)
        });
        if let Some(same) = same {
            return Ok((text.to_owned(), same.key().to_owned()));
        }
        source.key.clear();
    }
    let place = if source.key.is_empty() {
        source.key = key_of(&source, |key| {
            before.get(key).is_some() || taken.iter().any(|it| it == key)
        });
        None
    } else {
        Some(lines_of(text, &source.key).ok_or("this source is not in the file")?)
    };
    let (entry, new) = written(&source)?;
    let after = if let Some(place) = place {
        [&text[..place.start], &new, "\n", &text[place.end..]].concat()
    } else {
        let gap = if text.trim().is_empty() { "" } else { "\n" };
        format!("{}{gap}{new}\n", with_end(text))
    };
    let now = library(&after, false)?;
    let others = |library: &Library| -> Vec<Entry> {
        let others = library.iter().filter(|it| it.key() != source.key);
        others.cloned().collect()
    };
    if now.get(&source.key) != Some(&entry) || others(&before) != others(&now) {
        return Err("it cannot be written in this file".to_owned());
    }
    Ok((after, source.key))
}

fn with_end(text: &str) -> String {
    match text.trim_end() {
        "" => String::new(),
        text => format!("{text}\n"),
    }
}

/// The lines of the source `key`: from its key to the next one, without the
/// empty lines and the comments before that.
fn lines_of(text: &str, key: &str) -> Option<Range<usize>> {
    let mut start = None;
    let mut end = 0;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let is_key = !line.starts_with([' ', '\t', '#', '\n', '\r', '-']);
        if is_key {
            if start.is_some() {
                break;
            }
            let name = line.split_once(':').map_or("", |(name, _)| name.trim());
            if name.trim_matches(['"', '\'']) == key {
                start = Some(at);
            }
        }
        at += line.len();
        if start.is_some() && !line.trim().is_empty() && !line.starts_with('#') {
            end = at;
        }
    }
    start.map(|start| start..end)
}

/// `sagan1980`, or something like it that is not taken.
fn key_of(source: &Source, is_taken: impl Fn(&str) -> bool) -> String {
    let author = source
        .authors
        .first()
        .map(|it| it.split(',').next().unwrap_or(it));
    let name = author
        .filter(|it| !it.trim().is_empty())
        .unwrap_or(&source.title);
    let word = name
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let mut key: String = word.chars().filter(|c| c.is_alphanumeric()).collect();
    if key.is_empty() {
        key.push_str("source");
    }
    key.extend(source.date.chars().take_while(char::is_ascii_digit));
    let mut other = key.clone();
    let mut count = 1;
    while is_taken(&other) {
        count += 1;
        other = format!("{key}-{count}");
    }
    other
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cosmos() -> Source {
        Source {
            kind: "book".into(),
            title: "Kozmos: {evren} & $hayat$".into(),
            authors: vec!["Sagan, Carl".into(), "Türk Dil Kurumu".into()],
            date: "1980".into(),
            publisher: "Random House".into(),
            ..Source::default()
        }
    }

    #[test]
    fn sources_come_and_change() {
        let old =
            "# Mine\nknuth: # the book\n  type: Book\n  title: The TeXbook\n  note: x\n\n# Next\n";
        let (text, key) = with_source(old, &cosmos(), &["sagan1980".into()]).unwrap();
        assert_eq!(key, "sagan1980-2");
        assert!(text.starts_with(old.trim_end()), "{text}");
        let all = sources(&text, false).unwrap();
        assert_eq!(all.len(), 2);
        assert!(!all[0].is_whole && all[1].is_whole);
        let wanted = Source {
            key: key.clone(),
            is_whole: true,
            ..cosmos()
        };
        assert_eq!(all[1], wanted);

        let again = with_source(&text, &cosmos(), &[]).unwrap();
        assert_eq!(again, (text.clone(), key.clone()));

        let article = Source {
            key,
            kind: "article".into(),
            container: "Doğa".into(),
            volume: "12".into(),
            issue: "3".into(),
            pages: "4-9".into(),
            date: "2024-05-01".into(),
            publisher: String::new(),
            ..cosmos()
        };
        let (changed, _) = with_source(&text, &article, &[]).unwrap();
        let now = sources(&changed, false).unwrap();
        assert_eq!((now.len(), &now[1].container), (2, &article.container));
        assert_eq!(
            (&now[1].pages, &now[1].issue),
            (&article.pages, &article.issue)
        );
        assert!(now[1].is_whole, "{changed}");
        assert!(changed.starts_with(old.trim_end()));
        // The first one is changed without the second.
        let first = Source {
            key: "knuth".into(),
            ..cosmos()
        };
        let (third, _) = with_source(&changed, &first, &[]).unwrap();
        assert!(
            third.starts_with("# Mine\nknuth:\n") && third.contains("\n\n# Next\n"),
            "{third}"
        );

        let page = Source {
            kind: "web".into(),
            container: "Vikipedi".into(),
            url: "https://tr.wikipedia.org/wiki/Kozmos".into(),
            visited: "2026-12-25".into(),
            publisher: String::new(),
            ..cosmos()
        };
        let (text, _) = with_source("", &page, &[]).unwrap();
        let now = &sources(&text, false).unwrap()[0];
        assert_eq!(
            (&now.url, &now.visited, now.is_whole),
            (&page.url, &page.visited, true)
        );
    }

    #[test]
    fn what_is_wrong_is_said() {
        let bad = Source {
            url: "no address".into(),
            ..cosmos()
        };
        assert!(with_source("", &bad, &[]).is_err());
        assert!(
            with_source(
                "",
                &Source {
                    title: String::new(),
                    ..cosmos()
                },
                &[]
            )
            .is_err()
        );
        assert!(with_source("a: [", &cosmos(), &[]).is_err());
        assert!(
            with_source(
                "",
                &Source {
                    date: "soon".into(),
                    ..cosmos()
                },
                &[]
            )
            .is_err()
        );
    }

    #[test]
    fn bibtex_is_read() {
        let text = "@article{ada, title={On {Engines}}, author={Lovelace, Ada}, journal={Notes}, year={1843}}";
        let all = sources(text, true).unwrap();
        assert_eq!(
            (all[0].title.as_str(), all[0].container.as_str()),
            ("On Engines", "Notes")
        );
        assert_eq!(
            (all[0].authors[0].as_str(), all[0].date.as_str()),
            ("Lovelace, Ada", "1843")
        );
    }
}
