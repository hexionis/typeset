//! Tables and grids: their cells, rows and columns that come and go, cells
//! that become one, colours and lines.

use std::ops::Range;

use serde::{Deserialize, Serialize};
use typst_syntax::{LinkedNode, SyntaxKind, parse, parse_code};

use super::change::{Change, Page, Refused, Said};
use super::read::{self, child, fill_of, is_color};
use super::runs::{BREAK, Marks, Run, tidy};
use super::{Block, BlockKind};

/// What is done with a cell, or the row or column it is in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cells {
    RowBefore,
    RowAfter,
    RowRemove,
    ColumnBefore,
    ColumnAfter,
    ColumnRemove,
    /// It takes in what is beside it, or below it.
    MergeRight,
    MergeDown,
    /// It becomes the cells again that it covers.
    Split,
    /// The colour (`#rrggbb`) behind it, its row or its column.
    Fill {
        color: Option<String>,
        to: Reach,
    },
    /// The lines of the whole table.
    Lines(Lines),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Cell,
    Row,
    Column,
}

/// Which lines a table has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lines {
    /// Those of the site's theme.
    Theme,
    All,
    /// Only those between the rows.
    Rows,
    None,
}

impl Lines {
    fn code(self) -> Option<&'static str> {
        match self {
            Self::Theme => None,
            Self::All => Some("0.5pt"),
            Self::Rows => Some("(x: none, y: 0.5pt)"),
            Self::None => Some("none"),
        }
    }
}

/// What a reader of a cell needs to know besides its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Span {
    /// How many columns and rows it covers.
    pub columns: usize,
    pub rows: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Whether it can take in the cells beside it and below it.
    pub right: bool,
    pub down: bool,
}

/// Which part of a table a cell is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Group {
    /// The header that ends there.
    Head(usize),
    Body,
    Foot,
}

/// A cell in the text of a table or grid.
pub(super) struct Cell<'a> {
    range: Range<usize>,
    /// Its text between brackets; none if it is a formula or a command.
    pub(super) body: Option<LinkedNode<'a>>,
    group: Group,
    /// How many columns and rows it covers; none if it says where it is, or
    /// says it in another way than with numbers.
    size: Option<(usize, usize)>,
    fill: Option<String>,
}

/// The cells of `call` in their order. `None` if the text does not say which
/// there are.
pub(super) fn cells<'a>(call: &LinkedNode<'a>) -> Option<Vec<Cell<'a>>> {
    let mut found = Vec::new();
    collect(call, Group::Body, &mut found)?;
    Some(found)
}

fn collect<'a>(call: &LinkedNode<'a>, group: Group, found: &mut Vec<Cell<'a>>) -> Option<()> {
    for arg in child(call, SyntaxKind::Args)?.children() {
        let range = arg.range();
        let plain = |body| Cell {
            range: range.clone(),
            body,
            group,
            size: Some((1, 1)),
            fill: None,
        };
        match arg.kind() {
            SyntaxKind::Named => {}
            kind if is_sign(kind) => {}
            SyntaxKind::Spread => return None,
            SyntaxKind::ContentBlock => found.push(plain(Some(arg))),
            SyntaxKind::FuncCall => {
                let name = arg.children().next()?.get().full_text().to_string();
                match name.split_once('.').map(|(_, name)| name) {
                    Some("header") => collect(&arg, Group::Head(range.end), found)?,
                    Some("footer") => collect(&arg, Group::Foot, found)?,
                    Some("hline" | "vline") => {}
                    Some("cell") => {
                        let args = child(&arg, SyntaxKind::Args)?;
                        let is_text = |it: &LinkedNode<'_>| it.kind() == SyntaxKind::ContentBlock;
                        found.push(Cell {
                            body: args.children().find(is_text),
                            size: size_of(&args),
                            fill: fill_of(&arg),
                            ..plain(None)
                        });
                    }
                    _ => found.push(plain(None)),
                }
            }
            _ => found.push(plain(None)),
        }
    }
    Some(())
}

