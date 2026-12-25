//! Blocks that become others, stand elsewhere or are written anew.

use std::ops::Range;

use typst_syntax::parse;

use super::change::{Change, Page, PartKind, Refused, Said, Way, opening, said};
use super::numbers::counted;
use super::runs::{Marks, Run, tidy};
use super::write::write;
use super::{Block, BlockKind, Field, read};

/// A field that becomes something else.
struct Turned {
    /// Where its text starts now.
    start: usize,
    runs: Vec<Run>,
    /// The label of a heading.
    label: String,
}

/// What takes the place of the blocks: texts with what they say, and others
/// as they are.
enum Piece {
    Turned(Vec<Turned>),
    Kept(String),
    /// Items that stay, with a marker of the other kind.
    Marked(Range<usize>, Vec<usize>),
}

impl Page<'_> {
    pub(super) fn turn(&self, first: usize, last: usize, to: &PartKind) -> Result<Change, Refused> {
        let (a, b) = (self.field(first)?, self.field(last)?);
        if b < a {
            return Err(Refused::Nothing);
        }
        let mut pieces = Vec::new();
        for i in a.0..=b.0 {
            let block = &self.blocks[i];
            let from = if i == a.0 { a.1 } else { 0 };
            let end = if i == b.0 {
                b.1 + 1
            } else {
                block.fields.len()
            };
            self.pieces(block, from..end, to, &mut pieces)?;
        }
        let range = self.blocks[a.0].start..self.blocks[b.0].end;
        // An alignment stays with what it is around.
        let around = match self.blocks.get(a.0..=b.0) {
            Some([one]) if one.align.is_some() => one.inner.clone().filter(|_| {
                matches!(to, PartKind::Text | PartKind::Heading(_))
                    && !(one.align.as_deref() == Some("justify") && *to != PartKind::Text)
            }),
            _ => None,
        };

        let mut now = Vec::new();
        let mut wanted = Vec::new();
        for piece in &pieces {
            match piece {
                Piece::Turned(all) => {
                    for it in all {
                        if (first..=last).contains(&it.start) {
                            wanted.push(now.len());
                        }
                        now.push(Said::Runs(it.said(to)));
                    }
                }
                Piece::Kept(text) => now.extend(said(text, &read::blocks(text))),
                Piece::Marked(range, _) => {
                    let blocks = self.blocks[a.0..=b.0].iter();
                    let fields = blocks.flat_map(|it| &it.fields);
                    for field in
                        fields.filter(|it| range.contains(&it.start) || range.end == it.start)
                    {
                        if (first..=last).contains(&field.start) {
                            wanted.push(now.len());
                        }
                        now.push(Said::Runs(field.runs.clone()));
                    }
                }
            }
        }
        let from = self.count_before((a.0, 0));
        let count = self.count_before((b.0 + 1, 0)) - from;
        let gap = self.gap_after(b.0);
        let mut change = self.checked(from, count, &now, |way| {
            let mut text = String::new();
            let mut was_item = false;
            for piece in &pieces {
                let (new, is_item) = self.written(piece, to, way);
                if !text.is_empty() {
                    text.push_str(if is_item && was_item { "\n" } else { "\n\n" });
                }
                was_item = is_item;
                text.push_str(&new);
            }
            match &around {
                Some(inner) => {
                    text.insert_str(0, &self.text[range.start..inner.start]);
                    // A heading takes a line of its own.
                    if matches!(to, PartKind::Heading(_)) && text.contains("[=") {
                        text = text.replacen("[=", "[\n=", 1);
                    }
                    let rest = &self.text[inner.end..range.end];
                    if matches!(to, PartKind::Heading(_)) && !rest.starts_with('\n') {
                        text.push('\n');
                    }
                    text.push_str(rest);
                }
                None => text.push_str(gap),
            }
            (range.clone(), text)
        })?;
        let fields: Vec<usize> = wanted
            .iter()
            .filter_map(|i| change.fields.get(*i).copied())
            .collect();
        // It must be what was asked for.
        let after = read::blocks(&self.with(&change));
        let is_it = |start: &usize| {
            let block = after.iter().find_map(|block| {
                Some((block, block.fields.iter().find(|it| it.start == *start)?))
            });
            block.is_some_and(|(block, field)| is_now(block, field, to))
        };
        if !fields.iter().all(is_it) {
            return Err(Refused::Unsaid);
        }
        change.fields = fields;
        Ok(self.smallest(change))
    }

    fn pieces(
        &self,
        block: &Block,
        fields: Range<usize>,
        to: &PartKind,
        pieces: &mut Vec<Piece>,
    ) -> Result<(), Refused> {
        let turned = |field: &Field, label: &str| Turned {
            start: field.start,
            runs: field.runs.clone(),
            label: label.to_owned(),
        };
        let mut push = |new: Vec<Turned>| match pieces.last_mut() {
            Some(Piece::Turned(all)) => all.extend(new),
            _ => pieces.push(Piece::Turned(new)),
        };
        match block.kind {
            BlockKind::Text => push(block.fields.iter().map(|it| turned(it, "")).collect()),
            BlockKind::Heading => {
                let end = match (&block.align, &block.inner) {
                    (Some(_), Some(inner)) => inner.end,
                    _ => block.end,
                };
                let field = block.fields.first().ok_or(Refused::Unsaid)?;
                push(vec![turned(field, self.text[field.end..end].trim())]);
            }
            // What else the command says would be lost.
            BlockKind::Quote | BlockKind::Box if !block.is_simple => return Err(Refused::Unsaid),
            BlockKind::Quote | BlockKind::Box => {
                push(block.fields.iter().map(|it| turned(it, "")).collect());
            }
            BlockKind::List => {
                let all = &block.fields;
                let from = all[..=fields.start]
                    .iter()
                    .rposition(|it| it.item.is_some())
                    .ok_or(Refused::Unsaid)?;
                let to_end = all[fields.end..].iter().position(|it| it.item.is_some());
                let end = to_end.map_or(all.len(), |it| fields.end + it);
                if let PartKind::Item { ordered, .. } = to {
                    // Its whole list, and the lists in the same row of it.
                    let markers = list_of(all, from..end)
                        .filter(|it| it.ordered != *ordered)
                        .map(|it| it.start);
                    // Without numbers nothing says how they count.
                    let range = match &block.inner {
                        Some(list) if !ordered => list.clone(),
                        _ => block.start..block.end,
                    };
                    pieces.push(Piece::Marked(range, markers.collect()));
                    return Ok(());
                }
                let list = block.inner.clone().unwrap_or(block.start..block.end);
                let kept = |range: Range<usize>| {
                    let text = &self.text[range];
                    Piece::Kept(match &block.numbering {
                        Some(numbering) => counted(text, numbering),
                        None => text.to_owned(),
                    })
                };
                if let Some(item) = all[from].item
                    && item.start > list.start
                {
                    let before = self.text[..item.start].trim_end().len();
                    pieces.push(kept(list.start..before));
                }
                let new = all[from..end].iter().map(|it| turned(it, "")).collect();
                match pieces.last_mut() {
                    Some(Piece::Turned(all)) => all.extend::<Vec<_>>(new),
                    _ => pieces.push(Piece::Turned(new)),
                }
                if let Some(item) = all.get(end).and_then(|it| it.item) {
                    pieces.push(kept(item.start..list.end));
                }
            }
            _ if block.fields.is_empty() => {
                pieces.push(Piece::Kept(self.text[block.start..block.end].to_owned()));
            }
            _ => return Err(Refused::Nothing),
        }
        Ok(())
    }

    /// `piece` as Typst, and whether it is an item of a list.
    fn written(&self, piece: &Piece, to: &PartKind, way: Way) -> (String, bool) {
        let all = match piece {
            Piece::Kept(text) => return (text.clone(), false),
            Piece::Marked(range, markers) => {
                let mut text = String::new();
                let mut at = range.start;
                for marker in markers {
                    text.push_str(&self.text[at..*marker]);
                    let rest = &self.text[*marker..];
                    let size = rest
                        .find(|c: char| !c.is_ascii_digit())
                        .filter(|size| *size > 0)
                        .map_or(1, |size| size + 1);
                    text.push(if rest.starts_with('-') { '+' } else { '-' });
                    at = marker + size;
                }
                text.push_str(&self.text[at..range.end]);
                return (text, true);
            }
            Piece::Turned(all) => all,
        };
        let is_strict = way == Way::Strict;
        let one = |it: &Turned| write(&it.said(to), is_strict);
        match to {
            PartKind::Heading(level) => {
                let signs = "=".repeat(usize::from(*level.clamp(&1, &6)));
                let lines = all.iter().map(|it| {
                    let line = format!("{signs} {}", one(it));
                    if it.label.is_empty() {
                        line
                    } else {
                        format!("{line} {}", it.label)
                    }
                });
                (lines.collect::<Vec<_>>().join("\n\n"), false)
            }
            PartKind::Item { ordered, .. } => {
                let marker = if *ordered { '+' } else { '-' };
                let lines = all.iter().map(|it| format!("{marker} {}", one(it)));
                (lines.collect::<Vec<_>>().join("\n"), true)
            }
            _ => {
                let mut text = opening(to).unwrap_or_default();
                let is_in = !text.is_empty();
                text.push_str(&all.iter().map(one).collect::<Vec<_>>().join("\n\n"));
                if is_in {
                    text.push(']');
                }
                (text, false)
            }
        }
    }

    pub(super) fn align(
        &self,
        first: usize,
        last: usize,
        to: Option<&str>,
    ) -> Result<Change, Refused> {
        let block_at = |start: usize| self.blocks.iter().position(|it| it.start == start);
        let find = |start: usize| match self.field(start) {
            Ok((block, _)) => Ok(block),
            Err(err) => block_at(start).ok_or(err),
        };
        let (a, b) = (find(first)?, find(last)?);
        let around = match to {
            None => None,
            Some("justify") => Some("#par(justify: true)["),
            Some("center") => Some("#align(center)["),
            Some("right") => Some("#align(right)["),
            Some(_) => return Err(Refused::Unsaid),
        };
        let can = |block: &Block| match block.kind {
            BlockKind::Text => true,
            BlockKind::Heading | BlockKind::Math => to != Some("justify"),
            BlockKind::Typst => {
                to != Some("justify")
                    && (block.align.is_some()
                        || matches!(
                            block.name.as_deref(),
                            Some(
                                "circle"
                                    | "figure"
                                    | "image"
                                    | "line"
                                    | "polygon"
                                    | "rect"
                                    | "rotate"
                                    | "stack"
                            )
                        ))
            }
            _ => false,
        };
        let blocks = self.blocks.get(a..=b).ok_or(Refused::Nothing)?;
        if !blocks.iter().any(can) {
            return Err(Refused::Nothing);
        }
        let range = blocks[0].start..self.blocks[b].end;
        let inner = |block: &Block| match (&block.align, &block.inner) {
            (Some(_), Some(inner)) => self.text[inner.clone()].trim(),
            _ => &self.text[block.start..block.end],
        };
        let mut now = Vec::new();
        let mut fields = Vec::new();
        let from = self.count_before((a, 0));
        let made = |block: &Block, way: Way| {
            let text = &self.text[block.start..block.end];
            if !can(block) {
                return text.to_owned();
            }
            let plain = match block.kind {
                BlockKind::Text if way != Way::Kept => {
                    let one = |it: &Field| write(&it.runs, way == Way::Strict);
                    block
                        .fields
                        .iter()
                        .map(one)
                        .collect::<Vec<_>>()
                        .join("\n\n")
                }
                _ => inner(block).to_owned(),
            };
            match around {
                None => plain,
                Some(start) if block.kind == BlockKind::Text => format!("{start}{plain}]"),
                Some(start) => format!("{start}\n{plain}\n]"),
            }
        };
        for block in blocks {
            if !block.fields.is_empty() {
                for field in &block.fields {
                    if (first..=last).contains(&field.start) {
                        fields.push(now.len());
                    }
                    now.push(Said::Runs(field.runs.clone()));
                }
            } else {
                if (first..=last).contains(&block.start) {
                    fields.push(now.len());
                }
                now.extend(match can(block) {
                    true => vec![Said::Typst(made(block, Way::Kept).replace("\r\n", "\n"))],
                    false => said(self.text, std::slice::from_ref(block)),
                });
            }
        }
        let mut change = self.checked(from, now.len(), &now, |way| {
            let mut text = String::new();
            for (i, block) in blocks.iter().enumerate() {
                if i > 0 {
                    let gap = &self.text[blocks[i - 1].end..block.start];
                    text.push_str(if way == Way::Kept { gap } else { "\n\n" });
                }
                text.push_str(&made(block, way));
            }
            (range.clone(), text)
        })?;
        change.fields = fields
            .iter()
            .filter_map(|i| change.fields.get(*i).copied())
            .collect();
        Ok(self.smallest(change))
    }

    /// The block at `start` and the one beside it change places.
    pub(super) fn swap(&self, start: usize, is_up: bool) -> Result<Change, Refused> {
        let index = self.blocks.iter().position(|it| it.start == start);
        let index = index.ok_or(Refused::Stale)?;
        let other = if is_up {
            index.checked_sub(1)
        } else {
            Some(index + 1)
        };
        let other = other.filter(|it| *it < self.blocks.len());
        let other = other.ok_or(Refused::Nothing)?;
        let middle = index.max(other);
        // Rules hold for what comes after them.
        let pair = &self.blocks[middle - 1..=middle];
        if pair.iter().any(|it| it.kind == BlockKind::Rule) {
            return Err(Refused::Nothing);
        }
        self.exchange(middle - 1..middle + 1, middle, !is_up)
    }

    /// The block at `start` goes before the one at `to`, or to the end; with
    /// a heading everything up to the next one that is not below it.
    pub(super) fn carry(&self, start: usize, to: Option<usize>) -> Result<Change, Refused> {
        let index = |start: usize| self.blocks.iter().position(|it| it.start == start);
        let first = index(start).ok_or(Refused::Stale)?;
        let to = match to {
            Some(to) => index(to).ok_or(Refused::Stale)?,
            None => self.blocks.len(),
        };
        let end = match self.blocks[first].level {
            Some(level) => {
                let rest = &self.blocks[first + 1..];
                let next = rest
                    .iter()
                    .position(|it| it.level.is_some_and(|it| it <= level));
                next.map_or(self.blocks.len(), |next| first + 1 + next)
            }
            None => first + 1,
        };
        if (first..=end).contains(&to) {
            return Err(Refused::Nothing);
        }
        let (range, middle) = if to < first {
            (to..end, first)
        } else {
            (first..to, end)
        };
        // Rules hold for what comes after them.
        if self.blocks[range.clone()]
            .iter()
            .any(|it| it.kind == BlockKind::Rule)
        {
            return Err(Refused::Unsaid);
        }
        self.exchange(range, middle, to > first)
    }

    /// The blocks of `range` before `middle` and those from it on change
    /// places. The change is about the first ones, or the others.
    fn exchange(
        &self,
        range: Range<usize>,
        middle: usize,
        of_first: bool,
    ) -> Result<Change, Refused> {
        let first = &self.blocks[range.start..middle];
        let second = &self.blocks[middle..range.end];
        let size = |blocks: &[Block]| blocks.iter().map(|it| it.fields.len().max(1)).sum();
        let size: usize = size(second);
        let mut now = said(self.text, second);
        now.extend(said(self.text, first));
        let from = self.count_before((range.start, 0));
        let start = first[0].start;
        let end = second[second.len() - 1].end;
        let gap = first[first.len() - 1].end..second[0].start;
        let mut change = self.checked(from, now.len(), &now, |way| {
            let texts = [&self.text[gap.end..end], &self.text[start..gap.start]];
            let (gap, rest) = if way == Way::Kept {
                (&self.text[gap.clone()], "")
            } else {
                ("\n\n", self.gap_after(range.end - 1))
            };
            (start..end, format!("{}{gap}{}{rest}", texts[0], texts[1]))
        })?;
        let own = if of_first { size..now.len() } else { 0..size };
        change.fields = change.fields[own].to_vec();
        Ok(change)
    }

    /// The block at `start` becomes `text`.
    pub(super) fn write(&self, start: usize, text: &str) -> Result<Change, Refused> {
        let index = self.blocks.iter().position(|it| it.start == start);
        let index = index.ok_or(Refused::Stale)?;
        let text = text.trim().replace("\r\n", "\n");
        if text.is_empty() {
            return self.remove(start);
        }
        if !parse(&text).errors_and_warnings().0.is_empty() {
            return Err(Refused::Unsaid);
        }
        let block = &self.blocks[index];
        let now = said(&text, &read::blocks(&text));
        let from = self.count_before((index, 0));
        self.checked(from, block.fields.len().max(1), &now, |_| {
            (block.start..block.end, text.clone())
        })
    }

    /// `change` without what is the same at both ends of it.
    pub(super) fn smallest(&self, mut change: Change) -> Change {
        let old = &self.text[change.start..change.end];
        let same = |a: &str, b: &str| {
            let pairs = a.char_indices().zip(b.chars());
            let end = pairs.take_while(|((_, a), b)| a == b).last();
            end.map_or(0, |((at, c), _)| at + c.len_utf8())
        };
        let start = same(old, &change.text);
        let (old, new) = (&old[start..], &change.text[start..]);
        let pairs = old.chars().rev().zip(new.chars().rev());
        let end: usize = pairs
            .take_while(|(a, b)| a == b)
            .map(|(c, _)| c.len_utf8())
            .sum();
        change.start += start;
        change.end -= end;
        change.text = new[..new.len() - end].to_owned();
        change
    }
}

