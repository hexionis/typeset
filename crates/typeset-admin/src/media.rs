//! The site's pictures: which there are, where they are used, and with which
//! alternative text. Read from the files each time it is asked for.
//!
//! A `.typ` source uses the pictures its strings lead to, whether it shows
//! them itself or gives them to a function or its frontmatter. Elsewhere
//! (templates, styles, settings, data) a picture is used where its file name
//! is written. A picture that is left is used nowhere, unless a program puts
//! its name together; so deleting one keeps it in the trash.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use serde::Serialize;
use typeset_assets::{ImageOptions, VariantFormat, has_variants, picture_size, variants};
use typeset_typst::ImageAlt;

use crate::files::{FileError, SiteFiles, SitePath, is_closed};
use crate::overview::beside;
use crate::panel::Panel;

/// The largest picture that is read or taken.
pub(crate) const MAX_PICTURE: usize = 64 * 1024 * 1024;

/// Where pictures are.
const FOLDERS: [&str; 3] = ["content", "assets", "static"];

const PICTURES: [&str; 7] = ["avif", "gif", "jpeg", "jpg", "png", "svg", "webp"];

/// Other files that can name a picture.
const TEXTS: [&str; 18] = [
    "html", "css", "js", "mjs", "ts", "tsx", "jsx", "vue", "svelte", "json", "toml", "yaml", "yml",
    "csv", "xml", "bib", "md", "txt",
];

/// The largest of them that is read.
const MAX_TEXT: u64 = 2 * 1024 * 1024;

/// A picture of the site.
#[derive(Debug, Serialize)]
pub(crate) struct Picture {
    path: String,
    bytes: u64,
    /// When it changed, in milliseconds since 1970.
    modified: u64,
    /// For JPEG and PNG.
    size: Option<(u32, u32)>,
    uses: Vec<Use>,
    /// Other files that name it.
    named_in: BTreeSet<String>,
}

/// A place in a Typst source that uses a picture.
#[derive(Debug, Serialize)]
struct Use {
    file: String,
    line: usize,
    column: usize,
    written: String,
    /// `none` if it is no call of `image`: there is nothing to describe.
    alt: Alt,
}

#[derive(Debug, Serialize)]
#[serde(tag = "is", content = "text", rename_all = "snake_case")]
enum Alt {
    None,
    Missing,
    Text(String),
    Computed,
}

/// Whether the name is that of a picture.
fn is_picture(name: &str) -> bool {
    extension(name).is_some_and(|it| PICTURES.contains(&it.as_str()))
}

fn extension(name: &str) -> Option<String> {
    let (_, extension) = name.rsplit_once('.')?;
    Some(extension.to_ascii_lowercase())
}

/// Calls `f` with every file below `folder` and its path from the site.
pub(crate) fn each_file(folder: &Path, path: &str, f: &mut dyn FnMut(&fs::DirEntry, String)) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let below = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}/{name}")
        };
        if name.starts_with('.') || is_closed(&below) {
            continue;
        }
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => each_file(&entry.path(), &below, f),
            Ok(kind) if kind.is_file() => f(&entry, below),
            _ => {}
        }
    }
}

/// The paths of the site's pictures, in order.
pub(crate) fn paths(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for dir in FOLDERS {
        each_file(&root.join(dir), dir, &mut |_, path| {
            if is_picture(&path) {
                found.push(path);
            }
        });
    }
    found.sort();
    found
}

/// Calls `f` with every text file of the site and its path.
pub(crate) fn site_texts(root: &Path, f: &mut dyn FnMut(&str, &str)) {
    each_file(root, "", &mut |entry, path| {
        let is_text = extension(&path).is_some_and(|it| it == "typ" || TEXTS.contains(&&*it));
        if is_text
            && entry.metadata().is_ok_and(|data| data.len() <= MAX_TEXT)
            && let Ok(text) = fs::read_to_string(entry.path())
        {
            f(&path, &text);
        }
    });
}