fn size_of(args: &LinkedNode<'_>) -> Option<(usize, usize)> {
    if named(args, "x").or_else(|| named(args, "y")).is_some() {
        return None;
    }
    let count = |name| match named(args, name) {
        Some(value) if value.kind() == SyntaxKind::Int => {
            value.leaf_text().parse().ok().filter(|it| *it > 0)
        }
        Some(_) => None,
        None => Some(1),
    };
    Some((count("colspan")?, count("rowspan")?))
}

/// The value of the argument `name`.
fn named<'a>(args: &LinkedNode<'a>, name: &str) -> Option<LinkedNode<'a>> {
    let is_it = |it: &LinkedNode<'_>| {
        let first = it.children().next();
        it.kind() == SyntaxKind::Named && first.is_some_and(|it| it.leaf_text() == name)
    };
    args.children().find(is_it)?.children().next_back()
}

/// What only sets the parts of a list apart.
fn is_sign(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::LeftParen
            | SyntaxKind::RightParen
            | SyntaxKind::Comma
            | SyntaxKind::Space
            | SyntaxKind::LineComment
            | SyntaxKind::BlockComment
    )
}

/// The parts of a list in brackets: `(1fr, auto)`.
fn items<'a>(list: &LinkedNode<'a>) -> Vec<LinkedNode<'a>> {
    let inside = list
        .children()
        .take_while(|it| it.kind() != SyntaxKind::RightParen);
    inside.filter(|it| !is_sign(it.kind())).collect()
}

/// How many columns there are, and the text that says so.
enum Columns {
    Count(Range<usize>, usize),
    Each(Range<usize>, Vec<Range<usize>>),
}

impl Columns {
    fn read(args: &LinkedNode<'_>) -> Option<Self> {
        let value = named(args, "columns")?;
        match value.kind() {
            SyntaxKind::Int => Some(Self::Count(
                value.range(),
                value.leaf_text().parse().ok().filter(|it| *it > 0)?,
            )),
            SyntaxKind::Array => {
                let items = items(&value);
                let is_spread = items.iter().any(|it| it.kind() == SyntaxKind::Spread);
                let items: Vec<_> = items.iter().map(LinkedNode::range).collect();
                (!is_spread && !items.is_empty()).then(|| Self::Each(value.range(), items))
            }
            _ => None,
        }
    }

    fn count(&self) -> usize {
        match self {
            Self::Count(_, count) => *count,
            Self::Each(_, items) => items.len(),
        }
    }
}

/// Where a cell is, and how much it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spot {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Spot {
    fn covers(&self, x: usize, y: usize) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }

    fn meets(&self, other: &Self) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }

    fn is_in(&self, other: &Self) -> bool {
        other.covers(self.x, self.y) && other.covers(self.x + self.w - 1, self.y + self.h - 1)
    }

    /// Without what it has of the rows (or columns) `gone`; none if that is
    /// all of it.
    fn without(length: (usize, usize), gone: &Range<usize>) -> Option<(usize, usize)> {
        let (start, size) = length;
        let end = start + size;
        let lost = end.min(gone.end).saturating_sub(start.max(gone.start));
        let before = start.min(gone.end).saturating_sub(start.min(gone.start));
        (lost < size).then_some((start - before, size - lost))
    }
}

/// Where the cells are, as Typst puts them: each in the next free place.
/// `None` if one does not fit there.
fn places(cells: &[Cell<'_>], columns: usize) -> Option<Vec<Spot>> {
    let mut spots: Vec<Spot> = Vec::new();
    let mut next = 0;
    for cell in cells {
        let (w, h) = cell.size?;
        let is_taken = |at: usize| spots.iter().any(|it| it.covers(at % columns, at / columns));
        while is_taken(next) {
            next += 1;
        }
        let (x, y) = (next % columns, next / columns);
        let spot = Spot { x, y, w, h };
        if x + w > columns || spots.iter().any(|it| it.meets(&spot)) {
            return None;
        }
        spots.push(spot);
        next += w;
    }
    Some(spots)
}

/// What the cells of `call` cover, and what they can.
pub(super) fn spans(call: &LinkedNode<'_>, cells: &[Cell<'_>]) -> Vec<Option<Span>> {
    let columns = child(call, SyntaxKind::Args).and_then(|args| Columns::read(&args));
    let spots = columns.and_then(|columns| places(cells, columns.count()).zip(Some(columns)));
    let Some((spots, columns)) = spots else {
        return vec![None; cells.len()];
    };
    let can = |i, way| merged(cells, &spots, columns.count(), i, way).is_some();
    let span = |(i, cell): (usize, &Cell<'_>)| {
        Some(Span {
            columns: spots[i].w,
            rows: spots[i].h,
            fill: cell.fill.clone(),
            right: can(i, false),
            down: can(i, true),
        })
    };
    cells.iter().enumerate().map(span).collect()
}

