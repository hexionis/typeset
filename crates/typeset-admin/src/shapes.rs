//! What the pages look like from far away, drawn again only when their files
//! change.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use typeset_typst::writing::{Shape, shape};

use crate::files::{SiteFiles, SitePath};

/// How far down a page is drawn: more is not seen in a list.
const MOST: f32 = 260.0;

/// By path: the version of the file, and its shape.
#[derive(Default)]
pub(crate) struct Shapes(Mutex<HashMap<String, (String, Arc<Shape>)>>);

impl Shapes {
    /// Those of the pages at `paths` that can be read.
    pub(crate) fn of(
        &self,
        files: &SiteFiles,
        paths: impl Iterator<Item = String>,
    ) -> BTreeMap<String, Arc<Shape>> {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut before = std::mem::take(&mut *known);
        for path in paths {
            let Ok(file) = SitePath::new(&path).and_then(|path| files.read_text(&path)) else {
                continue;
            };
            let kept = before.remove(&path).filter(|(hash, _)| *hash == file.hash);
            let it = kept.unwrap_or_else(|| (file.hash, Arc::new(shape(&file.text, MOST))));
            known.insert(path, it);
        }
        known
            .iter()
            .map(|(path, (_, shape))| (path.clone(), shape.clone()))
            .collect()
    }
}
