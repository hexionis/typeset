**English** · [Türkçe](README.tr.md)

# The showcase

A site that uses every feature of Typeset at least once. When a guide leaves you wondering what something looks like in practice, find it here and copy it.

The site itself is written in Turkish, with an English part. The files are easy to follow all the same.

```sh
typeset dev --open --root examples/showcase
```

This shows drafts and future posts as well. `typeset build --root examples/showcase` makes the finished site in `dist/`.

## Find an example

### Writing

| What | Where |
|---|---|
| text of every kind, colours and sizes, list styles, footnotes, contents, two authors, an old address | `content/rehber/yazmak.typ` |
| formulas: MathML, numbered, described, and one that has to be drawn | `content/rehber/matematik.typ` |
| coloured code | `content/rehber/kod.typ` |
| tables, figures, pictures in several sizes, grids, columns | `content/rehber/tablolar-ve-gorseller.typ` |
| drawings, `class`, `raw-html`, `as-svg`, a Typst package of the site | `content/rehber/cizimler.typ`, `vendor/packages/local/guide-kit/` |
| a bibliography | `content/rehber/kaynakca.typ` |
| a Typst file that is shared, not a page | `content/_ortak.typ` |

### Pages and collections

| What | Where |
|---|---|
| a collection in a fixed order (`weight`) | `content/rehber/` |
| a collection by date, three on a page, with feeds | `content/haberler/` |
| list pages with a text of their own | `content/rehber/index.typ`, `content/haberler/index.typ` |
| links to a page, a folder, a heading | `content/rehber/ilk-site.typ` |
| a series, related pages, previous and next | `content/rehber/kurulum.typ`, `content/haberler/` |
| an address that differs from the file name (`slug`) | `content/haberler/ilk-surum.typ` |
| a page first published elsewhere, a page hidden from search | `content/haberler/baska-yerde.typ`, `content/arsiv.typ` |
| a draft and a future post | `content/haberler/taslak.typ`, `content/haberler/yol-haritasi.typ` |
| a page that joins the menu, and one below it | `content/ekip/index.typ`, `content/haber-arsivi.typ` |
| tags, categories and a grouping of its own (`series`) | `[taxonomies]` · `site.toml` |
| a 404 page | `content/404.typ` |
| a page without a PDF | `content/iletisim.typ` |

### Data

| What | Where |
|---|---|
| a data file with a schema | `data/team.toml`, `data/team.schema.toml` |
| a page for each record, in two languages | `content/ekip/`, `content/en/team/` |
| posts with a schema that refer to the data | `content/haberler/_collection.toml` |
| queries and an archive by year | `content/haber-arsivi.typ`, `content/rehber/veri.typ` |
| pages that know the site | `content/rehber/site-verisi.typ`, `content/index.typ` |

### Languages

| What | Where |
|---|---|
| a second language in a folder, or by file name | `content/en/`, `content/iletisim.en.typ` |
| name and menus for a language | `[lang.en]` · `site.toml` |
| other words for the interface | `i18n/tr.toml`, `i18n/en.toml` |

### Looks

| What | Where |
|---|---|
| a page with its own template | `templates/home.html` |
| one part of the theme replaced, a second menu, `[extra]` | `templates/partials/footer.html` |
| CSS of the site | `assets/css/_site.css` |
| templates for sharing pictures and PDFs | `themes/default/templates/og.typ`, `themes/default/templates/pdf.typ` |

### Scripts

| What | Where |
|---|---|
| a script of the theme, with a shared file | `themes/default/assets/js/`, `tsconfig.json` |
| a script for one page, with values from Typst | `content/rehber/betikler.typ`, `assets/js/grafik.ts` |
| interactive parts, two that talk to each other, one with Preact | `content/rehber/etkilesimli-parcalar.typ`, `assets/islands/` |
| a hook that counts pages and words into `/stats.json` | `hooks/`, `[hooks]` · `site.toml` |

## Three looks

The same pages, with three themes:

| | Try it with |
|---|---|
| `themes/default/`, for a blog and guides | `typeset dev --open --root examples/showcase` |
| `themes/docs/`, for documentation, with a side menu | the same, and `--env docs` |
| `themes/guide/`, a small theme that builds on `default` | the same, and `--env guide` |

`default` and `docs` also live inside Typeset: `typeset theme add docs` puts one into your site. This folder is where they are developed. If you want to write a theme, [read the guide](../../docs/theme-authoring.md) with `themes/guide/` open beside it.

## If you change something here

The tests build this site with `--strict`, so a single warning makes them fail.
