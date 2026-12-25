//! The shape of a text: each of its parts as it looks from far away, for the
//! map beside a page and wherever pages are told apart at a glance.

use std::fmt::Write as _;

use serde::Serialize;

use super::{Block, BlockKind, Field};

/// The width of a shape; its lines have about [`PER_LINE`] letters.
const WIDE: f32 = 64.0;
const PER_LINE: f32 = 62.0;
/// How tall a line is, and how far the next one is below it.
const LINE: f32 = 1.6;
const STEP: f32 = 3.4;
/// Between two parts.
const GAP: f32 = 3.0;

/// What is drawn in one colour: the path of an SVG, [`WIDE`] wide.
type Drawn = (&'static str, String);

/// The colours; what comes first lies under the others.
const KINDS: [&str; 9] = [
    "ground", "line", "heading", "quote", "box", "code", "math", "table", "picture",
];

/// A drawing of a part, or of a whole page.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Shape {
    /// 0 if it shows nothing.
    pub tall: f32,
    pub drawn: Vec<Drawn>,
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    kind: &'static str,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// The whole page, but only as far down as `most`.
pub fn shape(text: &str, most: f32) -> Shape {
    let mut tall = 0.0;
    let mut rects = Vec::new();
    for block in super::read::blocks(text) {
        let part = Part::of(text, &block);
        if part.tall == 0.0 {
            continue;
        }
        if tall >= most {
            break;
        }
        rects.extend(part.rects.into_iter().map(|rect| Rect {
            y: rect.y + tall,
            ..rect
        }));
        tall += part.tall + GAP;
    }
    rects.retain(|rect| rect.y < most);
    Shape {
        tall: tall.min(most),
        drawn: drawn(&rects),
    }
}

/// One part, whose places are counted in bytes of `text`.
pub(super) fn part(text: &str, block: &Block) -> Shape {
    let part = Part::of(text, block);
    Shape {
        tall: part.tall,
        drawn: drawn(&part.rects),
    }
}

fn drawn(rects: &[Rect]) -> Vec<Drawn> {
    let mut all = Vec::new();
    for kind in KINDS {
        let mut path = String::new();
        for it in rects.iter().filter(|rect| rect.kind == kind) {
            let [x, y, width, height] =
                [it.x, it.y, it.width, it.height].map(|n| (n * 10.0).round() / 10.0);
            let _ = write!(path, "M{x} {y}h{width}v{height}h-{width}z");
        }
        if !path.is_empty() {
            all.push((kind, path));
        }
    }
    all
}

#[derive(Default)]
struct Part {
    tall: f32,
    rects: Vec<Rect>,
}

impl Part {
    fn of(text: &str, block: &Block) -> Self {
        let source = text.get(block.start..block.end).unwrap_or_default();
        let name = block.name.as_deref().unwrap_or_default();
        let mut part = Self::default();
        match block.kind {
            BlockKind::Rule | BlockKind::Comment => {}
            BlockKind::Heading => {
                let tall = if block.level == Some(1) { 4.4 } else { 3.0 };
                let letters = block.fields.first().map_or(0.0, letters);
                part.add("heading", 0.0, (6.0 + letters * 1.3).min(WIDE), tall);
                part.tall = tall;
            }
            BlockKind::Text => {
                part.lines("line", block.fields.iter().map(letters).sum(), 0.0, WIDE)
            }
            BlockKind::List | BlockKind::Terms => {
                for field in &block.fields {
                    let depth = field.item.map_or(0, |item| item.depth).min(6);
                    #[allow(clippy::cast_precision_loss)] // it is at most 6
                    let x = 5.0 + depth as f32 * 5.0;
                    if field.item.is_some() {
                        part.add("line", x - 4.0, 2.0, LINE);
                    }
                    part.lines("line", letters(field), x, WIDE - x);
                }
            }
            BlockKind::Quote => {
                for field in &block.fields {
                    part.lines("quote", letters(field), 8.0, WIDE - 12.0);
                }
                part.rects.push(Rect {
                    kind: "quote",
                    x: 3.0,
                    y: 0.0,
                    width: LINE,
                    height: (part.tall - 1.8).max(LINE),
                });
            }
            BlockKind::Box => {
                part.tall = 3.0;
                for field in &block.fields {
                    part.lines("box", letters(field), 4.0, WIDE - 12.0);
                }
                part.tall += LINE;
                part.ground();
            }
            BlockKind::Code => part.code(source),
            BlockKind::Math => {
                part.add("math", WIDE * 0.3, WIDE * 0.4, STEP);
                part.tall = STEP;
            }
            BlockKind::Table | BlockKind::Grid | BlockKind::Typst => {
                let is_grid = block.kind == BlockKind::Grid;
                if block.kind != BlockKind::Typst || (name == "figure" && calls(source, &["table"]))
                {
                    part.cells(source, block.fields.len(), is_grid);
                } else if calls(source, PICTURES) {
                    part.add("picture", 0.0, WIDE, 24.0);
                    part.tall = 24.0;
                } else if name == "divider" {
                    part.add("line", 0.0, WIDE, 1.0);
                    part.tall = 1.0;
                } else if name == "outline" || name == "bibliography" {
                    for width in [40.0, 28.0, 34.0] {
                        part.add("line", 4.0, width, LINE);
                        part.tall += STEP;
                    }
                } else {
                    part.tall = 5.0;
                    part.ground();
                }
            }
        }
        part
    }

    fn add(&mut self, kind: &'static str, x: f32, width: f32, height: f32) {
        self.rects.push(Rect {
            kind,
            x,
            y: self.tall,
            width,
            height,
        });
    }

    /// The colour under all of it.
    fn ground(&mut self) {
        self.rects.push(Rect {
            kind: "ground",
            x: 0.0,
            y: 0.0,
            width: WIDE,
            height: self.tall,
        });
    }

    /// Lines of text, the last one as long as what is left for it.
    fn lines(&mut self, kind: &'static str, letters: f32, x: f32, width: f32) {
        let most = PER_LINE * width / WIDE;
        let mut left = letters.max(1.0);
        while left > 0.0 {
            self.add(kind, x, (width * (left / most).min(1.0)).max(2.0), LINE);
            self.tall += STEP;
            left -= most;
        }
    }

    fn code(&mut self, source: &str) {
        let lines: Vec<_> = source.lines().collect();
        let inside = lines.get(1..lines.len().saturating_sub(1));
        for line in inside.unwrap_or_default() {
            let words = line.trim();
            let x = count(line.chars().take_while(|c| c.is_whitespace())).min(40.0);
            if !words.is_empty() {
                self.add("code", x, count(words.chars()).min(WIDE - x), LINE);
            }
            self.tall += 3.0;
        }
        self.tall = self.tall.max(3.0);
    }

    fn cells(&mut self, source: &str, fields: usize, is_grid: bool) {
        let columns = columns(source).clamp(1, 12);
        let cells = match fields {
            0 => source.matches('[').count(),
            some => some,
        }
        .max(columns);
        let (kind, tall, step) = if is_grid {
            ("line", 9.0, 11.0)
        } else {
            ("table", 3.0, 4.2)
        };
        let width = WIDE / count(0..columns);
        for row in 0..cells.div_ceil(columns) {
            for column in 0..columns.min(cells - row * columns) {
                self.add(kind, count(0..column) * width, width - 1.4, tall);
            }
            self.tall += step;
        }
    }
}

/// What draws something that is seen as a picture.
const PICTURES: &[&str] = &[
    "image", "video", "rect", "circle", "ellipse", "polygon", "curve", "line", "path",
];

/// Whether one of the functions is called in `source`.
fn calls(source: &str, names: &[&str]) -> bool {
    source.match_indices('(').any(|(at, _)| {
        let before = &source[..at];
        let start = before
            .rfind(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
            .map_or(0, |i| {
                i + before[i..].chars().next().map_or(1, char::len_utf8)
            });
        names.contains(&&before[start..])
    })
}

/// How many columns a table says it has.
fn columns(source: &str) -> usize {
    let Some((_, after)) = source.split_once("columns:") else {
        return 1;
    };
    let after = after.trim_start();
    let Some(list) = after.strip_prefix('(') else {
        let end = after.find(|c: char| !c.is_ascii_digit());
        return after[..end.unwrap_or(after.len())].parse().unwrap_or(1);
    };
    let mut depth = 0_usize;
    let mut count = 0;
    let mut is_empty = true;
    for c in list.chars() {
        match c {
            ')' if depth == 0 => break,
            ',' if depth == 0 => {
                is_empty = true;
                continue;
            }
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if is_empty && !c.is_whitespace() {
            is_empty = false;
            count += 1;
        }
    }
    count
}

/// How many letters a field has; what is no letter counts as two.
fn letters(field: &Field) -> f32 {
    field
        .runs
        .iter()
        .map(|run| match run.atom {
            Some(_) => 2.0,
            None => count(run.text.chars()),
        })
        .sum()
}

#[allow(clippy::cast_precision_loss)] // it is only drawn
fn count(all: impl Iterator) -> f32 {
    all.count() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<&'static str> {
        let shape = shape(text, 1000.0);
        shape.drawn.into_iter().map(|(kind, _)| kind).collect()
    }

    #[test]
    fn each_part_has_its_look() {
        assert_eq!(kinds("= A\n\nText."), ["line", "heading"]);
        assert_eq!(kinds("#image(\"a.png\")"), ["picture"]);
        assert_eq!(kinds("```rs\nfn a() {}\n```"), ["code"]);
        assert_eq!(kinds("$ x $"), ["math"]);
        assert_eq!(kinds("#table(columns: 2, [a], [b])"), ["table"]);
        assert_eq!(kinds("#something()"), ["ground"]);
        assert!(kinds("#set text(red)\n// none").is_empty());
    }

    #[test]
    fn lines_are_as_many_as_the_letters_need() {
        let one = shape(&"a".repeat(60), 1000.0);
        assert_eq!(one.drawn[0].1.matches('M').count(), 1);
        let three = shape(&"a".repeat(130), 1000.0);
        assert_eq!(three.drawn[0].1.matches('M').count(), 3);
        let cut = shape(&"a ".repeat(9000), 100.0);
        assert!((cut.tall - 100.0).abs() < f32::EPSILON);
        assert_eq!(cut.drawn[0].1.matches('M').count(), 30);
    }

    #[test]
    fn columns_are_counted() {
        assert_eq!(columns("columns: 3, [a]"), 3);
        assert_eq!(columns("columns: (1fr, auto, minmax(1, 2)), [a]"), 3);
        assert_eq!(columns("columns: (1fr,)"), 1);
        assert_eq!(columns("[a]"), 1);
        assert!(calls("figure(image(\"a\"))", PICTURES));
        assert!(!calls("ünlü-image2(\"a\")", PICTURES));
    }
}
