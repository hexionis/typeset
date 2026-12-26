//! `typeset admin` end to end, in a real browser.

#[path = "common/browser.rs"]
mod browser;
#[path = "common/cdp.rs"]
mod cdp;
mod common;

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use cdp::Page;
use common::Server;
use typeset_admin::NewLogin;

/// A small site: path and text of each file.
fn site(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let config = "schema_version = 1\ntitle = \"T\"\nbase_url = \"https://example.com/\"\n";
    for (path, text) in [("site.toml", config)].iter().chain(files) {
        write(dir.path(), path, text);
    }
    dir
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn the_link_opens_the_panel_and_it_follows_the_site() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = site(&[
        ("content/index.typ", "Home"),
        (
            "content/draft.typ",
            "#metadata((draft: true))<frontmatter>\nDraft",
        ),
    ]);
    let (mut server, link) = Server::admin(dir.path());

    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait(
        "document.querySelector('h1.state') && document.querySelectorAll('.hang .piece').length === 2",
    );
    // The key does not stay in the address.
    assert_eq!(page.eval("location.pathname + location.search"), "/");
    assert_eq!(page.eval("document.cookie"), "");

    // The site is shown at its own address, drafts too.
    let site_url = page
        .eval("document.querySelector('.acts a[target=_blank]').href")
        .as_str()
        .unwrap()
        .to_owned();
    let panel_url = link.split('?').next().unwrap();
    assert_ne!(site_url, panel_url);
    assert_eq!(
        page.eval("document.querySelectorAll('.hang .piece.draft').length"),
        1
    );
    assert_eq!(
        page.eval("document.querySelectorAll('.hang .piece.bad').length"),
        0
    );

    write(dir.path(), "content/index.typ", "#let x =");
    page.wait(
        "document.querySelectorAll('.hang .piece.bad').length === 1 && document.querySelector('.wrong')",
    );
    write(dir.path(), "content/index.typ", "Fixed");
    page.wait(
        "document.querySelectorAll('.hang .piece.bad').length === 0 && !document.querySelector('.wrong')",
    );
    assert_eq!(page.problems, Vec::<String>::new());

    page.goto(&format!("{site_url}draft/"));
    page.wait("document.body.innerText.includes('Draft')");
    // A script of the site cannot use the panel.
    let stolen = page.eval(&format!(
        "fetch('{panel_url}api/v1/status', {{ credentials: 'include' }})\
         .then((answer) => answer.text(), () => 'refused')"
    ));
    assert_eq!(stolen, "refused");
    let sent = page.eval(&format!(
        "fetch('{panel_url}api/v1/files/content/index.typ', {{\
           method: 'PUT', credentials: 'include', mode: 'no-cors', body: '{{}}'\
         }}).then((answer) => answer.type, () => 'refused')"
    ));
    assert_eq!(sent, "refused");
    let file = fs::read_to_string(dir.path().join("content/index.typ"));
    assert_eq!(file.unwrap(), "Fixed");

    assert!(server.interrupt(Duration::from_secs(5)));
}

#[test]
fn overview_corrects_a_broken_link_creates_a_draft_and_undoes_both() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\", summary: \"Welcome\"))<frontmatter>\n#link(\"/aboot/\")[About]\n",
        ),
        (
            "content/about.typ",
            "#metadata((title: \"About\", summary: \"About us\"))<frontmatter>\nHello\n",
        ),
    ]);
    let (mut server, link) = Server::admin(dir.path());
    let panel_url = link.split('?').next().unwrap().to_owned();

    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait(
        "document.querySelectorAll('.hang .piece.bad').length === 1 && document.querySelector('#notes .notes > li')",
    );

    // Clicking the broken page opens its correction inline with the suggested fix.
    page.eval("document.querySelector('.hang .piece.bad').click()");
    page.wait("document.querySelector('#notes .fixit .btn.first')");
    assert!(page.text("#notes .fixit").contains("/about/"));

    // Applying the fix updates the source file and clears the error.
    page.eval("document.querySelector('#notes .fixit .btn.first').click()");
    page.wait("document.querySelectorAll('.hang .piece.bad').length === 0");
    let text = fs::read_to_string(dir.path().join("content/index.typ")).unwrap();
    assert!(text.contains("/about/"), "{text}");

    // Undoing restores the original file without reopening the correction form.
    page.eval("document.querySelector('.toast button').click()");
    page.wait("document.querySelectorAll('.hang .piece.bad').length === 1");
    let text = fs::read_to_string(dir.path().join("content/index.typ")).unwrap();
    assert!(text.contains("/aboot/"), "{text}");
    assert_eq!(
        page.eval("document.querySelector('#notes .fixit') === null"),
        true
    );

    // Creating a draft via the New page dialog writes the file, and Undo removes it.
    page.eval("document.querySelector('.acts .btn.first').click()");
    page.wait("document.querySelector('dialog.ask[open] input.big')");
    page.eval(
        "(() => { \
           const input = document.querySelector('dialog.ask input.big'); \
           input.value = 'Second note'; \
           input.dispatchEvent(new Event('input', { bubbles: true })); \
         })()",
    );
    page.wait("!document.querySelector('dialog.ask .btn.first').disabled");
    page.eval("document.querySelector('dialog.ask .btn.first').click()");
    // It is there to be written at once.
    page.wait("location.pathname === '/edit/content/second-note.typ' && document.querySelector('.write-page')");
    assert!(dir.path().join("content/second-note.typ").is_file());

    page.eval("document.querySelector('.toast button').click()");
    page.eval("document.querySelector('.write-back').click()");
    page.wait("document.querySelector('.nav')");
    page.eval("document.querySelector('.nav a[href=\"/\"]').click()");
    page.wait("document.querySelectorAll('.hang .piece').length === 2");
    assert!(!dir.path().join("content/second-note.typ").exists());

    // Running "Check the site" finishes cleanly.
    page.eval("document.querySelectorAll('.acts .btn')[1].click()");
    page.wait("document.querySelector('.toast.on') && !document.querySelectorAll('.acts .btn')[1].disabled");

    // Language and theme preferences persist across reloads.
    page.eval("document.querySelector('.panel-menu').click()");
    page.wait("document.querySelector('.about-panel button[lang=\"tr\"]')");
    page.eval("document.querySelector('.about-panel button[lang=\"tr\"]').click()");
    page.eval("document.querySelectorAll('.about-panel [role=\"group\"] button')[1].click()");
    page.wait("document.documentElement.lang === 'tr' && document.documentElement.dataset.theme === 'dark'");
    let kept = dir.path().join(".typeset/admin/preferences.json");
    let start = std::time::Instant::now();
    while !fs::read_to_string(&kept).is_ok_and(|it| it.contains("dark") && it.contains("\"tr\"")) {
        assert!(start.elapsed() < Duration::from_secs(20), "it was not kept");
        std::thread::sleep(Duration::from_millis(50));
    }
    page.goto(&panel_url);
    page.wait("document.querySelector('h1.state') && document.documentElement.lang === 'tr' && document.documentElement.dataset.theme === 'dark'");

    assert_eq!(page.problems, Vec::<String>::new());
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// Two languages, a collection with tags, and links between the pages.
const TWO_LANGUAGES: &str = r#"
schema_version = 1
title = "T"
base_url = "https://example.com/"
default_lang = "en"
languages = ["en", "tr"]

[taxonomies]
tags = {}
"#;

/// Presses a key wherever the keyboard stands.
fn press(page: &mut Page, key: &str, modifiers: &str) {
    page.eval(&format!(
        "document.activeElement.dispatchEvent(new KeyboardEvent('keydown', \
           {{ key: '{key}', bubbles: true, cancelable: true, {modifiers} }}))"
    ));
}

/// The panel in English, whatever the browser speaks.
fn in_english(page: &mut Page) {
    if page.eval("document.documentElement.lang") == "en" {
        return;
    }
    page.eval("document.querySelector('.panel-menu').click()");
    page.wait("document.querySelector('.about-panel button[lang=\"en\"]')");
    page.eval("document.querySelector('.about-panel button[lang=\"en\"]').click()");
    page.wait("document.documentElement.lang === 'en'");
    page.eval("document.querySelector('.panel-menu').click()");
    page.wait("!document.querySelector('.about-panel')");
}

/// Clicks the first of `selector` that says `text`, once it is there.
fn click(page: &mut Page, selector: &str, text: &str) {
    let find = format!(
        "[...document.querySelectorAll('{selector}')].find((it) => it.textContent.trim().startsWith('{text}') && !it.disabled)"
    );
    // Found and pressed at once: it may be drawn anew in between.
    page.wait(&format!(
        "((it) => {{ it?.click(); return !!it; }})({find})"
    ));
}

/// Writes into a field as somebody does.
fn fill(page: &mut Page, selector: &str, text: &str) {
    page.wait(&format!("document.querySelector('{selector}')"));
    page.eval(&format!(
        "(() => {{ const field = document.querySelector('{selector}'); field.value = '{text}'; \
           field.dispatchEvent(new Event('input', {{ bubbles: true }})); }})()"
    ));
}

#[test]
fn content_is_found_moved_tagged_scheduled_translated_and_deleted() {
    let Some(browser) = browser::find() else {
        return;
    };
    let note = |title: &str, more: &str| {
        format!("#metadata((title: \"{title}\", {more}))<frontmatter>\n{title}\n")
    };
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\n#link(\"/notes/first/\")[First]\n",
        ),
        (
            "content/notes/first.typ",
            &note(
                "First",
                "date: datetime(year: 2026, month: 3, day: 4), tags: (\"rust\",)",
            ),
        ),
        (
            "content/notes/second.typ",
            &note(
                "Second",
                "date: datetime(year: 2026, month: 3, day: 5), draft: true",
            ),
        ),
    ]);
    write(dir.path(), "site.toml", TWO_LANGUAGES);
    let read = |path: &str| fs::read_to_string(dir.path().join(path)).unwrap_or_default();
    let (mut server, link) = Server::admin(dir.path());

    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/content\"]')");
    in_english(&mut page);
    // The screens change without loading the panel again.
    page.eval("window.isSame = true; document.querySelector('.nav a[href=\"/content\"]').click()");
    page.wait("document.querySelectorAll('.rows .line[aria-rowindex]:not(.titles)').length === 3");
    assert_eq!(page.eval("window.isSame && location.pathname"), "/content");

    // Searching offers the filters it could mean.
    fill(&mut page, ".ask-for .input", "rus");
    page.wait("document.querySelectorAll('.rows .line[aria-rowindex]:not(.titles)').length === 1");
    click(&mut page, ".chips .chip", "");
    page.wait("document.querySelector('.chips .chip.on') && document.querySelector('.ask-for .input').value === ''");
    assert_eq!(
        page.eval("document.querySelectorAll('.rows .line[aria-rowindex]:not(.titles)').length"),
        1
    );
    click(&mut page, ".chips .chip.on", "");
    page.wait("document.querySelectorAll('.rows .line[aria-rowindex]:not(.titles)').length === 3");

    // The keyboard: down twice, select both with a range, look at one.
    page.eval("document.activeElement.blur()");
    press(&mut page, "j", "");
    press(&mut page, "x", "");
    press(&mut page, "j", "");
    press(&mut page, "x", "shiftKey: true");
    page.wait("document.querySelectorAll('.rows .tick :checked').length === 2");
    press(&mut page, " ", "");
    page.wait("document.querySelector('.peek')");
    press(&mut page, "Escape", "");
    page.wait("!document.querySelector('.peek')");

    // Both get a tag at once.
    click(&mut page, ".bulk button", "Tags");
    fill(&mut page, "dialog .f .input", "new");
    click(&mut page, "dialog .btn.first", "Save");
    page.wait("!document.querySelector('dialog') && document.querySelector('.rows').textContent.includes('new')");
    for file in ["content/notes/first.typ", "content/notes/second.typ"] {
        assert!(read(file).contains("\"new\""), "{}", read(file));
    }
    press(&mut page, "Escape", "");
    page.wait("!document.querySelector('.bulk')");

    // Renaming shows what changes, and takes the link along.
    let menu = |page: &mut Page, title: &str, item: &str| {
        page.wait(&format!(
            "document.querySelector('[aria-label=\"Actions: {title}\"]')"
        ));
        page.eval(&format!(
            "document.querySelector('[aria-label=\"Actions: {title}\"]').closest('button').click()"
        ));
        click(page, ".pop .item", item);
    };
    menu(&mut page, "First", "Move or rename");
    fill(&mut page, "dialog .f .input", "one");
    page.wait("document.querySelector('dialog .plan')");
    let plan = page.text("dialog .plan");
    assert!(plan.contains("/notes/one/"), "{plan}");
    assert!(plan.contains("content/index.typ"), "{plan}");
    click(&mut page, "dialog .btn.first", "Move");
    page.wait("document.querySelector('.rows [title=\"content/notes/one.typ\"]')");
    assert!(read("content/index.typ").contains("/notes/one/"));
    assert!(read("content/notes/one.typ").contains("/notes/first/"));

    // Ctrl Z takes it back, on another screen too.
    page.eval("document.querySelector('.head .seg a[href=\"/content/translations\"]').click()");
    page.wait("document.querySelector('.matrix')");
    press(&mut page, "z", "ctrlKey: true");
    page.wait("document.querySelector('.rows [title=\"content/notes/first.typ\"]')");
    assert!(read("content/index.typ").contains("/notes/first/"));

    // A translation is started where it is missing.
    page.eval("document.querySelector('.matrix [aria-label*=\"Start: First\"]').click()");
    page.wait("document.querySelectorAll('.matrix .there').length === 4");

    // In the calendar a page goes to another day.
    page.eval("document.querySelector('.head .seg a[href=\"/content/calendar\"]').click()");
    page.wait("document.querySelector('.month')");
    let month = "document.querySelector('#month').textContent";
    for _ in 0..120 {
        if page.eval(month) == "March 2026" {
            break;
        }
        click(&mut page, ".month-head .btn", "← Previous");
    }
    page.wait("document.querySelector('.day [data-page=\"content/notes/second.typ\"]')");
    page.eval(
        "(() => { \
           const data = new DataTransfer(); \
           const drag = (el, type) => el.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: data })); \
           const to = document.querySelector('time[datetime=\"2026-03-12\"]').closest('.day'); \
           drag(document.querySelector('[data-page=\"content/notes/second.typ\"]'), 'dragstart'); \
           drag(to, 'dragover'); \
           drag(to, 'drop'); \
         })()",
    );
    let on = |day: &str| {
        format!(
            "document.querySelector('time[datetime=\"{day}\"]').closest('.day').textContent.includes('Second')"
        )
    };
    page.wait(&on("2026-03-12"));
    assert!(read("content/notes/second.typ").contains("day: 12"));
    page.eval("document.querySelector('[data-page=\"content/notes/second.typ\"] .name').focus()");
    press(&mut page, "ArrowRight", "altKey: true");
    page.wait(&on("2026-03-13"));
    page.wait("document.activeElement.textContent === 'Second'");

    // Deleted pages can be brought back.
    page.eval("document.querySelector('.head .seg a[href=\"/content\"]').click()");
    menu(&mut page, "First", "Delete");
    page.wait("document.querySelector('dialog .files')");
    assert!(page.text("dialog .files").contains("content/index.typ"));
    click(&mut page, "dialog .btn.first", "Delete");
    page.wait("!document.querySelector('.rows [title=\"content/notes/first.typ\"]')");
    assert_eq!(read("content/notes/first.typ"), "");
    page.eval("document.querySelector('.head .seg a[href=\"/content/trash\"]').click()");
    click(&mut page, ".deleted .btn", "Restore");
    page.wait("document.querySelector('.nothing')");
    assert!(read("content/notes/first.typ").contains("First"));

    // A phone shows cards, and nothing sticks out.
    page.resize(390, 844);
    for screen in ["", "/translations", "/calendar", "/trash"] {
        page.eval(&format!(
            "document.querySelector('.head .seg a[href=\"/content{screen}\"]').click()"
        ));
        page.wait(&format!("location.pathname === '/content{screen}'"));
        assert_eq!(
            page.eval("(() => { const sheet = document.querySelector('.sheet'); return sheet.scrollWidth - sheet.clientWidth; })()"),
            0,
            "{screen}"
        );
    }

    // The look at a page runs none of its scripts, and the browser says so.
    page.problems
        .retain(|it| !it.contains("the document's frame is sandboxed"));
    assert_eq!(page.problems, Vec::<String>::new());
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// Types with the keyboard.
fn type_text(page: &mut Page, text: &str) {
    page.call("Input.insertText", serde_json::json!({ "text": text }));
}

