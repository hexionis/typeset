//! What the panel does with whole pages: moves and copies them, starts their
//! translations.
//!
//! A page that moves takes along everything that knows where it was:
//!
//! - links to it, by its file (`page-link("a.typ")`) or its address
//!   (`link("/a/")`), in every Typst file and in the menus of `site.toml`;
//! - what it names beside itself (`image("a.png")`), if its folder is another;
//! - its translations: pages that were one by the place of their files get a
//!   `translation_key`;
//! - its readers: the old address becomes one of its `aliases`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use typeset_site::config::{CONFIG_FILE, Config};
use typeset_site::discover::{self, CONTENT_DIR, Source};
use typeset_site::route;

use crate::changes::Changes;
use crate::edits::replace_in_toml;
use crate::files::{FileError, SiteFiles, SitePath};
use crate::overview::{Overview, PageInfo};

/// Fields whose texts are no links, whatever they look like.
const NO_LINKS: &[&str] = &["aliases", "slug", "title", "summary", "translation_key"];

/// How many folders deep Typst files are looked for.
const DEEPEST: usize = 32;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Move {
    path: String,
    to: String,
}

/// What a move does, before or after it is made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Moved {
    pub(crate) path: String,
    pub(crate) to: String,
    url: String,
    to_url: String,
    /// The old address leads to the new one.
    alias: bool,
    /// The other files that link to it.
    links: Vec<Links>,
}

