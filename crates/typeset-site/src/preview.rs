//! A page as it will look, with a text that is not saved: for an editor.
//!
//! The whole site is compiled, with every other page from the page cache, so
//! that menus, links and lists are those of a build. Only the page itself is
//! rendered, and nothing is written but the cache of the other pages. What
//! takes long and changes nothing in the text is left out: smaller images,
//! Open Graph images and the search index.

use std::path::Path;
use std::sync::Arc;

use typeset_typst::{Diagnostic, SiteData};

use crate::site::{SearchIndex, Site, SiteAsset, Unsaved, slash_path};

/// What a preview shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    Page,
    Pdf,
}

/// A previewed page.
#[derive(Debug)]
pub struct Preview {
    /// The page's URL, relative to `base_url`; empty if it did not compile.
    pub url: String,
    /// The page, if there is nothing wrong with it.
    pub html: Option<Arc<str>>,
    pub pdf: Option<Arc<[u8]>>,
    /// The files the site's pages use, images first of all: the page may use
    /// some that the last build does not have.
    pub files: Vec<SiteAsset>,
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<Diagnostic>,
    /// The fields of its frontmatter; `None` if they cannot be read.
    pub frontmatter: Option<serde_json::Map<String, serde_json::Value>>,
    /// Its words and how many minutes reading it takes.
    pub words: usize,
    pub minutes: usize,
}

impl Site {
    /// Shows the page of the source file `path` (relative to the root) as if
    /// `text` were saved. `None` if the site has no such page.
    pub fn preview(&mut self, path: &Path, text: String, kind: PreviewKind) -> Option<Preview> {
        let source = self
            .content
            .pages
            .iter()
            .find(|source| source.item.is_none() && source.path == path)?
            .clone();
        self.env.set_unsaved(source.file(), text.clone());
        self.unsaved = Some(Unsaved {
            path: source.path.clone(),
            text,
            pdf: kind == PreviewKind::Pdf,
        });
        let mut compilation = self.compile();
        let file = slash_path(&source.path);
        let about = |diagnostic: &Diagnostic| match &diagnostic.location {
            Some(location) => location.file == file,
            None => {
                diagnostic.message.starts_with(&format!("{file}:"))
                    || diagnostic.message.contains(&format!(" {file}:"))
            }
        };
        let failed = compilation
            .failed
            .iter()
            .find(|page| page.source.path == source.path);
        // What stopped the page may be in a file it imports.
        let mut errors = failed.map_or_else(Vec::new, |page| page.errors.clone());
        for error in &compilation.errors {
            if about(error) && !errors.contains(error) {
                errors.push(error.clone());
            }
        }
        let warnings = std::mem::take(&mut compilation.warnings);
        let mut preview = Preview {
            url: String::new(),
            html: None,
            pdf: None,
            files: Vec::new(),
            errors,
            warnings: warnings.into_iter().filter(about).collect(),
            frontmatter: None,
            words: 0,
            minutes: 0,
        };
        let page = compilation
            .pages
            .iter()
            .find(|page| page.source.path == source.path);
        let Some(page) = page else {
            let data = SiteData::default();
            preview.frontmatter = self.env.compile_frontmatter(source.file(), &data);
            return Some(preview);
        };
        preview.url.clone_from(&page.url);
        preview.frontmatter = Some(page.page.frontmatter.clone());
        preview.words = page.words;
        let speed = &self.config.build.reading_speed;
        preview.minutes = speed.minutes(page.words, &source.lang);
        if let Some(url) = &page.pdf {
            let found = compilation.assets.iter().find(|asset| asset.url == *url);
            preview.pdf = found.map(|asset| asset.data.clone());
        }
        if kind == PreviewKind::Page {
            let mut rendering = self.render_with(&compilation, SearchIndex::Now, None);
            preview.html = rendering.pages.pop().map(|page| page.html);
            preview.errors.append(&mut rendering.errors);
            preview.warnings.append(&mut rendering.warnings);
            preview.files = compilation.assets;
            preview.files.append(&mut rendering.assets);
        }
        Some(preview)
    }

    /// `markup` alone as HTML: a formula, a line of text.
    pub fn snippet(&mut self, markup: &str) -> Result<String, Vec<Diagnostic>> {
        // No file of this name can be a page.
        let path = Path::new("content/.snippet.typ");
        self.env.set_unsaved(path, markup.to_owned());
        let page = self.env.compile_page(path).output?;
        Ok(typeset_html::serialize(&page.body))
    }
}
