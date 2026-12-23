//! Tables and grids: their cells, and rows and columns that come and go.

use std::ops::Range;

use serde::Deserialize;
use typst_syntax::{LinkedNode, SyntaxKind, parse};

use super::change::{Change, Page, Refused, Said};
use super::read::child;
use super::{BlockKind, Run};

/// What becomes of the row or the column a cell is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cells {
    RowBefore,
    RowAfter,
    RowRemove,
    ColumnBefore,
    ColumnAfter,
    ColumnRemove,
}

/// A cell in the text of a table or grid.
pub(super) struct Cell<'a> {
    range: Range<usize>,
    /// Its text between brackets; none if it is a formula or a command.
    pub(super) body: Option<LinkedNode<'a>>,
    /// The end of the header it is in.
    head: Option<usize>,
    /// It is in a footer, or says where it is or how much it covers.
    is_special: bool,
}

/// The cells of `call` in their order. `None` if the text does not say which
/// there are.
pub(super) fn cells<'a>(call: &LinkedNode<'a>) -> Option<Vec<Cell<'a>>> {
    let mut found = Vec::new();
    collect(call, None, false, &mut found)?;
    Some(found)
}

fn collect<'a>(
    call: &LinkedNode<'a>,
    head: Option<usize>,
    is_special: bool,
    found: &mut Vec<Cell<'a>>,
) -> Option<()> {
    for arg in child(call, SyntaxKind::Args)?.children() {
        let range = arg.range();
        match arg.kind() {
            SyntaxKind::Named
            | SyntaxKind::Space
            | SyntaxKind::Comma
            | SyntaxKind::LineComment
            | SyntaxKind::BlockComment
            | SyntaxKind::LeftParen
            | SyntaxKind::RightParen => {}
            SyntaxKind::Spread => return None,
            SyntaxKind::ContentBlock => found.push(Cell {
                range,
                body: Some(arg),
                head,
                is_special,
            }),
            SyntaxKind::FuncCall => {
                let name = arg.children().next()?.get().full_text().to_string();
                match name.split_once('.').map(|(_, name)| name) {
                    Some("header") => collect(&arg, Some(range.end), is_special, found)?,
                    Some("footer") => collect(&arg, None, true, found)?,
                    Some("hline" | "vline") => {}
                    Some("cell") => {
                        let args = child(&arg, SyntaxKind::Args)?;
                        let is_placed = args
                            .children()
                            .filter(|it| it.kind() == SyntaxKind::Named)
                            .filter_map(|it| Some(it.children().next()?.leaf_text().to_string()))
                            .any(|it| matches!(it.as_str(), "x" | "y" | "colspan" | "rowspan"));
                        let is_text = |it: &LinkedNode<'_>| it.kind() == SyntaxKind::ContentBlock;
                        found.push(Cell {
                            range,
                            body: args.children().find(is_text),
                            head,
                            is_special: is_special || is_placed,
                        });
                    }
                    _ => found.push(Cell {
                        range,
                        body: None,
                        head,
                        is_special,
                    }),
                }
            }
            _ => found.push(Cell {
                range,
                body: None,
                head,
                is_special,
            }),
        }
    }
    Some(())
}

/// How many columns there are, and the text that says so.
enum Columns {
    Count(Range<usize>, usize),
    Each(Vec<Range<usize>>),
}

/// The parts of a list in brackets: `(1fr, auto)`.
fn items(list: &LinkedNode<'_>) -> Vec<Range<usize>> {
    let is_sign = |kind| {
        matches!(
            kind,
            SyntaxKind::LeftParen
                | SyntaxKind::RightParen
                | SyntaxKind::Comma
                | SyntaxKind::Space
                | SyntaxKind::LineComment
                | SyntaxKind::BlockComment
        )
    };
    let items = list.children().filter(|it| !is_sign(it.kind()));
    items.map(|it| it.range()).collect()
}

