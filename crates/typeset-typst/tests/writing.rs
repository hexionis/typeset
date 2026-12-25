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
    Block, BlockKind, Cells, Change, Edit, Field, Lines, Marks, Part, PartKind, Reach, Refused,
    Run, bibliography, blocks, change,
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
            Just("#[\n#set enum(numbering: \"a)\")\n3. a\n+ b\n  - c\n+ d\n]".to_owned()),
            Just("#align(center)[One\ntwo.\n\nThree]".to_owned()),
            Just("#align(right)[\n== Head <a>\n]".to_owned()),
            Just("#block(fill: rgb(\"#ffbf1f33\"))[a\n\nb]".to_owned()),
            Just("#table(columns: 2, table.header([a], [b]), [c], [*d*],\n  [], [f],)".to_owned()),
            Just("#grid(columns: (1fr, auto), align: (left, right))[a][b]".to_owned()),
            Just("#table(columns: 3, table.header([a], table.cell(colspan: 2)[b]),\n  table.cell(rowspan: 2)[c], [d], [e], [], [f],\n  table.footer([g], [h], [i]))".to_owned()),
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
        .replace("image(\"a.png\")", "[]")
        .replace("#page-link(\"b.typ\")", "#link(\"https://b.org\")");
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
            let names = ["p", "h2", "h3", "li", "dt", "dd"];
            // The sign of a heading belongs to it.
            let start = match block.kind {
                BlockKind::Heading => block.start,
                // `#par` is the paragraph.
                _ if block.align.as_deref() == Some("justify") => block.start,
                _ => field.start,
            };
            // Which cell it is says enough.
            if field.cell.is_none() && !is_there(start, field.end, &names) {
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
            for up in [true, false] {
                let edit = Edit::Move { block: block.start, up };
                check(&edit, (i.saturating_sub(1), last))?;
            }
            for to in before.iter().map(|it| Some(it.start)).chain([None]) {
                check(&Edit::Carry { block: block.start, to }, (0, before.len() - 1))?;
            }
            for to in [None, Some("center"), Some("justify")] {
                let to = to.map(str::to_owned);
                let (first, end) = (block.start, block.start);
                check(&Edit::Align { first, last: end, to }, (i, i))?;
            }
            for field in &block.fields {
                for to in [
                    PartKind::Text,
                    PartKind::Heading(2),
                    PartKind::Item { depth: 0, ordered: true },
                    PartKind::Item { depth: 0, ordered: false },
                    PartKind::Quote,
                    PartKind::Box("#1f8a5b".to_owned()),
                ] {
                    let last = before[last].fields.last().map_or(field.start, |it| it.start);
                    for last in [field.start, last.max(field.start)] {
                        let to = to.clone();
                        check(&Edit::Turn { first: field.start, last, to }, (i, before.len() - 1))?;
                    }
                }
                for to in [None, Some("right".to_owned())] {
                    let (first, last) = (field.start, field.start);
                    check(&Edit::Align { first, last, to }, (i, i))?;
                }
                for what in [
                    Cells::RowBefore, Cells::RowAfter, Cells::RowRemove,
                    Cells::ColumnBefore, Cells::ColumnAfter, Cells::ColumnRemove,
                    Cells::MergeRight, Cells::MergeDown, Cells::Split, Cells::Lines(Lines::All),
                    Cells::Fill { color: Some("#1f8a5b".to_owned()), to: Reach::Row },
                ] {
                    check(&Edit::Cells { field: field.start, what }, (i, i))?;
                }
                for (numbering, first) in [("1.", 1), ("i.", 12)] {
                    let numbering = numbering.to_owned();
                    check(&Edit::Numbers { field: field.start, numbering, first }, (i, i))?;
                }
                check(&Edit::Back { field: field.start }, (i.saturating_sub(1), i))?;
                check(&Edit::Indent { field: field.start }, (i, i))?;
            }
        }
    }
}

