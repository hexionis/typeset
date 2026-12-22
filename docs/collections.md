**English** · [Türkçe](tr/collections.md)

# Collections

A blog, a news page, a cookbook: a folder of pages that belong together, with a list that makes itself.

**On this page:** [Make one](#make-one) · [Tags](#tags-and-other-groupings) · [Series](#series) · [What pages know about each other](#what-pages-know-about-each-other)

## Make one

Put a file named `_collection.toml` in a folder. That is all it takes.

```toml
# content/posts/_collection.toml
title = "Posts"
sort_by = "date"      # or "weight", "title"
order = "desc"        # newest first; for weight and title the default is "asc"
paginate = 10         # posts on one list page; leave out for a single long page
feed = true           # Atom, RSS and JSON feeds
template = "collection.html"
```

Every page in the folder, and in folders inside it, is now a member.

- **The list** is at `/posts/`, then `/posts/page/2/` and so on.
- **Feeds** are beside it: `atom.xml`, `rss.xml`, `feed.json`.
- **To write something above the list,** add an `index.typ`. The template puts the list below your text, or you place it yourself with [`pages()`](web-package.md#asking-for-pages).
- **Order:** pages without a date or title go last. Titles follow the alphabet of the language: `ç` after `c` in Turkish, `å` after `z` in Swedish.

`typeset new collection notes` writes both files for you, and `typeset new page notes/first` a page in it. To make sure no post lacks a summary, or a level is never misspelled, give the collection a [schema](data.md#a-schema-for-a-collection).

All settings: [Collection settings](configuration.md#collection-settings-_collectiontoml).

## Tags and other groupings

Write `tags` or `categories` in a page, and pages for them appear:

- `/tags/`: all tags, with the number of posts.
- `/tags/typst/`: the posts with that tag, newest first.

`Typst` and `typst` are one tag; it is written as the first page wrote it.

Tags and categories are only the beginning. Ingredients, authors, places: any grouping you name in [`[taxonomies]`](configuration.md#taxonomies) gets the same pages, with feeds if you want them.

## Series

For a story in parts. Switch the grouping on:

```toml
# site.toml
[taxonomies]
tags = {}
categories = {}
series = {}
```

and name the series in each part:

```typst
#metadata((
  title: "Ownership",
  series: "Learning Rust",
  series_order: 2,
)) <frontmatter>
```

Readers can step through the parts, and `/series/learning-rust/` lists them. Parts without a `series_order` follow the numbered ones, oldest first. A page in several series shows the first.

## What pages know about each other

Typeset works these out for you. The `default` and `docs` themes show them; in your own templates they are `page.related` and so on, in Typst `page().related`.

| Name | What it is |
|---|---|
| `related` | up to three pages in the same language that share the most tags and groups; newest first among equals. [`[build] related`](configuration.md#build) changes how many, and what counts |
| `series` | `name`, `url`, `position` (from 1), `total`, `pages`, `previous`, `next`; empty outside a series |
| `previous`, `next` | the neighbours in the collection's order. Newest first means `next` is the *older* post |
| `backlinks` | pages that link here, by address |
| `word_count`, `reading_time` | words, and minutes rounded up |

- **Backlinks** count what somebody wrote: `page-link` and `/…` links. Lists that a page puts together from site data do not count.
- **Reading time** counts the words of the text, without drawings, formulas and scripts. In Chinese and Japanese, each character is a word. `[build] reading_speed` changes the speed. A page that reads site data does not know its own time yet: `page().reading_time` is `none` there, while templates always have it.

---

[← Writing content](content.md) · [The guide](README.md) · next: [Data →](data.md)