#[test]
fn a_page_is_written_with_its_preview_details_and_corrections() {
    let Some(browser) = browser::find() else {
        return;
    };
    let first = "content/notes/first.typ";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            first,
            "#metadata((\n  title: \"First\", // stays\n  tags: (\"rust\",),\n))<frontmatter>\n\n= Part\n\nSome words.\n",
        ),
        (
            "content/days/_collection.toml",
            "[schema]\ndate = { type = \"datetime\" }\n",
        ),
        (
            "content/days/day.typ",
            "#metadata((title: \"A day\", date: datetime(year: 2026, month: 3, day: 4)))<frontmatter>\n",
        ),
    ]);
    write(dir.path(), "site.toml", TWO_LANGUAGES);
    let read = || fs::read_to_string(dir.path().join(first)).unwrap();
    let wait_for_file = |what: &str| {
        let start = std::time::Instant::now();
        while !read().contains(what) {
            assert!(start.elapsed() < Duration::from_secs(20), "{}", read());
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (mut server, link) = Server::admin(dir.path());

    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/content\"]')");
    in_english(&mut page);
    page.eval(
        "window.heard = []; addEventListener('message', ({ data }) => window.heard.push(data.typeset)); \
         document.querySelector('.nav a[href=\"/content\"]').click()",
    );
    // The list leads to the editor; there the text can be seen as Typst.
    click(&mut page, ".rows .name", "First");
    page.wait("location.pathname === '/edit/content/notes/first.typ'");
    page.wait("window.heard.includes('ready')");
    page.wait("document.querySelector('.write-page')?.getAttribute('aria-busy') === 'false'");
    click(&mut page, ".write-seg button", "Side by side");
    page.wait("document.querySelector('.folded')");
    assert_eq!(page.text(".ty-head"), "= Part");

    // Without errors it saves itself, and the page follows without loading
    // again.
    page.eval("window.heard = []; document.querySelector('.cm-content').focus()");
    press(&mut page, "End", "ctrlKey: true");
    // The answer to the first save gets lost; it is tried again.
    lose_an_answer(&mut page);
    type_text(&mut page, "More words.");
    page.wait("window.heard.includes('updated')");
    wait_for_file("More words.");
    let is_saved = "document.querySelector('.write-state').textContent.startsWith('Saved') \
                    && document.querySelector('.write-save').disabled";
    page.wait(&format!("window.lost && {is_saved}"));
    assert_eq!(page.eval("window.heard.includes('ready')"), false);

    // An error is said under its line and corrected; until then nothing is
    // saved.
    type_text(&mut page, " #strog[x]");
    page.wait("document.querySelector('.note.error')?.textContent.includes('strong')");
    assert!(!read().contains("strog"));
    press(&mut page, ".", "ctrlKey: true");
    page.wait("!document.querySelector('.note')");
    wait_for_file("#strong[x]");

    // The form writes its field and nothing else.
    click(&mut page, ".write-about", "Details");
    page.wait("document.querySelector('.about .big input')?.value === 'First'");
    fill(&mut page, ".about .big input", "New name");
    click(&mut page, ".about .details .act", "Add");
    page.wait("document.querySelector('.pop .choices')");
    fill(&mut page, ".pop .picking input", "typst");
    click(&mut page, ".pop .choices button", "New: typst");
    wait_for_file("typst");
    let text = read();
    assert!(text.contains("title: \"New name\", // stays"), "{text}");
    assert!(
        text.contains("(\"rust\", \"typst\")") || text.contains("\"typst\""),
        "{text}"
    );
    assert!(text.ends_with("More words. #strong[x]"), "{text}");
    page.wait("document.querySelector('.write-top h1').textContent === 'New name'");
    let close_sheet = |page: &mut Page| {
        page.eval("document.querySelector('.about .sheet-top button').click()");
        page.wait("!document.querySelector('.about')");
    };
    close_sheet(&mut page);

    // What the form wrote is undone with the keys of the text.
    page.eval("document.querySelector('.cm-content').focus()");
    press(&mut page, "z", "ctrlKey: true");
    page.wait("!document.querySelector('.cm-content').textContent.includes('\"typst\"')");

    // Names are suggested.
    press(&mut page, "End", "ctrlKey: true");
    type_text(&mut page, " #stro");
    page.wait(
        "document.querySelector('.cm-tooltip-autocomplete li')?.textContent.startsWith('strong')",
    );
    press(&mut page, "Escape", "");
    press(&mut page, "z", "ctrlKey: true");
    page.wait("!document.querySelector('.cm-content').textContent.includes('#stro ')");
    page.wait(is_saved);

    // Changed elsewhere meanwhile: somebody chooses which one stays.
    click(&mut page, ".write .dots", "");
    click(&mut page, ".pop button", "Stop saving by itself");
    page.eval("document.querySelector('.cm-content').focus()");
    type_text(&mut page, "Mine.");
    page.wait("document.querySelector('.write-state').textContent.startsWith('Not saved')");
    write(
        dir.path(),
        first,
        "#metadata((title: \"Theirs\"))<frontmatter>\nTheirs.\n",
    );
    page.wait("document.querySelector('.write-alert')?.textContent.includes('changed elsewhere')");
    assert!(read().contains("Theirs."));
    click(&mut page, ".write-alert button", "The one in the file");
    page.wait("document.querySelector('.cm-content').textContent.includes('Theirs.')");
    page.wait("document.querySelector('.write-top h1').textContent === 'Theirs'");

    // What is not saved waits while another screen is open.
    page.eval("document.querySelector('.cm-content').focus()");
    press(&mut page, "End", "ctrlKey: true");
    type_text(&mut page, "Unsaved.");
    page.wait("document.querySelector('.write-state').textContent.startsWith('Not saved')");
    page.eval("document.querySelector('.write-back').click()");
    page.wait("location.pathname === '/content'");
    page.wait("document.querySelector('.toast')?.textContent.includes('is not saved')");
    assert!(!read().contains("Unsaved."));
    click(&mut page, ".rows .name", "Theirs");
    page.wait("document.querySelector('.cm-content')?.textContent.includes('Unsaved.')");
    // The key works wherever the focus is.
    page.eval("document.querySelector('.write-about').focus()");
    press(&mut page, "s", "ctrlKey: true");
    wait_for_file("Unsaved.");
    page.wait(is_saved);

    // A date without a time is shown where one with a time is asked for.
    page.eval("document.querySelector('.write-back').click()");
    click(&mut page, ".rows .name", "A day");
    click(&mut page, ".write-about", "Details");
    page.wait("document.querySelector('.about input[type=date]')?.value === '2026-03-04'");
    close_sheet(&mut page);

    // On a phone nothing sticks out.
    page.resize(390, 844);
    for (view, shown) in [
        ("Page", ".write-page"),
        ("Side by side", ".write-page"),
        ("Typst", ".write-text"),
    ] {
        click(&mut page, ".write-seg button", view);
        page.wait(&format!(
            "document.querySelector('{shown}').getClientRects()[0]?.height > 0"
        ));
        assert_eq!(
            page.eval("document.documentElement.scrollWidth"),
            390,
            "{view}"
        );
    }
    click(&mut page, ".foot-opens button", "Details");
    page.wait("document.querySelector('.about .big input')?.value === 'A day'");
    assert_eq!(page.eval("document.documentElement.scrollWidth"), 390);

    page.problems
        .retain(|it| !it.contains("the document's frame is sandboxed"));
    assert_eq!(page.problems, Vec::<String>::new());
    assert!(server.interrupt(Duration::from_secs(5)));
}

#[test]
fn a_page_is_seen_beside_its_original_in_other_widths_and_as_a_pdf() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/tr/first.typ";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            "content/first.typ",
            "#metadata((title: \"First\"))<frontmatter>\n\nIn English.\n",
        ),
        (
            path,
            "#metadata((title: \"İlk\"))<frontmatter>\n\nTürkçesi.\n\n#let x = 1\n\nSon söz.\n",
        ),
    ]);
    write(dir.path(), "site.toml", TWO_LANGUAGES);
    let read = || fs::read_to_string(dir.path().join(path)).unwrap();
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav')");
    in_english(&mut page);
    let host = link.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");

    // An address leads to a line: on the page, else in the text.
    page.goto(&format!("{host}/edit/{path}#7"));
    in_frame(
        &mut page,
        "document.getAnimations().some((it) => it.effect.target.textContent.startsWith('Son söz'))",
    );
    page.wait("document.querySelector('.write-page')?.getAttribute('aria-busy') === 'false'");

    // The original is beside it, and goes away again.
    page.eval("window.open = () => (window.tab = { close() {} })");
    push(
        &mut page,
        ".write-top button[aria-pressed=false].write-dark",
    );
    page.wait(
        "new URL(document.querySelector('.write-original iframe').src).pathname === '/first/'",
    );
    page.wait(
        "document.querySelector('.write-original').getBoundingClientRect().right \
         <= document.querySelector('.write-page').getBoundingClientRect().left",
    );
    push(&mut page, ".write-top button[aria-pressed=true].write-dark");
    page.wait("!document.querySelector('.write-original')");

    // As wide as a phone.
    push(&mut page, ".write-widths button[aria-label=Phone]");
    page.wait("document.querySelector('.write-page').clientWidth === 390");
    assert_eq!(in_frame(&mut page, "innerWidth"), 390);
    push(&mut page, ".write-widths button[aria-label=Wide]");

    // The menu makes a PDF of what is written now.
    click(&mut page, ".write .dots", "");
    click(&mut page, ".pop button", "Open its PDF");
    page.wait("window.tab?.location?.includes('/_typeset/draft/')");
    let tab = page.eval("window.tab.location");
    let pdf = Command::new("curl")
        .args(["-sD-", "-o/dev/null", tab.as_str().unwrap()])
        .output()
        .unwrap();
    let head = String::from_utf8_lossy(&pdf.stdout).to_lowercase();
    assert!(head.contains("content-type: application/pdf"), "{head}");

    // A picture that is dropped on the page comes after the part it is below.
    in_frame(
        &mut page,
        "(() => {
           const dataTransfer = new DataTransfer();
           dataTransfer.items.add(new File(['<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"30\" height=\"30\"/>'], 'Dot.svg', { type: 'image/svg+xml' }));
           const one = [...document.querySelectorAll('p')].find((it) => it.textContent === 'Türkçesi.');
           const { left, bottom } = one.getBoundingClientRect();
           one.dispatchEvent(new DragEvent('drop', { dataTransfer, clientX: left, clientY: bottom + 1, bubbles: true, cancelable: true }));
           return true;
         })()",
    );
    let start = std::time::Instant::now();
    while !read().contains("Türkçesi.\n\n#image(\"dot.svg\", alt: \"\")\n\n#let x = 1") {
        assert!(start.elapsed() < Duration::from_secs(20), "{}", read());
        std::thread::sleep(Duration::from_millis(50));
    }

    // It can be deleted from here, and then there is none.
    click(&mut page, ".write .dots", "");
    click(&mut page, ".pop button", "Delete");
    page.wait("document.querySelector('dialog[open]')");
    click(&mut page, "dialog[open] .btn", "Delete");
    page.wait("location.pathname === '/content'");
    assert!(!dir.path().join(path).exists());
    assert_eq!(page.problems, Vec::<String>::new());
    page.goto(&format!("{host}/edit/{path}"));
    page.wait("document.querySelector('.write-note h1')?.textContent === 'There is no such page.'");
}