/// `kind` is used by the snapshot alone; this keeps the list of kinds whole.
#[test]
fn every_kind_is_on_the_page() {
    use BlockKind::{
        Box, Code, Comment, Grid, Heading, List, Math, Quote, Rule, Table, Terms, Text, Typst,
    };
    let found = blocks(include_str!("writing/page.typ"));
    for kind in [
        Rule, Comment, Heading, Text, List, Terms, Quote, Box, Table, Grid, Code, Math, Typst,
    ] {
        assert!(found.iter().any(|block| block.kind == kind), "{kind:?}");
    }
}

/// The start of the field that `what` is in.
fn place(text: &str, what: &str) -> usize {
    let at = text.find(what).unwrap();
    let mut fields = blocks(text).into_iter().flat_map(|it| it.fields);
    let is_it = |it: &Field| (byte(text, it.start)..=byte(text, it.end)).contains(&at);
    fields.find(is_it).unwrap().start
}

/// Cells become one and several again, and rows and columns go through them.
#[test]
fn cells_cover_others() {
    let cells = |text: &str, cell: &str, what: Cells| {
        let field = place(text, cell);
        change(text, &Edit::Cells { field, what }).map(|it| (with(text, &it), it.fields))
    };
    let table = |rows: &str| format!("#table(\n  columns: 3,\n  {rows},\n)\n");
    let plain = table("table.header([A], [B], [C]),\n  [d], [e], [f],\n  [g], [], [i]");
    let fill = |to| Cells::Fill {
        color: Some("#2e9e6b".to_owned()),
        to,
    };
    let steps = [
        (
            &plain,
            "d]",
            Cells::MergeRight,
            "table.header([A], [B], [C]),\n  table.cell(colspan: 2)[d \\ e], [f],\n  [g], [], [i]",
        ),
        (
            &plain,
            "e]",
            Cells::MergeDown,
            "table.header([A], [B], [C]),\n  [d], table.cell(rowspan: 2)[e], [f],\n  [g], [i]",
        ),
        (
            &table("[a], table.cell(colspan: 2, rowspan: 2)[b],\n  [c]"),
            "b]",
            Cells::Split,
            "[a], [b], [],\n  [c], [], []",
        ),
        (
            &table("[a], table.cell(rowspan: 2)[b], [c],\n  [d], [e]"),
            "a]",
            Cells::RowAfter,
            "[a], table.cell(rowspan: 3)[b], [c],\n  [], [],\n  [d], [e]",
        ),
        // What goes on below the row moves there.
        (
            &table("[a], table.cell(rowspan: 2)[b], [c],\n  [d], [e]"),
            "a]",
            Cells::RowRemove,
            "[d], [b], [e]",
        ),
        (
            &table("[a], table.cell(rowspan: 2)[b], [c],\n  [d], [e]"),
            "d]",
            Cells::RowRemove,
            "[a], [b], [c]",
        ),
        (
            &plain,
            "A]",
            fill(Reach::Cell),
            "table.header(table.cell(fill: rgb(\"#2e9e6b33\"))[A], [B], [C]),\n  [d], [e], [f],\n  [g], [], [i]",
        ),
    ];
    for (text, cell, what, wanted) in steps {
        let (after, fields) = cells(text, cell, what.clone()).unwrap();
        assert_eq!(after, table(wanted), "{what:?}");
        assert_eq!(fields.len(), 1, "{what:?}");
    }
    // A header stays one, and the last column has nothing beside it.
    assert_eq!(cells(&plain, "A]", Cells::MergeDown), Err(Refused::Nothing));
    assert_eq!(
        cells(&plain, "f]", Cells::MergeRight),
        Err(Refused::Nothing)
    );
    let span = blocks(&plain)[0].fields[5].span.clone().unwrap();
    assert_eq!((span.right, span.down), (false, true));

    // A column goes through a wide cell.
    let wide = table("table.cell(colspan: 3)[a],\n  [b], [c], [d]");
    let (after, _) = cells(&wide, "c]", Cells::ColumnRemove).unwrap();
    assert_eq!(
        after,
        table("table.cell(colspan: 2)[a],\n  [b], [d]").replace("3", "2")
    );

    // A colour comes and goes without a trace, and so do lines.
    let (coloured, _) = cells(&plain, "e]", fill(Reach::Column)).unwrap();
    assert_eq!(coloured.matches("table.cell").count(), 3);
    let none = Cells::Fill {
        color: None,
        to: Reach::Column,
    };
    assert_eq!(cells(&coloured, "e]", none).unwrap().0, plain);
    let (lined, _) = cells(&plain, "e]", Cells::Lines(Lines::Rows)).unwrap();
    assert!(lined.contains("columns: 3, stroke: (x: none, y: 0.5pt),"));
    assert_eq!(blocks(&lined)[0].lines, Some(Lines::Rows));
    assert_eq!(
        cells(&lined, "e]", Cells::Lines(Lines::Theme)).unwrap().0,
        plain
    );

    // Columns whose cells are behind the brackets.
    let grid = "#grid(columns: (1fr, 1fr), gutter: 1em)[a][b]\n";
    let (after, _) = cells(grid, "a]", Cells::RowAfter).unwrap();
    let wanted = "#grid(columns: (1fr, 1fr), gutter: 1em, [a], [b],\n  [], [])\n";
    assert_eq!(after, wanted);
}

