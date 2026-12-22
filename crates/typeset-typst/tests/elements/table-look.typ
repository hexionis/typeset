// No stroke: the theme's lines.
#table(columns: 2, [a], [b])

// Colours: one, by position, of a cell; aligned as well.
#table(columns: 2, fill: yellow, [a], [b])
#table(columns: 2, fill: (x, y) => if y == 0 { navy }, align: right, table.header[a][b], [c], [d])
#table(columns: 2, table.cell(fill: red)[a], [b])

// Lines of the whole table: all, none, some.
#table(columns: 2, stroke: 2pt + red, [a], [b])
#table(columns: 2, stroke: none, [a], [b])
#table(columns: 2, stroke: (x: none, y: 1pt), [a], [b])

// Lines of one cell reach the cells next to it; the rest stays the theme's.
#table(columns: 3, [a], [b], [c], [d], table.cell(stroke: 2pt + blue)[e], [f], [g], [h], [i])
#table(columns: 2, table.cell(stroke: (right: none))[a], [b])

// Single lines: under the header, across some columns, at the edges.
#table(
  columns: 3,
  table.header[a][b][c],
  table.hline(stroke: 3pt),
  [d], [e], [f],
  table.hline(start: 1, end: 2, stroke: green),
  [g], [h], [i],
  table.hline(stroke: (paint: gray, dash: "dashed")),
  table.vline(x: 0, stroke: 2pt),
  table.vline(x: 3, start: 1, stroke: none),
)

// Merged cells: a line inside one is not drawn, one beside it is.
#table(
  columns: 2,
  table.cell(rowspan: 2)[a], [b],
  table.hline(stroke: 2pt),
  [c],
  table.cell(colspan: 2)[d],
)

// With space between the cells no edge is shared.
#table(columns: 2, gutter: 4pt, table.cell(stroke: 2pt)[a], [b], table.hline(stroke: red), [c], [d])

// A grid's cells: colour, with the space the author asked for.
#grid(columns: 2, fill: yellow, inset: 4pt, [a], grid.cell(fill: none)[b])