/// A key pressed in what has the focus, also in a frame.
fn key(page: &mut Page, key: &str, code: u32, modifiers: u32) {
    let text = if key == "Enter" { "\r" } else { "" };
    let mut event = serde_json::json!({
        "type": if text.is_empty() { "rawKeyDown" } else { "keyDown" },
        "key": key, "text": text, "windowsVirtualKeyCode": code, "modifiers": modifiers,
    });
    page.call("Input.dispatchKeyEvent", event.clone());
    event["type"] = "keyUp".into();
    page.call("Input.dispatchKeyEvent", event);
}

/// The value of an expression in the page's only frame, once it is true.
fn in_frame(page: &mut Page, expression: &str) -> serde_json::Value {
    let start = std::time::Instant::now();
    loop {
        let tree = page.call("Page.getFrameTree", serde_json::json!({}));
        let frame = &tree["frameTree"]["childFrames"][0]["frame"]["id"];
        if frame.is_string() {
            // The frame may be drawn anew just now.
            let world = page.ask(
                "Page.createIsolatedWorld",
                serde_json::json!({ "frameId": frame }),
            );
            let answer = world.and_then(|world| {
                page.ask(
                    "Runtime.evaluate",
                    serde_json::json!({
                        "expression": expression,
                        "contextId": world["executionContextId"],
                        "returnByValue": true,
                    }),
                )
            });
            let answer = answer.unwrap_or_default();
            let value = &answer["result"]["value"];
            if !matches!(
                value,
                serde_json::Value::Null | serde_json::Value::Bool(false)
            ) {
                return value.clone();
            }
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "waited for {expression}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Clicks right after `text` on the page in the frame, and again if the page
/// was drawn anew meanwhile and something else was there.
fn click_after(page: &mut Page, text: &str) {
    let start = std::time::Instant::now();
    loop {
        click_once_after(page, text);
        let writes = format!(
            "document.activeElement !== document.body && document.activeElement.textContent.includes('{text}') ? 'yes' : 'no'"
        );
        if in_frame(page, &writes) == "yes" {
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "cannot write at {text}"
        );
    }
}

fn click_once_after(page: &mut Page, text: &str) {
    let place = in_frame(
        page,
        &format!(
            "(() => {{
               const nodes = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
               while (nodes.nextNode()) {{
                 const node = nodes.currentNode;
                 const at = node.data.indexOf('{text}');
                 if (at < 0 || !node.parentElement.closest('[data-typeset-can]')) continue;
                 node.parentElement.scrollIntoView({{ block: 'center', behavior: 'instant' }});
                 const range = document.createRange();
                 range.setStart(node, at + {length});
                 const box = range.getBoundingClientRect();
                 return [box.x, box.y + box.height / 2];
               }}
             }})()",
            length = text.encode_utf16().count(),
        ),
    );
    let frame = page
        .eval("(({ x, y }) => [x, y])(document.querySelector('iframe').getBoundingClientRect())");
    let sum = |i: usize| place[i].as_f64().unwrap() + frame[i].as_f64().unwrap();
    for kind in ["mousePressed", "mouseReleased"] {
        page.call(
            "Input.dispatchMouseEvent",
            serde_json::json!({
                "type": kind, "x": sum(0), "y": sum(1), "button": "left", "clickCount": 1,
            }),
        );
    }
}

#[test]
fn a_page_is_written_on_the_page_itself() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    // What nobody touches is not how the program would write it.
    let text = "#metadata((title: \"First\"))<frontmatter>\n\n=  Part <part>\n\nSome words -- and\n  #strong[bold] ones.\n\n- one\n- two\n\n#let x = 1 // stays\n\nThe \"end\".\n";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (path, text),
    ]);
    let wait_for_file = |wanted: &str| {
        let start = std::time::Instant::now();
        loop {
            let now = fs::read_to_string(dir.path().join(path)).unwrap();
            if now == wanted {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "{now}\ninstead of\n{wanted}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    open_to_write(&mut page, &link, path);

    // A word more, with a sign that has to stay as it was right after it.
    click_after(&mut page, "Some words");
    // The answer to the save gets lost; it is tried again.
    lose_an_answer(&mut page);
    type_text(&mut page, " here");
    let one = text.replace("Some words", "Some words here");
    wait_for_file(&one);
    page.wait("window.lost && document.querySelector('.write-save').disabled && !document.querySelector('[role=alert]')");

    // A paragraph more, and it is undone.
    click_after(&mut page, "The “end”.");
    key(&mut page, "Enter", 13, 0);
    type_text(&mut page, "Şimdi yeni.");
    let two = one.replace("The \"end\".\n", "The \"end\".\n\nŞimdi yeni.\n");
    wait_for_file(&two);
    key(&mut page, "z", 90, 2);
    key(&mut page, "s", 83, 2);
    wait_for_file(&one);

    // A new line at the very end.
    click_after(&mut page, "The “end”.");
    key(&mut page, "Enter", 13, 8);
    type_text(&mut page, "low");
    let three = one.replace("The \"end\".", "The \"end\". \\ low");
    wait_for_file(&three);

    // Something copied elsewhere becomes text of this page.
    click_after(&mut page, "two");
    in_frame(
        &mut page,
        "(() => {
           const clipboardData = new DataTransfer();
           clipboardData.setData('text/html', '<p> and <b>more</b></p>');
           document.activeElement.dispatchEvent(
             new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
           return true;
         })()",
    );
    key(&mut page, "s", 83, 2);
    wait_for_file(&three.replace("- two", "- two and *more*"));

    // The compiler's page takes over, and nothing of the editor's is left.
    key(&mut page, "Escape", 27, 0);
    in_frame(
        &mut page,
        "!document.querySelector('[data-typeset-field], [data-typeset-gone]')
         && [...document.querySelectorAll('li')].some((it) => it.textContent === 'two and more' && it.querySelector('strong'))",
    );
    assert_eq!(page.problems, Vec::<String>::new());
}

/// The next save is made, but the browser does not hear of it.
fn lose_an_answer(page: &mut Page) {
    page.eval(
        "(() => { const real = fetch; window.fetch = async (url, init) => { \
           if (init?.method !== 'PUT') return real(url, init); \
           window.fetch = real; await real(url, init); window.lost = true; \
           throw new TypeError('Failed to fetch'); }; })()",
    );
}

/// Selects `text` on the page in the frame, as somebody does with a mouse.
fn choose(page: &mut Page, text: &str) {
    click_after(page, text);
    in_frame(
        page,
        &format!(
            "(() => {{
               const nodes = document.createTreeWalker(document.activeElement, NodeFilter.SHOW_TEXT);
               while (nodes.nextNode()) {{
                 const node = nodes.currentNode;
                 const at = node.data.indexOf('{text}');
                 if (at < 0) continue;
                 getSelection().setBaseAndExtent(node, at, node, at + {length});
                 return true;
               }}
             }})()",
            length = text.encode_utf16().count(),
        ),
    );
    page.wait("document.querySelector('.bubble')");
}

/// Presses the first button that fits `selector`, once it can be pressed.
fn push(page: &mut Page, selector: &str) {
    let find = format!(
        "[...document.querySelectorAll(\"{selector}\")].find((it) => !it.disabled && it.getClientRects().length)"
    );
    // Found and pressed at once: it may be drawn anew in between.
    page.wait(&format!(
        "((it) => {{ it?.click(); return !!it; }})({find})"
    ));
}

/// Opens `path` in the editor that writes on the page.
fn open_to_write(page: &mut Page, link: &str, path: &str) {
    page.goto(link);
    page.wait("document.querySelector('main h1')");
    let host = link.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
    page.goto(&format!("{host}/edit/{path}"));
    page.wait("document.querySelector('.write-page')?.getAttribute('aria-busy') === 'false'");
}

