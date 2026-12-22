//! What somebody did on the page, as one replaced range of its text.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::runs::{Marks, Run, is_space, tidy};
use super::write::{is_sound, with_links, write};
use super::{Block, BlockKind, Field, Places, read};

/// Something done on the page. Fields and blocks are named by their start.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase", deny_unknown_fields)]
pub enum Edit {
    /// The fields from `first` to `last`, and all between them, now say
    /// `parts`: letters typed or deleted, a paragraph parted, text pasted.
    /// The first part stays what `first` is.
    Replace {
        first: usize,
        last: usize,
        parts: Vec<Part>,
    },
    /// `parts` come after the block at `after`, or before all blocks that
    /// show something.
    Insert {
        after: Option<usize>,
        parts: Vec<Part>,
    },
    /// Backspace at the start of a field: an item leaves its list, a heading
    /// becomes a paragraph, a paragraph joins the text before it.
    Back { field: usize },
    /// Tab in an item of a list: it goes into the item before it.
    Indent { field: usize },
    /// The block goes.
    Remove { block: usize },
}

/// Text that gets a place of its own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    #[serde(default)]
    pub kind: PartKind,
    pub runs: Vec<Run>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartKind {
    /// What follows when somebody presses Enter: another item after an item,
    /// a paragraph after anything else.
    #[default]
    Next,
    Text,
    Heading(u8),
    Item {
        depth: usize,
        ordered: bool,
    },
    /// Its lines are letters without looks.
    Code,
}

/// The range to replace, and with what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    pub start: usize,
    pub end: usize,
    pub text: String,
    /// Where the parts are in the new text: the starts of their fields.
    pub fields: Vec<usize>,
    /// How many letters (and atoms) into the last of them the cursor is, when
    /// it was not the reader who put it there.
    pub offset: Option<usize>,
}

/// Why nothing changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// There is no such field or block: the text is another one by now.
    Stale,
    /// It makes no sense here: Tab in the first item of a list.
    Nothing,
    /// Typst has no way to say it here.
    Unsaid,
}

/// What `edit` changes in `text`.
pub fn change(text: &str, edit: &Edit) -> Result<Change, Refused> {
    let places = Places::new(text);
    let byte = |place: usize| places.byte(place).ok_or(Refused::Stale);
    let page = Page::new(text);
    let mut change = match edit {
        Edit::Replace { first, last, parts } => page.replace(byte(*first)?, byte(*last)?, parts),
        Edit::Insert { after, parts } => page.insert(after.map(byte).transpose()?, parts),
        Edit::Back { field } => page.back(byte(*field)?),
        Edit::Indent { field } => page.indent(byte(*field)?),
        Edit::Remove { block } => page.remove(byte(*block)?),
    }?;
    let after = page.with(&change);
    let after = Places::new(&after);
    for place in &mut change.fields {
        after.count(place);
    }
    places.count(&mut change.start);
    places.count(&mut change.end);
    Ok(change)
}

struct Page<'a> {
    text: &'a str,
    blocks: Vec<Block>,
}

/// What a reader finds: the runs of a field, or the Typst of a block without
/// one.
#[derive(Debug, Clone, PartialEq)]
enum Said {
    Runs(Vec<Run>),
    Typst(String),
}

impl Said {
    fn says(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Runs(a), Self::Runs(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.says(b))
            }
            _ => self == other,
        }
    }
}

fn said(text: &str, blocks: &[Block]) -> Vec<Said> {
    let mut said = Vec::new();
    for block in blocks {
        if block.fields.is_empty() {
            said.push(Said::Typst(text[block.start..block.end].to_owned()));
        }
        said.extend(
            block
                .fields
                .iter()
                .map(|field| Said::Runs(field.runs.clone())),
        );
    }
    said
}

