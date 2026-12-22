//! Writing on the page itself (21.3): a page's text as blocks and runs, and
//! what is done to them as changes of the text. Whatever the page, nothing
//! but the place somebody writes in may change.
//!
//! `PROPTEST_CASES=5000 cargo test --test writing` runs more cases.

mod generate;

use std::path::Path;

use generate::{damaged, page};
use proptest::prelude::*;
use typeset_typst::writing::{
    Block, BlockKind, Change, Edit, Marks, Part, PartKind, Refused, Run, blocks, change,
};
use typeset_typst::{Environment, EnvironmentOptions};

/// The byte of a place in UTF-16 units.
fn byte(text: &str, place: usize) -> usize {
    let mut units = 0;
    let mut at = text.char_indices();
    at.find(|(_, c)| {
        let is_here = units >= place;
        units += c.len_utf16();
        is_here
    })
    .map_or(text.len(), |(at, _)| at)
}

fn with(text: &str, change: &Change) -> String {
    let (start, end) = (byte(text, change.start), byte(text, change.end));
    [&text[..start], &change.text, &text[end..]].concat()
}

fn replace(field: usize, parts: Vec<Part>) -> Edit {
    Edit::Replace {
        first: field,
        last: field,
        parts,
    }
}

fn next(runs: Vec<Run>) -> Part {
    let kind = PartKind::Next;
    Part { kind, runs }
}