/// Saves until the file says each of `wanted`.
fn wait_for_parts(page: &mut Page, file: &Path, wanted: &[&str]) {
    let start = std::time::Instant::now();
    loop {
        page.eval("document.querySelector('.write-save:not(:disabled)')?.click()");
        let now = fs::read_to_string(file).unwrap();
        let Some(missing) = wanted.iter().find(|it| !now.contains(**it)) else {
            return;
        };
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{now}\nis without\n{missing}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The page `path` of the site as `typeset build` writes it.
fn built(root: &Path, path: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_typeset"))
        .args(["build", "--offline"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    fs::read_to_string(root.join("dist").join(path)).unwrap()
}

#[test]
fn each_button_for_text_shows_on_the_site() {
    let Some(browser) = browser::find() else {
        return;
    };
    // A word, the buttons to press with it selected, and what the file and
    // the site say then.
    let looks: &[(&str, &[&str], &str, &str)] = &[
        (
            "bold",
            &[".strip [data-do=strong]"],
            "*bold*",
            "<strong>bold</strong>",
        ),
        (
            "slanted",
            &[".bubble [data-do=emph]"],
            "_slanted_",
            "<em>slanted</em>",
        ),
        (
            "lined",
            &[".strip [data-do=underline]"],
            "#underline[lined]",
            "<span class=\"underline\">lined</span>",
        ),
        (
            "struck",
            &[".strip [data-do=strike]"],
            "#strike[struck]",
            "<s>struck</s>",
        ),
        (
            "bright",
            &[".strip [data-do=highlight]"],
            "#highlight[bright]",
            "<mark>bright</mark>",
        ),
        (
            "typed",
            &[".strip [data-do=code]"],
            "`typed`",
            "<code>typed</code>",
        ),
        (
            "above",
            &[".strip .more", ".pop [data-do=overline]"],
            "#overline[above]",
            "<span class=\"overline\">above</span>",
        ),
        (
            "raised",
            &[".strip .more", ".pop [data-do=super]"],
            "#super[raised]",
            "<sup>raised</sup>",
        ),
        (
            "lowered",
            &[".strip .more", ".pop [data-do=sub]"],
            "#sub[lowered]",
            "<sub>lowered</sub>",
        ),
        (
            "capital",
            &[".strip .more", ".pop [data-do=smallcaps]"],
            "#smallcaps[capital]",
            "<span class=\"smallcaps\">capital</span>",
        ),
        (
            "shouted",
            &[".strip .more", ".pop [data-do=upper]"],
            "SHOUTED",
            "SHOUTED",
        ),
        (
            "large",
            &[".strip .more", ".pop [data-do=size][data-value='1.25']"],
            "#text(size: 1.25em)[large]",
            "<span style=\"font-size: 1.25em\">large</span>",
        ),
        (
            "crimson",
            &[
                ".strip .opens:has(.ink)",
                ".pop [data-do=color][data-value='#df2d20']",
            ],
            "#text(fill: rgb(\"#df2d20\"))[crimson]",
            "<span style=\"color: #df2d20\">crimson</span>",
        ),
        (
            "yellow",
            &[
                ".strip .opens:has(.ink)",
                ".pop [data-do=marker][data-value='#ffe58a']",
            ],
            "#highlight(fill: rgb(\"#ffe58a\"))[yellow]",
            "<mark style=\"background-color: #ffe58a; color: #000\">yellow</mark>",
        ),
        (
            "linked",
            &[".strip .link", ".pop .choices button"],
            "#page-link(\"index.typ\")[linked]",
            "<a href=\"/\">linked</a>",
        ),
        (
            "plain",
            &[".strip [data-do=strong]", ".strip [data-do=clear]"],
            "a plain word",
            "<p>a plain word</p>",
        ),
    ];
    // A paragraph, the buttons to press with the caret in it.
    let parts: &[(&str, &[&str], &str, &str)] = &[
        (
            "Chapter",
            &[".strip .kinds", ".pop [data-value=heading1]"],
            "\n= Chapter\n",
            ">Chapter</h2>",
        ),
        (
            "Smaller",
            &[".strip .kinds", ".pop [data-value=heading2]"],
            "\n== Smaller\n",
            ">Smaller</h3>",
        ),
        (
            "Said",
            &[".strip .kinds", ".pop [data-value=quote]"],
            "#quote(block: true)[Said]",
            "<blockquote><p>Said</p></blockquote>",
        ),
        (
            "Boxed",
            &[".strip .kinds", ".pop [data-value=box]"],
            "#block(fill: rgb(\"#ffbf1f33\"), inset: 1em, radius: 6pt)[Boxed]",
            "padding: 1em\"><p>Boxed</p></div>",
        ),
        (
            "Middle",
            &[".strip [data-do=center]"],
            "#align(center)[Middle]",
            "<p style=\"text-align: center\">Middle</p>",
        ),
        (
            "Right",
            &[".strip [data-do=right]"],
            "#align(right)[Right]",
            "text-align: right\">Right</p>",
        ),
        (
            "Both",
            &[".strip [data-do=justify]"],
            "#par(justify: true)[Both]",
            "<p style=\"text-align: justify\">Both</p>",
        ),
        (
            "Dot",
            &[".strip [data-do=list]"],
            "\n- Dot\n",
            "<ul><li>Dot</li></ul>",
        ),
        (
            "Step",
            &[".strip [data-do=numbers]"],
            "\n+ Step\n",
            "<ol><li>Step</li></ol>",
        ),
    ];
    let mut text = String::from("#metadata((title: \"First\"))<frontmatter>\n");
    for (word, ..) in looks {
        text += &format!("\na {word} word\n");
    }
    for (word, ..) in parts {
        text += &format!("\n{word}\n\nBetween.\n");
    }
    let path = "content/first.typ";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (path, &text),
    ]);
    let file = dir.path().join(path);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    open_to_write(&mut page, &link, path);

    for (word, buttons, wanted, _) in looks {
        choose(&mut page, word);
        for button in *buttons {
            push(&mut page, button);
        }
        wait_for_parts(&mut page, &file, &[wanted]);
    }
    for (word, buttons, wanted, _) in parts {
        click_after(&mut page, word);
        for button in *buttons {
            push(&mut page, button);
        }
        wait_for_parts(&mut page, &file, &[wanted]);
    }

    let html = built(dir.path(), "first/index.html");
    for (.., wanted) in looks.iter().chain(parts) {
        assert!(html.contains(wanted), "{html}\nis without\n{wanted}");
    }
    assert_eq!(page.problems, Vec::<String>::new());
}

#[test]
fn each_part_that_is_added_shows_on_the_site() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    let names = [
        "Quote", "Box", "Table", "Columns", "Line", "Terms", "Code", "Formula", "Picture", "Typst",
        "Note", "Sum", "Move", "Contents",
    ];
    let mut text = String::from("#metadata((title: \"First\"))<frontmatter>\n\n= Part\n");
    for name in names {
        text += &format!("\n{name}.\n");
    }
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            "content/dot.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\"><rect width=\"40\" height=\"20\"/></svg>",
        ),
        (path, &text),
    ]);
    let file = dir.path().join(path);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1400, 900);
    open_to_write(&mut page, &link, path);
    let add = |page: &mut Page, after: &str, what: &str| {
        click_after(page, after);
        push(page, ".strip .add");
        push(page, &format!("[data-add={what}]"));
    };
    let writes = "document.activeElement?.isContentEditable && document.activeElement";

    add(&mut page, "Quote.", "quote");
    in_frame(&mut page, &format!("!!({writes}).closest('blockquote')"));
    type_text(&mut page, "Words");
    wait_for_parts(
        &mut page,
        &file,
        &["Quote.\n\n#quote(block: true)[Words]\n\nBox."],
    );

    add(&mut page, "Box.", "box");
    push(&mut page, ".add-step [data-value='#3b82d6']");
    in_frame(&mut page, &format!("({writes}).textContent.trim() === ''"));
    type_text(&mut page, "Tip");
    wait_for_parts(
        &mut page,
        &file,
        &["#block(fill: rgb(\"#3b82d633\"), inset: 1em, radius: 6pt)[Tip]"],
    );

    // The table grows by its own buttons, and Tab goes from cell to cell.
    add(&mut page, "Table.", "table");
    page.wait("document.querySelector('.sizing .grid')");
    page.eval("document.querySelector('.sizing .grid').focus()");
    key(&mut page, "Enter", 13, 0);
    in_frame(&mut page, &format!("!!({writes}).closest('th')"));
    type_text(&mut page, "Name");
    key(&mut page, "Tab", 9, 0);
    type_text(&mut page, "Count");
    wait_for_parts(&mut page, &file, &["table.header([Name], [Count], [])"]);
    push(&mut page, ".tools .cells");
    push(&mut page, ".pop [data-do=column-remove]");
    in_frame(&mut page, "document.querySelectorAll('th').length === 2");
    wait_for_parts(
        &mut page,
        &file,
        &["columns: 2", "table.header([Name], [])"],
    );

    add(&mut page, "Columns.", "columns");
    in_frame(&mut page, &format!("!!({writes}).closest('.grid')"));
    type_text(&mut page, "Left");
    key(&mut page, "Tab", 9, 0);
    type_text(&mut page, "Right");
    wait_for_parts(
        &mut page,
        &file,
        &["#grid(columns: (1fr, 1fr), gutter: 1.5em)[Left][Right]"],
    );

    add(&mut page, "Line.", "divider");
    wait_for_parts(&mut page, &file, &["Line.\n\n#divider()"]);
    add(&mut page, "Terms.", "terms");
    wait_for_parts(&mut page, &file, &["Terms.\n\n/ "]);
    add(&mut page, "Contents.", "contents");
    wait_for_parts(&mut page, &file, &["Contents.\n\n#outline()"]);

    add(&mut page, "Code.", "code");
    fill(&mut page, ".part textarea", "let x = 1;");
    wait_for_parts(&mut page, &file, &["let x = 1;\n```"]);

    push(&mut page, ".part .close");
    add(&mut page, "Formula.", "formula");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["$ E = m c^2 $"]);

    add(&mut page, "Picture.", "picture");
    push(&mut page, ".pop .thumbs button");
    page.wait("document.querySelector('.part input[name=alt]')");
    fill(&mut page, ".part input[name=alt]", "A dot");
    wait_for_parts(&mut page, &file, &["#image(\"dot.svg\", alt: \"A dot\")"]);
    fill(&mut page, ".part input[name=caption]", "Its #1 name");
    push(&mut page, ".part [data-width='50']");
    wait_for_parts(
        &mut page,
        &file,
        &["#figure(image(\"dot.svg\", alt: \"A dot\", width: 50%), caption: [Its \\#1 name])"],
    );

    // Who goes on elsewhere at once has written it all the same.
    fill(&mut page, ".part input[name=alt]", "A small dot");
    click_after(&mut page, "Part");
    wait_for_parts(&mut page, &file, &["alt: \"A small dot\", width: 50%"]);
    add(&mut page, "Typst.", "typst");
    fill(&mut page, ".pop textarea", "#(1 + 41)");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["Typst.\n\n#(1 + 41)"]);

    click_after(&mut page, "Note.");
    push(&mut page, ".strip .foot");
    fill(&mut page, ".pop textarea", "Below *it*");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["Note.#footnote[Below \\*it\\*]"]);
    click_after(&mut page, "Sum.");
    push(&mut page, ".strip .sum");
    fill(&mut page, ".pop input", "x^2");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["Sum.$x^2$"]);

    // A part goes down, is copied and deleted; Ctrl K and "/" open menus.
    click_after(&mut page, "Move.");
    push(&mut page, ".tools [data-do=up]");
    wait_for_parts(&mut page, &file, &["Move.\n\nSum."]);
    push(&mut page, ".tools [data-do=copy]");
    wait_for_parts(&mut page, &file, &["Move.\n\nMove.\n\nSum."]);
    click_after(&mut page, "Move.");
    push(&mut page, ".tools [data-do=remove]");
    wait_for_parts(
        &mut page,
        &file,
        &["#footnote[Below \\*it\\*]\n\nMove.\n\nSum."],
    );
    choose(&mut page, "Move");
    key(&mut page, "k", 75, 2);
    push(&mut page, ".pop .choices button");
    wait_for_parts(&mut page, &file, &["#page-link(\"index.typ\")[Move]."]);
    click_after(&mut page, "Contents.");
    key(&mut page, "Enter", 13, 0);
    type_text(&mut page, "/");
    page.wait("document.activeElement?.matches('.adding input')");
    push(&mut page, "[data-add=heading2]");
    in_frame(&mut page, &format!("({writes}).textContent.trim() === ''"));
    type_text(&mut page, "Below");
    wait_for_parts(&mut page, &file, &["Contents.\n\n== Below\n"]);

    let html = built(dir.path(), "first/index.html");
    for wanted in [
        "<blockquote><p>Words</p></blockquote>",
        "<p>Tip</p></div>",
        "<th scope=\"col\">Name</th>",
        "<div class=\"grid\" data-columns=\"2\"><div>Left</div><div>Right</div></div>",
        "<hr>",
        "<dl><dt>",
        "role=\"doc-toc\"",
        "let x = 1;",
        "<math display=\"block\"",
        "alt=\"A small dot\"",
        "Its #1 name</figcaption>",
        "<p>42</p>",
        "Below *it*</li>",
        "<a href=\"/\">Move</a>",
        ">Below</h3>",
    ] {
        assert!(html.contains(wanted), "{html}\nis without\n{wanted}");
    }
    assert_eq!(page.problems, Vec::<String>::new());
}

#[test]
fn cells_and_lists_are_changed_and_show_on_the_site() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    let text = "#metadata((title: \"First\"))<frontmatter>\n\n= Part\n\n\
        #table(columns: 3, table.header([Aa], [Ab], [Ac]), [Ba], [Bb], [Bc], [Ca], [Cb], [Cc])\n\n\
        + One\n+ Two\n";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (path, text),
    ]);
    let file = dir.path().join(path);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1400, 900);
    open_to_write(&mut page, &link, path);
    let cells = |page: &mut Page, cell: &str, buttons: &[&str]| {
        click_after(page, cell);
        push(page, ".tools .cells");
        for button in buttons {
            push(page, &format!(".pop {button}"));
        }
    };

    cells(&mut page, "Ba", &["[data-do=merge-down]"]);
    wait_for_parts(&mut page, &file, &["table.cell(rowspan: 2)[Ba"]);
    cells(&mut page, "Bb", &["[data-do=merge-right]"]);
    wait_for_parts(&mut page, &file, &["table.cell(colspan: 2)[Bb"]);
    cells(
        &mut page,
        "Cb",
        &["[data-do=cell-fill][data-value='#2e9e6b']"],
    );
    wait_for_parts(&mut page, &file, &["(fill: rgb(\"#2e9e6b33\"))[Cb]"]);
    cells(&mut page, "Cc", &["[data-lines=rows]"]);
    wait_for_parts(&mut page, &file, &["stroke: (x: none, y: 0.5pt)"]);

    click_after(&mut page, "One");
    push(&mut page, ".tools .counts");
    push(&mut page, ".pop [data-count='a)']");
    wait_for_parts(&mut page, &file, &["#set enum(numbering: \"a)\")"]);
    click_after(&mut page, "One");
    push(&mut page, ".tools .counts");
    fill(&mut page, ".pop input[name=first]", "3");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["3. One\n+ Two"]);

    let html = built(dir.path(), "first/index.html");
    for wanted in [
        "<td rowspan=\"2\"",
        "<td colspan=\"2\"",
        "background-color: #2e9e6b33",
        "<li value=\"3\" style=\"list-style-type: 'c) '\">One</li>",
    ] {
        assert!(html.contains(wanted), "{html}\nis without\n{wanted}");
    }
    assert_eq!(page.problems, Vec::<String>::new());
}

#[test]
fn sources_shapes_and_signs_show_on_the_site() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    let text = "#metadata((title: \"First\"))<frontmatter>\n\n= Part\n\n\
        Cite.\n\nAgain.\n\nScript.\n\nCircle.\n\nArrow.\n\nFormula.\n";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (path, text),
        ("static/x.js", "window.x = 1;"),
    ]);
    let file = dir.path().join(path);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1400, 900);
    open_to_write(&mut page, &link, path);
    // The first source is written with the form, and then it is in the list.
    click_after(&mut page, "Cite.");
    push(&mut page, ".strip .cite");
    push(&mut page, ".pop [data-do=new-source]");
    fill(&mut page, ".pop input[name=title]", "Cosmos");
    fill(&mut page, ".pop textarea[name=authors]", "Sagan, Carl");
    fill(&mut page, ".pop input[name=date]", "1980");
    fill(&mut page, ".pop input[name=publisher]", "Random House");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(
        &mut page,
        &file,
        &["Cite.@sagan1980\n", "#bibliography(\"/data/sources.yml\")"],
    );
    // A click on the page closes a menu.
    click_after(&mut page, "Cite.");
    push(&mut page, ".strip .cite");
    page.wait("document.querySelector('.pop [data-source]')");
    click_after(&mut page, "Again.");
    page.wait("!document.querySelector('.pop')");
    push(&mut page, ".strip .cite");
    push(&mut page, ".pop [data-source=sagan1980]");
    wait_for_parts(&mut page, &file, &["Again.@sagan1980\n"]);
    key(&mut page, "ArrowLeft", 37, 8);
    fill(&mut page, ".part input[name=place]", "p. 5");
    push(&mut page, ".part .btn.first");
    wait_for_parts(&mut page, &file, &["Again.@sagan1980[p. 5]"]);

    let add = |page: &mut Page, after: &str, what: &str| {
        click_after(page, after);
        push(page, ".strip .add");
        push(page, &format!("[data-add={what}]"));
    };
    // A page with another script loads again, but not under a new part.
    add(&mut page, "Script.", "typst");
    let script = "#html.elem(\"script\", attrs: (src: \"/x.js\"))";
    fill(&mut page, ".pop textarea", script);
    push(&mut page, ".pop .btn.first");
    in_frame(
        &mut page,
        "!!document.querySelector('script[src=\"/x.js\"]')",
    );
    add(&mut page, "Circle.", "shape");
    push(&mut page, ".pop [data-shape=circle]");
    push(&mut page, ".part [data-shape='#df2d20']");
    push(&mut page, ".part [data-filled=false]");
    wait_for_parts(
        &mut page,
        &file,
        &["#circle(width: 80pt, stroke: 2pt + rgb(\"#df2d20\"))"],
    );
    add(&mut page, "Arrow.", "shape");
    push(&mut page, ".pop [data-shape=arrow]");
    fill(&mut page, ".part input[name=turn]", "45");
    wait_for_parts(
        &mut page,
        &file,
        &["#rotate(45deg, reflow: true, polygon(fill: rgb(\"#1f74d6\"), "],
    );

    add(&mut page, "Formula.", "formula");
    fill(&mut page, ".pop .input.mono", "a +");
    push(&mut page, ".pop [data-sign='cancel(|x|)']");
    push(&mut page, ".pop [data-signs=letters]");
    push(&mut page, ".pop [data-sign=pi]");
    push(&mut page, ".pop .btn.first");
    wait_for_parts(&mut page, &file, &["$ a + cancel(pi) $"]);

    let html = built(dir.path(), "first/index.html");
    for wanted in [
        "Cosmos",
        "p. 5",
        "stroke=\"#df2d20\"",
        "fill=\"#1f74d6\"",
        "aria-label=\"a + π\"",
    ] {
        assert!(html.contains(wanted), "{html}\nis without\n{wanted}");
    }
    assert_eq!(page.problems, Vec::<String>::new());
}

