//! `Site::preview`: a page with a text that is not saved.

use std::fs;
use std::path::Path;

use typeset_site::preview::{Preview, PreviewKind};
use typeset_site::{Site, SiteOptions};

const PAGE: &str = "content/news/first.typ";

fn site(dir: &Path) -> Site {
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "site.toml",
        "schema_version = 1\ntitle = \"Test\"\nbase_url = \"https://example.com/\"\n",
    );
    write(
        "content/index.typ",
        "#metadata((title: \"Home\"))<frontmatter>\nHome",
    );
    write(
        "content/news/_collection.toml",
        "[schema.stars]\ntype = \"int\"\nrequired = true\n",
    );
    write(PAGE, &text("Saved", 1, "Old words"));
    write(
        "content/news/second.typ",
        &text(
            "Second",
            2,
            "#import \"@typeset/web:0.1.0\": *\n#page-link(\"first.typ\")[There]",
        ),
    );
    Site::load(dir, &SiteOptions::default()).unwrap()
}

fn text(title: &str, stars: u8, body: &str) -> String {
    format!("#metadata((title: \"{title}\", stars: {stars}))<frontmatter>\n\n{body}\n")
}

fn preview(site: &mut Site, text: String, kind: PreviewKind) -> Preview {
    site.preview(Path::new(PAGE), text, kind).unwrap()
}

#[test]
fn the_page_has_the_unsaved_text_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let mut site = site(dir.path());
    let new = text("Changed", 3, "New *words* here");
    let page = preview(&mut site, new, PreviewKind::Page);
    assert_eq!(page.errors, []);
    assert_eq!(page.url, "/news/first/");
    assert_eq!((page.words, page.minutes), (3, 1));
    let html = page.html.unwrap();
    assert!(html.contains("<title>Changed"), "{html}");
    assert!(
        html.contains("<p data-typeset-line=\"3\" data-typeset-at=\""),
        "{html}"
    );
    assert!(html.contains(">words</strong> here</p>"), "{html}");
    let saved = fs::read_to_string(dir.path().join(PAGE)).unwrap();
    assert_eq!(saved, text("Saved", 1, "Old words"));

    // A build afterwards knows nothing of it.
    let site = Site::load(dir.path(), &SiteOptions::default()).unwrap();
    let rendering = site.render(&site.compile());
    let first = rendering
        .pages
        .iter()
        .find(|page| page.url == "/news/first/");
    let html = &first.unwrap().html;
    assert!(html.contains("<p>Old words</p>"), "{html}");
}

#[test]
fn errors_are_at_the_lines_of_the_unsaved_text() {
    let dir = tempfile::tempdir().unwrap();
    let mut site = site(dir.path());
    let place = |page: &Preview| {
        let error = &page.errors[0];
        let location = error.location.as_ref().unwrap();
        (location.file.clone(), location.line, page.errors.len())
    };
    let page = preview(
        &mut site,
        text("A", 1, "Fine\n\n#nothing"),
        PreviewKind::Page,
    );
    assert_eq!(place(&page), (PAGE.into(), 5, 1));
    assert!(page.html.is_none());

    // The schema of the collection.
    let wrong = "\n\n#metadata((\n  title: \"A\",\n  stars: \"many\",\n))<frontmatter>\n";
    let page = preview(&mut site, wrong.into(), PreviewKind::Page);
    assert_eq!(place(&page), (PAGE.into(), 5, 1));

    // A link to a page that is not there; the page can still be seen.
    let link = "#import \"@typeset/web:0.1.0\": *\n#page-link(\"gone.typ\")[x]";
    let page = preview(&mut site, text("A", 1, link), PreviewKind::Page);
    assert_eq!(page.errors.len(), 1);
    assert!(page.html.is_some());

    // And it is well again.
    let page = preview(&mut site, text("A", 1, "Fine"), PreviewKind::Page);
    assert_eq!(page.errors, []);
}

#[test]
fn a_pdf_of_the_unsaved_text() {
    let dir = tempfile::tempdir().unwrap();
    let mut site = site(dir.path());
    let page = preview(&mut site, text("A", 1, "Fine"), PreviewKind::Pdf);
    assert_eq!(page.errors, []);
    assert!(page.pdf.unwrap().starts_with(b"%PDF"));
    assert!(
        site.preview(
            Path::new("content/none.typ"),
            String::new(),
            PreviewKind::Page
        )
        .is_none()
    );
}
