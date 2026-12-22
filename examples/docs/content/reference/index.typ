#metadata((
  title: "Reference",
  summary: "For looking things up.",
  weight: 2,
  translation_key: "reference",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link, pages

No stories here, only names and what they do.

#for p in pages(collection: "reference") [
  - #page-link(p.path)[*#p.title*]: #p.summary
]