/// A file with links to a page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Links {
    file: String,
    count: usize,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PageError {
    #[error(transparent)]
    File(#[from] FileError),
    /// Not with this page or this place; the code says why.
    #[error("{message}")]
    Refused { code: &'static str, message: String },
}

pub(crate) fn refused(code: &'static str, message: impl Into<String>) -> PageError {
    PageError::Refused {
        code,
        message: message.into(),
    }
}

/// The site around the pages that are worked on.
pub(crate) struct Pages<'a> {
    root: &'a Path,
    pub(crate) files: &'a SiteFiles,
    pub(crate) config: Config,
    pub(crate) overview: &'a Overview,
}

impl<'a> Pages<'a> {
    pub(crate) fn new(
        root: &'a Path,
        files: &'a SiteFiles,
        config: Config,
        overview: &'a Overview,
    ) -> Self {
        Self {
            root,
            files,
            config,
            overview,
        }
    }

    /// Moves pages, in this order. With `links`, links to them follow.
    pub(crate) fn move_all(
        &self,
        moves: &[Move],
        links: bool,
    ) -> Result<(Changes<'a>, Vec<Moved>), PageError> {
        let mut changes = Changes::new(self.files);
        let mut typst = self.typst_files();
        let mut taken: BTreeMap<&str, &str> = self
            .overview
            .pages
            .iter()
            .map(|page| (page.url.as_str(), page.path.as_str()))
            .collect();
        for it in moves {
            taken.retain(|_, path| *path != it.path);
        }
        let mut done: Vec<Moved> = Vec::new();
        for (i, it) in moves.iter().enumerate() {
            if moves[..i].iter().any(|before| before.path == it.path) {
                return Err(refused("invalid", format!("`{}` is moved twice", it.path)));
            }
            let moved = self.move_one(it, links, &typst, &mut changes)?;
            let other = taken.get(moved.to_url.as_str()).copied().or_else(|| {
                let before = done.iter().find(|before| before.to_url == moved.to_url);
                before.map(|before| before.to.as_str())
            });
            if let Some(other) = other {
                let message = format!("`{other}` is at `{}` already", moved.to_url);
                return Err(refused("taken", message));
            }
            for path in &mut typst {
                if *path == it.path {
                    path.clone_from(&it.to);
                }
            }
            done.push(moved);
        }
        Ok((changes, done))
    }

    fn move_one(
        &self,
        it: &Move,
        links: bool,
        typst: &[String],
        changes: &mut Changes<'a>,
    ) -> Result<Moved, PageError> {
        let (page, from) = self.page(&it.path)?;
        let old = self.source(&it.path)?;
        let to = SitePath::new(&it.to)?;
        let new = self.source(&it.to)?;
        if old.name.is_none() || new.name.is_none() {
            let message = "an `index.typ` is the page of its folder; it cannot be moved by itself";
            return Err(refused("index", message));
        }
        if route::is_not_found(&old) || route::is_not_found(&new) {
            return Err(refused("index", "the 404 page stays where it is"));
        }
        if new.lang != old.lang {
            let message = format!("`{}` is for another language (`{}`)", it.to, new.lang);
            return Err(refused("language", message));
        }
        if it.path == it.to {
            return Err(refused("same", "it is there already"));
        }
        if changes.text(&to)?.is_some() {
            let message = format!("there is a file `{}` already", it.to);
            return Err(refused("taken", message));
        }

        let mut text = changes.expect(&from)?;
        // What its address ends with, if that is not the file's name.
        let last = page.url.trim_end_matches('/').rsplit('/').next();
        let slug = last.filter(|last| Some(*last) != old.name.as_deref());
        let to_url =
            route::url(&new, slug, &self.config).map_err(|message| refused("invalid", message))?;
        let target = Target {
            path: &it.path,
            to: &it.to,
            url: &page.url,
            to_url: &to_url,
        };

        text = self.rebase(&text, (&it.path, &it.to), &target, changes);
        let alias = page.url != to_url && !page.draft;
        if page.url != to_url {
            let aliases = typeset_typst::frontmatter_strings(&text, "aliases")
                .ok_or_else(|| unwritable(&it.path))?;
            let same =
                |one: &str, two: &str| one.trim_end_matches('/') == two.trim_end_matches('/');
            // It may come back to where it was once.
            let mut now: Vec<String> = aliases
                .iter()
                .filter(|alias| !same(alias, &to_url))
                .cloned()
                .collect();
            if alias && !now.iter().any(|alias| same(alias, &page.url)) {
                now.push(page.url.clone());
            }
            if now != aliases {
                text = if now.is_empty() {
                    typeset_typst::remove_frontmatter(&text, "aliases")
                } else {
                    let now = typeset_typst::string_array(&now);
                    set(&text, "aliases", &now, &it.path)?
                };
            }
        }

        // Pages that were translations by the place of their files.
        if (&old.dirs, &old.name) != (&new.dirs, &new.name)
            && !page.translations.is_empty()
            && typeset_typst::frontmatter_strings(&text, "translation_key")
                .is_some_and(|key| key.is_empty())
        {
            let key = typeset_typst::string_literal(&place(&old));
            text = set(&text, "translation_key", &key, &it.path)?;
            for other in self.overview.pages.iter().filter(|other| {
                other.group == page.group && other.path != page.path && other.from.is_none()
            }) {
                let path = SitePath::new(&other.path)?;
                let other_text = changes.expect(&path)?;
                let with = set(&other_text, "translation_key", &key, &other.path)?;
                changes.set(&path, Some(with))?;
            }
        }
        changes.set(&from, None)?;
        changes.set(&to, Some(text))?;

        let mut found = Vec::new();
        for (path, text, count) in self.links_to(&target, typst, changes)? {
            if links {
                changes.set(&path, Some(text))?;
            }
            found.push(Links {
                file: path.as_str().to_owned(),
                count,
            });
        }
        Ok(Moved {
            path: it.path.clone(),
            to: it.to.clone(),
            url: page.url.clone(),
            to_url,
            alias,
            links: found,
        })
    }

    /// The files that link to each of `paths`.
    pub(crate) fn linked(&self, paths: &[String]) -> Result<Vec<Vec<Links>>, PageError> {
        let changes = Changes::new(self.files);
        let typst = self.typst_files();
        let links = |path: &String| {
            let (page, _) = self.page(path)?;
            let target = Target {
                path,
                to: path,
                url: &page.url,
                to_url: &page.url,
            };
            let found = self.links_to(&target, &typst, &changes)?;
            Ok(found
                .into_iter()
                .map(|(file, _, count)| Links {
                    file: file.as_str().to_owned(),
                    count,
                })
                .collect())
        };
        paths.iter().map(links).collect()
    }

    /// Pages with what they are called.
    pub(crate) fn titled(
        &self,
        paths: &[String],
    ) -> Result<Vec<(String, Option<String>)>, PageError> {
        paths
            .iter()
            .map(|path| Ok((path.clone(), self.page(path)?.0.title.clone())))
            .collect()
    }

    /// Copies a page to `to`, as a draft of today called `title`.
    pub(crate) fn copy(
        &self,
        path: &str,
        to: &str,
        title: &str,
        now: i64,
    ) -> Result<Changes<'a>, PageError> {
        let (_, from) = self.page(path)?;
        let (mut changes, to_path, _) = self.free(to)?;
        let mut text = self.rebase(
            &changes.expect(&from)?,
            (path, to),
            &Target::none(),
            &changes,
        );
        for name in ["slug", "aliases", "translation_key"] {
            text = typeset_typst::remove_frontmatter(&text, name);
        }
        text = set(&text, "title", &typeset_typst::string_literal(title), path)?;
        if typeset_typst::has_frontmatter(&text, "date") {
            let today = typeset_site::new_page::date(now);
            text = set(&text, "date", &today, path)?;
        }
        text = set(&text, "draft", "true", path)?;
        changes.set(&to_path, Some(text))?;
        Ok(changes)
    }

    /// Starts the translation of a page into `lang`: a copy of it, a draft,
    /// at `to` or where the pages of that language are. Its path too.
    pub(crate) fn translate(
        &self,
        path: &str,
        lang: &str,
        to: Option<&str>,
    ) -> Result<(Changes<'a>, String), PageError> {
        let (page, from) = self.page(path)?;
        if !self.config.languages.iter().any(|other| other == lang) {
            let message = format!("the site has no language `{lang}`");
            return Err(refused("language", message));
        }
        if page.lang == lang || page.translations.iter().any(|other| other == lang) {
            let message = format!("`{path}` is there in `{lang}` already");
            return Err(refused("taken", message));
        }
        let to = to.map_or_else(|| self.place_in(page, lang), str::to_owned);
        let (mut changes, to_path, new) = self.free(&to)?;
        if new.lang != lang {
            let message = format!("`{to}` is for another language (`{}`)", new.lang);
            return Err(refused("language", message));
        }
        let original = changes.expect(&from)?;
        let mut text = self.rebase(&original, (path, &to), &Target::none(), &changes);
        for name in ["slug", "aliases"] {
            text = typeset_typst::remove_frontmatter(&text, name);
        }
        let old = self.source(path)?;
        let keyed = typeset_typst::frontmatter_strings(&original, "translation_key")
            .is_none_or(|key| !key.is_empty());
        if !keyed && (&old.dirs, &old.name) != (&new.dirs, &new.name) {
            let key = typeset_typst::string_literal(&place(&old));
            text = set(&text, "translation_key", &key, path)?;
            for other in self
                .overview
                .pages
                .iter()
                .filter(|other| other.group == page.group && other.from.is_none())
            {
                let at = SitePath::new(&other.path)?;
                let with = set(&changes.expect(&at)?, "translation_key", &key, &other.path)?;
                changes.set(&at, Some(with))?;
            }
        }
        text = set(&text, "draft", "true", path)?;
        changes.set(&to_path, Some(text))?;
        Ok((changes, to))
    }

    /// Where the translation of `page` into `lang` goes: beside it as
    /// `a.en.typ`, or into the folder of the language, as the site does it.
    fn place_in(&self, page: &PageInfo, lang: &str) -> String {
        let below = page.path.strip_prefix("content/").unwrap_or(&page.path);
        let is_lang = |name: &str| self.config.languages.iter().any(|it| it == name);
        let below = match below.split_once('/') {
            Some((first, rest)) if is_lang(first) => rest,
            _ => below,
        };
        let stem = below.strip_suffix(".typ").unwrap_or(below);
        let stem = match stem.rsplit_once('.') {
            Some((stem, end)) if is_lang(end) => stem,
            _ => stem,
        };
        let suffixes = |collection: &Option<String>| {
            self.overview.folders.iter().any(|folder| {
                folder.lang == lang && folder.collection == *collection && !folder.suffix.is_empty()
            })
        };
        if lang == self.config.default_lang {
            format!("{CONTENT_DIR}/{stem}.typ")
        } else if suffixes(&page.collection) {
            format!("{CONTENT_DIR}/{stem}.{lang}.typ")
        } else {
            format!("{CONTENT_DIR}/{lang}/{stem}.typ")
        }
    }

    /// A page with a file of its own.
    fn page(&self, path: &str) -> Result<(&'a PageInfo, SitePath), PageError> {
        let at = SitePath::new(path)?;
        let page = self
            .overview
            .pages
            .iter()
            .find(|page| page.path == path)
            .ok_or_else(|| FileError::Missing(path.to_owned()))?;
        if let Some(from) = &page.from {
            let message = format!("`{path}` is made from `{from}`");
            return Err(refused("from_data", message));
        }
        Ok((page, at))
    }

    fn source(&self, path: &str) -> Result<Source, PageError> {
        discover::source_of(Path::new(path), &self.config)
            .map_err(|message| refused("invalid", message))
    }

    /// A place for a new page that has neither a file nor a page yet.
    fn free(&self, to: &str) -> Result<(Changes<'a>, SitePath, Source), PageError> {
        let changes = Changes::new(self.files);
        let path = SitePath::new(to)?;
        let source = self.source(to)?;
        if changes.text(&path)?.is_some() {
            return Err(refused("taken", format!("there is a file `{to}` already")));
        }
        let url = route::url(&source, None, &self.config)
            .map_err(|message| refused("invalid", message))?;
        if let Some(other) = self.overview.pages.iter().find(|page| page.url == url) {
            let message = format!("`{}` is at `{url}` already", other.path);
            return Err(refused("taken", message));
        }
        Ok((changes, path, source))
    }

    /// The text of the page at `path` for the place `to`: files it names
    /// from its folder are named from the new one, and links to itself lead
    /// to where `target` goes.
    fn rebase(
        &self,
        text: &str,
        (path, to): (&str, &str),
        target: &Target<'_>,
        changes: &Changes<'_>,
    ) -> String {
        let (folder, new_folder) = (parent(path), parent(to));
        let new = |value: &str| {
            if let Some(new) = target.follow(value, folder, new_folder) {
                return Some(new);
            }
            if folder == new_folder || value.starts_with('/') || value.contains(':') {
                return None;
            }
            let (file, rest) = split_link(value);
            // A word that happens to be a file's name is none.
            if !file.contains(['.', '/']) {
                return None;
            }
            let file = join(folder, file)?;
            let path = SitePath::new(&file).ok()?;
            let is_there = match changes.text(&path) {
                Ok(text) => text.is_some(),
                // A picture, or what only typeset opens.
                Err(_) => self.root.join(&file).is_file(),
            };
            is_there.then(|| relative(new_folder, &file) + rest)
        };
        typeset_typst::rewrite_strings(text, NO_LINKS, new).0
    }

    /// The files with links to `target`, with those links changed, and how
    /// many they have.
    fn links_to(
        &self,
        target: &Target<'_>,
        typst: &[String],
        changes: &Changes<'_>,
    ) -> Result<Vec<(SitePath, String, usize)>, PageError> {
        let mut found = Vec::new();
        let name = target.path.rsplit('/').next().unwrap_or(target.path);
        let url = target.url.trim_end_matches('/');
        for file in typst {
            if file == target.path {
                continue;
            }
            let path = SitePath::new(file)?;
            let text = match changes.text(&path) {
                Ok(Some(text)) => text,
                // Deleted meanwhile, or no text: there is no link in it.
                Ok(None) | Err(FileError::NotText(_) | FileError::Closed(_)) => continue,
                Err(err) => return Err(err.into()),
            };
            // Reading its syntax takes much longer.
            if !text.contains(name) && !text.contains(url) {
                continue;
            }
            let folder = parent(file);
            let new = |value: &str| target.follow(value, folder, folder);
            let (text, count) = typeset_typst::rewrite_strings(&text, NO_LINKS, new);
            if count > 0 {
                found.push((path, text, count));
            }
        }
        let config = SitePath::new(CONFIG_FILE)?;
        if let Some(text) = changes.text(&config)?
            && let Some((text, count)) = replace_in_toml(&text, target.url, target.to_url)
        {
            found.push((config, text, count));
        }
        Ok(found)
    }

    /// The Typst files of the site, by path. Links are not followed.
    fn typst_files(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut folders = vec![(String::new(), 0)];
        while let Some((folder, depth)) = folders.pop() {
            let Ok(entries) = fs::read_dir(self.root.join(&folder)) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                let (Ok(kind), Some(name)) = (
                    entry.file_type(),
                    entry.file_name().to_str().map(str::to_owned),
                ) else {
                    continue;
                };
                let path = if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                };
                if SitePath::new(&path).is_err() {
                    continue;
                }
                if kind.is_dir() && depth < DEEPEST {
                    folders.push((path, depth + 1));
                } else if kind.is_file() && path.ends_with(".typ") {
                    found.push(path);
                }
            }
        }
        found.sort();
        found
    }
}

