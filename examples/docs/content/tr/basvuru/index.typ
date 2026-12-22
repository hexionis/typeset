#metadata((
  title: "Başvuru",
  summary: "Bakıp bulmak için.",
  weight: 2,
  translation_key: "reference",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link, pages

Burada anlatı yok, yalnızca adlar ve ne yaptıkları.

#for p in pages(collection: "basvuru") [
  - #page-link(p.path)[*#p.title*]: #p.summary
]
