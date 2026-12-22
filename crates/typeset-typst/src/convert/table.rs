//! Tables and grids, using the cell grid Typst itself resolves (positions,
//! spans, header and footer rows).

use std::ops::Range;
use std::sync::Arc;

use typeset_html::Element;
use typst_library::diag::SourceResult;
use typst_library::foundations::{Packed, Smart, StyleChain};
use typst_library::introspection::SplitLocator;
use typst_library::layout::resolve::{Cell, CellGrid, Entry, Header, Line, LinePosition};
use typst_library::layout::{Abs, Alignment, GridCell, GridElem, HAlignment, Sides};
use typst_library::model::{TableCell, TableElem};
use typst_library::visualize::Stroke;

use super::style::{background, border, padding};
use super::{Converter, Mode};

impl Converter<'_, '_> {
    pub(super) fn table(
        &mut self,
        locator: &mut SplitLocator<'_>,
        elem: &Packed<TableElem>,
        styles: StyleChain<'_>,
    ) -> SourceResult<Element> {
        let Some(grid) = elem.grid.as_deref() else {
            // Only missing if the table was never prepared; render nothing.
            return Ok(Element::new("table"));
        };
        let columns = grid.non_gutter_column_count();
        let rows: Vec<&[Entry]> = grid.entries.chunks(columns.max(1)).collect();
        let header_range = |header: &Header| -> Range<usize> {
            if grid.has_gutter {
                header.range.start / 2..header.range.end.div_ceil(2)
            } else {
                header.range.clone()
            }
        };

        // Consecutive headers at the very top form the <thead>.
        let mut thead_end = 0;
        let leading_headers = grid
            .headers
            .iter()
            .take_while(|header| {
                let range = header_range(header);
                let consecutive = range.start == thead_end;
                if consecutive {
                    thead_end = range.end;
                }
                consecutive
            })
            .count();

        // The footer forms the <tfoot>.
        let tfoot_start = grid
            .footer
            .as_ref()
            .map(|footer| {
                if grid.has_gutter {
                    footer.start.div_ceil(2)
                } else {
                    footer.start
                }
            })
            .unwrap_or(rows.len())
            .max(thead_end);

        // A table without a stroke of its own keeps the theme's lines.
        let lines = Lines {
            grid,
            columns,
            rows: rows.len(),
            head: thead_end,
            own: elem.stroke.get_cloned(styles)
                != StyleChain::default().get_cloned(TableElem::stroke),
        };

        let mut thead = Element::new("thead");
        let mut tbody = Element::new("tbody");
        let mut tfoot = Element::new("tfoot");
        let mut next_header = leading_headers;

        for (y, row) in rows.iter().enumerate() {
            if y < thead_end {
                thead = thead.child(self.row(locator, row, y, &lines, "th", styles)?);
            } else if y >= tfoot_start {
                tfoot = tfoot.child(self.row(locator, row, y, &lines, "td", styles)?);
            } else {
                // Repeated headers in the middle of the table stay header cells.
                let in_header = grid
                    .headers
                    .get(next_header)
                    .map(|header| header_range(header))
                    .is_some_and(|range| {
                        let inside = range.contains(&y);
                        if inside && y + 1 == range.end {
                            next_header += 1;
                        }
                        inside
                    });
                let tag = if in_header { "th" } else { "td" };
                tbody = tbody.child(self.row(locator, row, y, &lines, tag, styles)?);
            }
        }

        let mut table = Element::new("table");
        // Cells side by side share a line; with space between them (the
        // browser's default) it would be drawn twice.
        if !grid.has_gutter && lines.any() {
            table = table.attr("style", "border-collapse: collapse");
        }
        if !thead.child_nodes().is_empty() {
            table = table.child(thead);
        }
        table = table.child(tbody);
        if !tfoot.child_nodes().is_empty() {
            table = table.child(tfoot);
        }
        Ok(table)
    }