/// The middle of the first element that fits `selector`.
fn middle(page: &mut Page, selector: &str) -> (f64, f64) {
    let find = format!("document.querySelector(\"{selector}\")");
    page.wait(&find);
    let place = page.eval(&format!(
        "(({{ x, y, width, height }}) => [x + width / 2, y + height / 2])({find}.getBoundingClientRect())"
    ));
    (place[0].as_f64().unwrap(), place[1].as_f64().unwrap())
}

fn mouse(page: &mut Page, kind: &str, (x, y): (f64, f64)) {
    page.call(
        "Input.dispatchMouseEvent",
        serde_json::json!({
            "type": kind, "x": x, "y": y, "button": "left", "buttons": 1, "clickCount": 1,
        }),
    );
}

#[test]
fn sections_move_on_the_map_and_notes_stay_beside_them() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    let long = "Many words of this page. ".repeat(400);
    let long = long.trim_end();
    let page_of = |rest: &str| format!("#metadata((title: \"First\"))<frontmatter>\n\n{rest}");
    let [one, two, three] = [
        format!("= One\n\n{long}\n"),
        "= Two\n\n#image(\"a.svg\")\n\n== Inner\n\nInside of two.\n".to_owned(),
        "= Three\n\nThe last words.\n".to_owned(),
    ];
    let start = page_of(&[&*one, &two, &three].join("\n"));
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            "content/a.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\"/>",
        ),
        (path, &start),
    ]);
    let file = dir.path().join(path);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1440, 900);
    page.call(
        "Emulation.setEmulatedMedia",
        serde_json::json!({ "features": [{ "name": "prefers-reduced-motion", "value": "reduce" }] }),
    );
    open_to_write(&mut page, &link, path);

    // A click on the map goes there, and the frame on the map goes along.
    let part = |name: &str| format!(".map-part[aria-label='{name}']");
    let top = "parseFloat(document.querySelector('.map-view').style.top)";
    page.wait("document.querySelector('.map-view')");
    let before = page.eval(top).as_f64().unwrap();
    push(&mut page, &part("Three"));
    in_frame(&mut page, "scrollY > 100");
    page.wait(&format!("{top} > {before}"));

    // A note is beside its part.
    click_after(&mut page, "Inside of two.");
    push(&mut page, ".side-card.add button");
    page.wait("document.activeElement.matches('.side-card.own textarea')");
    type_text(&mut page, "Ask Ada about this");
    page.wait(&format!(
        "document.querySelector(\"{}\")",
        ".map-part.own[aria-label='Paragraf: Inside of two.']"
    ));

    // A section is dragged with all that is in it.
    let from = middle(&mut page, &part("Two"));
    let to = middle(&mut page, &part("One"));
    mouse(&mut page, "mousePressed", from);
    mouse(&mut page, "mouseMoved", (from.0, from.1 - 20.0));
    page.wait("document.querySelectorAll('.map-part[data-held=true]').length === 4");
    mouse(&mut page, "mouseMoved", (to.0, to.1 - 6.0));
    page.wait("document.querySelector('.map-drop')");
    mouse(&mut page, "mouseReleased", (to.0, to.1 - 6.0));
    let moved = page_of(&[&*two, &one, &three].join("\n"));
    wait_for_parts(&mut page, &file, &[&moved]);
    // The note went along.
    let kept = ".map-part.own[aria-label='Paragraf: Inside of two.']";
    page.wait(&format!("document.querySelector(\"{kept}\")"));

    // By the keyboard, and back again.
    page.eval(&format!(
        "document.querySelector(\"{}\").focus()",
        part("Three")
    ));
    key(&mut page, "ArrowUp", 38, 1);
    let up = page_of(&[&*two, &three, &one].join("\n"));
    wait_for_parts(&mut page, &file, &[&up]);
    push(&mut page, ".write-foot p[role=status] button");
    wait_for_parts(&mut page, &file, &[&moved]);

    // What could be better stands beside its part, with its correction.
    page.wait("document.querySelector('.side-card.hint form input')");
    page.eval(
        "(() => { const it = document.querySelector('.side-card.hint form input'); it.value = 'A \"box\"'; it.form.requestSubmit(); })()",
    );
    wait_for_parts(
        &mut page,
        &file,
        &["#image(\"a.svg\", alt: \"A \\\"box\\\"\")"],
    );
    page.wait("!document.querySelector('.side-card.hint')");

    // The note is still there later, and nowhere else.
    let folder = dir.path().join(".typeset/admin/notes");
    let start = std::time::Instant::now();
    while !fs::read_dir(&folder).is_ok_and(|mut it| it.next().is_some()) {
        assert!(start.elapsed() < Duration::from_secs(5), "it was not kept");
        std::thread::sleep(Duration::from_millis(50));
    }
    let host = link.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
    page.goto(&format!("{host}/edit/{path}"));
    page.wait("document.querySelector('.side-card.own textarea')?.value === 'Ask Ada about this'");
    page.wait(&format!("document.querySelector(\"{kept}\")"));
    assert!(!fs::read_to_string(&file).unwrap().contains("Ada"));
    let html = built(dir.path(), "first/index.html");
    assert!(html.contains("Inside of two.") && !html.contains("Ada"));
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);

    // It can be deleted, and that can be undone.
    push(&mut page, ".side-card.own .side-cross");
    page.wait("!document.querySelector('.side-card.own')");
    push(&mut page, ".write-foot p[role=status] button");
    page.wait("document.querySelector('.side-card.own textarea')?.value === 'Ask Ada about this'");
    assert_eq!(page.problems, Vec::<String>::new());
}

#[test]
fn a_page_goes_back_to_what_it_was() {
    let Some(browser) = browser::find() else {
        return;
    };
    let path = "content/first.typ";
    let page_of = |rest: &str| format!("#metadata((title: \"First\"))<frontmatter>\n\n{rest}");
    let first = page_of("= Boxes\n\nThe old words of this part.\n\n- one\n- two\n\nThe end.\n");
    let second = page_of("= Boxes\n\nThe new words of this part.\n\nThe end.\n\nMore.\n");
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (path, &first),
    ]);
    let file = dir.path().join(path);
    let days_ago = |days: u64| {
        let time = std::time::SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
        let file = fs::File::options().write(true).open(&file).unwrap();
        file.set_modified(time).unwrap();
    };
    days_ago(3);
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1440, 900);
    open_to_write(&mut page, &link, path);
    let bars = |n: usize| format!("document.querySelectorAll('.time-bars > i').length === {n}");
    page.wait(&bars(1));

    // Another program changes it, then somebody writes here.
    fs::write(&file, &second).unwrap();
    days_ago(1);
    page.wait(&bars(2));
    in_frame(&mut page, "document.body.textContent.includes('More.')");
    click_after(&mut page, "More.");
    type_text(&mut page, " And more.");
    let third = second.replace("More.", "More. And more.");
    wait_for_parts(&mut page, &file, &[&third]);
    page.wait(&bars(3));

    // The oldest is shown as it was, with what is different since.
    let go = |page: &mut Page, i: usize| {
        page.eval(&format!(
            "(() => {{ const it = document.querySelector('.time input'); it.value = '{i}';
               it.dispatchEvent(new Event('input', {{ bubbles: true }})); }})()"
        ));
    };
    go(&mut page, 0);
    page.wait("document.querySelector('.past-page iframe') && document.querySelectorAll('.side-card.changed').length === 3");
    page.wait("document.querySelectorAll('.map-part.changed').length === 3");
    assert_eq!(
        page.eval("document.querySelector('.diff-words del').textContent + document.querySelector('.diff-words ins').textContent"),
        "oldnew"
    );

    // One part comes back.
    let bring = |page: &mut Page, text: &str| {
        let find = format!(
            "[...document.querySelectorAll('.side-card.changed')].find((it) => it.textContent.includes('{text}'))?.querySelector('.side-do')"
        );
        page.wait(&find);
        page.eval(&format!("{find}.click()"));
    };
    bring(&mut page, "Sonradan silindi");
    let listed = third.replace("part.\n\n", "part.\n\n- one\n- two\n\n");
    wait_for_parts(&mut page, &file, &[&listed]);
    page.wait("document.querySelectorAll('.side-card.changed').length === 2");
    bring(&mut page, "Sonradan değişti");
    wait_for_parts(&mut page, &file, &[&listed.replace("new", "old")]);

    // Esc leaves the past; then all of it comes back, and that is undone.
    key(&mut page, "Escape", 27, 0);
    page.wait("!document.querySelector('.past-page') && !document.querySelector('.past-bar')");
    go(&mut page, 0);
    push(&mut page, ".past-bar .main");
    let start = std::time::Instant::now();
    while fs::read_to_string(&file).unwrap() != first {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(50));
    }
    page.wait("!document.querySelector('.past-page')");
    in_frame(
        &mut page,
        "!document.body.textContent.includes('And more.')",
    );
    push(&mut page, ".write-foot p[role=status] button");
    wait_for_parts(&mut page, &file, &["More. And more."]);

    // On a phone the map, the notes and the history open by their buttons.
    page.call(
        "Emulation.setDeviceMetricsOverride",
        serde_json::json!({ "width": 390, "height": 800, "deviceScaleFactor": 1, "mobile": true }),
    );
    let open = |page: &mut Page, name: &str| {
        let find = format!(
            "[...document.querySelectorAll('.foot-opens button')].find((it) => it.textContent.startsWith('{name}'))"
        );
        page.wait(&find);
        page.eval(&format!("{find}.click()"));
    };
    page.wait("!document.querySelector('.map') && !document.querySelector('.time')");
    open(&mut page, "Harita");
    push(&mut page, "dialog .map-part[aria-label=Boxes]");
    page.wait("!document.querySelector('dialog')");
    open(&mut page, "Notlar");
    push(&mut page, "dialog .in > .side-do");
    page.wait("document.activeElement.matches('dialog textarea')");
    type_text(&mut page, "Later");
    push(&mut page, ".sheet-top button");
    page.wait("!document.querySelector('dialog')");
    open(&mut page, "Geçmiş");
    page.wait("document.querySelector('.time input')");
    go(&mut page, 0);
    page.wait("document.querySelector('.past-page iframe')");
    open(&mut page, "Farklar");
    page.wait("document.querySelector('dialog .side-card.changed')");
    assert_eq!(page.problems, Vec::<String>::new());
}

