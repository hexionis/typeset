#metadata((
  title: "What will not break",
  summary: "What a new version may change, and what it may not.",
  weight: 30,
  translation_key: "compatibility",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

A site should not need repairs because a tool got newer. So version numbers mean something:

#table(
  columns: (auto, auto, 1fr),
  table.header([From 1.1.0 to], [Name], [What to expect]),
  [`1.1.1`], [patch], [mistakes fixed. Upgrade without a second thought],
  [`1.2.0`], [minor], [new things. What you use stays as it is],
  [`2.0.0`], [major], [something you use may have changed. The list of changes says how to move over],
)

= What stays the same in 1.x

- commands, their options, and the codes they end with,
- settings in `site.toml`, `theme.toml`, `_collection.toml` and `_from_data.toml`,
- the names at the top of a page: `title`, `date`, `tags` and the rest,
- what `@typeset/web` offers,
- what templates know, and the class names in the HTML,
- how hooks are called, and what scripts can import.

Tests hold a list of all these names. If one disappears, they fail.

= What may change

- the wording of messages,
- file names inside `.typeset/` and `assets/` of the finished site,
- small things in the HTML, when Typst itself gets better. The list of changes mentions them.

#note[
  Before something goes away in 2.0, a 1.x version warns you about it.
]

In full: #link("https://github.com/hexionis/typeset/blob/main/docs/compatibility.md")[what will not break], and #link("https://github.com/hexionis/typeset/blob/main/docs/reference/surface.md")[the list of names].