impl Page<'_> {
    /// Changes the row or column of the cell at `start`.
    pub(super) fn cells(&self, start: usize, what: Cells) -> Result<Change, Refused> {
        let at = self.field(start)?;
        let block = &self.blocks[at.0];
        let cell = block.fields[at.1].cell.ok_or(Refused::Nothing)?;
        if !matches!(block.kind, BlockKind::Table | BlockKind::Grid) {
            return Err(Refused::Nothing);
        }
        let root = parse(self.text);
        let root = LinkedNode::new(&root);
        let call = root
            .children()
            .find(|it| it.kind() == SyntaxKind::FuncCall && it.range().start == block.start + 1)
            .ok_or(Refused::Unsaid)?;
        let cells = cells(&call).ok_or(Refused::Unsaid)?;
        if cells.iter().any(|it| it.is_special) {
            return Err(Refused::Unsaid);
        }

        let args = child(&call, SyntaxKind::Args).ok_or(Refused::Unsaid)?;
        let named = |name: &str| {
            args.children()
                .filter(|it| it.kind() == SyntaxKind::Named)
                .find(|it| {
                    it.children()
                        .next()
                        .is_some_and(|it| it.leaf_text() == name)
                })
                .and_then(|it| it.children().next_back())
        };
        let columns = named("columns").ok_or(Refused::Unsaid)?;
        let columns = match columns.kind() {
            SyntaxKind::Int => {
                let count = columns.leaf_text().parse().map_err(|_| Refused::Unsaid)?;
                Columns::Count(columns.range(), count)
            }
            SyntaxKind::Array => Columns::Each(items(&columns)),
            _ => return Err(Refused::Unsaid),
        };
        let count = match &columns {
            Columns::Count(_, count) => *count,
            Columns::Each(items) => items.len(),
        };
        // Whole rows, and a header that is one of them.
        if count == 0 || !cells.len().is_multiple_of(count) {
            return Err(Refused::Unsaid);
        }
        let rows: Vec<&[Cell<'_>]> = cells.chunks(count).collect();
        let has_split_row = |row: &&[Cell<'_>]| row.iter().any(|it| it.head != row[0].head);
        if rows.iter().any(has_split_row) {
            return Err(Refused::Unsaid);
        }

        let (y, x) = (cell / count, cell % count);
        let row = rows[y];
        // What changes, each at its place, and the cells that come (`true`)
        // and go, by the number of the cell they come before.
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        let mut came = Vec::new();
        let mut went = Vec::new();
        let empty = vec!["[]"; count].join(", ");
        match what {
            Cells::RowAfter => {
                let end = row[0].head.unwrap_or(row[count - 1].range.end);
                edits.push((end..end, format!(",\n  {empty}")));
                came.extend(std::iter::repeat_n((y + 1) * count, count));
            }
            Cells::RowBefore => {
                if row[0].head.is_some() {
                    return Err(Refused::Nothing);
                }
                let start = row[0].range.start;
                edits.push((start..start, format!("{empty},\n  ")));
                came.extend(std::iter::repeat_n(y * count, count));
            }
            Cells::RowRemove => {
                if row[0].head.is_some() || rows.len() == 1 {
                    return Err(Refused::Nothing);
                }
                let range = match rows.get(y + 1) {
                    Some(next) => row[0].range.start..next[0].range.start,
                    None => {
                        let before = &rows[y - 1][count - 1];
                        before.head.unwrap_or(before.range.end)..row[count - 1].range.end
                    }
                };
                edits.push((range, String::new()));
                went.extend(y * count..(y + 1) * count);
            }
            Cells::ColumnBefore | Cells::ColumnAfter => {
                let after = what == Cells::ColumnAfter;
                let beside = |range: &Range<usize>, text: &str| {
                    if after {
                        (range.end..range.end, format!(", {text}"))
                    } else {
                        (range.start..range.start, format!("{text}, "))
                    }
                };
                match &columns {
                    Columns::Count(range, _) => {
                        edits.push((range.clone(), (count + 1).to_string()));
                    }
                    Columns::Each(items) => edits.push(beside(&items[x], "auto")),
                }
                if let Some(align) = named("align").filter(|it| it.kind() == SyntaxKind::Array) {
                    let items = items(&align);
                    if items.len() == count {
                        edits.push(beside(&items[x], "auto"));
                    }
                }
                for (y, row) in rows.iter().enumerate() {
                    edits.push(beside(&row[x].range, "[]"));
                    came.push(y * count + x + usize::from(after));
                }
            }
            Cells::ColumnRemove => {
                if count == 1 {
                    return Err(Refused::Nothing);
                }
                // With the comma after it, or the one before it if it is the
                // last.
                let without = |x: usize, range: &dyn Fn(usize) -> Range<usize>| {
                    if x + 1 < count {
                        range(x).start..range(x + 1).start
                    } else {
                        range(x - 1).end..range(x).end
                    }
                };
                match &columns {
                    Columns::Count(range, _) => {
                        edits.push((range.clone(), (count - 1).to_string()));
                    }
                    // A list of one needs its comma.
                    Columns::Each(_) if count == 2 => {
                        let list = named("columns").ok_or(Refused::Unsaid)?;
                        edits.push((list.range(), "1".to_owned()));
                    }
                    Columns::Each(items) => {
                        edits.push((without(x, &|x| items[x].clone()), String::new()));
                    }
                }
                if let Some(align) = named("align").filter(|it| it.kind() == SyntaxKind::Array) {
                    let items = items(&align);
                    if items.len() == count {
                        if count == 2 {
                            let left = &self.text[items[1 - x].clone()];
                            edits.push((align.range(), left.to_owned()));
                        } else {
                            edits.push((without(x, &|x| items[x].clone()), String::new()));
                        }
                    }
                }
                for (y, row) in rows.iter().enumerate() {
                    edits.push((without(x, &|x| row[x].range.clone()), String::new()));
                    went.push(y * count + x);
                }
            }
        }
        edits.sort_by_key(|(range, _)| range.start);
        // Something else is between the cells.
        if edits.windows(2).any(|two| two[0].0.end > two[1].0.start) {
            return Err(Refused::Unsaid);
        }

        let mut said = Vec::new();
        let empty = || Said::Runs(Vec::<Run>::new());
        for i in 0..=cells.len() {
            said.extend(came.iter().filter(|at| **at == i).map(|_| empty()));
            if went.contains(&i) {
                continue;
            }
            let field = block.fields.iter().find(|it| it.cell == Some(i));
            said.extend(field.map(|it| Said::Runs(it.runs.clone())));
        }
        let from = self.count_before((at.0, 0));
        let mut change = self.checked(from, block.fields.len(), &said, |_| {
            let (start, end) = (
                edits.first().map_or(block.start, |it| it.0.start),
                edits.last().map_or(block.start, |it| it.0.end),
            );
            let mut text = String::new();
            let mut place = start;
            for (range, new) in &edits {
                text.push_str(&self.text[place..range.start]);
                text.push_str(new);
                place = range.end;
            }
            text.push_str(&self.text[place..end]);
            (start..end, text)
        })?;
        // The cell the cursor goes to: the one that came beside this one, or
        // the one that is where it was.
        let place = match what {
            Cells::RowAfter => cell + count,
            Cells::RowBefore => cell,
            Cells::RowRemove => cell - if y + 1 < rows.len() { 0 } else { count },
            Cells::ColumnBefore => y * (count + 1) + x,
            Cells::ColumnAfter => y * (count + 1) + x + 1,
            Cells::ColumnRemove => y * (count - 1) + x.min(count - 2),
        };
        let after = super::read::blocks(&self.with(&change));
        let mut fields = after.iter().flat_map(|it| &it.fields);
        let field = fields.find(|it| it.cell == Some(place) && change.fields.contains(&it.start));
        change.fields = field.map(|it| it.start).into_iter().collect();
        Ok(change)
    }
}
