//! Small changes to a page's source, for the admin panel. They touch only the
//! bytes they are about: the rest stays as its author wrote it.

use std::ops::Range;

use typst_syntax::{LinkedNode, Source, SyntaxKind, ast};

use crate::diag::{self, SourceLocation};
use crate::field;

/// `value` as a string in Typst, with its quotes.
pub fn string_literal(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// `text` with its frontmatter field `name` set to `code`, a value in Typst.
/// A page without frontmatter gets one. `None` if its frontmatter is not a
/// dictionary written there (`#metadata(variable)`).
pub fn set_frontmatter(text: &str, name: &str, code: &str) -> Option<String> {
    let source = Source::detached(text);
    let Some(call) = field::frontmatter_call(&LinkedNode::new(source.root())) else {
        return Some(format!(
            "#metadata((\n  {name}: {code},\n))<frontmatter>\n\n{text}"
        ));
    };
    let dict = field::dictionary(&call)?;
    if let Some((_, entry)) = field::entry(&dict, name) {
        let value = field::values(&entry).last()?;
        return Some(replaced(text, value.range(), code));
    }
    let children: Vec<LinkedNode<'_>> = dict.children().collect();
    let Some(last) = children.iter().rposition(field::is_value) else {
        return Some(replaced(text, dict.range(), &format!("({name}: {code})")));
    };
    // The comma after the last entry and a comment beside it stay with it.
    let end = children[last].range().end;
    let mut after = end;
    let mut comma = false;
    for child in &children[last + 1..] {
        match child.kind() {
            SyntaxKind::Comma => comma = true,
            SyntaxKind::LineComment | SyntaxKind::BlockComment => {}
            SyntaxKind::Space if !child.leaf_text().contains('\n') => continue,
            _ => break,
        }
        after = child.range().end;
    }
    let kept = &text[end..after];
    let comma = if comma { "" } else { "," };
    // On a line of its own if the last entry is, with its indentation.
    let indent = children[..last].last().and_then(|space| {
        let space = space.leaf_text();
        space.rfind('\n').map(|at| space[at..].to_owned())
    });
    let added = match indent {
        Some(indent) => format!("{comma}{kept}{indent}{name}: {code},"),
        None => format!("{comma}{kept} {name}: {code}"),
    };
    Some(replaced(text, end..after, &added))
}

/// `text` without its frontmatter field `name`, with the comment beside it;
/// as it is if the field is not written there.
pub fn remove_frontmatter(text: &str, name: &str) -> String {
    let source = Source::detached(text);
    let found = field::frontmatter_call(&LinkedNode::new(source.root()))
        .and_then(|call| field::dictionary(&call))
        .and_then(|dict| Some((field::entry(&dict, name)?.1, dict)));
    let Some((entry, dict)) = found else {
        return text.to_owned();
    };
    if field::values(&dict).count() == 1 {
        return replaced(text, dict.range(), "(:)");
    }
    let children: Vec<LinkedNode<'_>> = dict.children().collect();
    let at = children
        .iter()
        .position(|child| child.range() == entry.range())
        .unwrap_or_default();
    // Its comma, and what follows on its line.
    let mut end = entry.range().end;
    let mut comma = false;
    for child in &children[at + 1..] {
        match child.kind() {
            SyntaxKind::Comma if !comma => comma = true,
            SyntaxKind::LineComment | SyntaxKind::BlockComment => {}
            SyntaxKind::Space if !child.leaf_text().contains('\n') => {}
            _ => break,
        }
        end = child.range().end;
    }
    // A line of its own goes with it.
    let before = &text[..entry.range().start];
    let line = before.trim_end_matches([' ', '\t']);
    let start = match line.strip_suffix('\n') {
        Some(line) if text[end..].starts_with(['\n', '\r']) => line.trim_end_matches('\r').len(),
        _ => before.len(),
    };
    replaced(text, start..end, "")
}

/// The texts of the frontmatter field `name`: a string, or an array of
/// strings; none if it is not there. `None` if it is anything else.
pub fn frontmatter_strings(text: &str, name: &str) -> Option<Vec<String>> {
    let source = Source::detached(text);
    let Some(call) = field::frontmatter_call(&LinkedNode::new(source.root())) else {
        return Some(Vec::new());
    };
    let Some((_, entry)) = field::entry(&field::dictionary(&call)?, name) else {
        return Some(Vec::new());
    };
    let value = field::values(&entry).last()?;
    let string = |node: &LinkedNode<'_>| Some(node.cast::<ast::Str<'_>>()?.get().to_string());
    match value.kind() {
        SyntaxKind::Str => Some(vec![string(&value)?]),
        SyntaxKind::Array => field::values(&value).map(|item| string(&item)).collect(),
        // `("a")` is no array, but a string all the same.
        SyntaxKind::Parenthesized => Some(vec![string(&field::values(&value).next()?)?]),
        _ => None,
    }
}

