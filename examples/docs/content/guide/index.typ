#metadata((
  title: "Guide",
  summary: "From an empty folder to a site on the internet.",
  weight: 1,
  translation_key: "guide",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link, pages

Read it in order the first time. Later, take what you need.

#for p in pages(collection: "guide") [
  - #page-link(p.path)[*#p.title*]: #p.summary
]
