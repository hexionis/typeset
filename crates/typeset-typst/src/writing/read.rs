//! Reading a page's text: blocks, fields and runs. Places are bytes here.

use std::ops::Range;

use typst_syntax::ast;
use typst_syntax::{LinkedNode, SyntaxKind, parse};

use super::runs::{BREAK, Marks, Run, is_space, tidy};
use super::{Block, BlockKind, Field, Item};

/// Commands that stay among the words around them.
const INLINE: &[&str] = &[
    "box",
    "cite",
    "emph",
    "footnote",
    "h",
    "highlight",
    "link",
    "lower",
    "overline",
    "ref",
    "smallcaps",
    "smartquote",
    "strike",
    "strong",
    "sub",
    "super",
    "text",
    "underline",
    "upper",
];

/// Commands that end the paragraph they are in.
const BLOCKS: &[&str] = &[
    "align",
    "bibliography",
    "block",
    "colbreak",
    "columns",
    "divider",
    "enum",
    "figure",
    "grid",
    "heading",
    "image",
    "list",
    "outline",
    "pad",
    "pagebreak",
    "par",
    "quote",
    "stack",
    "table",
    "terms",
    "title",
    "v",
];

pub(super) fn blocks(text: &str) -> Vec<Block> {
    let root = parse(text);
    let mut reader = Reader {
        text,
        blocks: Vec::new(),
        words: Vec::new(),
        is_apart: true,
    };
    reader.read(&LinkedNode::new(&root));
    reader.blocks
}

/// The parts of a field's own text that can be kept or replaced each on its
/// own, and what they say: words, the spaces between them, commands. `None`
/// if it is no such text.
pub(super) fn pieces(text: &str) -> Option<Vec<(Range<usize>, Vec<Run>)>> {
    let root = parse(text);
    let reader = Reader {
        text,
        blocks: Vec::new(),
        words: Vec::new(),
        is_apart: true,
    };
    let nodes = nodes(&LinkedNode::new(&root));
    let mut pieces = Vec::new();
    for unit in units(&nodes) {
        let start = nodes[unit.first].range().start;
        let end = nodes[unit.last].range().end;
        if unit.kind != SyntaxKind::Text {
            let mut runs = Vec::new();
            reader.runs(&nodes[unit.first..=unit.last], &Marks::default(), &mut runs)?;
            pieces.push((start..end, runs));
            continue;
        }
        let mut at = start;
        while let Some(first) = text[at..end].chars().next() {
            let kind = is_space(first);
            let size = text[at..end].find(|c| is_space(c) != kind);
            let next = size.map_or(end, |size| at + size);
            let run = Run::text(&text[at..next], &Marks::default());
            pieces.push((at..next, vec![run]));
            at = next;
        }
    }
    Some(pieces)
}

struct Reader<'a> {
    text: &'a str,
    blocks: Vec<Block>,
    /// What may become a paragraph.
    words: Vec<LinkedNode<'a>>,
    /// Whether an empty line, or nothing, is before the next node.
    is_apart: bool,
}

impl<'a> Reader<'a> {
    fn read(&mut self, root: &LinkedNode<'a>) {
        for node in root.children() {
            match node.kind() {
                SyntaxKind::Parbreak => {
                    self.end_words();
                    self.is_apart = true;
                    continue;
                }
                SyntaxKind::Heading => {
                    self.end_words();
                    self.heading(&node);
                }
                SyntaxKind::ListItem | SyntaxKind::EnumItem => {
                    self.end_words();
                    self.item(&node);
                }
                SyntaxKind::TermItem => {
                    self.end_words();
                    self.term(&node);
                }
                SyntaxKind::Label if self.words.iter().all(is_blank) && !self.is_apart => {
                    // It names the block before it.
                    self.words.clear();
                    if let Some(block) = self.blocks.last_mut() {
                        block.end = node.range().end;
                    }
                }
                _ => {
                    self.words.push(node);
                    continue;
                }
            }
            self.is_apart = false;
        }
        self.end_words();
    }