/// Whether the frontmatter field `name` is written in a page.
pub fn has_frontmatter(text: &str, name: &str) -> bool {
    let source = Source::detached(text);
    field::frontmatter_call(&LinkedNode::new(source.root()))
        .and_then(|call| field::dictionary(&call))
        .is_some_and(|dict| field::entry(&dict, name).is_some())
}

/// `values` as an array in Typst: `("a", "b")`, `("a",)`, `()`.
pub fn string_array(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| string_literal(value)).collect();
    match items.as_slice() {
        [one] => format!("({one},)"),
        items => format!("({})", items.join(", ")),
    }
}

/// Whether `name` can be written as the name of a frontmatter field.
pub fn is_field_name(name: &str) -> bool {
    typst_syntax::is_ident(name)
}

/// `text` with every string for which `new` has another in its place, and how
/// many those are. The frontmatter fields `except` are left alone.
pub fn rewrite_strings(
    text: &str,
    except: &[&str],
    new: impl Fn(&str) -> Option<String>,
) -> (String, usize) {
    let source = Source::detached(text);
    let root = LinkedNode::new(source.root());
    let kept: Vec<Range<usize>> = field::frontmatter_call(&root)
        .and_then(|call| field::dictionary(&call))
        .map(|dict| {
            let entries = except.iter().filter_map(|name| field::entry(&dict, name));
            entries.map(|(_, entry)| entry.range()).collect()
        })
        .unwrap_or_default();
    let mut found = Vec::new();
    each_string(&root, &mut |range, value| {
        if !kept.iter().any(|kept| kept.contains(&range.start))
            && let Some(new) = new(value)
        {
            found.push((range, new));
        }
    });
    let mut out = text.to_owned();
    for (range, new) in found.iter().rev() {
        out.replace_range(range.clone(), &string_literal(new));
    }
    (out, found.len())
}

/// The file of the image that the call at `line` and `column` shows, as it is
/// written there; `None` if it is not (`image(path)`).
pub fn image_path(text: &str, line: usize, column: usize) -> Option<String> {
    let source = Source::detached(text);
    let at = source.lines().line_column_to_byte(line - 1, column - 1)?;
    calls(&LinkedNode::new(source.root()))
        .into_iter()
        .find(|call| call.range().start == at)
        .and_then(|call| Some(first_string(&call)?.1))
}

/// What the call of `image` a string is written in says for screen readers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageAlt {
    Missing,
    Text(String),
    /// Something that is only known when it runs.
    Computed,
}

/// A string of a source, and where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenString {
    pub value: String,
    pub line: usize,
    pub column: usize,
    /// If it is the file of a call of `image`; the place is the call's then.
    pub image: Option<ImageAlt>,
}

/// Every string of `text`, in order.
pub fn written_strings(text: &str) -> Vec<WrittenString> {
    let source = Source::detached(text);
    let root = LinkedNode::new(source.root());
    let mut images = Vec::new();
    for call in calls(&root) {
        let is_image = call
            .cast::<ast::FuncCall<'_>>()
            .is_some_and(|call| match call.callee() {
                ast::Expr::Ident(name) => name.get() == "image",
                ast::Expr::FieldAccess(access) => access.field().get() == "image",
                _ => false,
            });
        if is_image && let Some((name, _)) = first_string(&call) {
            images.push((name.range(), call.range(), alt_of(&call)));
        }
    }
    let mut found = Vec::new();
    each_string(&root, &mut |range, value| {
        let image = images.iter().find(|(name, ..)| *name == range);
        let at = image.map_or(range.start, |(_, call, _)| call.start);
        if let Some((line, column)) = source.lines().byte_to_line_column(at) {
            found.push(WrittenString {
                value: value.to_owned(),
                line: line + 1,
                column: column + 1,
                image: image.map(|(.., alt)| alt.clone()),
            });
        }
    });
    found
}