/// The site's pictures, the newest first.
pub(crate) fn list(root: &Path) -> Vec<Picture> {
    let mut pictures = BTreeMap::new();
    let mut texts = Vec::new();
    each_file(root, "", &mut |entry, path| {
        let Ok(data) = entry.metadata() else { return };
        let is_ours = FOLDERS
            .iter()
            .any(|dir| path.starts_with(&format!("{dir}/")));
        if is_ours && is_picture(&path) {
            let since = |time: std::time::SystemTime| time.duration_since(UNIX_EPOCH).ok();
            let modified = data.modified().ok().and_then(since);
            let picture = Picture {
                path: path.clone(),
                bytes: data.len(),
                modified: modified.map_or(0, |time| time.as_millis().try_into().unwrap_or(0)),
                size: extension(&path)
                    .filter(|it| has_variants(it))
                    .and_then(|_| picture_size(&entry.path())),
                uses: Vec::new(),
                named_in: BTreeSet::new(),
            };
            pictures.insert(path, picture);
        } else if data.len() <= MAX_TEXT
            && extension(&path).is_some_and(|it| it == "typ" || TEXTS.contains(&it.as_str()))
        {
            texts.push(path);
        }
    });

    let mut names: HashMap<String, Vec<String>> = HashMap::new();
    for path in pictures.keys() {
        names
            .entry(name_of(path).to_owned())
            .or_default()
            .push(path.clone());
    }
    for file in texts {
        let Ok(text) = fs::read_to_string(root.join(&file)) else {
            continue;
        };
        let named = |name: &str, pictures: &mut BTreeMap<String, Picture>| {
            for path in names.get(name).into_iter().flatten() {
                if let Some(picture) = pictures.get_mut(path) {
                    picture.named_in.insert(file.clone());
                }
            }
        };
        if !file.ends_with(".typ") {
            text.split(['"', '\'', '(', ')', '`', '<', '>', '\n'])
                .flat_map(|part| [part].into_iter().chain(part.split([' ', ',', ';', '\t'])))
                .for_each(|part| named(name_of(part.trim()), &mut pictures));
            continue;
        }
        // Few sources name one: the others need not be parsed.
        let low = text.to_ascii_lowercase();
        if !PICTURES.iter().any(|end| low.contains(&format!(".{end}"))) {
            continue;
        }
        for it in typeset_typst::written_strings(&text) {
            let lead = [
                beside(&file, &it.value),
                // An address of the site: `/card.png` is `static/card.png`.
                it.value
                    .strip_prefix('/')
                    .map(|path| format!("static/{path}")),
            ];
            let Some(path) = lead
                .into_iter()
                .flatten()
                .find(|it| pictures.contains_key(it))
            else {
                named(name_of(&it.value), &mut pictures);
                continue;
            };
            if let Some(picture) = pictures.get_mut(&path) {
                picture.uses.push(Use {
                    file: file.clone(),
                    line: it.line,
                    column: it.column,
                    written: it.value,
                    alt: match it.image {
                        None => Alt::None,
                        Some(ImageAlt::Missing) => Alt::Missing,
                        Some(ImageAlt::Text(text)) => Alt::Text(text),
                        Some(ImageAlt::Computed) => Alt::Computed,
                    },
                });
            }
        }
    }
    let mut pictures: Vec<Picture> = pictures.into_values().collect();
    pictures.sort_by(|a, b| (b.modified, &a.path).cmp(&(a.modified, &b.path)));
    pictures
}

/// The last part of a path or an address.
fn name_of(path: &str) -> &str {
    let path = path.split(['?', '#']).next().unwrap_or_default();
    path.rsplit('/').next().unwrap_or_default()
}

/// A copy that is published beside a picture.
#[derive(Debug, Serialize)]
pub(crate) struct Copy {
    format: &'static str,
    width: u32,
    bytes: usize,
}

/// The copies a build makes of the picture. Slow the first time; the next
/// build finds them.
pub(crate) fn copies(panel: &Panel, path: &SitePath) -> Result<Vec<Copy>, FileError> {
    let name = path.as_str();
    if !extension(name).is_some_and(|it| has_variants(&it)) {
        return Ok(Vec::new());
    }
    let Ok(config) = panel.config() else {
        return Ok(Vec::new());
    };
    let options = ImageOptions {
        widths: config.images.widths.clone(),
        avif: config.images.avif,
        quality: config.images.quality,
    };
    let data = panel.files.read(path, MAX_PICTURE)?;
    let cache = panel.root.join(".typeset/cache/images");
    let made = typeset_typst::catch_panic("while resizing the picture", || {
        variants(&data, &options, Some(&cache))
    });
    let made = match made {
        Ok(Ok(made)) => made,
        _ => return Err(FileError::NotPicture(name.to_owned())),
    };
    let original = if made.mime == "image/png" {
        "PNG"
    } else {
        "JPEG"
    };
    let copy = |it: &typeset_assets::Variant| Copy {
        format: match it.format {
            VariantFormat::Avif => "AVIF",
            VariantFormat::Original => original,
        },
        width: it.width,
        bytes: it.data.len(),
    };
    Ok(made.variants.iter().map(copy).collect())
}