/// Which lines the table `call` has, if it says so in one of our ways.
pub(super) fn lines(call: &LinkedNode<'_>) -> Option<Lines> {
    let Some(value) = named(&child(call, SyntaxKind::Args)?, "stroke") else {
        return Some(Lines::Theme);
    };
    let text = value.get().full_text();
    [Lines::All, Lines::Rows, Lines::None]
        .into_iter()
        .find(|it| it.code() == Some(text.as_str()))
}

/// The place of the cell `i` once it took in what is beside or below it, and
/// the cells that go into it.
fn merged(
    cells: &[Cell<'_>],
    spots: &[Spot],
    columns: usize,
    i: usize,
    is_down: bool,
) -> Option<(Spot, Vec<usize>)> {
    let own = spots[i];
    let mut other = if is_down {
        Spot {
            y: own.y + own.h,
            h: 1,
            ..own
        }
    } else {
        Spot {
            x: own.x + own.w,
            w: 1,
            ..own
        }
    };
    if other.x >= columns {
        return None;
    }
    let first = spots.iter().filter(|it| it.meets(&other));
    if is_down {
        other.h = first
            .map(|it| (it.y + it.h).saturating_sub(other.y))
            .max()?;
    } else {
        other.w = first
            .map(|it| (it.x + it.w).saturating_sub(other.x))
            .max()?;
    }
    let met: Vec<usize> = (0..spots.len())
        .filter(|at| spots[*at].meets(&other))
        .collect();
    let is_whole = met
        .iter()
        .map(|at| spots[*at].w * spots[*at].h)
        .sum::<usize>()
        == other.w * other.h;
    let can = |at: &usize| {
        spots[*at].is_in(&other) && cells[*at].group == cells[i].group && cells[*at].body.is_some()
    };
    let spot = if is_down {
        Spot {
            h: own.h + other.h,
            ..own
        }
    } else {
        Spot {
            w: own.w + other.w,
            ..own
        }
    };
    (is_whole && cells[i].body.is_some() && met.iter().all(can)).then_some((spot, met))
}

/// A cell of the table as it will be.
struct Entry {
    /// The cell it was; none if it is new, or stands elsewhere in the text.
    old: Option<usize>,
    /// What stands there now, if it is not the old text.
    text: Option<String>,
    /// What is in it, if that can be written in.
    runs: Option<Vec<Run>>,
    spot: Spot,
    group: Group,
}

/// `source`, a call or a cell without one, with other arguments. Only a cell
/// (`callee`) that says nothing else goes without its command.
fn with_args(source: &str, callee: Option<&str>, args: &[(&str, Option<String>)]) -> String {
    let mut text = source.to_owned();
    for (name, value) in args {
        text = with_arg(&text, callee, name, value.as_deref()).unwrap_or(text);
    }
    text
}

fn with_arg(source: &str, callee: Option<&str>, name: &str, value: Option<&str>) -> Option<String> {
    let root = parse_code(source);
    let root = LinkedNode::new(&root);
    let call = child(&root, SyntaxKind::FuncCall).filter(|call| {
        let own = call.children().next().map(|it| it.get().full_text());
        callee.is_none_or(|callee| own.is_some_and(|own| own == callee))
    });
    let Some(call) = call else {
        let (value, callee) = (value?, callee?);
        return Some(if source.starts_with('[') {
            format!("{callee}({name}: {value}){source}")
        } else {
            format!("{callee}({name}: {value}, {source})")
        });
    };
    let args = child(&call, SyntaxKind::Args)?;
    let all = if child(&args, SyntaxKind::LeftParen).is_some() {
        items(&args)
    } else {
        Vec::new()
    };
    let is_named = |it: &LinkedNode<'_>| it.kind() == SyntaxKind::Named;
    let put = |range: Range<usize>, new: &str| {
        Some([&source[..range.start], new, &source[range.end..]].concat())
    };
    match (named(&args, name), value) {
        (Some(old), Some(value)) => put(old.range(), value),
        (None, None) => None,
        (None, Some(value)) => match (all.iter().rfind(|it| is_named(it)), all.first()) {
            (Some(last), _) => put(
                last.range().end..last.range().end,
                &format!(", {name}: {value}"),
            ),
            (None, Some(first)) => put(
                first.range().start..first.range().start,
                &format!("{name}: {value}, "),
            ),
            (None, None) => match child(&args, SyntaxKind::RightParen) {
                Some(end) => put(
                    end.range().start..end.range().start,
                    &format!("{name}: {value}"),
                ),
                None => put(
                    args.range().start..args.range().start,
                    &format!("({name}: {value})"),
                ),
            },
        },
        (Some(old), None) => {
            let i = all
                .iter()
                .position(|it| it.range().end == old.range().end)?;
            let is_block = |it: &LinkedNode<'_>| it.kind() == SyntaxKind::ContentBlock;
            let rest = args.children().filter(|it| !is_sign(it.kind()));
            let rest: Vec<_> = rest.filter(|it| it.range() != all[i].range()).collect();
            if let ([body], Some(_)) = (rest.as_slice(), callee)
                && is_block(body)
            {
                return Some(source[body.range()].to_owned());
            }
            match (i.checked_sub(1), all.get(i + 1)) {
                (Some(before), _) => put(all[before].range().end..all[i].range().end, ""),
                (None, Some(next)) => put(all[i].range().start..next.range().start, ""),
                (None, None) => put(all[i].range(), ""),
            }
        }
    }
}

/// Without the parts `gone` of a list: with the commas after them, or the one
/// before if they are the last.
fn cut(items: &[Range<usize>], gone: &Range<usize>) -> Range<usize> {
    match items.get(gone.end) {
        Some(next) => items[gone.start].start..next.start,
        None => items[gone.start - 1].end..items[gone.end - 1].end,
    }
}

impl Page<'_> {
    /// Changes the cell at `start`, or the row or column it is in.
    pub(super) fn cells(&self, start: usize, what: &Cells) -> Result<Change, Refused> {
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
        let args = child(&call, SyntaxKind::Args).ok_or(Refused::Unsaid)?;
        if let Some(gathered) = self.gathered(&call, &args) {
            return self.cells_in(&gathered, call.range(), at.0, cell, what);
        }
        if let Cells::Lines(lines) = what {
            return self.lines(at, &call, *lines);
        }

        let cells = cells(&call).ok_or(Refused::Unsaid)?;
        let columns = Columns::read(&args).ok_or(Refused::Unsaid)?;
        let spots = places(&cells, columns.count()).ok_or(Refused::Unsaid)?;
        let table = Table {
            page: self,
            block,
            args,
            cells,
            columns,
            spots,
        };
        let (entries, mut edits, (x, y)) = table.done(cell, what)?;
        table.edit(&entries, &mut edits)?;

        let said: Vec<Said> = entries
            .iter()
            .filter_map(|it| it.runs.clone().map(Said::Runs))
            .collect();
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
        // The cursor goes to the cell that is in this place now.
        let place = entries.iter().position(|it| it.spot.covers(x, y));
        self.go_to(&mut change, place);
        Ok(change)
    }

    /// Only the field of the cell `place` is named.
    fn go_to(&self, change: &mut Change, place: Option<usize>) {
        let after = read::blocks(&self.with(change));
        let mut fields = after.iter().flat_map(|it| &it.fields);
        let field = fields
            .find(|it| it.cell.is_some() && it.cell == place && change.fields.contains(&it.start));
        change.fields = field.map(|it| it.start).into_iter().collect();
    }

    /// The page with the cells behind the brackets of `call` in them:
    /// `#grid(columns: 2)[a][b]`. None if there are none.
    fn gathered(&self, call: &LinkedNode<'_>, args: &LinkedNode<'_>) -> Option<String> {
        let open = child(args, SyntaxKind::LeftParen)?.range().end;
        let close = child(args, SyntaxKind::RightParen)?.range();
        let behind = args.children().filter(|it| it.range().start >= close.end);
        let behind: Vec<_> = behind.map(|it| &self.text[it.range()]).collect();
        let inside = self.text[open..close.start].trim_end();
        let inside = inside.strip_suffix(',').unwrap_or(inside);
        (!behind.is_empty()).then(|| {
            let (before, after) = (&self.text[..open], &self.text[call.range().end..]);
            let comma = if inside.is_empty() { "" } else { ", " };
            [before, inside, comma, &behind.join(", "), ")", after].concat()
        })
    }

    /// What `what` does to the page `text`, whose block at `range` says the
    /// same as the one here.
    fn cells_in(
        &self,
        text: &str,
        range: Range<usize>,
        block: usize,
        cell: usize,
        what: &Cells,
    ) -> Result<Change, Refused> {
        let page = Page::new(text);
        let is_same =
            super::change::said(text, &page.blocks) == super::change::said(self.text, &self.blocks);
        let fields = page.blocks.get(block).map(|it| it.fields.as_slice());
        let field = fields.and_then(|it| it.iter().find(|it| it.cell == Some(cell)));
        let field = field.filter(|_| is_same).ok_or(Refused::Unsaid)?;
        let change = page.cells(field.start, what)?;
        let after = page.with(&change);
        let rest = self.text.len() - range.end;
        Ok(Change {
            text: after[range.start..after.len() - rest].to_owned(),
            start: range.start,
            end: range.end,
            ..change
        })
    }

    fn lines(
        &self,
        at: (usize, usize),
        call: &LinkedNode<'_>,
        lines: Lines,
    ) -> Result<Change, Refused> {
        let block = &self.blocks[at.0];
        let new = with_args(
            &self.text[call.range()],
            None,
            &[("stroke", lines.code().map(str::to_owned))],
        );
        let said: Vec<_> = block
            .fields
            .iter()
            .map(|it| Said::Runs(it.runs.clone()))
            .collect();
        let from = self.count_before((at.0, 0));
        let mut change = self.checked(from, said.len(), &said, |_| (call.range(), new.clone()))?;
        self.go_to(&mut change, block.fields[at.1].cell);
        Ok(self.smallest(change))
    }
}