    fn row(
        &mut self,
        locator: &mut SplitLocator<'_>,
        row: &[Entry],
        y: usize,
        lines: &Lines<'_>,
        tag: &'static str,
        styles: StyleChain<'_>,
    ) -> SourceResult<Element> {
        let mut tr = Element::new("tr");
        let scope = y < lines.head;
        // Merged entries (covered by a span) have no cell of their own.
        for (x, cell) in row.iter().enumerate() {
            let Some(cell) = cell.as_cell() else { continue };
            let body = match cell.body.to_packed::<TableCell>() {
                Some(table_cell) => &table_cell.body,
                None => &cell.body,
            };
            let children =
                self.block_children(locator.next(&body.span()), body, styles, Mode::Fragment)?;
            let mut td = Element::new(tag);
            if scope {
                td = td.attr("scope", "col");
            }
            if cell.colspan.get() > 1 {
                td = td.attr("colspan", cell.colspan.to_string());
            }
            if cell.rowspan.get() > 1 {
                td = td.attr("rowspan", cell.rowspan.to_string());
            }
            let mut css = Vec::new();
            if let Some(table_cell) = cell.body.to_packed::<TableCell>() {
                css.extend(cell_align(table_cell.align.get(styles)));
            }
            css.extend(background(&cell.fill, styles));
            css.extend(lines.css(cell, x, y));
            if !css.is_empty() {
                td = td.attr("style", css.join("; "));
            }
            tr = tr.child(td.children(children));
        }
        Ok(tr)
    }

    /// `<div class="grid" data-columns="N">` with a `<div>` per cell, in
    /// reading order. A grid is layout, so the theme lays it out with CSS
    /// (`.grid[data-columns="2"]`); spans become `data-colspan` and
    /// `data-rowspan`.
    pub(super) fn grid(
        &mut self,
        locator: &mut SplitLocator<'_>,
        elem: &Packed<GridElem>,
        styles: StyleChain<'_>,
    ) -> SourceResult<Element> {
        let mut div = Element::new("div").attr("class", "grid");
        let Some(grid) = elem.grid.as_deref() else {
            // Only missing if the grid was never prepared; render nothing.
            return Ok(div);
        };
        div = div.attr("data-columns", grid.non_gutter_column_count().to_string());
        // Merged entries (covered by a span) have no cell of their own.
        for cell in grid.entries.iter().filter_map(Entry::as_cell) {
            let body = match cell.body.to_packed::<GridCell>() {
                Some(grid_cell) => &grid_cell.body,
                None => &cell.body,
            };
            let children =
                self.block_children(locator.next(&body.span()), body, styles, Mode::Fragment)?;
            let mut item = Element::new("div");
            if cell.colspan.get() > 1 {
                item = item.attr("data-colspan", cell.colspan.to_string());
            }
            if cell.rowspan.get() > 1 {
                item = item.attr("data-rowspan", cell.rowspan.to_string());
            }
            let fill = background(&cell.fill, styles);
            let mut css = Vec::new();
            if let Some(grid_cell) = cell.body.to_packed::<GridCell>() {
                css.extend(cell_align(grid_cell.align.get(styles)));
                // Without a background, the space around is the theme's.
                if fill.is_some()
                    && let Smart::Custom(inset) = grid_cell.inset.get(styles)
                {
                    let sides = [inset.top, inset.right, inset.bottom, inset.left];
                    css.extend(padding(sides.map(Option::unwrap_or_default)));
                }
            }
            css.extend(fill);
            if !css.is_empty() {
                item = item.attr("style", css.join("; "));
            }
            div = div.child(item.children(children));
        }
        Ok(div)
    }
}

/// The lines of a table, as borders of its cells.
struct Lines<'a> {
    grid: &'a CellGrid,
    columns: usize,
    rows: usize,
    /// How many rows the `<thead>` has.
    head: usize,
    /// Whether the author gave the table a stroke; otherwise its lines are the
    /// theme's, except where a cell or a line says something.
    own: bool,
}

/// What the author wants on one side of a cell: a line, or none.
type Side<'a> = Option<&'a Arc<Stroke<Abs>>>;

