#metadata((
  title: "Writing",
  summary: "Pages, blogs, data and formulas.",
  weight: 20,
  translation_key: "content",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": note

= A page

A file is a page, and where it lies is its address: `content/about.typ` becomes `/about/`. It starts with a few facts about itself. The rest is your text.

```typst
#metadata((
  title: "Harbour at night",
  date: datetime(year: 2026, month: 12, day: 1),
  summary: "What the lamps do to the water.",
  tags: ("photos", "sea"),
))<frontmatter>

= Before sunset

I went *early*, and it was _still_ too late.
```

`=` makes a heading, `*` bold, `_` italic, `-` a list. The rest of Typst works too.

= A blog

A folder with a `_collection.toml` is a collection. It gets a list page by itself, and feeds if you want them:

```toml
title = "Journal"
sort_by = "date"
feed = true
```

You can also say what every post must have. A forgotten date is then a mistake with a line number, not a surprise on the site:

```toml
[schema]
title = { type = "string", required = true, max = 70 }
date = { type = "date", required = true }
```

= A list of posts, anywhere

Pages know the rest of the site. The three newest posts, on your home page:

```typst
#import "@typeset/web:0.1.0": pages, page-link

#for post in pages(collection: "journal", sort: "-date", limit: 3) [
  - #page-link(post.path)[#post.title]
]
```

= Tables that many pages use

Put facts into `data/`, as TOML, JSON, YAML or CSV, and read them wherever you need them. The table of #page-link("../reference/commands.typ")[commands] on this site is made that way, once for both languages. Typeset can even make a page for each entry: one for everybody in a team, say.

= Formulas

Between two dollar signs, in the line, $E = m c^2$, or on a line of their own:

$ integral_0^1 x^2 dif x = 1/3 $

They are real text (MathML): readable aloud, and sharp at any size.

#note[
  All of this in detail: #link("https://github.com/hexionis/typeset/blob/main/docs/content.md")[writing], #link("https://github.com/hexionis/typeset/blob/main/docs/collections.md")[collections], #link("https://github.com/hexionis/typeset/blob/main/docs/data.md")[data] and #link("https://github.com/hexionis/typeset/blob/main/docs/web-package.md")[pages that know the site].
]