    fn push(&mut self, kind: BlockKind, range: Range<usize>, fields: Vec<Field>) {
        self.blocks.push(Block {
            kind,
            start: range.start,
            end: range.end,
            level: None,
            name: None,
            fields,
        });
    }

    fn heading(&mut self, node: &LinkedNode<'a>) {
        let body = child(node, SyntaxKind::Markup);
        let field =
            body.and_then(|body| Some(vec![self.field(&nodes(&body), body.range().start)?]));
        let level = node.cast::<ast::Heading<'_>>().map(|it| it.depth().get());
        self.push(BlockKind::Heading, node.range(), field.unwrap_or_default());
        self.blocks.last_mut().expect("just pushed").level = level;
    }

    /// Whether the last block goes on with an item: nothing but space is
    /// between them.
    fn goes_on(&self, kind: BlockKind, start: usize) -> bool {
        self.blocks.last().is_some_and(|last| {
            last.kind == kind && self.text[last.end..start].chars().all(is_space)
        })
    }

    fn item(&mut self, node: &LinkedNode<'a>) {
        let mut fields = Vec::new();
        let is_read = self.item_fields(node, 0, &mut fields).is_some();
        if !is_read {
            fields.clear();
        }
        let range = node.range();
        if self.goes_on(BlockKind::List, range.start) {
            let last = self.blocks.last_mut().expect("it goes on");
            last.end = range.end;
            last.fields.append(&mut fields);
        } else {
            self.push(BlockKind::List, range, fields);
        }
    }

