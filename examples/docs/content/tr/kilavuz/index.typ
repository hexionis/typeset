#metadata((
  title: "Kılavuz",
  summary: "Boş bir klasörden internetteki bir siteye.",
  weight: 1,
  translation_key: "guide",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link, pages

İlk seferinde sırayla oku. Sonra gerekeni al.

#for p in pages(collection: "kilavuz") [
  - #page-link(p.path)[*#p.title*]: #p.summary
]