#[test]
fn pictures_are_uploaded_described_used_and_deleted() {
    let Some(browser) = browser::find() else {
        return;
    };
    let note = "content/notes/first.typ";
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            note,
            "#metadata((title: \"First\"))<frontmatter>\n\nSome words.\n",
        ),
        (
            "static/img/free.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\"/>",
        ),
    ]);
    let root = dir.path();
    let wait_for = |path: &str, what: &str| {
        let start = std::time::Instant::now();
        loop {
            let text = fs::read_to_string(root.join(path)).unwrap_or_default();
            if text.contains(what) {
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{path}: {text}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (mut server, link) = Server::admin(root);
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/media\"]')");
    in_english(&mut page);
    page.eval("document.querySelector('.nav a[href=\"/media\"]').click()");
    page.wait("document.querySelectorAll('.frame').length === 1");

    // Two are dropped; one is no picture.
    let drop = |page: &mut Page, on: &str, name: &str| {
        page.eval(&format!(
            "(() => {{ const data = new DataTransfer(); \
               data.items.add(new File(['<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"30\" height=\"30\"/>'], '{name}', {{ type: 'image/svg+xml' }})); \
               data.items.add(new File(['words'], 'words.txt', {{ type: 'text/plain' }})); \
               document.querySelector('{on}').dispatchEvent(new DragEvent('drop', {{ dataTransfer: data, bubbles: true, cancelable: true }})); }})()"
        ));
    };
    drop(&mut page, ".film", "Güneşli Gün.svg");
    page.wait("document.querySelector('.frame.developing[aria-pressed=true]')");
    assert!(root.join("static/img/gunesli-gun.svg").exists());
    page.wait("document.querySelector('.toast')?.textContent.includes('words.txt')");
    page.wait("document.querySelector('.info h2').textContent === 'gunesli-gun.svg'");

    // From here into a page, where it can be described.
    click(&mut page, ".info button", "Put into a page");
    click(&mut page, ".info .choices button", "First");
    page.wait("location.pathname === '/edit/content/notes/first.typ'");
    wait_for(note, "gunesli-gun.svg\", alt: \"\")");
    // Dropped into the text it goes beside the page.
    click(&mut page, ".write-seg button", "Typst");
    drop(&mut page, ".cm-content", "Beside.svg");
    wait_for(note, "#image(\"beside.svg\", alt: \"");
    assert!(root.join("content/notes/beside.svg").exists());

    page.eval("document.querySelector('.write-back').click()");
    page.wait("document.querySelector('.nav')");
    page.eval("document.querySelector('.nav a[href=\"/media\"]').click()");
    let frame = |name: &str| format!("document.querySelector('.frame[data-key$=\"{name}\"]')");
    page.wait(&frame("beside.svg"));
    page.eval(&format!("{}.click()", frame("beside.svg")));
    fill(&mut page, ".info textarea", "A square");
    click(&mut page, ".info button", "Save");
    wait_for(note, "#image(\"beside.svg\", alt: \"A square\")");

    // The keyboard goes through them and enlarges one.
    page.eval(&format!("{}.focus()", frame("beside.svg")));
    press(&mut page, "ArrowRight", "");
    page.wait("document.activeElement.classList.contains('frame') && !document.activeElement.dataset.key.includes('beside')");
    press(&mut page, " ", "");
    page.wait("document.querySelector('dialog.large[open] img').naturalWidth > 0");
    click(&mut page, "dialog.large button", "Close");

    // What nothing uses is deleted, and comes back.
    click(&mut page, ".places button", "Unused");
    page.wait("document.querySelectorAll('.frame').length === 1");
    page.wait("document.querySelector('.info h2').textContent === 'free.svg'");
    click(&mut page, ".info button", "Delete");
    click(&mut page, "dialog.ask button", "Delete");
    page.wait("!document.querySelector('.frame')");
    assert!(!root.join("static/img/free.svg").exists());
    click(&mut page, ".toast button", "Undo");
    page.wait("document.querySelectorAll('.frame').length === 1");
    assert!(root.join("static/img/free.svg").exists());
    page.resize(390, 844);
    assert_eq!(
        page.eval("document.documentElement.scrollWidth <= innerWidth"),
        true
    );
    assert!(server.interrupt(Duration::from_secs(5)));
}

#[test]
fn data_menus_and_terms_are_edited_and_keep_their_comments() {
    let Some(browser) = browser::find() else {
        return;
    };
    let team = "# Everybody\n\n[[members]]\nname = \"Ada\" # the first\nsince = 2025-03-01\nabout = { en = \"Hi\" }\n\n\
                [[members]]\nname = \"Can\"\nsince = 2026-01-10\n";
    let page_of = |title: &str, tags: &str| {
        format!("#metadata((title: \"{title}\", tags: {tags}))<frontmatter>\nWords\n")
    };
    let dir = site(&[
        (
            "content/index.typ",
            "#import \"@typeset/web:0.1.0\": data-file\n\
             #metadata((title: \"Home\"))<frontmatter>\n#data-file(\"team\").members.len()\n",
        ),
        ("content/a.typ", &page_of("Aa", "(\"typst\", \"web\")")),
        ("content/b.typ", &page_of("Bb", "(\"web\",)")),
        ("data/team.toml", team),
        (
            "data/team.schema.toml",
            "[members]\ntype = \"list\"\n[members.items]\ntype = \"object\"\n[members.items.fields]\n\
             name = { type = \"string\", required = true }\nsince = \"date\"\n\
             about = { type = \"object\", fields = { en = \"string\" } }\n",
        ),
    ]);
    let config = "schema_version = 1\ntitle = \"T\"\nbase_url = \"https://example.com/\"\n\n[menu]\n\
                  main = [\n  { title = \"A\", url = \"/a/\" }, # first\n  { title = \"B\", url = \"/b/\" },\n]\n";
    write(dir.path(), "site.toml", config);
    let root = dir.path();
    let wait_for = |path: &str, is_so: &dyn Fn(&str) -> bool| {
        let start = std::time::Instant::now();
        loop {
            let text = fs::read_to_string(root.join(path)).unwrap_or_default();
            if is_so(&text) {
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "{path}: {text}");
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (mut server, link) = Server::admin(root);
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/data\"]')");
    in_english(&mut page);
    // The menus are a part of the look of the site, the terms one of the pages.
    let open = |page: &mut Page, href: &str| {
        let screen = match href {
            "/menus" => "/theme",
            "/terms" => "/content",
            _ => href,
        };
        page.eval(&format!(
            "document.querySelector('.nav a[href=\"{screen}\"]').click()"
        ));
        if screen != href {
            let part = format!("document.querySelector('.head .seg a[href=\"{href}\"]')");
            page.wait(&part);
            page.eval(&format!("{part}.click()"));
        }
    };

    // A row that is empty cannot be saved; a filled one can, above the others.
    open(&mut page, "/data");
    page.wait("document.querySelectorAll('.cells tbody').length === 2");
    page.wait("document.querySelector('.about a')?.textContent === 'Home'");
    click(&mut page, ".lists .btn", "Add a row");
    page.wait("document.activeElement.dataset.cell === '2/name'");
    page.wait("document.querySelector('.problems')?.textContent.includes('cannot be empty')");
    page.wait("document.querySelector('.savebar .first').disabled");
    fill(&mut page, "[data-cell=\"2/name\"]", "Eda");
    page.wait("!document.querySelector('.savebar .first').disabled");
    page.eval("document.querySelector('[data-cell=\"2/name\"]').focus()");
    press(&mut page, "ArrowUp", "altKey: true");
    page.wait("document.querySelector('[data-cell=\"1/name\"]').value === 'Eda' && document.activeElement.dataset.cell === '1/name'");
    press(&mut page, "ArrowUp", "altKey: true");
    page.wait("document.querySelector('[data-cell=\"0/name\"]').value === 'Eda'");
    // The parts of a value open below its row.
    page.eval("document.querySelector('[data-cell=\"1/about\"]').click()");
    fill(&mut page, ".inside-row input", "Hello");
    // Another screen does not lose it.
    open(&mut page, "/menus");
    page.wait("document.querySelectorAll('.menu-rows li').length === 2");
    open(&mut page, "/data");
    page.wait("document.querySelector('[data-cell=\"0/name\"]')?.value === 'Eda'");
    click(&mut page, ".about button", "The file itself");
    page.wait("document.querySelector('.source').readOnly && document.querySelector('.source').value.includes('Hello')");
    click(&mut page, ".savebar button", "Save");
    let now = "# Everybody\n\n[[members]]\nname = \"Eda\"\n\n\
               [[members]]\nname = \"Ada\" # the first\nsince = 2025-03-01\nabout = { en = \"Hello\" }\n\n\
               [[members]]\nname = \"Can\"\nsince = 2026-01-10\n";
    wait_for("data/team.toml", &|text| text == now);
    page.wait("!document.querySelector('.savebar')");
    click(&mut page, ".toast button", "Undo");
    wait_for("data/team.toml", &|text| text == team);
    page.wait("document.querySelector('.source').value.startsWith('# Everybody\\n\\n[[members]]\\nname = \"Ada\"')");

    // B goes under A, and A gets another name.
    open(&mut page, "/menus");
    page.wait("document.querySelectorAll('.menu-rows li').length === 2");
    page.eval("document.querySelectorAll('.menu-rows .name-in')[1].focus()");
    press(&mut page, "ArrowRight", "altKey: true");
    page.wait("document.querySelector('.menu-rows li.child')");
    page.wait("document.querySelector('.look-of ul ul button').textContent === 'B'");
    fill(&mut page, ".menu-rows .name-in", "Start");
    click(&mut page, ".savebar button", "Save");
    wait_for("site.toml", &|text| {
        text.ends_with("main = [\n  { title = \"Start\", url = \"/a/\", children = [{ title = \"B\", url = \"/b/\" }] }, # first\n]\n")
    });
    click(&mut page, ".toast button", "Undo");
    wait_for("site.toml", &|text| text == config);
    page.wait("document.querySelectorAll('.menu-rows li').length === 2 && !document.querySelector('.menu-rows li.child')");
    click(&mut page, ".lists .btn", "Add to the menu");
    click(&mut page, ".choices button", "Home");
    page.wait("document.querySelectorAll('.menu-rows .name-in')[2]?.value === 'Home'");
    click(&mut page, ".savebar button", "Cancel");
    page.wait("document.querySelectorAll('.menu-rows li').length === 2");

    // `typst` becomes a part of `web`.
    open(&mut page, "/terms");
    page.wait("document.querySelectorAll('.term-list li').length === 2");
    page.wait("document.querySelector('.term-list [aria-current] b').textContent === 'web'");
    click(&mut page, ".term-list button", "typst");
    page.wait("document.querySelector('.term .big').value === 'typst'");
    click(&mut page, ".term .btn", "Merge with another");
    click(&mut page, ".term .choices button", "web");
    page.wait(
        "document.querySelector('.will-do .hint')?.textContent.includes('the two are merged')",
    );
    click(&mut page, ".will-do button", "Merge");
    wait_for("content/a.typ", &|text| text.contains("tags: (\"web\",)"));
    wait_for("site.toml", &|text| {
        text.contains("renamed = { typst = \"web\" }")
    });
    page.wait("document.querySelectorAll('.term-list li').length === 1");
    click(&mut page, ".toast button", "Undo");
    wait_for("content/a.typ", &|text| {
        text.contains("(\"typst\", \"web\")")
    });
    wait_for("site.toml", &|text| text == config);

    assert_eq!(page.problems, Vec::<String>::new());
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// Settings as a form and as the file, the look of the theme before it is
/// saved, and the hooks run by hand.
#[test]
fn settings_and_the_theme_are_seen_before_they_are_saved() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nWords\n",
        ),
        (
            "themes/paper/theme.toml",
            "schema_version = 1\nname = \"paper\"\nversion = \"1.0.0\"\n\n[options.accent]\n\
             type = \"color\"\ndefault = \"#112233\"\n",
        ),
        (
            "themes/paper/templates/page.html",
            "<!doctype html><html><head><title>{{ page.title }}</title></head>\
             <body><p id=\"c\">{{ theme.options.accent }}</p>{{ page.content }}</body></html>",
        ),
        ("hooks/ok.sh", "#!/bin/sh\ntouch hooks/ran\n"),
    ]);
    let root = dir.path();
    let config = "# Mine\nschema_version = 1\ntitle = \"T\" # short\n\
                  base_url = \"https://example.com/\"\ntheme = \"paper\"\n\n\
                  [images]\nquality = 70\n\n[hooks]\npost_build = [[\"sh\", \"hooks/ok.sh\"]]\n";
    write(root, "site.toml", config);
    let settings = || fs::read_to_string(root.join("site.toml")).unwrap();
    let wait_for = |is_so: &dyn Fn() -> bool| {
        let start = std::time::Instant::now();
        while !is_so() {
            assert!(start.elapsed() < Duration::from_secs(20), "{}", settings());
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    let (mut server, link) = Server::admin(root);
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/settings\"]')");
    in_english(&mut page);
    let open = |page: &mut Page, href: &str| {
        page.eval(&format!(
            "document.querySelector('a[href=\"{href}\"]').click()"
        ));
    };

    // A wrong value says so in its place and is not saved.
    open(&mut page, "/settings");
    page.wait("document.querySelector('#s-images')");
    let quality = "#s-images [aria-label=\"AVIF quality\"]";
    fill(&mut page, quality, "300");
    page.wait("document.querySelector('#s-images .bad')?.textContent.includes('at most 100')");
    page.wait("document.querySelector('.savebar .first').disabled");
    fill(&mut page, quality, "50");
    page.wait("document.querySelector('.changed-lines')?.textContent.includes('quality = 50')");
    page.wait("!document.querySelector('.savebar .first').disabled");
    click(&mut page, ".savebar .first", "Save");
    wait_for(&|| settings() == config.replace("70", "50"));
    page.wait("!document.querySelector('.savebar .first')");

    // The theme with another colour, before and after it is saved.
    open(&mut page, "/theme");
    page.wait("document.querySelector('.looking iframe')");
    fill(&mut page, ".looking input[type=text]", "#ffcc00");
    page.wait("document.querySelector('.looking iframe').src.includes('/_typeset/draft/look')");
    page.wait("document.querySelector('.looking .details .act')?.textContent === 'Make it darker'");
    assert!(!settings().contains("accent"));
    click(&mut page, ".looking .details .act", "Make it darker");
    page.wait("document.querySelector('.looking input[type=text]').value !== '#ffcc00'");
    page.wait("!document.querySelector('.savebar .first').disabled");
    click(&mut page, ".savebar .first", "Save");
    wait_for(&|| settings().contains("accent = \"#"));
    assert!(settings().starts_with("# Mine\nschema_version = 1\ntitle = \"T\" # short\n"));

    // A file of the theme as the site's own.
    page.wait("document.querySelector('.theme-files')");
    page.eval("document.querySelector('.theme-files').open = true");
    click(&mut page, ".theme-files .act", "Copy");
    wait_for(&|| root.join("templates/page.html").exists());

    // The hooks, by hand.
    open(&mut page, "/settings");
    page.wait("document.querySelector('a[href=\"/settings/hooks\"]')");
    open(&mut page, "/settings/hooks");
    page.wait("document.querySelector('.rows-of')?.textContent.includes('ok.sh')");
    let _ = fs::remove_file(root.join("hooks/ran"));
    click(&mut page, ".narrow .btn", "Run them now");
    wait_for(&|| root.join("hooks/ran").exists());
    page.wait("document.querySelector('.rows-of').textContent.includes('ran, ')");
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// `git <args>` in `dir`, with nobody's settings.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {said}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// What changed is seen, chosen and published; an error stops it; an earlier
/// release and an earlier version of a page come back.
#[test]
fn changes_are_published_and_an_earlier_release_comes_back() {
    let Some(browser) = browser::find() else {
        return;
    };
    let page_of =
        |title: &str, text: &str| format!("#metadata((title: \"{title}\"))<frontmatter>\n{text}\n");
    let dir = site(&[
        ("content/index.typ", &page_of("Home", "One two three")),
        ("content/other.typ", &page_of("Other", "Words")),
        (".gitignore", "/dist/\n/.typeset/\n"),
    ]);
    let root = dir.path();
    let there = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    git(there.path(), &["init", "-q", "--bare", "-b", "main"]);
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "First"]);
    let url = there.path().to_str().unwrap();
    git(root, &["remote", "add", "origin", url]);
    git(root, &["push", "-qu", "origin", "main"]);
    write(root, "content/index.typ", &page_of("Home", "One TWO three"));
    write(
        root,
        "content/other.typ",
        &page_of("Other", "#nothing-there"),
    );

    let (mut server, link) = Server::admin(root);
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.top a[href=\"/publish\"]')");
    in_english(&mut page);
    page.eval("document.querySelector('.top a[href=\"/publish\"]').click()");

    // The page with an error is not chosen by itself.
    page.wait("document.querySelectorAll('.file').length === 2");
    page.wait("document.querySelector('.file.off .is-red')");
    page.eval("document.querySelector('.file:not(.off) .name').click()");
    page.wait("document.querySelector('.words .del')?.textContent.trim() === 'two'");
    page.wait("document.querySelector('.words .ins')?.textContent.trim() === 'TWO'");
    page.wait("document.querySelector('.route textarea').value === 'Corrections in Home'");

    // Chosen all the same, it stops the publication.
    page.eval("document.querySelector('.file.off input').click()");
    click(&mut page, ".route .btn", "Publish two changes");
    page.wait("document.querySelector('.went-wrong a[href^=\"/edit/content/other.typ#\"]')");
    assert_eq!(git(root, &["log", "--format=%s"]), "First");

    page.eval("document.querySelectorAll('.file input')[1].click()");
    fill(&mut page, ".route textarea", "Two is louder");
    click(&mut page, ".route .btn", "Publish one change");
    page.wait("document.querySelectorAll('.steps .done').length === 3");
    page.wait("document.querySelector('.past li .name b').textContent === 'Two is louder'");
    let log = |dir: &Path| git(dir, &["log", "--format=%s", "main"]);
    assert_eq!(log(there.path()), "Two is louder\nFirst");

    // Back to the first; the files of this computer stay.
    click(&mut page, ".past .act", "Go back to this one: First");
    page.wait("document.querySelector('dialog')");
    click(&mut page, "dialog .btn", "Go back and publish");
    page.wait("document.querySelector('.past li .name b').textContent === 'Back to: First'");
    let published = git(there.path(), &["show", "main:content/index.typ"]);
    assert!(published.contains("One two three"), "{published}");
    let here = || fs::read_to_string(root.join("content/index.typ")).unwrap();
    assert!(here().contains("One TWO three"));
    page.wait("document.querySelectorAll('.file.off').length === 2");

    // One page as it was, and undone. Its row is still open.
    click(&mut page, ".inside-file .act", "Its history");
    page.wait("document.querySelectorAll('.narrow-list > li').length === 3");
    click(&mut page, ".narrow-list .act", "Make it as it was: First");
    page.wait("document.querySelector('dialog')");
    click(&mut page, "dialog .btn", "Do it");
    let becomes = |text: &str| {
        let start = std::time::Instant::now();
        while !here().contains(text) {
            assert!(start.elapsed() < Duration::from_secs(20), "{}", here());
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    becomes("One two three");
    click(&mut page, ".toast button", "Undo");
    becomes("One TWO three");

    // The site is built, with a report.
    write(root, "content/other.typ", &page_of("Other", "Words"));
    page.eval("history.back()");
    page.wait("document.querySelector('.head .seg a[href=\"/publish/build\"]')");
    page.eval("document.querySelector('.head .seg a[href=\"/publish/build\"]').click()");
    page.wait("document.querySelector('.row .btn.first')");
    click(&mut page, ".row .btn", "Build");
    page.wait("document.querySelector('.two li .mono')");
    assert!(root.join("dist/index.html").exists());
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// Pages, their texts, settings and actions are found from one field; the
/// keyboard goes everywhere, and what happens outside is said.
#[test]
fn everything_is_found_from_one_field_and_by_keys() {
    let Some(browser) = browser::find() else {
        return;
    };
    let page_of =
        |title: &str, text: &str| format!("#metadata((title: \"{title}\"))<frontmatter>\n{text}\n");
    let dir = site(&[
        ("content/index.typ", &page_of("Home", "Words")),
        (
            "content/light.typ",
            &page_of("Işık ve gölge", "Nothing here"),
        ),
        (
            "content/other.typ",
            &page_of("Other", "First\n\nA lantern of İstanbul"),
        ),
    ]);
    let root = dir.path();
    let (mut server, link) = Server::admin(root);
    let mut page = Page::open(&browser);
    page.goto(&link);
    page.wait("document.querySelector('.nav a[href=\"/settings\"]')");
    in_english(&mut page);
    page.wait("document.querySelectorAll('.hang .piece').length === 3");
    let find = |page: &mut Page, text: &str| {
        press(page, "k", "ctrlKey: true");
        fill(page, ".palette input", text);
    };
    let first = "document.querySelector('.palette [aria-selected=true]')";

    // Without its accents, and with a wrong letter.
    find(&mut page, "isik");
    page.wait(&format!("{first}.textContent.startsWith('Işık ve gölge')"));
    fill(&mut page, ".palette input", "golke");
    page.wait(&format!("{first}?.textContent.startsWith('Işık ve gölge')"));

    // In a text: it opens at the line.
    fill(&mut page, ".palette input", "istanbul lantern");
    page.wait(&format!("{first}?.querySelector('.snippet mark')"));
    press(&mut page, "Enter", "");
    page.wait("location.pathname === '/edit/content/other.typ'");
    in_frame(
        &mut page,
        "document.getAnimations().some((it) => it.effect.target.textContent.startsWith('A lantern'))",
    );

    // A setting: its field has the focus.
    find(&mut page, "avif quality");
    page.wait(&format!("{first}?.textContent.startsWith('AVIF quality')"));
    press(&mut page, "Enter", "");
    page.wait("document.activeElement.getAttribute('aria-label') === 'AVIF quality'");

    // Letters go to the screens, but not while somebody writes.
    press(&mut page, "g", "");
    press(&mut page, "m", "");
    assert_eq!(page.eval("location.pathname"), "/settings");
    page.eval("document.activeElement.blur()");
    press(&mut page, "g", "");
    press(&mut page, "m", "");
    page.wait("location.pathname === '/menus'");
    page.wait("!document.querySelector('dialog')");

    // Without a word there is what was opened last.
    press(&mut page, "k", "ctrlKey: true");
    page.wait(&format!("{first}?.textContent.startsWith('Other')"));
    page.wait("document.activeElement.closest('.palette')");
    press(&mut page, "Enter", "");
    page.wait(
        "location.pathname === '/edit/content/other.typ' && !document.querySelector('.palette')",
    );
    page.eval("history.back()");
    page.wait("location.pathname === '/menus'");

    // What is not there can be made.
    find(&mut page, "Brand new");
    page.wait(&format!("{first}?.textContent.includes('New page titled')"));
    press(&mut page, "Enter", "");
    page.wait("document.querySelector('dialog .input.big')?.value === 'Brand new'");
    click(&mut page, "dialog .btn", "Cancel");

    // Longer after the panel wrote something than it takes for its own.
    std::thread::sleep(Duration::from_millis(3100));
    write(root, "content/light.typ", &page_of("Işık", "More"));
    page.wait("document.querySelector('.toast').textContent.includes('light.typ changed outside the panel')");
    write(root, "content/light.typ", &page_of("Işık", "#nope"));
    page.wait("document.querySelector('.toast').textContent.includes('could not be built')");
    write(root, "content/light.typ", &page_of("Işık", "Fine"));
    page.wait("document.querySelector('.toast').textContent.includes('The error is gone')");
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// Runs `typeset admin password` as somebody at the terminal would: the key
/// of the codes.
fn set_password(root: &Path, state: &Path, password: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_typeset"))
        .args(["admin", "password", "--root"])
        .arg(root)
        .env("NO_COLOR", "1")
        .env("XDG_STATE_HOME", state)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut answers = child.stdin.take().unwrap();
    write!(answers, "{password}\n{password}\n000\n").unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let mut lines = lines.by_ref().map(Result::unwrap);
    let key = lines
        .find_map(|line| Some(line.split_once("this key: ")?.1.to_owned()))
        .unwrap();
    assert!(lines.any(|line| line.contains("That is not the code")));
    writeln!(answers, "{}", NewLogin::code_after(&key, 0)).unwrap();
    assert!(lines.any(|line| line.contains("The password is set")));
    assert!(child.wait().unwrap().success());
    key
}

#[test]
fn on_a_server_the_owner_comes_in_with_a_password() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = site(&[
        ("content/index.typ", "Home"),
        (
            "content/note.typ",
            "#metadata((title: \"Note\", draft: true))<frontmatter>\nFirst",
        ),
    ]);
    let (root, state) = (dir.path(), tempfile::tempdir().unwrap());
    let password = "correct horse battery";
    let key = set_password(root, state.path(), password);
    let (mut server, url) = Server::admin_on_server(root, state.path());
    let log_in = |page: &mut Page| {
        page.wait("document.querySelector('#code')");
        let code = NewLogin::code_after(&key, 0);
        page.eval(&format!(
            "document.querySelector('#password').value = '{password}';\
             document.querySelector('#code').value = '{code}';\
             document.querySelector('form').requestSubmit()"
        ));
    };

    let mut page = Page::open(&browser);
    page.resize(390, 844);
    page.goto(&format!("{url}/edit/content/note.typ"));
    page.wait("document.querySelector('#code')");
    assert_eq!(page.eval("document.body.innerText.includes('Note')"), false);
    assert_eq!(barriers(&mut page), Vec::<String>::new());
    log_in(&mut page);
    // It goes on to where they wanted to be; scripts do not see the cookies.
    page.wait(
        "location.pathname === '/edit/content/note.typ' && document.querySelector('.write-page')",
    );
    assert_eq!(page.eval("document.cookie"), "");

    // The page comes through its own gate.
    page.wait("document.querySelector('iframe')?.src.includes('/_typeset/draft/')");
    page.eval("document.querySelector('.write-back').click()");
    page.wait("document.querySelector('.panel-menu')");
    in_english(&mut page);
    let wide = "document.documentElement.scrollWidth";
    for path in [
        "/",
        "/content",
        "/media",
        "/publish",
        "/settings",
        "/settings/sessions",
    ] {
        page.goto(&format!("{url}{path}"));
        page.wait(&format!(
            "location.pathname === '{path}' && document.querySelector('main h1')"
        ));
        assert_eq!(page.eval(wide), 390, "{path}");
        // The part that is open can be seen among the others.
        let seen = "[...document.querySelectorAll('main nav.seg [aria-current]')]\
                    .every((it) => it.getBoundingClientRect().right <= innerWidth)";
        assert_eq!(page.eval(seen), true, "{path}");
    }
    page.eval(
        "window.heard = []; addEventListener('message', ({ data }) => window.heard.push(data.typeset))",
    );
    page.eval("document.querySelector('.nav a[href=\"/content\"]').click()");
    click(&mut page, ".rows .name", "Note");
    page.wait("window.heard.includes('ready')");
    assert_eq!(page.problems, Vec::<String>::new());

    // The session ends: what was being written is still there, and is saved
    // after the owner came in again in another tab.
    page.eval(
        "fetch('/api/v1/leave', { method: 'POST', headers: { 'x-typeset-token': \
         document.querySelector('meta[name=typeset-token]').content } }).then((it) => it.status)",
    );
    click(&mut page, ".write-seg button", "Typst");
    page.eval("document.querySelector('.cm-content').focus()");
    press(&mut page, "End", "ctrlKey: true");
    type_text(&mut page, " and more");
    // The event stream is gone with the server's next word.
    write(root, "content/index.typ", "Home again");
    page.wait("document.querySelector('.lost a[href=\"/login\"]')");
    let code = NewLogin::code_after(&key, 1);
    let entered = page.eval(&format!(
        "fetch('/login?to=/', {{ method: 'POST', body: new URLSearchParams({{ password: '{password}', code: '{code}' }}) }}).then((it) => it.status)"
    ));
    assert_eq!(entered, 200);
    page.eval("dispatchEvent(new Event('focus'))");
    page.wait("!document.querySelector('.lost')");
    click(&mut page, "button", "Save");
    let note = root.join("content/note.typ");
    let start = std::time::Instant::now();
    while !fs::read_to_string(&note)
        .unwrap()
        .contains("First and more")
    {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(50));
    }

    page.goto(&format!("{url}/settings/sessions"));
    page.wait("document.querySelectorAll('.rows-of li').length > 3");
    click(&mut page, ".rows-of button", "Leave");
    page.wait("document.querySelector('#code')");
    assert!(server.interrupt(Duration::from_secs(5)));
}

/// A site with something on every screen: pages in two languages, terms, a
/// menu, data, a picture, an error, something deleted and a git repository.
fn full_site() -> tempfile::TempDir {
    let dir = site(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\"))<frontmatter>\nHome\n",
        ),
        (
            "content/first.typ",
            "#metadata((title: \"First\", date: datetime(year: 2026, month: 3, day: 4), tags: (\"one\", \"two\")))<frontmatter>\n\n= Part\n\nSome words, *bold* ones.\n\n- one\n- two\n\n#image(\"dot.svg\", alt: \"A dot\")\n\n#table(columns: 2, [a], [b])\n\n== More\n\nThe end.\n",
        ),
        ("content/dot.svg", DOT),
        (
            "content/tr/first.typ",
            "#metadata((title: \"İlk\", draft: true))<frontmatter>\nTürkçesi.\n",
        ),
        (
            "content/old.typ",
            "#metadata((title: \"Old\"))<frontmatter>\nOld.\n",
        ),
        (
            "data/people.toml",
            "[[people]]\nname = \"Ada\"\nborn = 1815\n",
        ),
        (".gitignore", "/dist/\n/.typeset/\n"),
    ]);
    let root = dir.path();
    write(
        root,
        "site.toml",
        &format!("{TWO_LANGUAGES}\n[[menu.main]]\ntitle = \"First\"\nurl = \"/first/\"\n"),
    );
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "First"]);
    write(
        root,
        "content/index.typ",
        "#metadata((title: \"Home\"))<frontmatter>\nHome again\n",
    );
    dir
}

