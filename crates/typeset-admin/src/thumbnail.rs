//! Small copies of the site's pictures, for lists of them.

use axum::http::header;
use axum::response::{IntoResponse, Response};
use typeset_assets::{ImageOptions, has_variants, variants};

use crate::files::{FileError, SitePath};
use crate::media::MAX_PICTURE;
use crate::panel::Panel;

/// How wide they are, in pixels.
const WIDTH: u32 = 320;

/// Where they are kept.
const CACHE: &str = ".typeset/cache/thumbnails";

/// What an SVG may do if it is opened on its own: nothing.
const POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";

/// The picture, or all of it with `full`.
pub(crate) fn answer(panel: &Panel, path: &SitePath, full: bool) -> Result<Response, FileError> {
    let name = path.as_str();
    let kind = typeset_server::content_type(name);
    if !kind.starts_with("image/") {
        return Err(FileError::NotPicture(name.to_owned()));
    }
    let mut data = panel.files.read(path, MAX_PICTURE)?;
    let is_resized = !full
        && name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| has_variants(extension));
    if is_resized {
        let options = ImageOptions {
            widths: vec![WIDTH],
            avif: false,
            ..ImageOptions::default()
        };
        // One that is small already, or broken, is shown as it is.
        let small = variants(&data, &options, Some(&panel.root.join(CACHE))).ok();
        if let Some(small) = small.and_then(|mut made| made.variants.pop()) {
            data = small.data.to_vec();
        }
    }
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_SECURITY_POLICY, POLICY),
    ];
    Ok((headers, data).into_response())
}