/// A page that is linked to, and where it goes.
struct Target<'a> {
    path: &'a str,
    to: &'a str,
    url: &'a str,
    to_url: &'a str,
}

impl Target<'_> {
    /// No page at all.
    fn none() -> Self {
        Self {
            path: "",
            to: "",
            url: "",
            to_url: "",
        }
    }

    /// The link `value` of a file in `folder`, which will be in
    /// `new_folder`, once the page has moved; none if it leads elsewhere.
    fn follow(&self, value: &str, folder: &str, new_folder: &str) -> Option<String> {
        if self.path.is_empty() {
            return None;
        }
        let (link, rest) = split_link(value);
        if link.ends_with(".typ") {
            if let Some(from_root) = link.strip_prefix('/') {
                return (from_root == self.path).then(|| format!("/{}{rest}", self.to));
            }
            let is_it = join(folder, link).is_some_and(|path| path == self.path);
            return is_it.then(|| relative(new_folder, self.to) + rest);
        }
        if link == self.url {
            return Some(format!("{}{rest}", self.to_url));
        }
        let bare = self.url.trim_end_matches('/');
        (link == bare && !bare.is_empty())
            .then(|| format!("{}{rest}", self.to_url.trim_end_matches('/')))
    }
}

/// What links pages of different languages: `notes/first`.
fn place(source: &Source) -> String {
    let mut parts = source.dirs.clone();
    parts.extend(source.name.clone());
    parts.join("/")
}

