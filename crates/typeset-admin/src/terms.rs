//! Renames, merges and deletes a term of a taxonomy on every page that has
//! it, in one language.
//!
//! - A term is what has the same address: `Typst` and `typst` are one
//!   ([`typeset_site::taxonomies`]).
//! - The address of a published term that is renamed leads to the new one:
//!   `renamed` of its taxonomy in `site.toml`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use typeset_site::config::CONFIG_FILE;
use typeset_site::rewrite::{read_toml, rewrite_toml};
use typeset_site::taxonomies::slug;
use typeset_site::taxonomies::term_url;

use crate::changes::Changes;
use crate::files::SitePath;
use crate::pages::{PageError, Pages, refused};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewTerm {
    taxonomy: String,
    lang: String,
    term: String,
    /// Its new name; it is taken off its pages without one.
    to: Option<String>,
    /// Only says what would happen.
    #[serde(default)]
    pub(crate) dry: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct TermChange {
    /// The name it gets: as the pages that have it already write it.
    to: Option<String>,
    to_url: Option<String>,
    /// There are pages with the new name already.
    merges: bool,
    /// The old address leads to the new one.
    redirects: bool,
    /// The pages that change.
    pages: Vec<String>,
    /// Pages that have it from a data file or a computation.
    skipped: Vec<String>,
}

/// What a site has that says nothing about its taxonomies.
const DEFAULT: [&str; 2] = ["tags", "categories"];

impl<'a> Pages<'a> {
    pub(crate) fn change_term(
        &self,
        new: &NewTerm,
    ) -> Result<(Changes<'a>, TermChange), PageError> {
        let NewTerm {
            taxonomy,
            lang,
            term,
            ..
        } = new;
        if !self.config.taxonomies.contains_key(taxonomy) {
            let message = format!("the site has no taxonomy `{taxonomy}`");
            return Err(refused("invalid", message));
        }
        let old = slug(term);
        let url = |name: &str| {
            term_url(taxonomy, name, lang, &self.config).ok_or_else(|| {
                refused(
                    "invalid",
                    format!("`{name}` has no letter or digit for its address"),
                )
            })
        };
        url(term)?;
        let pages = || self.overview.pages.iter().filter(|page| page.lang == *lang);
        let mut to = new.to.as_deref().map(|to| to.trim().to_owned());
        let mut merges = false;
        if let Some(to) = &mut to {
            url(to)?;
            let mut others =
                pages().flat_map(|page| page.terms.get(taxonomy).into_iter().flatten());
            let other = others.find(|name| slug(name) == slug(to) && slug(name) != old);
            if let Some(other) = other {
                merges = true;
                to.clone_from(other);
            }
        }

        let mut changes = Changes::new(self.files);
        let mut change = TermChange {
            to_url: to.as_deref().map(url).transpose()?,
            merges,
            redirects: false,
            pages: Vec::new(),
            skipped: Vec::new(),
            to,
        };
        let mut published = false;
        for page in pages() {
            let terms = page.terms.get(taxonomy);
            let has_it = terms.is_some_and(|terms| terms.iter().any(|name| slug(name) == old));
            // A page that does not compile has no terms here.
            if !has_it && !page.failed {
                continue;
            }
            published |= has_it && !page.draft && !page.later;
            if page.from.is_some() {
                change.skipped.push(page.path.clone());
                continue;
            }
            let path = SitePath::new(&page.path)?;
            let text = changes.expect(&path)?;
            match with_term(&text, taxonomy, &old, change.to.as_deref()) {
                Some(new) if new != text => {
                    changes.set(&path, Some(new))?;
                    change.pages.push(page.path.clone());
                }
                Some(_) if !has_it => {}
                _ if has_it => change.skipped.push(page.path.clone()),
                _ => {}
            }
        }
        // While a page has it, it has a page of its own.
        change.redirects = published
            && change.skipped.is_empty()
            && change.to.as_ref().is_some_and(|to| slug(to) != old);
        let site = SitePath::new(CONFIG_FILE)?;
        let text = changes.expect(&site)?;
        let to = change.to.as_deref();
        if let Some(text) = with_renamed(&text, taxonomy, term, to, change.redirects)? {
            changes.set(&site, Some(text))?;
        }
        Ok((changes, change))
    }
}

/// The text of a page with another term in place of the one with this slug.
/// `None` if its terms are not written there.
fn with_term(text: &str, taxonomy: &str, old: &str, to: Option<&str>) -> Option<String> {
    let before = typeset_typst::frontmatter_strings(text, taxonomy)?;
    let mut terms: Vec<String> = Vec::new();
    for name in &before {
        let name = match to {
            _ if slug(name) != old => name.as_str(),
            Some(to) => to,
            None => continue,
        };
        // Once, where it has both.
        if !terms.iter().any(|it| slug(it) == slug(name)) {
            terms.push(name.to_owned());
        }
    }
    if !before.iter().any(|name| slug(name) == old) || terms == before {
        return Some(text.to_owned());
    }
    match &*terms {
        [] => Some(typeset_typst::remove_frontmatter(text, taxonomy)),
        [one] if is_one_text(text, taxonomy) => {
            typeset_typst::set_frontmatter(text, taxonomy, &typeset_typst::string_literal(one))
        }
        _ => typeset_typst::set_frontmatter(text, taxonomy, &typeset_typst::string_array(&terms)),
    }
}

/// Whether the field is written as a text, not as a list: `series: "A"`.
fn is_one_text(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        text[at + name.len()..]
            .trim_start()
            .strip_prefix(':')
            .is_some_and(|value| value.trim_start().starts_with('"'))
    })
}