/// A list counts in its own way, and stays a list that can be written in.
#[test]
fn lists_count_in_their_own_way() {
    let numbers = |text: &str, item: &str, numbering: &str, first| {
        let edit = Edit::Numbers {
            field: place(text, item),
            numbering: numbering.to_owned(),
            first,
        };
        change(text, &edit).map(|it| with(text, &it))
    };
    let plain = "a\n\n+ one\n+ two\n  + in\n\nb\n";
    let lettered = "a\n\n#[\n#set enum(numbering: \"a)\")\n3. one\n+ two\n  + in\n]\n\nb\n";
    assert_eq!(numbers(plain, "two", "a)", 3).as_deref(), Ok(lettered));
    assert_eq!(numbers(lettered, "two", "1.", 1).as_deref(), Ok(plain));
    let inner = plain.replace("  + in", "  5. in");
    assert_eq!(numbers(plain, "in", "1.", 5), Ok(inner));
    assert_eq!(numbers("- a\n", "a", "a)", 1), Err(Refused::Nothing));

    let block = &blocks(lettered)[1];
    let first = |i: usize| block.fields[i].item.unwrap().first;
    assert_eq!(block.numbering.as_deref(), Some("a)"));
    assert_eq!([first(0), first(1), first(2)], [Some(3), Some(3), Some(1)]);

    // Enter, Backspace and the other kinds work in it too.
    let done = |edit: &Edit| with(lettered, &change(lettered, edit).unwrap());
    let two = place(lettered, "two");
    let plain_run = |text: &str| Run {
        text: text.to_owned(),
        ..Run::default()
    };
    let parted = replace(
        two,
        vec![next(vec![plain_run("two")]), next(vec![plain_run("x")])],
    );
    assert_eq!(done(&parted), lettered.replace("+ two", "+ two\n+ x"));
    let back = done(&Edit::Back {
        field: place(lettered, "one"),
    });
    let wrapped = |list: &str| format!("#[\n#set enum(numbering: \"a)\")\n{list}\n]");
    assert_eq!(
        back,
        format!("a\n\none\n\n{}\n\nb\n", wrapped("+ two\n  + in"))
    );
    let dots = Edit::Turn {
        first: two,
        last: two,
        to: PartKind::Item {
            depth: 0,
            ordered: false,
        },
    };
    assert_eq!(done(&dots), "a\n\n- one\n- two\n  + in\n\nb\n");
    let text = format!("{}\n", wrapped("+ one\n+ "));
    let field = blocks(&text)[0].fields[1].start;
    let left = with(&text, &change(&text, &Edit::Back { field }).unwrap());
    assert_eq!(left, format!("{}\n", wrapped("+ one")));
}

