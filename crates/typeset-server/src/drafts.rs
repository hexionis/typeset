//! Pages as they will look, before they are saved: an editor puts them here
//! and shows them in a frame. They are served at the site's address, where
//! their styles, pictures and links lead to the right places.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use typeset_site::site::SiteAsset;

/// Where they are served: `/_typeset/draft/<name>`.
pub(crate) const PREFIX: &str = "_typeset/draft/";

/// Follows the editor's cursor, tells it where the reader is, and takes over
/// a new version without losing the place; lets somebody write on the page.
const SCRIPT: &str = concat!(
    include_str!("client/draft.js"),
    include_str!("client/write.js"),
);

/// How many are kept; the oldest goes first.
const KEPT: usize = 8;

/// The drafts being shown.
#[derive(Clone, Default)]
pub struct Drafts(Arc<Mutex<VecDeque<Draft>>>);

struct Draft {
    name: String,
    page: Shown,
    files: Vec<SiteAsset>,
}

/// What a draft is shown as.
#[derive(Clone)]
pub enum Shown {
    Page(Arc<str>),
    Pdf(Arc<[u8]>),
}

impl Drafts {
    /// Shows `page` as the draft `name` and returns its path at the site's
    /// address. `files` are those it may use besides those of the last build.
    pub fn show(&self, name: &str, page: Shown, files: Vec<SiteAsset>) -> String {
        let mut drafts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        drafts.retain(|draft| draft.name != name);
        if drafts.len() == KEPT {
            drafts.pop_front();
        }
        drafts.push_back(Draft {
            name: name.to_owned(),
            page,
            files,
        });
        format!("/{PREFIX}{name}")
    }

    /// The draft at `key` (a path without the first `/`): its type and
    /// contents.
    pub(crate) fn page(&self, key: &str) -> Option<(&'static str, Vec<u8>)> {
        let name = key.strip_prefix(PREFIX)?;
        let drafts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let draft = drafts.iter().find(|draft| draft.name == name)?;
        Some(match &draft.page {
            Shown::Page(html) => (
                "text/html; charset=utf-8",
                crate::with_script(html, SCRIPT).into(),
            ),
            Shown::Pdf(pdf) => ("application/pdf", pdf.to_vec()),
        })
    }

    /// The file at `key` that a draft uses.
    pub(crate) fn file(&self, key: &str) -> Option<Arc<[u8]>> {
        let drafts = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut files = drafts.iter().rev().flat_map(|draft| &draft.files);
        let found = files.find(|file| file.url.trim_start_matches('/') == key)?;
        Some(found.data.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_draft_goes_first() {
        let drafts = Drafts::default();
        for i in 0..=KEPT {
            let page = Shown::Page(format!("<body>{i}</body>").into());
            let file = SiteAsset {
                url: format!("/{i}.png"),
                data: Arc::from(&b"x"[..]),
            };
            drafts.show(&format!("d{i}"), page, vec![file]);
        }
        assert!(drafts.page("_typeset/draft/d0").is_none());
        assert!(drafts.file("0.png").is_none());
        let (kind, page) = drafts.page("_typeset/draft/d1").unwrap();
        assert_eq!(kind, "text/html; charset=utf-8");
        assert!(page.starts_with(b"<body>1<script>"));
        assert!(drafts.file("1.png").is_some());
        assert!(drafts.page("d1").is_none());
    }
}