impl Lines<'_> {
    /// Whether the author decides about any line.
    fn any(&self) -> bool {
        let grid = self.grid;
        let mut lines = grid.hlines.iter().chain(&grid.vlines);
        let mut cells = grid.entries.iter().filter_map(Entry::as_cell);
        self.own
            || lines.any(|lines| !lines.is_empty())
            || cells.any(|cell| {
                let own = &cell.stroke_overridden;
                own.top || own.right || own.bottom || own.left
            })
    }

    /// The borders of `cell` at column `x`, row `y`, where the theme does not
    /// decide. Both cells at an edge get the same border: in a table with
    /// collapsed borders the wider one would win.
    fn css(&self, cell: &Cell, x: usize, y: usize) -> Vec<String> {
        let (right, bottom) = (x + cell.colspan.get(), y + cell.rowspan.get());
        let grid = self.grid;
        let sides = [
            (
                "top",
                line(&grid.hlines, y, x, LinePosition::Before),
                self.stroke(cell, |s| s.top.as_ref(), |o| o.top),
                self.neighbour(
                    y.checked_sub(1),
                    Some(x),
                    |s| s.bottom.as_ref(),
                    |o| o.bottom,
                ),
            ),
            (
                "right",
                line(&grid.vlines, right - 1, y, LinePosition::After)
                    .or_else(|| self.line_before(&grid.vlines, right, self.columns, y)),
                self.stroke(cell, |s| s.right.as_ref(), |o| o.right),
                self.neighbour(Some(y), Some(right), |s| s.left.as_ref(), |o| o.left),
            ),
            (
                "bottom",
                line(&grid.hlines, bottom - 1, x, LinePosition::After)
                    .or_else(|| self.line_before(&grid.hlines, bottom, self.rows, x)),
                self.stroke(cell, |s| s.bottom.as_ref(), |o| o.bottom),
                self.neighbour(Some(bottom), Some(x), |s| s.top.as_ref(), |o| o.top),
            ),
            (
                "left",
                line(&grid.vlines, x, y, LinePosition::Before),
                self.stroke(cell, |s| s.left.as_ref(), |o| o.left),
                self.neighbour(Some(y), x.checked_sub(1), |s| s.right.as_ref(), |o| o.right),
            ),
        ];
        let sides = sides.map(|(name, line, (stroke, overridden), neighbour)| {
            // `hidden` also removes the other cell's border at that edge.
            let own = overridden.then_some(stroke);
            let css = match line.or(own).or(neighbour) {
                Some(stroke) => Some(stroke.map_or("hidden".to_owned(), |s| border(s))),
                // Without a stroke of the table, only the cell itself can have
                // taken its line away.
                None if self.own || stroke.is_none() => {
                    Some(stroke.map_or("none".to_owned(), |s| border(s)))
                }
                None => None,
            };
            (name, css)
        });
        if let Some(all) = &sides[0].1
            && sides.iter().all(|(_, css)| css.as_ref() == Some(all))
        {
            return vec![format!("border: {all}")];
        }
        sides
            .iter()
            .filter_map(|(name, css)| Some(format!("border-{name}: {}", css.as_ref()?)))
            .collect()
    }

    /// The stroke on one side of a cell, and whether the cell itself asks for it.
    fn stroke<'c>(
        &self,
        cell: &'c Cell,
        side: impl Fn(&'c Sides<Option<Arc<Stroke<Abs>>>>) -> Side<'c>,
        overridden: impl Fn(&Sides<bool>) -> bool,
    ) -> (Side<'c>, bool) {
        (side(&cell.stroke), overridden(&cell.stroke_overridden))
    }

    /// The stroke a cell next to this one asks for on the shared edge.
    fn neighbour<'c>(
        &'c self,
        y: Option<usize>,
        x: Option<usize>,
        side: impl Fn(&'c Sides<Option<Arc<Stroke<Abs>>>>) -> Side<'c>,
        overridden: impl Fn(&Sides<bool>) -> bool,
    ) -> Option<Side<'c>> {
        let (y, x) = (y?, x?);
        // With space between the cells, no edge is shared.
        if self.grid.has_gutter || x >= self.columns || y >= self.rows {
            return None;
        }
        let entries = &self.grid.entries;
        let cell = match entries.get(y * self.columns + x)? {
            Entry::Cell(cell) => cell,
            Entry::Merged { parent } => entries.get(*parent)?.as_cell()?,
        };
        let (stroke, own) = self.stroke(cell, side, overridden);
        own.then_some(stroke)
    }

    /// A line drawn before track `next`, seen from the track in front of it:
    /// on the table's edge, or when no space lies between.
    fn line_before<'l>(
        &self,
        lines: &'l [Vec<Line>],
        next: usize,
        end: usize,
        at: usize,
    ) -> Option<Side<'l>> {
        (next == end || !self.grid.has_gutter)
            .then(|| line(lines, next, at, LinePosition::Before))
            .flatten()
    }
}

/// The last line at a track that covers position `at`: a stroke, or `None`
/// for a line that removes the others.
fn line(lines: &[Vec<Line>], track: usize, at: usize, position: LinePosition) -> Option<Side<'_>> {
    lines
        .get(track)?
        .iter()
        .rev()
        .find(|line| {
            line.position == position
                && line.start <= at
                && line.end.is_none_or(|end| at < end.get())
        })
        .map(|line| line.stroke.as_ref())
}

/// `text-align` for a cell's resolved alignment, unless it is the start.
fn cell_align(align: Smart<Alignment>) -> Option<String> {
    match align.custom()?.x()? {
        HAlignment::Start => None,
        align => Some(super::style::text_align(align)),
    }
}