/// What the buttons do to a text.
#[test]
fn a_heading_takes_its_section_along() {
    let text = "#let a = 1\n\n= A\nOne\n\n== B\nTwo\n\n$ x $\n\n= C\nThree\n";
    let place = |what: &str| {
        let at = text.find(what).unwrap();
        let block = blocks(text).into_iter().find(|it| it.end > at);
        block.unwrap().start
    };
    let carry = |what: &str, to: Option<&str>| {
        let edit = Edit::Carry {
            block: place(what),
            to: to.map(place),
        };
        change(text, &edit).map(|it| with(text, &it))
    };
    assert_eq!(
        carry("= C", Some("= A")).unwrap(),
        "#let a = 1\n\n= C\nThree\n\n= A\nOne\n\n== B\nTwo\n\n$ x $\n"
    );
    assert_eq!(
        carry("= A", None).unwrap(),
        "#let a = 1\n\n= C\nThree\n\n= A\nOne\n\n== B\nTwo\n\n$ x $\n"
    );
    assert_eq!(
        carry("== B", None).unwrap(),
        "#let a = 1\n\n= A\nOne\n\n= C\nThree\n\n== B\nTwo\n\n$ x $\n"
    );
    // A part that is no heading goes alone.
    assert_eq!(
        carry("$ x", Some("= A")).unwrap(),
        "#let a = 1\n\n$ x $\n\n= A\nOne\n\n== B\nTwo\n\n= C\nThree\n"
    );
    // It is there already, or the place is inside of it.
    assert_eq!(carry("= A", Some("= A")), Err(Refused::Nothing));
    assert_eq!(carry("= A", Some("Two")), Err(Refused::Nothing));
    assert_eq!(carry("= A", Some("= C")), Err(Refused::Nothing));
    // A rule holds for what comes after it.
    assert_eq!(carry("= A", Some("#let")), Err(Refused::Unsaid));
}

#[test]
fn a_page_reads_its_sources_from_another_file_too() {
    let file = "/data/sources.yml";
    let cite = |text: &str| {
        let edit = Edit::Cite { file: file.into() };
        change(text, &edit).map(|it| with(text, &it))
    };
    let own = "a\n\n#bibliography(\"/data/sources.yml\")\n";
    assert_eq!(cite("a\n").as_deref(), Ok(own));
    assert_eq!(cite(own), Err(Refused::Nothing));
    let two = "a\n\n#bibliography((\"b.bib\", \"/data/sources.yml\"), style: \"apa\")\n";
    let one = two.replace("(\"b.bib\", \"/data/sources.yml\")", "\"b.bib\"");
    assert_eq!(cite(&one).as_deref(), Ok(two));
    assert_eq!(bibliography(two), ["b.bib", file]);
    let unknown = "#let f = \"b.bib\"\n#bibliography(f)\n";
    assert_eq!(cite(unknown), Err(Refused::Unsaid));
}