/// The letters of runs, without the space between them.
fn letters(runs: &[Run]) -> String {
    let texts = runs
        .iter()
        .map(|run| run.atom.as_ref().unwrap_or(&run.text));
    texts
        .flat_map(|text| text.chars())
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The change must stay between the blocks around `from` and `to`.
fn check_place(
    source: &str,
    blocks: &[Block],
    (from, to): (usize, usize),
    change: &Change,
) -> Result<(), TestCaseError> {
    let least = from.checked_sub(1).map_or(0, |before| blocks[before].end);
    let most = blocks.get(to + 1).map_or(usize::MAX, |after| after.start);
    prop_assert!(
        least <= change.start && change.start <= change.end && change.end <= most,
        "{change:?} is not in {least}..{most} of\n{source}"
    );
    Ok(())
}

fn source() -> impl Strategy<Value = String> {
    let ends = prop_oneof![4 => Just("\n"), 1 => Just("\r\n")];
    let apart = prop::collection::vec(
        prop_oneof![
            Just("// a comment".to_owned()),
            Just("One -- two ... three\n  four #strong[five] six\\-seven.".to_owned()),
            Just("- one\n\n  more of it\n  - two\n\n- three".to_owned()),
            Just("+ a\n+ b\n\n  c".to_owned()),
            Just("#quote(block: true)[\n  One.\n\n  Two *three*.\n]".to_owned()),
            Just("/ a: b\n/ c: d".to_owned()),
            Just("= Head <label>".to_owned()),
            page(),
        ],
        1..5,
    )
    .prop_map(|parts| parts.join("\n\n"));
    (prop_oneof![apart, page(), damaged()], ends).prop_map(|(text, end)| text.replace('\n', end))
}

fn marks() -> impl Strategy<Value = Marks> {
    let link = prop::sample::select(vec!["https://a.b/c?d=1#e", "/x \"y\"/", "<label>", "a\\b"]);
    let color = prop::sample::select(vec!["#ff0000", "#00bb77"]);
    let highlight = prop::sample::select(vec!["", "#ffee00"]);
    (
        prop::option::weighted(0.1, link),
        prop::option::weighted(0.1, color),
        prop::option::weighted(0.1, prop::sample::select(vec![0.8, 1.25])),
        prop::option::weighted(0.1, highlight),
        prop::collection::vec(prop::bool::weighted(0.12), 9),
    )
        .prop_map(|(link, color, size, highlight, on)| Marks {
            link: link.map(str::to_owned),
            color: color.map(str::to_owned),
            size,
            highlight: highlight.map(str::to_owned),
            underline: on[0],
            overline: on[1],
            strike: on[2],
            smallcaps: on[3],
            sup: on[4],
            sub: on[5],
            strong: on[6],
            emph: on[7],
            code: on[8],
        })
}

/// Letters somebody could type, those that mean something in Typst among
/// them.
fn typed() -> impl Strategy<Value = String> {
    let piece = prop::sample::select(vec![
        "a",
        "İş",
        "ğü",
        "word",
        " ",
        " ",
        " ",
        "1",
        "2.",
        "*",
        "_",
        "#",
        "$",
        "`",
        "\\",
        "[",
        "]",
        "<",
        ">",
        "@",
        "=",
        "-",
        "--",
        "---",
        "+",
        "/",
        "//",
        "/*",
        "*/",
        ".",
        "...",
        "~",
        "\"",
        "'",
        ",",
        ";",
        ":",
        "(",
        ")",
        "{",
        "}",
        "&",
        "%",
        "–",
        "…",
        "’",
        "😀",
        "\u{a0}",
        "\u{ad}",
        "-?",
        "http",
        "https://a.b",
        "mailto:",
        "#set",
        "#x",
        "<a>",
        "@a",
        "= ",
        "- ",
        "1. ",
        "/ a: ",
        "\n",
        "u{41}",
        "let",
        ".b",
        "(1)",
    ]);
    prop::collection::vec(piece, 0..8).prop_map(|pieces| pieces.concat())
}

fn runs() -> impl Strategy<Value = Vec<Run>> {
    let run = (typed(), marks()).prop_map(|(text, marks)| Run {
        text,
        marks,
        ..Run::default()
    });
    prop::collection::vec(run, 0..5)
}

/// All fields, with the number of their block.
fn fields(blocks: &[Block]) -> Vec<(usize, usize, Vec<Run>)> {
    let fields = blocks.iter().enumerate().flat_map(|(i, block)| {
        let fields = block.fields.iter();
        fields.map(move |field| (i, field.start, field.runs.clone()))
    });
    fields.collect()
}

#[test]
fn a_page_as_blocks() {
    let text = include_str!("writing/page.typ");
    let blocks = serde_json::to_string_pretty(&blocks(text)).unwrap();
    insta::assert_snapshot!(blocks);
}

/// Everything that can be written in is found on the page, and so is what
/// the compiler made of the formulas and commands among the words.
#[test]
fn the_page_says_where_its_parts_are() {
    let text = include_str!("writing/page.typ")
        .replace(", #unknown(1)[kept]", "")
        .replace("image(\"a.png\")", "[]");
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("main.typ"), "").unwrap();
    let mut environment = Environment::new(&EnvironmentOptions::new(dir.path())).unwrap();
    environment.set_unsaved(Path::new("main.typ"), text.clone());
    let page = environment.compile_page(Path::new("main.typ")).output;
    let html = typeset_html::serialize(&page.unwrap().body);
    let places: Vec<(String, usize)> = scraper::Html::parse_fragment(&html)
        .select(&scraper::Selector::parse("[data-typeset-at]").unwrap())
        .map(|it| {
            let at = it.attr("data-typeset-at").unwrap().parse().unwrap();
            (it.value().name().to_owned(), at)
        })
        .collect();
    let is_there = |start: usize, end: usize, names: &[&str]| {
        let mut places = places.iter();
        places.any(|(name, at)| (start..end).contains(at) && names.contains(&name.as_str()))
    };
    let mut missing = Vec::new();
    for block in blocks(&text) {
        for field in &block.fields {
            let names = ["p", "h2", "li", "dt", "dd"];
            // The sign of a heading belongs to it.
            let start = match block.kind {
                BlockKind::Heading => block.start,
                _ => field.start,
            };
            if !is_there(start, field.end, &names) {
                missing.push(format!("{:?} at {start}", field.runs));
            }
            for run in &field.runs {
                let Some((start, end)) = run.at else { continue };
                if run.atom.as_deref() == Some("\\") {
                    continue;
                }
                let names = ["math", "sup", "a", "span"];
                if !is_there(start, end, &names) {
                    missing.push(format!("{:?} at {start}", run.atom));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}\n{places:?}");
}

#[test]
fn a_page_with_windows_lines_stays_one() {
    let text = "= A\r\n\r\nOne\r\ntwo.\r\n\r\n- a\r\n- b\r\n";
    let two = blocks(text)[1].fields[0].start;
    let plain = |text: &str| Run {
        text: text.to_owned(),
        ..Run::default()
    };
    let edit = replace(
        two,
        vec![next(vec![plain("One")]), next(vec![plain("two.")])],
    );
    let after = with(text, &change(text, &edit).unwrap());
    assert_eq!(after, "= A\r\n\r\nOne\r\n\r\ntwo.\r\n\r\n- a\r\n- b\r\n");
}

#[test]
fn signs_stay_as_they_were_written() {
    let text = "One -- two ... \\- #strong[three]\n  four *five* -- six.";
    let mut runs = blocks(text)[0].fields[0].runs.clone();
    let four = runs.iter_mut().find(|run| run.text.contains("four"));
    let four = four.unwrap();
    four.text = four.text.replace("four", "for");
    let after = with(text, &change(text, &replace(0, vec![next(runs)])).unwrap());
    assert_eq!(after, text.replace("four", "for"));

    // A word more, right before a sign.
    let mut runs = blocks(text)[0].fields[0].runs.clone();
    runs[0].text = runs[0].text.replacen("One ", "One more ", 1);
    let after = with(text, &change(text, &replace(0, vec![next(runs)])).unwrap());
    assert_eq!(after, text.replace("One ", "One more "));

    // No space is left behind in an item that had no text.
    let text = "- a\n- \n\nb\n";
    let field = blocks(text)[0].fields[1].start;
    let runs = vec![Run {
        text: "x".into(),
        ..Run::default()
    }];
    let after = with(
        text,
        &change(text, &replace(field, vec![next(runs)])).unwrap(),
    );
    assert_eq!(after, "- a\n- x\n\nb\n");
    // Such an item ends the list.
    let done = change(text, &Edit::Back { field }).unwrap();
    assert_eq!(
        (with(text, &done).as_str(), done.fields),
        ("- a\n\nb\n", vec![])
    );
}

proptest! {
    /// What a field says already changes nothing.
    #[test]
    fn own_runs_change_nothing(source in source()) {
        let blocks = blocks(&source);
        let mut end = 0;
        for block in &blocks {
            prop_assert!(end <= block.start && block.start <= block.end, "{source}");
            end = block.end;
        }
        for (_, field, runs) in fields(&blocks) {
            let change = change(&source, &replace(field, vec![next(runs.clone())]));
            let Ok(change) = change else {
                return Err(TestCaseError::fail(format!("{change:?} {runs:?}\n{source}")));
            };
            prop_assert_eq!(with(&source, &change), source.clone(), "{:?}", runs);
        }
    }

    /// Whatever is written is there afterwards, and nothing else changed.
    #[test]
    fn what_is_written_is_said(
        source in source(),
        at in any::<prop::sample::Index>(),
        new in runs(),
        more in prop::option::weighted(0.3, runs()),
        is_added in any::<bool>(),
    ) {
        let before = blocks(&source);
        let fields = fields(&before);
        if fields.is_empty() {
            return Ok(());
        }
        let (block, field, own) = &fields[at.index(fields.len())];
        let runs = if is_added { [own.as_slice(), &new].concat() } else { new };
        let parts: Vec<_> = [Some(runs), more].into_iter().flatten().map(next).collect();
        let change = match change(&source, &replace(*field, parts.clone())) {
            Ok(change) => change,
            Err(Refused::Unsaid) => return Ok(()),
            Err(err) => return Err(TestCaseError::fail(format!("{err:?}\n{source}"))),
        };
        check_place(&source, &before, (*block, *block), &change)?;
        let after = with(&source, &change);
        let now = blocks(&after);
        for (start, part) in change.fields.iter().zip(&parts).filter(|_| change.fields.len() == parts.len()) {
            let mut fields = now.iter().flat_map(|block| &block.fields);
            let field = fields.find(|field| field.start == *start);
            let said = field.map(|field| letters(&field.runs));
            prop_assert_eq!(said, Some(letters(&part.runs)), "{}\n--- after:\n{}", source, after);
        }
    }

    /// In a paragraph, everything somebody can type can be written.
    #[test]
    fn letters_are_never_refused(new in runs()) {
        for source in ["x", "a b\n\n= c\n", "= x", "- x\n- y", "#quote(block: true)[x]"] {
            let field = blocks(source)[0].fields[0].start;
            let change = change(source, &replace(field, vec![next(new.clone())]));
            prop_assert!(change.is_ok(), "{new:?} in {source}");
        }
    }

    /// The other things that can be done stay in their place too.
    #[test]
    fn other_edits_stay_in_their_place(source in source(), new in runs()) {
        let before = blocks(&source);
        let check = |edit: &Edit, around: (usize, usize)| match change(&source, edit) {
            Ok(change) => check_place(&source, &before, around, &change),
            Err(Refused::Stale) => Err(TestCaseError::fail(format!("{edit:?}\n{source}"))),
            Err(_) => Ok(()),
        };
        for (i, block) in before.iter().enumerate() {
            check(&Edit::Remove { block: block.start }, (i, i))?;
            let parts = vec![next(new.clone())];
            let last = (i + 1).min(before.len() - 1);
            check(&Edit::Insert { after: Some(block.start), parts }, (i, last))?;
            for field in &block.fields {
                check(&Edit::Back { field: field.start }, (i.saturating_sub(1), i))?;
                check(&Edit::Indent { field: field.start }, (i, i))?;
            }
        }
    }
}

/// `kind` is used by the snapshot alone; this keeps the list of kinds whole.
#[test]
fn every_kind_is_on_the_page() {
    use BlockKind::{Code, Comment, Heading, List, Math, Quote, Rule, Terms, Text, Typst};
    let found = blocks(include_str!("writing/page.typ"));
    for kind in [
        Rule, Comment, Heading, Text, List, Terms, Quote, Code, Math, Typst,
    ] {
        assert!(found.iter().any(|block| block.kind == kind), "{kind:?}");
    }
}