fn set(text: &str, name: &str, code: &str, path: &str) -> Result<String, PageError> {
    typeset_typst::set_frontmatter(text, name, code).ok_or_else(|| unwritable(path))
}

fn unwritable(path: &str) -> PageError {
    let message = format!("the frontmatter of `{path}` is not written there");
    refused("frontmatter", message)
}

/// The folder of the file `path`; empty for the site's own.
fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// A link without its `#…` or `?…`, and that.
fn split_link(link: &str) -> (&str, &str) {
    link.split_at(link.find(['#', '?']).unwrap_or(link.len()))
}

/// The path that `link` names from `folder`; none outside the site.
fn join(folder: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in link.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The file `path` as it is named from `folder`.
fn relative(folder: &str, path: &str) -> String {
    let from: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    let to: Vec<&str> = path.split('/').collect();
    let same = from
        .iter()
        .zip(&to[..to.len() - 1])
        .take_while(|(one, two)| one == two)
        .count();
    let mut parts = vec![".."; from.len() - same];
    parts.extend(&to[same..]);
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_from_folders() {
        assert_eq!(
            join("content/a", "../b/c.typ").as_deref(),
            Some("content/b/c.typ")
        );
        assert_eq!(join("content", "./c.typ").as_deref(), Some("content/c.typ"));
        assert_eq!(join("content", "../../c.typ"), None);
        assert_eq!(relative("content/a", "content/b/c.typ"), "../b/c.typ");
        assert_eq!(relative("content/a", "content/a/c.typ"), "c.typ");
        assert_eq!(relative("content", "content/a/c.typ"), "a/c.typ");
        assert_eq!(relative("", "content/c.typ"), "content/c.typ");
        assert_eq!(relative("content/content", "content/c.typ"), "../c.typ");
    }

    #[test]
    fn links_follow_a_page() {
        let target = Target {
            path: "content/a/x.typ",
            to: "content/b/y.typ",
            url: "/a/x/",
            to_url: "/b/y/",
        };
        let follow = |value: &str| target.follow(value, "content/a", "content/a");
        for (link, new) in [
            ("x.typ", "../b/y.typ"),
            ("./x.typ#top", "../b/y.typ#top"),
            ("/content/a/x.typ", "/content/b/y.typ"),
            ("/a/x/", "/b/y/"),
            ("/a/x", "/b/y"),
            ("/a/x/#top", "/b/y/#top"),
            ("/a/x/?q=1", "/b/y/?q=1"),
        ] {
            assert_eq!(follow(link).as_deref(), Some(new), "{link}");
        }
        for link in ["/a/x/z/", "/a/", "x", "../x.typ", "https://a.b/a/x/", ""] {
            assert_eq!(follow(link), None, "{link}");
        }
    }
}