fn alt_of(call: &LinkedNode<'_>) -> ImageAlt {
    let args = call.children().find(|node| node.kind() == SyntaxKind::Args);
    let Some((_, entry)) = args.and_then(|args| field::entry(&args, "alt")) else {
        return ImageAlt::Missing;
    };
    match field::values(&entry).last() {
        Some(value) if value.kind() == SyntaxKind::None => ImageAlt::Missing,
        Some(value) => value
            .cast::<ast::Str<'_>>()
            .map_or(ImageAlt::Computed, |text| {
                ImageAlt::Text(text.get().to_string())
            }),
        None => ImageAlt::Computed,
    }
}

/// `text` with `alt` as the alternative text of the image `path`: of the call
/// closest to `line` and `column` among those that have `was` now, or none.
/// `None` if there is no such call.
pub fn set_image_alt(
    text: &str,
    path: &str,
    (line, column): (usize, usize),
    was: Option<&str>,
    alt: &str,
) -> Option<String> {
    let source = Source::detached(text);
    let lines = source.lines();
    let at = lines
        .line_column_to_byte(line.saturating_sub(1), column.saturating_sub(1))
        .unwrap_or(text.len());
    let (call, name) = calls(&LinkedNode::new(source.root()))
        .into_iter()
        .filter_map(|call| {
            let (name, written) = first_string(&call)?;
            let now = alt_of(&call);
            let is_it = match (was, &now) {
                (None, ImageAlt::Missing) => true,
                (Some(was), ImageAlt::Text(now)) => was == now,
                _ => false,
            };
            (written == path && is_it).then_some((call, name))
        })
        .min_by_key(|(call, _)| call.range().start.abs_diff(at))?;
    let alt = string_literal(alt);
    // `alt: none` is as good as nothing.
    let args = call
        .children()
        .find(|node| node.kind() == SyntaxKind::Args)?;
    match field::entry(&args, "alt") {
        Some((_, entry)) => {
            let value = field::values(&entry).last()?;
            Some(replaced(text, value.range(), &alt))
        }
        None => {
            let end = name.range().end;
            Some(replaced(text, end..end, &format!(", alt: {alt}")))
        }
    }
}

/// Where the strings that are one of `values` are written in `text`, the
/// source `file`.
pub fn string_locations(file: &str, text: &str, values: &[&str]) -> Vec<SourceLocation> {
    let source = Source::detached(text);
    strings(&LinkedNode::new(source.root()), values)
        .into_iter()
        .filter_map(|range| diag::location(&source, range, file.to_owned()))
        .collect()
}

/// `text` with the strings that are one of `values` replaced by `new`; `None`
/// if there are none.
pub fn replace_strings(text: &str, values: &[&str], new: &str) -> Option<String> {
    let source = Source::detached(text);
    let found = strings(&LinkedNode::new(source.root()), values);
    let new = string_literal(new);
    (!found.is_empty()).then(|| {
        let mut out = text.to_owned();
        for range in found.into_iter().rev() {
            out.replace_range(range, &new);
        }
        out
    })
}

fn replaced(text: &str, range: Range<usize>, new: &str) -> String {
    format!("{}{new}{}", &text[..range.start], &text[range.end..])
}

/// The function calls in the order they are written, outer ones first.
fn calls<'a>(node: &LinkedNode<'a>) -> Vec<LinkedNode<'a>> {
    let mut found = Vec::new();
    if node.kind() == SyntaxKind::FuncCall {
        found.push(node.clone());
    }
    for child in node.children() {
        found.extend(calls(&child));
    }
    found
}

/// The first argument of `call` if it is a string, and its value.
fn first_string<'a>(call: &LinkedNode<'a>) -> Option<(LinkedNode<'a>, String)> {
    let args = call
        .children()
        .find(|node| node.kind() == SyntaxKind::Args)?;
    let first = field::values(&args).next()?;
    let value = first.cast::<ast::Str<'_>>()?.get().to_string();
    Some((first, value))
}