/// Takes in the picture `data` as `path`, or with a number after its name if
/// there is another one: where it is. One that is there already stays alone.
pub(crate) fn upload(files: &SiteFiles, path: &str, data: &[u8]) -> Result<String, FileError> {
    let refused = || FileError::NotPicture(name_of(path).to_owned());
    let is_ours = FOLDERS
        .iter()
        .any(|dir| path.starts_with(&format!("{dir}/")));
    let (stem, end) = path.rsplit_once('.').ok_or_else(refused)?;
    if !is_ours || !is_picture(path) || !is_a(&end.to_ascii_lowercase(), data) {
        return Err(refused());
    }
    for n in 1..1000 {
        let path = if n == 1 {
            path.to_owned()
        } else {
            format!("{stem}-{n}.{end}")
        };
        let at = SitePath::new(&path)?;
        match files.create(&at, data) {
            Err(FileError::Exists(_)) => {
                if files
                    .read(&at, MAX_PICTURE)
                    .is_ok_and(|there| there == data)
                {
                    return Ok(path);
                }
            }
            done => return done.map(|()| path),
        }
    }
    Err(FileError::Exists(path.to_owned()))
}

/// Whether `data` begins as files with this extension do: a renamed HEIC or
/// PDF would be shown by no browser.
fn is_a(extension: &str, data: &[u8]) -> bool {
    match extension {
        "jpg" | "jpeg" => data.starts_with(&[0xff, 0xd8, 0xff]),
        "png" => data.starts_with(b"\x89PNG\r\n\x1a\n"),
        "gif" => data.starts_with(b"GIF8"),
        "webp" => data.len() > 12 && data.starts_with(b"RIFF") && data[8..].starts_with(b"WEBP"),
        "avif" => data.len() > 12 && data[4..].starts_with(b"ftypavi"),
        "svg" => std::str::from_utf8(data).is_ok_and(|text| text.contains("<svg")),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_found_where_they_are_used() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        for path in [
            "content/notes/a.svg",
            "content/b.svg",
            "assets/logo.svg",
            "static/card one.svg",
            "static/free.svg",
            "dist/b.svg",
            "content/helper.svg",
            "assets/site.toml.svg",
        ] {
            write(path, "<svg/>");
        }
        write(
            "content/notes/n.typ",
            "#metadata((image: \"/card one.svg\"))<frontmatter>\n#image(\"a.svg\") #image(\"../b.svg\", alt: \"B\")\n\
             #let x = \"../b.svg\"\n#image(\"/content/b.svg\", alt: y)\n#photo(\"helper.svg\")\n// free.svg",
        );
        write(
            "templates/base.html",
            "<img src=\"{{ asset('logo.svg') }}\">",
        );
        write("dist/index.html", "free.svg");
        let seen = list(dir.path());
        let uses = |path: &str| {
            let it = seen.iter().find(|it| it.path == path).unwrap();
            let uses = it
                .uses
                .iter()
                .map(|it| format!("{}:{} {:?}", it.line, it.column, it.alt));
            (
                uses.collect::<Vec<_>>(),
                it.named_in.iter().cloned().collect::<Vec<_>>(),
            )
        };
        let none = Vec::<String>::new;
        assert_eq!(seen.len(), 7);
        assert_eq!(
            uses("content/notes/a.svg"),
            (vec!["2:2 Missing".into()], none())
        );
        assert_eq!(
            uses("content/b.svg").0,
            ["2:18 Text(\"B\")", "3:10 None", "4:2 Computed"]
        );
        assert_eq!(uses("static/card one.svg").0, ["1:19 None"]);
        assert_eq!(
            uses("assets/logo.svg"),
            (none(), vec!["templates/base.html".into()])
        );
        // By a function: another folder's, but its name.
        assert_eq!(
            uses("content/helper.svg"),
            (none(), vec!["content/notes/n.typ".into()])
        );
        assert_eq!(uses("static/free.svg"), (none(), none()));
        assert_eq!(paths(dir.path()).len(), 7);
    }

    #[test]
    fn uploads_never_write_over_another() {
        let dir = tempfile::tempdir().unwrap();
        let files = SiteFiles::open(dir.path()).unwrap();
        let up = |path: &str, data: &[u8]| upload(&files, path, data);
        assert_eq!(
            up("static/img/a.svg", b"<svg/>").unwrap(),
            "static/img/a.svg"
        );
        assert_eq!(
            up("static/img/a.svg", b"<svg/>").unwrap(),
            "static/img/a.svg"
        );
        assert_eq!(
            up("static/img/a.svg", b"<svg />").unwrap(),
            "static/img/a-2.svg"
        );
        for (path, data) in [
            ("static/a.png", &b"<svg/>"[..]),
            ("static/a.html", b"<svg/>"),
            ("templates/a.svg", b"<svg/>"),
            ("static", b"<svg/>"),
        ] {
            assert!(
                matches!(up(path, data), Err(FileError::NotPicture(_))),
                "{path}"
            );
        }
        assert!(matches!(
            up("static/../a.svg", b"<svg/>"),
            Err(FileError::Closed(_))
        ));
        assert_eq!(
            fs::read(dir.path().join("static/img/a.svg")).unwrap(),
            b"<svg/>"
        );
    }
}
