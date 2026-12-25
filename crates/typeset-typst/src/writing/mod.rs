//! A page's text as somebody sees it who writes on the page itself: blocks,
//! the places in them that hold text, and letters with their looks.
//!
//! The text stays the only source. [`blocks`] reads it with Typst's own
//! parser; [`change`] turns something done on the page into one replaced
//! range, so that everything else keeps its bytes. What was written is read
//! again before it is handed out: if it does not say what is on the page,
//! nothing changes. What is not understood is a block or an [`Run::atom`]
//! with its Typst, never lost and never guessed at.
//!
//! Places are counted in UTF-16 units, as browsers count them.

mod cells;
mod change;
mod cite;
mod numbers;
mod read;
mod runs;
mod shape;
mod turn;
mod write;

use std::ops::Range;

use serde::Serialize;

pub use cells::{Cells, Lines, Reach, Span};
pub use change::{Change, Edit, Part, PartKind, Refused, change};
pub use cite::bibliography;
pub use runs::{Marks, Run};
pub use shape::{Shape, shape};

/// What a block is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    /// Shows nothing itself: `#set`, `#let`, `#import`, the frontmatter.
    Rule,
    /// A comment on lines of its own.
    Comment,
    Heading,
    Text,
    List,
    Terms,
    Quote,
    /// Paragraphs in a `#block`.
    Box,
    Table,
    Grid,
    Code,
    Math,
    /// Any other Typst.
    Typst,
}

/// A part of the page's text with nothing but space around it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Block {
    pub kind: BlockKind,
    pub start: usize,
    pub end: usize,
    /// The level of a heading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<usize>,
    /// The function it calls, if it is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `center`, `right`, `justify`: what `#align` or `#par` around it says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<String>,
    /// The colour of a box.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Which lines a table has, if it is one of the usual ways.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<Lines>,
    /// How a list counts, if not in the usual way: `a)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbering: Option<String>,
    /// What is in the brackets of a command around it.
    #[serde(skip)]
    pub(crate) inner: Option<Range<usize>>,
    /// The command around it says nothing that would be lost without it.
    #[serde(skip)]
    pub(crate) is_simple: bool,
    /// How it looks from far away; only of what [`blocks`] gives.
    pub shape: Shape,
    /// Where it can be written in. None if only its Typst can be changed.
    pub fields: Vec<Field>,
}

/// A place that holds text: a paragraph, a heading, an item of a list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Field {
    pub start: usize,
    pub end: usize,
    /// The item of a list it is the first text of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Item>,
    /// Which cell of a table or grid it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<usize>,
    /// What that cell covers, if the text says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<Span>,
    pub runs: Vec<Run>,
}

/// An item of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Item {
    /// Where its marker is.
    pub start: usize,
    /// How many lists are around its own.
    pub depth: usize,
    pub ordered: bool,
    /// The number its list starts with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<u64>,
    /// The number its marker says.
    #[serde(skip)]
    pub(crate) number: Option<u64>,
}

/// The blocks of `text`, a page's file.
pub fn blocks(text: &str) -> Vec<Block> {
    let mut blocks = read::blocks(text);
    let places = Places::new(text);
    for block in &mut blocks {
        block.shape = shape::part(text, block);
        places.count(&mut block.start);
        places.count(&mut block.end);
        for field in &mut block.fields {
            places.count(&mut field.start);
            places.count(&mut field.end);
            if let Some(item) = &mut field.item {
                places.count(&mut item.start);
            }
            for (start, end) in field.runs.iter_mut().filter_map(|run| run.at.as_mut()) {
                places.count(start);
                places.count(end);
            }
        }
    }
    blocks
}

/// Between bytes and UTF-16 units.
struct Places<'a> {
    text: &'a str,
    /// The bytes and units before every 256th byte (or a little after it).
    marks: Vec<(usize, usize)>,
}

impl<'a> Places<'a> {
    fn new(text: &'a str) -> Self {
        let mut marks = vec![(0, 0)];
        let mut units = 0;
        for (byte, c) in text.char_indices() {
            if byte >= marks.len() * 256 {
                marks.push((byte, units));
            }
            units += c.len_utf16();
        }
        Self { text, marks }
    }

    fn count(&self, place: &mut usize) {
        let after = self.marks.partition_point(|(byte, _)| byte <= place);
        let (byte, units) = self.marks[after - 1];
        *place = units + self.text[byte..*place].encode_utf16().count();
    }

    /// The byte at `units`; `None` if there is none, or it is inside a
    /// character.
    fn byte(&self, units: usize) -> Option<usize> {
        let after = self.marks.partition_point(|(_, before)| *before <= units);
        let (start, mut at) = self.marks[after - 1];
        for (byte, c) in self.text[start..].char_indices() {
            if at >= units {
                return (at == units).then_some(start + byte);
            }
            at += c.len_utf16();
        }
        (at == units).then_some(self.text.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_counted_both_ways() {
        let text = "aşk 🎉 ".repeat(200);
        let places = Places::new(&text);
        let mut units = 0;
        for (byte, c) in text.char_indices() {
            let mut place = byte;
            places.count(&mut place);
            assert_eq!(place, units);
            assert_eq!(places.byte(units), Some(byte));
            if c.len_utf16() == 2 {
                assert_eq!(places.byte(units + 1), None);
            }
            units += c.len_utf16();
        }
        assert_eq!(places.byte(units), Some(text.len()));
        assert_eq!(places.byte(units + 1), None);
    }
}