struct Table<'a> {
    page: &'a Page<'a>,
    block: &'a Block,
    args: LinkedNode<'a>,
    cells: Vec<Cell<'a>>,
    columns: Columns,
    spots: Vec<Spot>,
}

type Edits = Vec<(Range<usize>, String)>;
/// The cells, what changes besides them, and where the cursor goes to.
type Done = (Vec<Entry>, Edits, (usize, usize));

impl Table<'_> {
    fn runs(&self, cell: usize) -> Option<Vec<Run>> {
        let field = self.block.fields.iter().find(|it| it.cell == Some(cell));
        field.map(|it| it.runs.clone())
    }

    /// The cell as it stands now, with other arguments.
    fn text(&self, cell: usize, args: &[(&str, Option<String>)]) -> String {
        let callee = match self.block.kind {
            BlockKind::Table => "table.cell",
            _ => "grid.cell",
        };
        with_args(
            &self.page.text[self.cells[cell].range.clone()],
            Some(callee),
            args,
        )
    }

    /// The part of the table the row `y` is in; none if it is in several.
    fn group(&self, y: usize) -> Option<Group> {
        let own = self.spots.iter().zip(&self.cells);
        let mut own = own.filter(|(spot, _)| (spot.y..spot.y + spot.h).contains(&y));
        let group = own.next()?.1.group;
        own.all(|(_, cell)| cell.group == group).then_some(group)
    }

    /// The table after `what` is done to the cell `i`, what changes besides
    /// the cells, and the place the cursor goes to.
    fn done(&self, i: usize, what: &Cells) -> Result<Done, Refused> {
        let columns = self.columns.count();
        let rows = self.spots.iter().map(|it| it.y + it.h).max().unwrap_or(0);
        let own = self.spots[i];
        let mut edits = Vec::new();
        let mut entries: Vec<Entry> = (0..self.cells.len())
            .map(|i| Entry {
                old: Some(i),
                text: None,
                runs: self.runs(i),
                spot: self.spots[i],
                group: self.cells[i].group,
            })
            .collect();
        let empty = |x, y, group| Entry {
            old: None,
            text: None,
            runs: Some(Vec::new()),
            spot: Spot { x, y, w: 1, h: 1 },
            group,
        };
        // Typst fills the end of a table that is not whole.
        for y in 0..rows {
            for x in 0..columns {
                if !entries.iter().any(|it| it.spot.covers(x, y)) {
                    entries.push(empty(x, y, self.group(y).ok_or(Refused::Unsaid)?));
                }
            }
        }

        let mut to = (own.x, own.y);
        match what {
            Cells::RowBefore | Cells::RowAfter => {
                let at = own.y + if *what == Cells::RowAfter { own.h } else { 0 };
                let above = at.checked_sub(1).map(|y| self.group(y));
                let below = (at < rows).then(|| self.group(at));
                let group = match (above, below) {
                    (None, Some(Some(Group::Head(_)))) | (Some(Some(Group::Foot)), None) => {
                        return Err(Refused::Nothing);
                    }
                    (Some(a), Some(b)) if a == b => a.ok_or(Refused::Unsaid)?,
                    _ => Group::Body,
                };
                for it in &mut entries {
                    if it.spot.y >= at {
                        it.spot.y += 1;
                    } else if it.spot.y + it.spot.h > at {
                        it.spot.h += 1;
                    }
                }
                for x in 0..columns {
                    if !entries.iter().any(|it| it.spot.covers(x, at)) {
                        entries.push(empty(x, at, group));
                    }
                }
                to.1 = at;
            }
            Cells::ColumnBefore | Cells::ColumnAfter => {
                let is_after = *what == Cells::ColumnAfter;
                let at = own.x + if is_after { own.w } else { 0 };
                for it in &mut entries {
                    if it.spot.x >= at {
                        it.spot.x += 1;
                    } else if it.spot.x + it.spot.w > at {
                        it.spot.w += 1;
                    }
                }
                for y in 0..rows {
                    if !entries.iter().any(|it| it.spot.covers(at, y)) {
                        entries.push(empty(at, y, self.group(y).ok_or(Refused::Unsaid)?));
                    }
                }
                let beside = |items: &[Range<usize>]| match items.get(at) {
                    Some(next) if !is_after => (next.start..next.start, "auto, ".to_owned()),
                    _ => (items[at - 1].end..items[at - 1].end, ", auto".to_owned()),
                };
                match &self.columns {
                    Columns::Count(range, _) => {
                        edits.push((range.clone(), (columns + 1).to_string()));
                    }
                    Columns::Each(_, items) => edits.push(beside(items)),
                }
                if let Some((_, items)) = self.aligns() {
                    edits.push(beside(&items));
                }
                to.0 = at;
            }
            Cells::RowRemove => {
                let gone = own.y..own.y + own.h;
                if matches!(self.cells[i].group, Group::Head(_)) || gone.len() == rows {
                    return Err(Refused::Nothing);
                }
                entries.retain_mut(|it| {
                    let is_moved = gone.contains(&it.spot.y);
                    let Some((y, h)) = Spot::without((it.spot.y, it.spot.h), &gone) else {
                        return false;
                    };
                    (it.spot.y, it.spot.h) = (y, h);
                    // The next row starts with other cells: it goes there.
                    if is_moved && let Some(old) = it.old.take() {
                        let size = |it: usize| (it > 1).then(|| it.to_string());
                        it.text = Some(self.text(old, &[("rowspan", size(h))]));
                    }
                    true
                });
                to.1 = own.y.min(rows - gone.len() - 1);
            }
            Cells::ColumnRemove => {
                let gone = own.x..own.x + own.w;
                if gone.len() == columns {
                    return Err(Refused::Nothing);
                }
                entries.retain_mut(|it| match Spot::without((it.spot.x, it.spot.w), &gone) {
                    Some((x, w)) => {
                        (it.spot.x, it.spot.w) = (x, w);
                        true
                    }
                    None => false,
                });
                let left = columns - gone.len();
                match &self.columns {
                    Columns::Count(range, _) => edits.push((range.clone(), left.to_string())),
                    // A list of one needs its comma.
                    Columns::Each(range, _) if left == 1 => {
                        edits.push((range.clone(), "1".to_owned()))
                    }
                    Columns::Each(_, items) => edits.push((cut(items, &gone), String::new())),
                }
                if let Some((range, items)) = self.aligns() {
                    if left == 1 {
                        let left = &items[if gone.start == 0 { columns - 1 } else { 0 }];
                        edits.push((range, self.page.text[left.clone()].to_owned()));
                    } else {
                        edits.push((cut(&items, &gone), String::new()));
                    }
                }
                to.0 = own.x.min(left - 1);
            }
            Cells::MergeRight | Cells::MergeDown => {
                let is_down = *what == Cells::MergeDown;
                let (spot, met) = merged(&self.cells, &self.spots, columns, i, is_down)
                    .ok_or(Refused::Nothing)?;
                self.join(&mut entries[i], i, &met)?;
                entries[i].spot = spot;
                entries.retain(|it| it.old.is_none_or(|old| !met.contains(&old)));
            }
            Cells::Split => {
                if own.w * own.h == 1 {
                    return Err(Refused::Nothing);
                }
                (entries[i].spot.w, entries[i].spot.h) = (1, 1);
                for y in own.y..own.y + own.h {
                    let others = (own.x..own.x + own.w).filter(|x| (*x, y) != (own.x, own.y));
                    entries.extend(others.map(|x| empty(x, y, self.cells[i].group)));
                }
            }
            Cells::Fill { color, to } => {
                if !color.as_deref().is_none_or(is_color) {
                    return Err(Refused::Unsaid);
                }
                // Only a breath of it: the words stay readable, light or dark.
                let fill = color.as_ref().map(|it| format!("rgb(\"{it}33\")"));
                for it in &mut entries {
                    let is_in = match to {
                        Reach::Cell => it.old == Some(i),
                        Reach::Row => (own.y..own.y + own.h).contains(&it.spot.y),
                        Reach::Column => (own.x..own.x + own.w).contains(&it.spot.x),
                    };
                    if let (true, Some(old)) = (is_in, it.old) {
                        it.text = Some(self.text(old, &[("fill", fill.clone())]));
                    }
                }
            }
            Cells::Lines(_) => return Err(Refused::Nothing),
        }
        entries.sort_by_key(|it| (it.spot.y, it.spot.x));
        Ok((entries, edits, to))
    }

    /// The list that says how each column is aligned, and its parts.
    fn aligns(&self) -> Option<(Range<usize>, Vec<Range<usize>>)> {
        let align = named(&self.args, "align").filter(|it| it.kind() == SyntaxKind::Array)?;
        let items: Vec<_> = items(&align).iter().map(LinkedNode::range).collect();
        (items.len() == self.columns.count()).then(|| (align.range(), items))
    }

    /// `entry`, the cell `i`, also says what the cells `others` say, each on
    /// a line of its own.
    fn join(&self, entry: &mut Entry, i: usize, others: &[usize]) -> Result<(), Refused> {
        let own = &self.cells[i];
        let mut runs = Vec::new();
        let mut words = Vec::new();
        for at in std::iter::once(&i).chain(others) {
            let new = self.runs(*at).ok_or(Refused::Unsaid)?;
            if new.is_empty() {
                continue;
            }
            if !runs.is_empty() {
                runs.push(Run::atom(BREAK, (0, 0), &Marks::default()));
            }
            runs.extend(new);
            let body = self.cells[*at]
                .body
                .as_ref()
                .ok_or(Refused::Unsaid)?
                .range();
            words.push(self.page.text[body.start + 1..body.end - 1].trim());
        }
        if self.runs(i).as_ref() == Some(&runs) {
            return Ok(());
        }
        let body = own.body.as_ref().ok_or(Refused::Unsaid)?.range();
        let (before, after) = (
            &self.page.text[own.range.start..body.start],
            &self.page.text[body.end..own.range.end],
        );
        entry.text = Some(format!("{before}[{}]{after}", words.join(" \\ ")));
        entry.runs = Some(tidy(&runs));
        Ok(())
    }

    /// The changes of the text that make its cells `entries`.
    fn edit(&self, entries: &[Entry], edits: &mut Edits) -> Result<(), Refused> {
        let range = |i: usize| self.cells[i].range.clone();
        let is_kept = |i: usize| entries.iter().any(|it| it.old == Some(i));
        let is_near = |a: usize, b: usize| self.cells[a].group == self.cells[b].group;

        // How much of the table a cell covers.
        for it in entries {
            let Some(old) = it.old else { continue };
            let was = self.spots[old];
            let mut text = it
                .text
                .clone()
                .unwrap_or_else(|| self.page.text[range(old)].to_owned());
            let callee = if self.block.kind == BlockKind::Table {
                "table.cell"
            } else {
                "grid.cell"
            };
            for (name, was, now) in [("colspan", was.w, it.spot.w), ("rowspan", was.h, it.spot.h)] {
                if was != now {
                    let size = (now > 1).then(|| now.to_string());
                    text = with_args(&text, Some(callee), &[(name, size)]);
                }
            }
            if text != self.page.text[range(old)] {
                edits.push((range(old), text));
            }
        }

        // The cells that go, with the commas between them.
        let mut at = 0;
        while at < self.cells.len() {
            if is_kept(at) {
                at += 1;
                continue;
            }
            let first = at;
            while at < self.cells.len() && !is_kept(at) && is_near(first, at) {
                at += 1;
            }
            let last = at - 1;
            let next = Some(at).filter(|it| *it < self.cells.len() && is_near(first, *it));
            let before = first.checked_sub(1).filter(|it| is_near(first, *it));
            let row = |i: usize| self.spots[i].y;
            let is_line = before.is_none_or(|it| row(it) != row(first));
            let gone = match (next, before) {
                (Some(next), None) => range(first).start..range(next).start,
                (Some(next), _) if is_line || row(next) == row(last) => {
                    range(first).start..range(next).start
                }
                (_, Some(before)) => range(before).end..range(last).end,
                (None, None) => match (self.cells[first].group, self.head()) {
                    (Group::Body, Some(head)) => head..range(last).end,
                    _ => return Err(Refused::Unsaid),
                },
            };
            edits.push((gone, String::new()));
        }

        // Those that come.
        let mut at = 0;
        while at < entries.len() {
            if entries[at].old.is_some() {
                at += 1;
                continue;
            }
            let first = at;
            let group = entries[first].group;
            while at < entries.len() && entries[at].old.is_none() && entries[at].group == group {
                at += 1;
            }
            let near = |it: &&Entry| it.group == group && it.old.is_some();
            let before = first.checked_sub(1).map(|it| &entries[it]).filter(near);
            let next = entries.get(at).filter(near);
            let gap = |a: usize, b: usize| if a == b { ", " } else { ",\n  " };
            let mut text = String::new();
            let mut row = entries[first].spot.y;
            for (i, it) in entries[first..at].iter().enumerate() {
                if i > 0 {
                    text.push_str(gap(row, it.spot.y));
                }
                row = it.spot.y;
                text.push_str(it.text.as_deref().unwrap_or("[]"));
            }
            let start = entries[first].spot.y;
            let is_beside = |it: &Entry, y: usize| it.spot.y == y;
            let is_next = next.is_some_and(|it| is_beside(it, row))
                && !before.is_some_and(|it| is_beside(it, start));
            let (place, text) = match (before, next, self.head()) {
                (None, Some(next), _) | (Some(_), Some(next), _) if is_next || before.is_none() => {
                    let old = next.old.expect("it is an old one");
                    (range(old).start, format!("{text}{}", gap(row, next.spot.y)))
                }
                (Some(before), ..) => {
                    let old = before.old.expect("it is an old one");
                    (
                        range(old).end,
                        format!("{}{text}", gap(before.spot.y, start)),
                    )
                }
                (None, _, Some(head)) if group == Group::Body => (head, format!(",\n  {text}")),
                _ => return Err(Refused::Unsaid),
            };
            edits.push((place..place, text));
        }

        edits.sort_by_key(|(range, _)| (range.start, range.end));
        // Something else is between the cells.
        if edits.windows(2).any(|two| two[0].0.end > two[1].0.start) {
            return Err(Refused::Unsaid);
        }
        Ok(())
    }

    /// Where the header ends.
    fn head(&self) -> Option<usize> {
        self.cells.iter().find_map(|it| match it.group {
            Group::Head(end) => Some(end),
            _ => None,
        })
    }
}