    /// The texts of an item and of those in it. `None` if there is something
    /// else in it.
    fn item_fields(
        &self,
        node: &LinkedNode<'a>,
        depth: usize,
        fields: &mut Vec<Field>,
    ) -> Option<()> {
        let body = child(node, SyntaxKind::Markup)?;
        let mut item = Some(Item {
            start: node.range().start,
            depth,
            ordered: node.kind() == SyntaxKind::EnumItem,
        });
        let mut words = Vec::new();
        let mut end_words = |words: &mut Vec<LinkedNode<'a>>, fields: &mut Vec<Field>| {
            // An item without a text has a place for one.
            if item.is_some() || !words.iter().all(is_blank) {
                let mut field = self.field(words, body.range().start)?;
                field.item = item.take();
                fields.push(field);
            }
            words.clear();
            Some(())
        };
        for node in body.children() {
            match node.kind() {
                SyntaxKind::Parbreak => end_words(&mut words, fields)?,
                SyntaxKind::ListItem | SyntaxKind::EnumItem => {
                    end_words(&mut words, fields)?;
                    self.item_fields(&node, depth + 1, fields)?;
                }
                _ => words.push(node),
            }
        }
        end_words(&mut words, fields)
    }

    fn term(&mut self, node: &LinkedNode<'a>) {
        let mut fields = Vec::new();
        for body in node.children().filter(|it| it.kind() == SyntaxKind::Markup) {
            if let Some(field) = self.field(&nodes(&body), body.range().start) {
                fields.push(field);
            }
        }
        if fields.len() != 2 {
            fields.clear();
        }
        let range = node.range();
        if self.goes_on(BlockKind::Terms, range.start) {
            let last = self.blocks.last_mut().expect("it goes on");
            last.end = range.end;
            last.fields.append(&mut fields);
        } else {
            self.push(BlockKind::Terms, range, fields);
        }
    }

    /// Makes paragraphs and commands of what was between other blocks.
    fn end_words(&mut self) {
        let words = std::mem::take(&mut self.words);
        let units = units(&words);
        let is_alone = units.iter().filter(|unit| !unit.is_blank()).count() == 1;
        let mut from = None;
        for (i, unit) in units.iter().enumerate() {
            let Some(kind) = self.kind_alone(&units, i, is_alone) else {
                from = from.or(Some(unit.first));
                continue;
            };
            if let Some(from) = from.take() {
                self.paragraph(&words[from..unit.first]);
            }
            let range = words[unit.first].range().start..words[unit.last].range().end;
            if kind == BlockKind::Typst && unit.is_label() {
                // It names the block before it.
                if let Some(block) = self.blocks.last_mut() {
                    block.end = range.end;
                }
                continue;
            }
            let fields = if kind == BlockKind::Quote {
                self.body_fields(unit).unwrap_or_default()
            } else {
                Vec::new()
            };
            self.push(kind, range, fields);
            self.blocks.last_mut().expect("just pushed").name = unit.name.clone();
        }
        if let Some(from) = from {
            self.paragraph(&words[from..]);
        }
    }

    fn paragraph(&mut self, words: &[LinkedNode<'a>]) {
        let words = trimmed(words);
        let (Some(first), Some(last)) = (words.first(), words.last()) else {
            return;
        };
        let range = first.range().start..last.range().end;
        match self.field(words, range.start) {
            Some(field) => self.push(BlockKind::Text, range, vec![field]),
            None => self.push(BlockKind::Typst, range, Vec::new()),
        }
    }

    /// What the unit `i` is if it is no part of a paragraph.
    fn kind_alone(&self, units: &[Unit<'a>], i: usize, is_alone: bool) -> Option<BlockKind> {
        let unit = &units[i];
        // The line it is on has nothing else, unless it is a label.
        let is_line = |unit: Option<&Unit<'a>>| unit.is_none_or(|it| it.has_newline);
        let is_after_block = |i: usize| {
            i > 0 && {
                let before = units[..i].iter().rposition(|unit| !unit.is_blank());
                before.is_some_and(|before| self.kind_alone(units, before, is_alone).is_some())
            }
        };
        let after = units[i + 1..]
            .iter()
            .find(|it| !it.is_label() && it.kind != SyntaxKind::Space || it.has_newline);
        let has_line = is_line(i.checked_sub(1).map(|before| &units[before])) && is_line(after);
        match unit.kind {
            SyntaxKind::LetBinding
            | SyntaxKind::SetRule
            | SyntaxKind::ShowRule
            | SyntaxKind::ModuleImport => Some(BlockKind::Rule),
            SyntaxKind::ModuleInclude => Some(BlockKind::Typst),
            SyntaxKind::LineComment | SyntaxKind::BlockComment if has_line => {
                Some(BlockKind::Comment)
            }
            SyntaxKind::Equation if unit.is_block => Some(BlockKind::Math),
            SyntaxKind::Raw if unit.is_block => Some(BlockKind::Code),
            SyntaxKind::Label if is_after_block(i) => Some(BlockKind::Typst),
            SyntaxKind::Space | SyntaxKind::Label | SyntaxKind::Equation | SyntaxKind::Raw => None,
            _ if !unit.is_code => None,
            _ => match unit.name.as_deref() {
                Some("metadata") => Some(BlockKind::Rule),
                Some("quote") if unit.is_block => Some(BlockKind::Quote),
                Some("raw") if unit.is_block => Some(BlockKind::Typst),
                Some("quote" | "raw") => None,
                Some(name) if BLOCKS.contains(&name) => Some(BlockKind::Typst),
                Some(name) if INLINE.contains(&name) => None,
                _ if is_alone || (has_line && unit.is_call) => Some(BlockKind::Typst),
                _ => None,
            },
        }
    }

    /// The paragraphs in the only content a command has.
    fn body_fields(&self, unit: &Unit<'a>) -> Option<Vec<Field>> {
        let args = child(unit.call.as_ref()?, SyntaxKind::Args)?;
        let block = args
            .children()
            .rfind(|it| it.kind() == SyntaxKind::ContentBlock)?;
        let body = child(&block, SyntaxKind::Markup)?;
        let mut fields = Vec::new();
        let all = nodes(&body);
        for words in all.split(|it| it.kind() == SyntaxKind::Parbreak) {
            if !words.iter().all(is_blank) || all.is_empty() {
                fields.push(self.field(words, body.range().start)?);
            }
        }
        Some(fields)
    }

    /// The text that `words` are; `at` is where it goes if there are none.
    fn field(&self, words: &[LinkedNode<'a>], at: usize) -> Option<Field> {
        let words = trimmed(words);
        let mut runs = Vec::new();
        self.runs(words, &Marks::default(), &mut runs)?;
        let start = words.first().map_or(at, |it| it.range().start);
        Some(Field {
            start,
            end: words.last().map_or(start, |it| it.range().end),
            item: None,
            runs: tidy(&runs),
        })
    }

    /// `None` if there is something in it that cannot be among words.
    fn runs(&self, nodes: &[LinkedNode<'a>], marks: &Marks, runs: &mut Vec<Run>) -> Option<()> {
        for unit in &units(nodes) {
            let node = &nodes[unit.first];
            let range = node.range().start..nodes[unit.last].range().end;
            let source = &self.text[range.clone()];
            let atom = || Run::atom(source, (range.start, range.end), marks);
            let leaf = |c: char| Run::text(c, marks);
            runs.push(match unit.kind {
                SyntaxKind::Space | SyntaxKind::SmartQuote => Run::text(source, marks),
                SyntaxKind::Text => Run::text(source, marks),
                // A quotation mark that stays straight.
                SyntaxKind::Escape => match node.cast::<ast::Escape<'_>>()?.get() {
                    '"' | '\'' => atom(),
                    c if is_space(c) => atom(),
                    c => leaf(c),
                },
                SyntaxKind::Shorthand => leaf(node.cast::<ast::Shorthand<'_>>()?.get()),
                SyntaxKind::Linebreak => Run::atom(BREAK, (range.start, range.end), marks),
                SyntaxKind::Link => {
                    let mut marks = marks.clone();
                    if marks.link.replace(source.to_owned()).is_some() {
                        return None;
                    }
                    Run::text(source, &marks)
                }
                SyntaxKind::Strong if !marks.strong => {
                    let mut marks = marks.clone();
                    marks.strong = true;
                    self.runs(&inner(node)?, &marks, runs)?;
                    continue;
                }
                SyntaxKind::Emph if !marks.emph => {
                    let mut marks = marks.clone();
                    marks.emph = true;
                    self.runs(&inner(node)?, &marks, runs)?;
                    continue;
                }
                SyntaxKind::Raw if !unit.is_block => code(node, marks).unwrap_or_else(atom),
                SyntaxKind::Equation if !unit.is_block => atom(),
                SyntaxKind::Strong
                | SyntaxKind::Emph
                | SyntaxKind::Label
                | SyntaxKind::Ref
                | SyntaxKind::LineComment
                | SyntaxKind::BlockComment => atom(),
                _ if unit.is_code => {
                    if let Some(run) = unit.call.as_ref().and_then(|it| raw(it, marks)) {
                        runs.push(run);
                        continue;
                    }
                    if let Some((marks, body)) = unit.call.as_ref().and_then(|it| look(it, marks)) {
                        match body {
                            Some(body) => self.runs(&self::nodes(&body), &marks, runs)?,
                            None => {
                                let to = marks.link.clone()?;
                                let text = to.strip_prefix("mailto:").unwrap_or(&to);
                                let text = text.strip_prefix("tel:").unwrap_or(text);
                                runs.push(Run::text(text, &marks));
                            }
                        }
                        continue;
                    }
                    atom()
                }
                _ => return None,
            });
        }
        Some(())
    }
}

/// A node, or a `#` with what belongs to it.
struct Unit<'a> {
    first: usize,
    last: usize,
    kind: SyntaxKind,
    is_code: bool,
    /// A block of code or mathematics, a quotation of its own.
    is_block: bool,
    has_newline: bool,
    call: Option<LinkedNode<'a>>,
    is_call: bool,
    /// The function it calls.
    name: Option<String>,
}

impl Unit<'_> {
    fn is_blank(&self) -> bool {
        self.kind == SyntaxKind::Space
    }

    fn is_label(&self) -> bool {
        self.kind == SyntaxKind::Label && !self.is_code
    }
}

fn units<'a>(nodes: &[LinkedNode<'a>]) -> Vec<Unit<'a>> {
    let mut units = Vec::new();
    let mut i = 0;
    while let Some(node) = nodes.get(i) {
        let first = i;
        let is_code = node.kind() == SyntaxKind::Hash;
        let mut what = node;
        if is_code && let Some(next) = nodes.get(i + 1) {
            what = next;
            i += 1;
            if nodes
                .get(i + 1)
                .is_some_and(|it| it.kind() == SyntaxKind::Semicolon)
            {
                i += 1;
            }
        }
        let call = (is_code && what.kind() == SyntaxKind::FuncCall).then(|| what.clone());
        let name = call.as_ref().and_then(|call| {
            let callee = call.children().next()?;
            let is_name = matches!(callee.kind(), SyntaxKind::Ident | SyntaxKind::FieldAccess);
            is_name.then(|| callee.get().full_text().to_string())
        });
        let is_block = match what.kind() {
            SyntaxKind::Equation => what
                .cast::<ast::Equation<'_>>()
                .is_some_and(ast::Equation::block),
            SyntaxKind::Raw => what.cast::<ast::Raw<'_>>().is_some_and(ast::Raw::block),
            SyntaxKind::FuncCall if matches!(name.as_deref(), Some("quote" | "raw")) => {
                let args = what.cast::<ast::FuncCall<'_>>().map(ast::FuncCall::args);
                args.into_iter().flat_map(ast::Args::items).any(|arg| {
                    matches!(arg, ast::Arg::Named(named) if named.name().get() == "block"
                        && matches!(named.expr(), ast::Expr::Bool(on) if on.get()))
                })
            }
            _ => false,
        };
        units.push(Unit {
            first,
            last: i,
            kind: what.kind(),
            is_code,
            is_block,
            has_newline: node.kind() == SyntaxKind::Space
                && node.leaf_text().contains(['\n', '\r']),
            is_call: call.is_some(),
            call,
            name,
        });
        i += 1;
    }
    units
}