/// The places of the strings that are one of `values`.
fn strings(node: &LinkedNode<'_>, values: &[&str]) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    each_string(node, &mut |range, value| {
        if values.contains(&value) {
            found.push(range);
        }
    });
    found
}

/// Calls `f` with the place and the value of every string, in order.
fn each_string(node: &LinkedNode<'_>, f: &mut dyn FnMut(Range<usize>, &str)) {
    if let Some(string) = node.cast::<ast::Str<'_>>() {
        return f(node.range(), &string.get());
    }
    for child in node.children() {
        each_string(&child, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_gets_another_value() {
        let set = |text: &str| set_frontmatter(text, "summary", "\"S\"").unwrap();
        assert_eq!(
            set("#metadata((title: \"A\", summary: \"old\"))<frontmatter>\nText"),
            "#metadata((title: \"A\", summary: \"S\"))<frontmatter>\nText"
        );
        assert_eq!(
            set("#metadata((\n  summary: [*a*, b], // note\n  title: \"A\"\n))<frontmatter>"),
            "#metadata((\n  summary: \"S\", // note\n  title: \"A\"\n))<frontmatter>"
        );
    }

    #[test]
    fn a_missing_field_is_added() {
        let set = |text: &str| set_frontmatter(text, "summary", "\"S\"").unwrap();
        for (before, after) in [
            ("((title: \"A\"))", "((title: \"A\", summary: \"S\"))"),
            ("((title: \"A\", ))", "((title: \"A\", summary: \"S\" ))"),
            ("((:))", "((summary: \"S\"))"),
            (
                "((\n  title: \"A\",\n  draft: true,\n))",
                "((\n  title: \"A\",\n  draft: true,\n  summary: \"S\",\n))",
            ),
            (
                "((\n    title: \"A\" // no comma\n))",
                "((\n    title: \"A\", // no comma\n    summary: \"S\",\n))",
            ),
            (
                "((\n  title: \"A\", // a title\n  // the end\n))",
                "((\n  title: \"A\", // a title\n  summary: \"S\",\n  // the end\n))",
            ),
            (
                "((..base, title: \"A\",\n   draft: true))",
                "((..base, title: \"A\",\n   draft: true,\n   summary: \"S\",))",
            ),
        ] {
            let page = |call: &str| format!("Önce\n#metadata{call}<frontmatter>\nSonra");
            assert_eq!(set(&page(before)), page(after));
        }
        // Without a frontmatter.
        assert_eq!(
            set("= Hi\n"),
            "#metadata((\n  summary: \"S\",\n))<frontmatter>\n\n= Hi\n"
        );
    }

    #[test]
    fn a_frontmatter_from_elsewhere_is_left_alone() {
        let text = "#let f = (title: 1)\n#metadata(f)<frontmatter>";
        assert_eq!(set_frontmatter(text, "summary", "1"), None);
    }

    #[test]
    fn images_get_an_alternative_text() {
        let text = "#image(\"a.png\")\n#figure(image(\"a.png\", width: 50%), caption: [A])\n\
                    #image(\"b.png\", alt: none)\n#let photo(path) = image(path)\n#photo(\"c.png\")";
        assert_eq!(image_path(text, 1, 2).as_deref(), Some("a.png"));
        assert_eq!(image_path(text, 2, 9).as_deref(), Some("a.png"));
        assert_eq!(image_path(text, 4, 20), None);
        let set = |path, at| set_image_alt(text, path, at, None, "Bir \"kedi\"");
        let line =
            |text: Option<String>, n: usize| text.unwrap().lines().nth(n - 1).unwrap().to_owned();
        assert_eq!(
            line(set("a.png", (1, 2)), 1),
            r#"#image("a.png", alt: "Bir \"kedi\"")"#
        );
        // The file changed a little since: the closest call is meant.
        assert_eq!(
            line(set("a.png", (2, 3)), 2),
            r#"#figure(image("a.png", alt: "Bir \"kedi\"", width: 50%), caption: [A])"#
        );
        assert_eq!(
            line(set("b.png", (3, 2)), 3),
            r#"#image("b.png", alt: "Bir \"kedi\"")"#
        );
        assert_eq!(set("d.png", (1, 2)), None);
        // One that has a text gets another only if that is the text.
        let text = "#image(\"a.png\", alt: \"A\") #image(\"a.png\", alt: x)";
        let again = |was| set_image_alt(text, "a.png", (1, 2), was, "B");
        assert_eq!(again(None), None);
        assert_eq!(again(Some("C")), None);
        assert_eq!(
            again(Some("A")).as_deref(),
            Some("#image(\"a.png\", alt: \"B\") #image(\"a.png\", alt: x)")
        );
    }

    #[test]
    fn strings_are_found_and_replaced() {
        let text = "#link(\"/eski/\")[a] #let x = \"/eski/\"\n\"/eski/\" #link(\"/eski/b/\")[b]";
        let at = string_locations("a.typ", text, &["/eski/"]);
        let places: Vec<(usize, usize, usize)> = at
            .iter()
            .map(|at| (at.line, at.column, at.length))
            .collect();
        assert_eq!(places, [(1, 7, 8), (1, 29, 8)]);
        assert_eq!(
            replace_strings(text, &["/eski/", "/eski/b/"], "/yeni/").unwrap(),
            "#link(\"/yeni/\")[a] #let x = \"/yeni/\"\n\"/eski/\" #link(\"/yeni/\")[b]"
        );
        assert_eq!(replace_strings(text, &["/x/"], "/y/"), None);
    }

    #[test]
    fn a_field_is_removed() {
        let page = |dict: &str| format!("Önce\n#metadata({dict})<frontmatter>\nSonra");
        for (before, after) in [
            ("(title: \"A\", slug: \"s\")", "(title: \"A\", )"),
            ("(slug: \"s\", title: \"A\")", "(title: \"A\")"),
            ("(slug: \"s\")", "(:)"),
            ("(title: \"A\")", "(title: \"A\")"),
            (
                "(\n  title: \"A\",\n  slug: \"s\", // old\n  draft: true,\n)",
                "(\n  title: \"A\",\n  draft: true,\n)",
            ),
            (
                "(\n  title: \"A\",\n  slug: \"s\"\n)",
                "(\n  title: \"A\",\n)",
            ),
        ] {
            assert_eq!(remove_frontmatter(&page(before), "slug"), page(after));
        }
        assert_eq!(remove_frontmatter("Text", "slug"), "Text");
    }

    #[test]
    fn a_list_of_texts_is_read_and_written() {
        let read = |value: &str| {
            let text = format!("#metadata((title: \"A\", tags: {value}))<frontmatter>");
            frontmatter_strings(&text, "tags")
        };
        let texts = |texts: &[&str]| Some(texts.iter().map(|&it| it.to_owned()).collect());
        assert_eq!(read("\"a\""), texts(&["a"]));
        assert_eq!(read("(\"a\")"), texts(&["a"]));
        assert_eq!(read("(\"a\", \"b \\\"c\\\"\",)"), texts(&["a", "b \"c\""]));
        assert_eq!(read("()"), texts(&[]));
        assert_eq!(read("(\"a\", x)"), None);
        assert_eq!(read("tags"), None);
        assert_eq!(frontmatter_strings("Text", "tags"), texts(&[]));
        assert_eq!(string_array(&[]), "()");
        assert_eq!(string_array(&["a".into()]), "(\"a\",)");
        assert_eq!(string_array(&["a".into(), "b".into()]), "(\"a\", \"b\")");
    }

    #[test]
    fn strings_are_rewritten_outside_some_fields() {
        let text = "#metadata((aliases: (\"/a/\",), next: \"/a/\"))<frontmatter>\n\
                    #link(\"/a/\")[a] `\"/a/\"` #link(\"/b/\")[b]";
        let new = |value: &str| (value == "/a/").then(|| "/c/".to_owned());
        assert_eq!(
            rewrite_strings(text, &["aliases"], new),
            (
                "#metadata((aliases: (\"/a/\",), next: \"/c/\"))<frontmatter>\n\
                 #link(\"/c/\")[a] `\"/a/\"` #link(\"/b/\")[b]"
                    .to_owned(),
                2
            )
        );
    }
}