const DOT: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"30\" height=\"30\"><circle cx=\"15\" cy=\"15\" r=\"9\"/></svg>";

/// The screens, with what is there once they are drawn.
const SCREENS: [(&str, &str); 13] = [
    ("/", "h1.state"),
    ("/content", ".rows .name"),
    (
        "/content/translations",
        "main table, main .rows, main [role=grid]",
    ),
    ("/content/calendar", "main h2, main table, main [role=grid]"),
    (
        "/content/trash",
        "main .rows-of li, main .rows .line, main li",
    ),
    ("/media", ".frame"),
    ("/data", "main table"),
    ("/data/people.toml", "main input"),
    ("/terms", "main h1"),
    ("/menus", "main h1"),
    ("/theme", ".looking iframe"),
    ("/settings", "main .sets input"),
    ("/publish", "main h1"),
];

/// What stands over a screen: where, what is pressed, and what then opens.
const OVER: [(&str, &str, &str); 11] = [
    ("/content", ".rows .dots", ".pop"),
    ("/", ".panel-menu", ".about-panel"),
    ("/", ".find", "dialog[open] .palette input, .palette input"),
    ("/media", ".frame", ".info"),
    ("/edit/content/first.typ", ".write-page", ".strip"),
    ("/edit/content/first.typ", ".write .dots", ".pop"),
    ("/edit/content/first.typ", ".strip .add", ".add-list"),
    ("/edit/content/first.typ", ABOUT, ".about .big input"),
    (
        "/edit/content/first.typ",
        ".write-seg button:nth-child(2)",
        ".cm-content",
    ),
    ("/edit/content/tr/first.typ", ".write-page", ".strip"),
    (
        "/edit/content/wrong.typ",
        ".write-page",
        ".write-foot [role=alert], .write-top",
    ),
];
const ABOUT: &str = ".write-about, .foot-opens button";