fn child<'a>(node: &LinkedNode<'a>, kind: SyntaxKind) -> Option<LinkedNode<'a>> {
    node.children().find(|it| it.kind() == kind)
}

fn nodes<'a>(node: &LinkedNode<'a>) -> Vec<LinkedNode<'a>> {
    node.children().collect()
}

/// What is between the marks of `*strong*` and `_emph_`.
fn inner<'a>(node: &LinkedNode<'a>) -> Option<Vec<LinkedNode<'a>>> {
    child(node, SyntaxKind::Markup).map(|body| nodes(&body))
}

fn is_blank(node: &LinkedNode<'_>) -> bool {
    node.kind() == SyntaxKind::Space
}

fn trimmed<'n, 'a>(mut nodes: &'n [LinkedNode<'a>]) -> &'n [LinkedNode<'a>] {
    while let [first, rest @ ..] = nodes
        && is_blank(first)
    {
        nodes = rest;
    }
    while let [rest @ .., last] = nodes
        && is_blank(last)
    {
        nodes = rest;
    }
    nodes
}

/// `` `code` `` of one line and no language.
fn code(node: &LinkedNode<'_>, marks: &Marks) -> Option<Run> {
    let raw = node.cast::<ast::Raw<'_>>()?;
    let mut lines = raw.lines();
    let (Some(line), None, None) = (lines.next(), lines.next(), raw.lang()) else {
        return None;
    };
    let text = line.get().as_str();
    let mut marks = marks.clone();
    (!text.is_empty() && !std::mem::replace(&mut marks.code, true)).then(|| Run::text(text, &marks))
}

