**English** · [Türkçe](tr/web-package.md)

# `@typeset/web`

A page can ask about the rest of the site: *which are my newest posts? what is in the menu?* This package has the answers. It is built in; there is nothing to install.

```typst
#import "@typeset/web:0.1.0": pages, page-link

#for post in pages(collection: "posts", limit: 3) [
  - #page-link(post.path)[#post.title]
]
```

That is a list of your three newest posts, and it is always up to date.

**On this page:** [What it offers](#what-it-offers) · [A page record](#a-page-record) · [Asking for pages](#asking-for-pages) · [Grouping](#grouping) · [Menus](#menus) · [Marks for HTML](#marks-for-html) · [Scripts](#scripts-and-their-values) · [Typst's `html`](#typsts-own-html)

## What it offers

| Name | Gives you |
|---|---|
| `site` | from `site.toml`: `title`, `author`, `base_url`, `default_lang`, `languages`, `menus`, `extra`, `taxonomies`, `theme` (`name`, `version`, `options`; `none` without a theme) |
| `page()` | this page, and [its relations](collections.md#what-pages-know-about-each-other) |
| `pages()` | all pages, [or the ones you ask for](#asking-for-pages) |
| `collection("posts")` | a collection in this page's language, in order |
| `terms("tags")` | the tags: `name`, `slug`, `url`, `pages` |
| `group-by(…)` | [pages in groups](#grouping) |
| `menu("main")` | [a menu](#menus) |
| `data-file("team")` | [a data file](data.md#data-files) |
| `item()` | the record, in [pages from data](data.md#pages-from-data) |
| `page-link(…)` | [a link by file](content.md#links) |
| `class`, `raw-html`, `as-svg` | [marks for HTML](#marks-for-html) |
| `script`, `data`, `island` | [scripts](#scripts-and-their-values) |

The frontmatter is read before the site is known, so it cannot use any of this: `title: site.title` does not work.

## A page record

`path` (its file), `url`, `lang`, `title`, `date`, `updated`, `summary`, `draft`, `noindex`, `weight`, `reading_time`, `translation_key`, `translations` (`lang`, `url`, `title`), `authors`, `terms` (as in `terms.tags`), `term_links` (`name`, `slug`, `url`), and `frontmatter`, where your own fields are.

## Asking for pages

```typst
#pages(collection: "posts", limit: 5)
#pages(taxonomy: "tags", term: "typst", sort: "title")
#pages(where: p => "typst" in p.terms.tags and p.date != none, sort: "-date")
```

| Say | To get |
|---|---|
| `collection` | pages of a collection, in its order |
| `taxonomy`, `term` | pages with a tag, by name or slug, newest first. Without `term`: with any tag of that kind |
| `named` | the page a frontmatter field [points at](data.md#pointing-at-something), or the pages a list of them points at, in that order |
| `where` | pages for which your function says `true` |
| `sort` | an order: `"title"`, `"-date"` (backwards), `("weight", "title")`. Your own fields work too. What has no value goes last |
| `limit`, `offset` | at most so many, after leaving out so many |
| `lang` | `"en"`, or `none` for every language. Otherwise this page's language with `collection` or `taxonomy`, and every language without them |

Texts are sorted by the alphabet of the language. A collection, grouping or sort field that does not exist is an error, not an empty list. A field that a collection's schema describes exists, even before a page uses it.

## Grouping

An archive by year:

```typst
#import "@typeset/web:0.1.0": pages, group-by, page-link

#for year in group-by(pages(collection: "posts", sort: "-date"), "year") [
  == #year.name
  #for post in year.pages [
    - #page-link(post.path)[#post.title]
  ]
]
```

Group by `"year"`, `"month"`, a grouping (`"tags"`), any field (`"level"`), or a function (`p => p.title.first()`).

Each group has `name` (`2026`, `"2026-12"`, or the value), `pages`, `date` (the first day, for years and months) and `url` (for tags). Groups come in the order of their first page, tags by name. Pages without a value form a last group whose `name` is `none`. A page with two tags is in both groups.

## Menus

```typst
#import "@typeset/web:0.1.0": menu

#for item in menu("main") [
  - #link(item.url)[#item.title] #if item.active [(you are here)]
]
```

Items from `site.toml` and [pages that added themselves](content.md#putting-a-page-in-a-menu), together and in order. Each has `title`, `url`, `children`, `current` (exactly this page) and `active` (this page or one below it). Another language: `menu("main", lang: "tr")`. `site.menus` has only what is in `site.toml`.

## Marks for HTML

```typst
#class("callout")[Read this first.]              // <div class="callout">
#class("badge", inline: true)[new]               // <span class="badge">
#as-svg(alt: "Flow chart")[#diagram]             // as a drawing, exactly as Typst sets it
#raw-html("<iframe src=\"https://…\"></iframe>") // as it is
```

`raw-html` is **not checked in any way**. Give it only HTML you trust. In the page's PDF, these marks show just their content, and `raw-html` shows nothing.

## Scripts and their values

```typst
#import "@typeset/web:0.1.0": script, data, island

#data("chart", (title: "Sales", values: (3, 1, 4)))
#script("js/chart.ts")

#island("islands/quiz.tsx", props: (level: 2), load: "visible")[The quiz is loading…]
```

- `script` loads a script on this page only, and `data` hands it values. [Scripts](scripts.md)
- `island` puts an interactive part into the page. What is in the brackets shows until it is ready, and always in PDFs and feeds. [Islands](islands.md)

## Typst's own `html`

For an element Typeset has no name for:

```typst
#html.details[#html.summary[More] The rest of the story.]
Press #html.elem("kbd")[Ctrl] + #html.elem("kbd")[C].
#html.elem("article", attrs: (class: "card"))[A *card*.]
#html.frame[#diagram]                            // like as-svg
```

- Inside, everything is ordinary Typst.
- Nothing is cleaned, but it must be well formed: `<br>` has no content, and `<script>` and `<style>` hold only plain text.
- `<html>`, `<head>` and `<body>` belong to [templates](templates.md).
- Inline `<script>` and `<style>` are blocked by the security headers of the [ready-made server](deploy.md). Use `script()` and the theme's CSS.
- In PDFs and formulas only the content remains, with `<details>` open.

---

[← Data](data.md) · [The guide](README.md) · next: [Configuration →](configuration.md)