impl<'a> Page<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            blocks: read::blocks(text),
        }
    }

    fn with(&self, change: &Change) -> String {
        let (before, after) = (&self.text[..change.start], &self.text[change.end..]);
        [before, &change.text, after].concat()
    }

    /// The block and field that start at `start`.
    fn field(&self, start: usize) -> Result<(usize, usize), Refused> {
        let found = self.blocks.iter().enumerate().find_map(|(b, block)| {
            let f = block.fields.iter().position(|field| field.start == start)?;
            Some((b, f))
        });
        found.ok_or(Refused::Stale)
    }

    /// How many things are said before the field.
    fn count_before(&self, (block, field): (usize, usize)) -> usize {
        let before = self.blocks[..block].iter().map(|it| it.fields.len().max(1));
        before.sum::<usize>() + field
    }

    /// The first of the changes that `make` makes, plainly and then strictly,
    /// after which the page says what it said, but `parts` instead of
    /// `count` things from the thing `from` on.
    fn checked(
        &self,
        from: usize,
        count: usize,
        parts: &[Said],
        make: impl Fn(Way) -> (Range<usize>, String),
    ) -> Result<Change, Refused> {
        let mut wanted = said(self.text, &self.blocks);
        wanted.splice(from..from + count, parts.iter().cloned());
        for way in [Way::Kept, Way::Plain, Way::Strict] {
            let (range, text) = make(way);
            let mut change = Change {
                start: range.start,
                end: range.end,
                text,
                fields: Vec::new(),
                offset: None,
            };
            let after = self.with(&change);
            let blocks = read::blocks(&after);
            let now = said(&after, &blocks);
            if now.len() == wanted.len() && now.iter().zip(&wanted).all(|(a, b)| a.says(b)) {
                let starts = blocks.iter().flat_map(|block| {
                    let starts = block.fields.iter().map(|field| field.start);
                    starts.chain(block.fields.is_empty().then_some(block.start))
                });
                change.fields = starts.skip(from).take(parts.len()).collect();
                return Ok(change);
            }
        }
        Err(Refused::Unsaid)
    }

    fn replace(&self, first: usize, last: usize, parts: &[Part]) -> Result<Change, Refused> {
        let [part, rest @ ..] = parts else {
            return Err(Refused::Nothing);
        };
        let (at, end) = (self.field(first)?, self.field(last)?);
        let (from, to) = (self.count_before(at), self.count_before(end));
        if to < from {
            return Err(Refused::Nothing);
        }
        let block = &self.blocks[at.0];
        let field = &block.fields[at.1];
        let field_end = self.blocks[end.0].fields[end.1].end;
        let runs = ready(part)?;
        // A paragraph without a text is none.
        if runs.is_empty() && block.kind == BlockKind::Text {
            return match rest {
                [] if at.0 == end.0 => self.remove(block.start),
                [] => self.checked(from, to + 1 - from, &[], |_| {
                    (
                        self.start_of_gap(at.0)..self.blocks[end.0].end,
                        String::new(),
                    )
                }),
                _ => {
                    let rest: Vec<_> = rest.iter().map(first_part).collect();
                    let said = expected(&rest)?;
                    self.checked(from, to + 1 - from, &said, |way| {
                        let text = self.parts(None, &rest, way).unwrap_or_default();
                        (field.start..field_end, text)
                    })
                }
            };
        }
        let mut said = vec![Said::Runs(runs.clone())];
        said.extend(expected(rest)?);
        // What belongs to the block and is no text stays with it: the label
        // of a heading.
        let has_tail = at == end && block.kind == BlockKind::Heading;
        let tail = if has_tail {
            field.end..block.end
        } else {
            field_end..field_end
        };
        self.checked(from, to + 1 - from, &said, |way| {
            let mut text = write(&runs, way == Way::Strict);
            if way == Way::Kept {
                text = kept(&self.text[field.start..field.end], &text);
            }
            // The space that sets a marker apart.
            if !runs.is_empty() && self.text[..field.start].ends_with(['-', '+', '=', '.']) {
                text.insert(0, ' ');
            }
            text.push_str(&self.text[tail.clone()]);
            text.push_str(
                &self
                    .parts(Some((block, field)), rest, way)
                    .unwrap_or_default(),
            );
            if !rest.is_empty() && has_tail {
                text.push_str(self.gap_after(at.0));
            }
            (field.start..tail.end, text)
        })
    }

    fn insert(&self, after: Option<usize>, parts: &[Part]) -> Result<Change, Refused> {
        let parts: Vec<_> = parts.iter().map(first_part).collect();
        let index = match after {
            Some(start) => {
                let found = self.blocks.iter().position(|block| block.start == start);
                Some(found.ok_or(Refused::Stale)?)
            }
            // The rules a page starts with stay first.
            None => {
                let shown = self
                    .blocks
                    .iter()
                    .position(|block| block.kind != BlockKind::Rule);
                shown.unwrap_or(self.blocks.len()).checked_sub(1)
            }
        };
        let said = expected(&parts)?;
        if said.is_empty() {
            return Err(Refused::Nothing);
        }
        let from = index.map_or(0, |index| self.count_before((index + 1, 0)));
        self.checked(from, 0, &said, |way| {
            let text = self.parts(None, &parts, way).unwrap_or_default();
            match index {
                Some(index) => {
                    let end = self.blocks[index].end;
                    (end..end, format!("\n\n{text}{}", self.gap_after(index)))
                }
                None if self.blocks.is_empty() => (0..self.text.len(), format!("{text}\n")),
                None => (0..0, format!("{text}\n\n")),
            }
        })
    }

    /// The empty line a new block needs after the block `index`, if there is
    /// none yet.
    fn gap_after(&self, index: usize) -> &'static str {
        let end = self.blocks[index].end;
        let gap = self
            .blocks
            .get(index + 1)
            .map(|next| &self.text[end..next.start]);
        match gap.map(|gap| gap.matches('\n').count()) {
            None if self.text[end..].contains('\n') => "",
            None => "\n",
            Some(0) => "\n\n",
            Some(1) => "\n",
            Some(_) => "",
        }
    }

    /// Where the space before the block `index` starts.
    fn start_of_gap(&self, index: usize) -> usize {
        let before = index.checked_sub(1).map(|before| self.blocks[before].end);
        before.unwrap_or(self.blocks[index].start)
    }

    /// `parts` as blocks after each other; after a field, they start with the
    /// space that sets them apart from it.
    fn parts(&self, after: Option<(&Block, &Field)>, parts: &[Part], way: Way) -> Option<String> {
        let mut text = String::new();
        let indent = after.map_or("", |(_, field)| {
            let place = field.item.map_or(field.start, |item| item.start);
            indent(self.text, place)
        });
        let mut was_item = after.is_some_and(|(_, field)| field.item.is_some());
        for (i, part) in parts.iter().enumerate() {
            let runs = ready(part).ok()?;
            let words = write(&runs, way == Way::Strict);
            let (marker, is_item) = match part.kind {
                PartKind::Next => match after.and_then(|(_, field)| field.item) {
                    Some(item) => (if item.ordered { "+ " } else { "- " }.to_owned(), true),
                    None => (String::new(), false),
                },
                PartKind::Text => (String::new(), false),
                PartKind::Heading(level) => {
                    let signs = usize::from(level.clamp(1, 6));
                    (format!("{} ", "=".repeat(signs)), false)
                }
                PartKind::Item { depth, ordered } => {
                    let marker = if ordered { "+ " } else { "- " };
                    (format!("{}{marker}", "  ".repeat(depth.min(16))), true)
                }
                PartKind::Code => (String::new(), false),
            };
            if i > 0 || after.is_some() {
                text.push_str(if is_item && was_item { "\n" } else { "\n\n" });
                text.push_str(indent);
            }
            was_item = is_item;
            text.push_str(&marker);
            text.push_str(&match part.kind {
                PartKind::Code => fenced(&part.runs),
                _ => words,
            });
        }
        Some(text)
    }

    fn back(&self, start: usize) -> Result<Change, Refused> {
        let at = self.field(start)?;
        let block = &self.blocks[at.0];
        let field = &block.fields[at.1];
        let from = self.count_before(at);
        let runs = Said::Runs(field.runs.clone());
        let at_start = |change: Change| Change {
            offset: Some(0),
            ..change
        };
        if let Some(item) = field.item {
            if item.depth > 0 {
                return self.shift(at, false).map(at_start);
            }
            let change = self.checked(from, 1, &[runs], |way| {
                let before = if item.start == block.start {
                    ""
                } else {
                    "\n\n"
                };
                let start = if item.start == block.start {
                    item.start
                } else {
                    self.text[..item.start].trim_end().len()
                };
                let mut text = before.to_owned();
                text.push_str(&write(&field.runs, way == Way::Strict));
                if let Some(next) = block.fields.get(at.1 + 1) {
                    let next = next.item.map_or(next.start, |item| item.start);
                    let gap = &self.text[field.end..next];
                    text.push_str(if gap.matches('\n').count() < 2 {
                        "\n"
                    } else {
                        ""
                    });
                } else {
                    text.push_str(self.gap_after(at.0));
                }
                (start..field.end, text)
            });
            return change.map(at_start);
        }
        if block.kind == BlockKind::Heading {
            let mut runs = field.runs.clone();
            let label = self.text[field.end..block.end].trim();
            if !label.is_empty() {
                runs.push(Run::text(" ", &Marks::default()));
                runs.push(Run::atom(label, (0, 0), &Marks::default()));
            }
            let runs = tidy(&runs);
            if runs.is_empty() {
                return self.remove(block.start);
            }
            let change = self.checked(from, 1, &[Said::Runs(runs.clone())], |way| {
                let mut text = write(&runs, way == Way::Strict);
                text.push_str(self.gap_after(at.0));
                (block.start..block.end, text)
            });
            return change.map(at_start);
        }
        // The text right before this one.
        let before = match at.1.checked_sub(1) {
            Some(before) => &block.fields[before],
            None => {
                let before = at.0.checked_sub(1).ok_or(Refused::Nothing)?;
                self.blocks[before].fields.last().ok_or(Refused::Nothing)?
            }
        };
        let joined = [before.runs.as_slice(), &field.runs].concat();
        let part = Part {
            kind: PartKind::Next,
            runs: joined,
        };
        let mut change = self.replace(before.start, start, &[part])?;
        change.offset = Some(before.runs.iter().map(length).sum());
        Ok(change)
    }

    fn indent(&self, start: usize) -> Result<Change, Refused> {
        self.shift(self.field(start)?, true)
    }

    /// Moves an item, and those in it, one list in or out.
    fn shift(&self, at: (usize, usize), is_in: bool) -> Result<Change, Refused> {
        let fields = &self.blocks[at.0].fields;
        let item = fields[at.1].item.ok_or(Refused::Nothing)?;
        let column = |place: usize| indent(self.text, place).len();
        let depth = if is_in {
            Some(item.depth)
        } else {
            item.depth.checked_sub(1)
        };
        let depth = depth.ok_or(Refused::Nothing)?;
        // The item before it in its list, or the one it is in.
        let other = fields[..at.1]
            .iter()
            .filter_map(|field| field.item)
            .rev()
            .find(|other| other.depth <= depth)
            .filter(|other| other.depth == depth)
            .ok_or(Refused::Nothing)?;
        let target = column(other.start) + if is_in { 2 } else { 0 };
        let inside = fields[at.1 + 1..]
            .iter()
            .take_while(|field| field.item.is_none_or(|inner| inner.depth > item.depth));
        let end = inside.last().unwrap_or(&fields[at.1]).end;
        let start = item.start - column(item.start);
        let moved = &self.text[start..end];
        let own = column(item.start);
        let lines: Vec<String> = moved
            .split('\n')
            .map(|line| {
                let has = line.len() - line.trim_start_matches([' ', '\t']).len();
                let wants = (has + target).saturating_sub(own);
                if line.trim().is_empty() {
                    return line.to_owned();
                }
                format!("{}{}", " ".repeat(wants), &line[has..])
            })
            .collect();
        let from = self.count_before(at);
        let runs = Said::Runs(fields[at.1].runs.clone());
        let change = self.checked(from, 1, &[runs], |_| (start..end, lines.join("\n")))?;
        // It must have moved.
        let after = read::blocks(&self.with(&change));
        let now = after.iter().flat_map(|block| &block.fields);
        let mut now = now.filter(|field| Some(&field.start) == change.fields.first());
        let wanted = if is_in { item.depth + 1 } else { depth };
        match now.next_back().and_then(|field| field.item) {
            Some(item) if item.depth == wanted => Ok(change),
            _ => Err(Refused::Unsaid),
        }
    }

    fn remove(&self, start: usize) -> Result<Change, Refused> {
        let index = self.blocks.iter().position(|block| block.start == start);
        let index = index.ok_or(Refused::Stale)?;
        let block = &self.blocks[index];
        let from = self.count_before((index, 0));
        self.checked(from, block.fields.len().max(1), &[], |_| {
            match self.blocks.get(index + 1) {
                // What is before the next block stays what it is.
                Some(next) => (block.start..next.start, String::new()),
                None => (self.start_of_gap(index)..block.end, String::new()),
            }
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// With the bytes of the old text where it says the same.
    Kept,
    Plain,
    Strict,
}

/// The first of several parts is a paragraph where nothing is before it.
fn first_part(part: &Part) -> Part {
    let mut part = part.clone();
    if part.kind == PartKind::Next {
        part.kind = PartKind::Text;
    }
    part
}

fn ready(part: &Part) -> Result<Vec<Run>, Refused> {
    if !is_sound(&part.runs) {
        return Err(Refused::Unsaid);
    }
    Ok(with_links(&part.runs))
}

/// What a page says after `parts` came into it.
fn expected(parts: &[Part]) -> Result<Vec<Said>, Refused> {
    parts
        .iter()
        .map(|part| match part.kind {
            PartKind::Code => Ok(Said::Typst(fenced(&part.runs))),
            _ => ready(part).map(Said::Runs),
        })
        .collect()
}

/// Lines of code between fences longer than any in them.
fn fenced(runs: &[Run]) -> String {
    let code: String = runs.iter().map(|run| run.text.as_str()).collect();
    let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}\n{}\n{fence}", code.trim_matches(['\n', '\r']))
}

/// How many places for a cursor a run has.
fn length(run: &Run) -> usize {
    match run.atom {
        Some(_) => 1,
        None => run.text.encode_utf16().count(),
    }
}

/// The space the line of `place` starts with; none if there is more before
/// `place`.
fn indent(text: &str, place: usize) -> &str {
    let line = text[..place].rfind('\n').map_or(0, |at| at + 1);
    let before = &text[line..place];
    let end = before.len() - before.trim_start_matches([' ', '\t']).len();
    if end == before.len() {
        before
    } else {
        &before[..end]
    }
}

/// `new` with the bytes of `old` at both ends as far as they say the same:
/// where lines were broken, and which of several signs were used.
fn kept(old: &str, new: &str) -> String {
    let (a, b) = common(old.char_indices(), new.char_indices(), |i, c| {
        i + c.len_utf8()
    });
    let (old_rest, new_rest) = (&old[a..], &new[b..]);
    let from_end = |s: &str| s.char_indices().rev().collect::<Vec<_>>().into_iter();
    let ends = common(from_end(old_rest), from_end(new_rest), |i, _| i);
    let c = if ends.0 == 0 { old_rest.len() } else { ends.0 };
    let d = if ends.1 == 0 { new_rest.len() } else { ends.1 };
    [&old[..a], &new_rest[..d], &old_rest[c..]].concat()
}

/// How far two texts say the same, up to the last space both have there.
fn common(
    old: impl Iterator<Item = (usize, char)>,
    new: impl Iterator<Item = (usize, char)>,
    after: impl Fn(usize, char) -> usize,
) -> (usize, usize) {
    let (mut old, mut new) = (old.peekable(), new.peekable());
    let mut last = (0, 0);
    while let (Some(&(i, a)), Some(&(j, b))) = (old.peek(), new.peek()) {
        if is_space(a) && is_space(b) {
            let mut ends = (after(i, a), after(j, b));
            while let Some((i, a)) = old.next_if(|(_, c)| is_space(*c)) {
                ends.0 = after(i, a);
            }
            while let Some((j, b)) = new.next_if(|(_, c)| is_space(*c)) {
                ends.1 = after(j, b);
            }
            last = ends;
        } else if a == b {
            old.next();
            new.next();
        } else {
            break;
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> Vec<Run> {
        vec![Run::text(text, &Marks::default())]
    }

    fn part(kind: PartKind, text: &str) -> Part {
        let runs = plain(text);
        Part { kind, runs }
    }

    fn done(text: &str, edit: &Edit) -> String {
        let change = change(text, edit).unwrap_or_else(|err| panic!("{err:?}: {edit:?}"));
        Page::new(text).with(&change)
    }

    #[test]
    fn only_the_field_changes() {
        let text = "= A <a>\n\nOne *two*\n  three four.\n\n#rect()\n\n- x\n  - y\n- z\n";
        let start = text.find("One").unwrap();
        let mut runs = read::blocks(text)[1].fields[0].runs.clone();
        runs.push(Run::text(" #5", &Marks::default()));
        let kind = PartKind::Next;
        let edit = Edit::Replace {
            first: start,
            last: start,
            parts: vec![Part { kind, runs }],
        };
        assert_eq!(done(text, &edit), text.replace("four.", "four. \\#5"));
    }

    #[test]
    fn enter_parts_a_field() {
        let parts = vec![part(PartKind::Next, "a"), part(PartKind::Next, "b")];
        let at = |first| Edit::Replace {
            first,
            last: first,
            parts: parts.clone(),
        };
        assert_eq!(done("ab\n", &at(0)), "a\n\nb\n");
        assert_eq!(done("= ab <l>\nc", &at(2)), "= a <l>\n\nb\n\nc");
        assert_eq!(done("- ab\n  - c\n", &at(2)), "- a\n- b\n  - c\n");
        assert_eq!(done("+ x\n  - ab\n", &at(8)), "+ x\n  - a\n  - b\n");
    }

    #[test]
    fn backspace_undoes_what_a_field_is() {
        let back = |field| Edit::Back { field };
        assert_eq!(done("a\n\nb\n", &back(3)), "ab\n");
        assert_eq!(done("= a\nb\n", &back(2)), "a\n\nb\n");
        assert_eq!(done("- a\n- b\n- c\n", &back(6)), "- a\n\nb\n\n- c\n");
        assert_eq!(done("- a\n  - b\n  - c\n", &back(8)), "- a\n- b\n  - c\n");
        let nothing = change("#rect()\n\nb", &back(9));
        assert_eq!(nothing, Err(Refused::Nothing));
    }
}