#[test]
fn blocks_become_others() {
    let turn = |text: &str, first: &str, last: &str, to: PartKind| {
        let edit = Edit::Turn {
            first: place(text, first),
            last: place(text, last),
            to,
        };
        change(text, &edit).map(|it| with(text, &it))
    };
    let item = |ordered| PartKind::Item { depth: 0, ordered };
    let gold = || PartKind::Box("#ffbf1f".to_owned());
    let cases = [
        (
            "One\n\nTwo\n",
            "One",
            "One",
            PartKind::Heading(2),
            "== One\n\nTwo\n",
        ),
        (
            "= One <a>\n\nTwo\n",
            "One",
            "One",
            PartKind::Heading(3),
            "=== One <a>\n\nTwo\n",
        ),
        ("= One\nTwo\n", "One", "One", PartKind::Text, "One\n\nTwo\n"),
        (
            "One\nmore\n\nTwo\n",
            "One",
            "Two",
            item(false),
            "- One more\n- Two\n",
        ),
        (
            "- a\n- b\n  - c\n- d\n",
            "b",
            "b",
            item(true),
            "+ a\n+ b\n  - c\n+ d\n",
        ),
        (
            "- a\n- b\n- c\n",
            "b",
            "b",
            PartKind::Text,
            "- a\n\nb\n\n- c\n",
        ),
        (
            "- a\n- b\n",
            "a",
            "b",
            PartKind::Quote,
            "#quote(block: true)[a\n\nb]\n",
        ),
        (
            "#quote(block: true)[a\n\nb]\n",
            "a",
            "a",
            PartKind::Text,
            "a\n\nb\n",
        ),
        (
            "a\n\nb",
            "a",
            "a",
            gold(),
            "#block(fill: rgb(\"#ffbf1f33\"), inset: 1em, radius: 6pt)[a]\n\nb",
        ),
        (
            "#align(center)[a]\n",
            "a]",
            "a]",
            PartKind::Heading(1),
            "#align(center)[\n= a\n]\n",
        ),
        (
            "a \\] b\n",
            "a",
            "a",
            PartKind::Quote,
            "#quote(block: true)[a \\] b]\n",
        ),
    ];
    for (text, first, last, to, wanted) in cases {
        assert_eq!(
            turn(text, first, last, to.clone()).as_deref(),
            Ok(wanted),
            "{text:?} {to:?}"
        );
    }
    // What it says besides would be lost.
    let text = "#quote(block: true, attribution: [X])[a]";
    assert_eq!(turn(text, "a]", "a]", PartKind::Text), Err(Refused::Unsaid));

    let align = |text: &str, to: Option<&str>| {
        let block = &blocks(text)[0];
        let start = block.fields.first().map_or(block.start, |it| it.start);
        let to = to.map(str::to_owned);
        let edit = Edit::Align {
            first: start,
            last: start,
            to,
        };
        with(text, &change(text, &edit).unwrap())
    };
    for (text, to, wanted) in [
        ("One\ntwo\n", "center", "#align(center)[One\ntwo]\n"),
        ("= One\n", "right", "#align(right)[\n= One\n]\n"),
        ("One\n", "justify", "#par(justify: true)[One]\n"),
        (
            "#image(\"a.png\")\n",
            "center",
            "#align(center)[\n#image(\"a.png\")\n]\n",
        ),
    ] {
        assert_eq!(align(text, Some(to)), wanted);
        assert_eq!(align(wanted, None), text);
    }
    assert_eq!(
        align("#align(center)[One]", Some("right")),
        "#align(right)[One]"
    );

    let text = "#table(\n  columns: 2,\n  table.header([A], [B]),\n  [c], [d],\n)\n";
    let cells = |what, cell: &str| {
        let edit = Edit::Cells {
            field: place(text, cell),
            what,
        };
        change(text, &edit).map(|it| with(text, &it))
    };
    let table = |columns: usize, rows: &str| {
        Ok(format!(
            "#table(\n  columns: {columns},\n  table.header({rows},\n)\n"
        ))
    };
    assert_eq!(
        cells(Cells::RowAfter, "A]"),
        table(2, "[A], [B]),\n  [], [],\n  [c], [d]")
    );
    assert_eq!(
        cells(Cells::RowAfter, "d]"),
        table(2, "[A], [B]),\n  [c], [d],\n  [], []")
    );
    assert_eq!(
        cells(Cells::RowBefore, "d]"),
        table(2, "[A], [B]),\n  [], [],\n  [c], [d]")
    );
    assert_eq!(
        cells(Cells::RowRemove, "d]"),
        Ok("#table(\n  columns: 2,\n  table.header([A], [B]),\n)\n".into())
    );
    assert_eq!(cells(Cells::RowRemove, "A]"), Err(Refused::Nothing));
    assert_eq!(
        cells(Cells::ColumnAfter, "A]"),
        table(3, "[A], [], [B]),\n  [c], [], [d]")
    );
    assert_eq!(cells(Cells::ColumnRemove, "d]"), table(1, "[A]),\n  [c]"));

    let text = "= A\nOne\n\n$ x $\n";
    let last = blocks(text)[2].start;
    let up = change(
        text,
        &Edit::Move {
            block: last,
            up: true,
        },
    )
    .unwrap();
    assert_eq!(with(text, &up), "= A\n$ x $\n\nOne\n");
    let write = |new: &str| {
        change(
            text,
            &Edit::Write {
                block: last,
                text: new.into(),
            },
        )
    };
    assert_eq!(with(text, &write("$ y $").unwrap()), "= A\nOne\n\n$ y $\n");
    assert_eq!(write("$ y"), Err(Refused::Unsaid));
}