/// `#raw("code")`, for letters that cannot be between backticks.
fn raw(call: &LinkedNode<'_>, marks: &Marks) -> Option<Run> {
    let call = call.cast::<ast::FuncCall<'_>>()?;
    let ast::Expr::Ident(name) = call.callee() else {
        return None;
    };
    let mut args = call.args().items();
    let (Some(ast::Arg::Pos(ast::Expr::Str(text))), None) = (args.next(), args.next()) else {
        return None;
    };
    let text = text.get();
    let mut marks = marks.clone();
    let is_line = !text.is_empty() && !text.contains(['\n', '\r']);
    (name.as_str() == "raw" && is_line && !std::mem::replace(&mut marks.code, true))
        .then(|| Run::text(text.as_str(), &marks))
}

/// The looks `call` gives to the letters in it, and those; none if it is a
/// link that shows its address. `None` if it does anything else.
fn look<'a>(call: &LinkedNode<'a>, marks: &Marks) -> Option<(Marks, Option<LinkedNode<'a>>)> {
    let func = call.cast::<ast::FuncCall<'_>>()?;
    let ast::Expr::Ident(name) = func.callee() else {
        return None;
    };
    let mut marks = marks.clone();
    let mut body = false;
    let mut named = Vec::new();
    let mut address = None;
    for arg in func.args().items() {
        match arg {
            ast::Arg::Pos(ast::Expr::ContentBlock(_)) if !body => body = true,
            ast::Arg::Pos(ast::Expr::Str(to)) if address.is_none() && !body => {
                address = Some(to.get().to_string());
            }
            ast::Arg::Pos(ast::Expr::Label(to)) if address.is_none() && !body => {
                address = Some(format!("<{}>", to.get()));
            }
            ast::Arg::Named(arg) => named.push((arg.name().get().as_str(), arg.expr())),
            _ => return None,
        }
    }
    let on = |mark: &mut bool| (!std::mem::replace(mark, true)).then_some(());
    match (name.as_str(), named.as_slice(), &address) {
        ("strong", [], None) => on(&mut marks.strong)?,
        ("emph", [], None) => on(&mut marks.emph)?,
        ("underline", [], None) => on(&mut marks.underline)?,
        ("overline", [], None) => on(&mut marks.overline)?,
        ("strike", [], None) => on(&mut marks.strike)?,
        ("smallcaps", [], None) => on(&mut marks.smallcaps)?,
        ("super", [], None) => on(&mut marks.sup)?,
        ("sub", [], None) => on(&mut marks.sub)?,
        ("highlight", fill, None) => {
            let fill = match fill {
                [] => String::new(),
                [("fill", fill)] => color(*fill)?,
                _ => return None,
            };
            if marks.highlight.replace(fill).is_some() {
                return None;
            }
        }
        ("text", [_, ..], None) => {
            for (name, value) in &named {
                let is_new = match *name {
                    "fill" => marks.color.replace(color(*value)?).is_none(),
                    "size" => marks.size.replace(em(*value)?).is_none(),
                    _ => false,
                };
                if !is_new {
                    return None;
                }
            }
        }
        ("link", [], Some(to)) => {
            if marks.link.replace(to.clone()).is_some() {
                return None;
            }
            if !body {
                return (!to.starts_with('<')).then_some((marks, None));
            }
        }
        _ => return None,
    }
    let args = child(call, SyntaxKind::Args)?;
    let block = child(&args, SyntaxKind::ContentBlock)?;
    Some((marks, Some(child(&block, SyntaxKind::Markup)?)))
}

/// `rgb("#rrggbb")`.
fn color(value: ast::Expr<'_>) -> Option<String> {
    let ast::Expr::FuncCall(call) = value else {
        return None;
    };
    let ast::Expr::Ident(name) = call.callee() else {
        return None;
    };
    let mut args = call.args().items();
    let (Some(ast::Arg::Pos(ast::Expr::Str(hex))), None) = (args.next(), args.next()) else {
        return None;
    };
    let hex = hex.get().to_ascii_lowercase();
    (name.as_str() == "rgb" && is_color(&hex)).then(|| hex.to_string())
}

pub(super) fn is_color(hex: &str) -> bool {
    hex.len() == 7
        && hex.starts_with('#')
        && hex[1..]
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn em(value: ast::Expr<'_>) -> Option<f64> {
    match value {
        ast::Expr::Numeric(number) => match number.get() {
            (size, ast::Unit::Em) => Some(size),
            _ => None,
        },
        _ => None,
    }
}