/// `site.toml` with the renamed term; `None` if nothing changes there.
fn with_renamed(
    text: &str,
    taxonomy: &str,
    term: &str,
    to: Option<&str>,
    redirects: bool,
) -> Result<Option<String>, PageError> {
    let invalid = |message: String| refused("settings", message);
    let site = read_toml(text).ok_or_else(|| invalid(format!("`{CONFIG_FILE}` cannot be read")))?;
    let place = ["taxonomies", taxonomy, "renamed"];
    let before = site.pointer(&format!("/{}", place.join("/")));
    let before = before
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut renamed = Map::new();
    for (name, value) in &before {
        let is_it = value
            .as_str()
            .is_some_and(|value| slug(value) == slug(term));
        match to {
            // It is there again.
            Some(to) if slug(name) == slug(to) => {}
            // Straight to where it is now.
            Some(to) if is_it => drop(renamed.insert(name.clone(), to.into())),
            None if is_it => {}
            _ => drop(renamed.insert(name.clone(), value.clone())),
        }
    }
    if let (true, Some(to)) = (redirects, to) {
        renamed.insert(term.to_owned(), to.into());
    }
    if renamed == before {
        return Ok(None);
    }
    let mut text = text.to_owned();
    if site.get("taxonomies").is_none() {
        for name in DEFAULT {
            text = rewrite_toml(&text, &["taxonomies", name], &json!({})).map_err(invalid)?;
        }
    }
    let renamed = Value::Object(renamed);
    rewrite_toml(&text, &place, &renamed)
        .map(Some)
        .map_err(invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_term_changes_at_its_place() {
        let page = |tags: &str| {
            format!("#metadata((\n  title: \"A\",\n  tags: {tags},\n))<frontmatter>\n")
        };
        let change = |tags: &str, to| with_term(&page(tags), "tags", "typst", to).unwrap();
        assert_eq!(
            change("(\"a\", \"Typst\", \"b\")", Some("X")),
            page("(\"a\", \"X\", \"b\")")
        );
        assert_eq!(change("(\"b\", \"typst\")", Some("b")), page("(\"b\",)"));
        assert_eq!(change("\"typst\"", Some("X")), page("\"X\""));
        assert_eq!(change("(\"b\", \"typst\")", None), page("(\"b\",)"));
        assert!(!change("(\"typst\",)", None).contains("tags"));
        assert_eq!(change("(\"b\",)", Some("X")), page("(\"b\",)"));
        assert_eq!(with_term(&page("all"), "tags", "typst", None), None);
    }

    #[test]
    fn old_names_lead_straight_to_the_new_one() {
        let renamed = |text: &str, term: &str, to: Option<&str>| {
            with_renamed(text, "tags", term, to, to.is_some()).unwrap()
        };
        let text = renamed("title = \"T\"\n", "a", Some("b")).unwrap();
        assert_eq!(
            text,
            "title = \"T\"\n\n[taxonomies]\ntags = { renamed = { a = \"b\" } }\ncategories = {}\n"
        );
        let text = renamed(&text, "b", Some("c")).unwrap();
        assert!(
            text.contains("{ renamed = { a = \"c\", b = \"c\" } }"),
            "{text}"
        );
        let text = renamed(&text, "c", Some("a")).unwrap();
        assert!(
            text.contains("{ renamed = { b = \"a\", c = \"a\" } }"),
            "{text}"
        );
        assert_eq!(renamed(&text, "x", None), None);
        let text = renamed(&text, "a", None).unwrap();
        assert!(text.contains("tags = { renamed = {} }"), "{text}");
    }
}