impl Turned {
    /// What it says as `to`: only a heading has a label of its own, and only
    /// a paragraph several lines in the text.
    fn said(&self, to: &PartKind) -> Vec<Run> {
        let mut runs = self.runs.clone();
        if !matches!(to, PartKind::Heading(_)) && !self.label.is_empty() {
            runs.push(Run::text(" ", &Marks::default()));
            runs.push(Run::atom(self.label.as_str(), (0, 0), &Marks::default()));
        }
        for run in &mut runs {
            if run.atom.is_none() && !run.marks.code && run.text.contains(['\n', '\r']) {
                let words: Vec<_> = run.text.split(['\n', '\r']).map(str::trim).collect();
                let mut text = words.join(" ");
                if run.text.starts_with(char::is_whitespace) && !text.starts_with(' ') {
                    text.insert(0, ' ');
                }
                run.text = text;
            }
        }
        tidy(&runs)
    }
}

/// The items of the lists that `fields` are in.
fn list_of(all: &[Field], fields: Range<usize>) -> impl Iterator<Item = super::Item> {
    let depth = |i: usize| all[i].item.map(|it| it.depth);
    let least = fields.clone().filter_map(depth).min().unwrap_or(0);
    let is_end = |i: &usize| depth(*i).is_some_and(|it| it < least);
    let start = (0..fields.start).rev().find(is_end).map_or(0, |i| i + 1);
    let end = (fields.end..all.len()).find(is_end).unwrap_or(all.len());
    let chosen: Vec<usize> = fields.filter_map(depth).collect();
    let items = all[start..end].iter().filter_map(|it| it.item);
    let items: Vec<_> = items.filter(|it| chosen.contains(&it.depth)).collect();
    items.into_iter()
}

fn is_now(block: &Block, field: &Field, to: &PartKind) -> bool {
    match to {
        PartKind::Next | PartKind::Text => block.kind == BlockKind::Text,
        PartKind::Heading(level) => {
            block.kind == BlockKind::Heading && block.level == Some(usize::from(*level))
        }
        PartKind::Item { ordered, .. } => field.item.is_none_or(|it| it.ordered == *ordered),
        PartKind::Quote => block.kind == BlockKind::Quote,
        PartKind::Box(color) => {
            block.kind == BlockKind::Box && block.fill.as_deref() == Some(color)
        }
        PartKind::Code | PartKind::Typst => false,
    }
}