/// What keeps somebody from using what the page shows now.
fn barriers(page: &mut Page) -> Vec<String> {
    let axe = include_str!("../../../third_party/axe-core/axe.min.js");
    page.eval(&format!("{axe}; 0"));
    let found = page.eval(
        "axe.run(document, { iframes: false, resultTypes: ['violations'] }).then(({ violations }) => \
           violations.flatMap(({ id, nodes }) => nodes.map((it) => `${id}: ${it.html.slice(0, 160)} ${it.failureSummary.split('\\n')[1]}`)))",
    );
    let found = found.as_array().unwrap().iter();
    found.map(|it| it.as_str().unwrap().to_owned()).collect()
}

/// Finds nothing wrong on any screen, with the rules of axe-core for WCAG 2.2
/// AA and good practice.
fn no_barriers(width: u32, height: u32, scheme: &str) {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = full_site();
    let (_server, link) = Server::admin(dir.path());
    let host = link.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
    let mut page = Page::open(&browser);
    page.resize(width, height);
    page.call(
        "Emulation.setEmulatedMedia",
        serde_json::json!({ "features": [
            { "name": "prefers-color-scheme", "value": scheme },
            { "name": "prefers-reduced-motion", "value": "reduce" },
        ] }),
    );
    page.goto(&link);
    page.wait("document.querySelector('.panel-menu')");
    in_english(&mut page);
    let status = page.eval(
        "fetch('/api/v1/trash', { method: 'POST', body: JSON.stringify({ paths: ['content/old.typ'] }), headers: { \
         'content-type': 'application/json', 'x-typeset-token': document.querySelector('meta[name=typeset-token]').content } }).then((it) => it.status)",
    );
    assert_eq!(status, 200);
    // The site was built once without it: there is something to show.
    write(
        dir.path(),
        "content/wrong.typ",
        "#metadata((title: \"Wrong\"))<frontmatter>\n#nothing-there\n",
    );
    page.wait("document.querySelector('.wrong')");
    let mut wrong = Vec::new();
    let screens = SCREENS.map(|(path, there)| (path, "", there));
    for (path, press, there) in screens.into_iter().chain(OVER) {
        page.goto(&format!("{host}{path}"));
        page.wait(&format!("location.pathname === '{path}'"));
        // Pressed first, if something is to be, and then looked for.
        let start = std::time::Instant::now();
        let find = format!(
            "(() => {{
               if (document.querySelector('.write-page[aria-busy=true]') && !document.querySelector('.write-foot [role=alert]')) return false;
               const button = [...document.querySelectorAll(`{press}` || `body`)].find((it) => !it.disabled && it.getClientRects().length);
               if (`{press}` && !window.pressed && button) (window.pressed = button).click();
               return (!`{press}` || !!window.pressed) && !!document.querySelector(`{there}`);
             }})()"
        );
        while page.eval(&find) == false && start.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(50));
        }
        if page.eval(&find) == false {
            wrong.push(format!("{path} {press}: there is no {there}"));
            continue;
        }
        // What fades in is looked at once it is there.
        page.wait("document.getAnimations().every((it) => it.playState !== 'running')");
        let found = barriers(&mut page);
        wrong.extend(found.iter().map(|it| format!("{path} {press}: {it}")));
    }
    assert!(
        wrong.is_empty(),
        "{} findings\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn no_screen_has_a_barrier() {
    no_barriers(1440, 900, "light");
}

#[test]
fn no_screen_has_a_barrier_on_a_phone_in_the_dark() {
    no_barriers(390, 844, "dark");
}

#[test]
fn everything_on_a_screen_is_reached_with_tab_and_seen() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = full_site();
    let (_server, link) = Server::admin(dir.path());
    let host = link.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
    let mut page = Page::open(&browser);
    page.resize(1440, 900);
    page.goto(&link);
    page.wait("document.querySelector('.panel-menu')");
    in_english(&mut page);
    let mut wrong = Vec::new();
    for (path, there) in SCREENS {
        // The preview is a page of its own; the trash is empty here.
        if path == "/theme" || path == "/content/trash" {
            continue;
        }
        page.goto(&format!("{host}{path}"));
        page.wait(&format!(
            "location.pathname === '{path}' && document.querySelector('{there}')"
        ));
        // What takes the focus with Tab; of radio buttons only one does.
        page.eval(
            "window.look = (el) => { const { outlineStyle, outlineWidth, boxShadow, borderColor, backgroundColor } = getComputedStyle(el); \
               return [outlineStyle === 'none' ? '' : outlineWidth, boxShadow, borderColor, backgroundColor].join(); }; \
             window.all = [...document.querySelectorAll('a[href], button, input, textarea, select, summary, [tabindex]')] \
               .filter((it) => it.tabIndex >= 0 && !it.disabled && it.type !== 'radio' && it.checkVisibility({ visibilityProperty: true })); \
             window.plain = new Map(all.map((it) => [it, look(it)])); window.met = new Set(); 0",
        );
        let count = page.eval("all.length").as_u64().unwrap();
        for _ in 0..count + 12 {
            key(&mut page, "Tab", 9, 0);
            page.eval("met.add(document.activeElement); 0");
            let is_seen = page.eval(
                "(() => { const it = document.activeElement; \
                   if (it === document.body || !plain.has(it)) return ''; \
                   const { top, bottom, left, right } = it.getBoundingClientRect(); \
                   if (bottom < 1 || top > innerHeight - 1 || right < 1 || left > innerWidth - 1) return `not in view: ${it.outerHTML.slice(0, 120)}`; \
                   return look(it) === plain.get(it) ? `looks the same: ${it.outerHTML.slice(0, 120)}` : ''; })()",
            );
            let is_seen = is_seen.as_str().unwrap();
            if !is_seen.is_empty() {
                wrong.push(format!("{path}: {is_seen}"));
            }
            if page.eval("all.every((it) => !it.isConnected || met.has(it))") == true {
                break;
            }
        }
        let missed = page.eval(
            "all.filter((it) => it.isConnected && !met.has(it)).map((it) => it.outerHTML.slice(0, 120))",
        );
        for it in missed.as_array().unwrap() {
            wrong.push(format!("{path}: never reached: {it}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} findings\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Goes on with Tab until what has the focus is `wanted`.
fn tab_to(page: &mut Page, wanted: &str) {
    for _ in 0..60 {
        if page.eval(&format!("!!document.activeElement.matches('{wanted}')")) == true {
            return;
        }
        key(page, "Tab", 9, 0);
    }
    panic!("Tab does not lead to {wanted}");
}

#[test]
fn a_page_is_made_and_written_without_a_mouse() {
    let Some(browser) = browser::find() else {
        return;
    };
    let dir = full_site();
    let (_server, link) = Server::admin(dir.path());
    let mut page = Page::open(&browser);
    page.resize(1440, 900);
    page.goto(&link);
    page.wait("document.querySelector('.panel-menu')");
    in_english(&mut page);
    // The keys work once the site is known.
    page.wait("document.querySelector('h1.state')");

    // A new page: N, its title, Enter.
    key(&mut page, "n", 78, 0);
    page.wait("document.querySelector('dialog[open]') && document.activeElement.matches('dialog[open] input')");
    type_text(&mut page, "By hand");
    key(&mut page, "Enter", 13, 0);
    page.wait("location.pathname.endsWith('/by-hand.typ')");
    page.wait("document.querySelector('.write-page')?.getAttribute('aria-busy') === 'false'");
    let path = page.eval("decodeURI(location.pathname).slice('/edit/'.length)");
    let file = dir.path().join(path.as_str().unwrap());

    // Tab leads into the page; what is written there is made bold with a key.
    tab_to(&mut page, "iframe");
    in_frame(&mut page, "document.activeElement.isContentEditable");
    type_text(&mut page, "Written ");
    key(&mut page, "b", 66, 2);
    type_text(&mut page, "by keys");
    key(&mut page, "b", 66, 2);
    key(&mut page, "s", 83, 2);
    let wait_for = |wanted: &str| {
        let start = std::time::Instant::now();
        while !fs::read_to_string(&file).unwrap().contains(wanted) {
            let now = fs::read_to_string(&file).unwrap();
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "{now}\nis without\n{wanted}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    wait_for("Written *by keys*");

    // "/" in an empty line puts a part in; the arrows go through them.
    key(&mut page, "Enter", 13, 0);
    type_text(&mut page, "/");
    page.wait("document.activeElement.closest('.add-list, .pop')");
    type_text(&mut page, "quote");
    key(&mut page, "Enter", 13, 0);
    in_frame(&mut page, "document.activeElement.closest('blockquote')");
    type_text(&mut page, "Said once.");
    key(&mut page, "s", 83, 2);
    wait_for("Said once.");
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("#quote(block: true)["), "{text}");

    // Out of the text again, to the buttons after it.
    key(&mut page, "Escape", 27, 0);
    tab_to(&mut page, ".write-back");
    key(&mut page, "Enter", 13, 0);
    page.wait("location.pathname === '/content'");
}
