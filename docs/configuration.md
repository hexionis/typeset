**English** · [Türkçe](tr/configuration.md)

# Configuration

Everything about your site is in one file, `site.toml`, in the site's folder. It is written in [TOML](https://toml.io): names, equals signs, values. If you misspell something, Typeset says so instead of guessing.

Three lines make a working site:

```toml
schema_version = 1
title = "My site"
base_url = "https://example.com"
```

Every other setting has a sensible default. Add one when you want something else.

**On this page:** [The site](#the-site) · [`[theme]`](#theme) · [`[menu]`](#menu) · [`[lang]`](#language-specific-settings-langcode) · [`[taxonomies]`](#taxonomies) · [`[build]`](#build) · [`[images]`](#images) · [`[feeds]`](#feeds) · [`[seo]`](#seo) · [`[scripts]`](#scripts) · [`[hooks]`](#hooks) · [`[extra]`](#extra) · [Profiles](#profiles-envname) · [Environment variables](#environment-variables) · [`_collection.toml`](#collection-settings-_collectiontoml)

<details>
<summary>A full example to copy from</summary>

```toml
schema_version = 1
title = "My site"
author = "Jane Doe"
base_url = "https://example.com"
default_lang = "en"
languages = ["en", "tr"]
theme = "default"

[menu]
main = [
  { title = "Posts", url = "/posts/" },
  { title = "About", url = "/about/" },
]

[taxonomies]
tags = { feed = true, paginate = 20 }
categories = {}
series = {}

[build]
pdf = true
og_images = true

[images]
widths = [480, 800, 1200, 1600, 2000]
quality = 70

[feeds]
formats = ["atom", "rss"]
limit = 20

[seo]
image = "/images/card.png"
twitter = "@handle"

[scripts]
env = { API_URL = "https://api.example.com" }

[extra]
github = "https://github.com/handle"

[env.development]
build = { drafts = true, future = true }
```

</details>

## The site

| Setting | | |
|---|---|---|
| `schema_version` | required | `1`. It says which version of this file's format you use |
| `title` | required | the site's name |
| `base_url` | required | where the site is on the internet: `https://example.com`, or in a folder, `https://example.com/blog/` |
| `author` | | for pages that name nobody. Where an author is needed and there is none, `title` stands in |
| `default_lang` | `"en"` | the main language: `en`, `tr`, `en-US` |
| `languages` | | all languages, the main one included. [Several languages](content.md#several-languages) |
| `theme` | | the name of a folder in `themes/`, or a table, see below |

## `[theme]`

To set a theme's own options, write it as a table:

```toml
[theme]
name = "default"

[theme.options]
accent = "#0F766E"
list = "cards"
```

What you leave out stays as the theme has it. `typeset theme info` lists what a theme offers. For a value that only counts in one [profile](#profiles-envname), use `[env.development.theme.options]`.

## `[menu]`

```toml
[menu]
main = [
  { title = "Posts", url = "/posts/" },
  { title = "Guide", url = "/guide/", children = [
    { title = "Installation", url = "/guide/install/" },
  ] },
  { title = "Source", url = "https://example.org/code", weight = 100 },
]
```

| Setting | |
|---|---|
| `title` | what it says |
| `url` | where it goes: a `/` path on the site, or a full address |
| `weight` | its place, small first; `0` if you leave it out. Equal ones stay in the order you wrote them |
| `children` | items below it, written the same way |

Both included themes show the menu named `main`. Choose any names you like for others, such as `footer`, and show them in your templates. A page can also [put itself in a menu](content.md#putting-a-page-in-a-menu).

## Language-specific settings: `[lang.<code>]`

```toml
[lang.tr]
title = "Sitem"
menu.main = [{ title = "Yazılar", url = "/tr/yazilar/" }]
```

A menu here replaces the one with the same name in `[menu]` for that language; the others are shared. The language has to be in `languages`.

## `[taxonomies]`

Your groupings. Without this section you have `tags` and `categories`. **With it you have only what you list,** so list those two as well if you want to keep them.

```toml
[taxonomies]
tags = { feed = true, paginate = 20, title = "Tags" }
series = { title = { en = "Series", tr = "Seriler" } }
```

The name is also the field pages use: `series: "Learning Rust"`. You get `/series/` with all of them and `/series/learning-rust/` for each.

| Setting | |
|---|---|
| `feed` | `true` gives each term feeds: `/tags/typst/atom.xml` |
| `paginate` | posts on one page |
| `title` | the name people see; one for all languages, or one for each |
| `renamed` | `{ old = "new" }`: `/tags/old/` leads to `/tags/new/`. [The panel](admin.md) writes this when you rename a tag. It stays quiet where the old term still has pages, or the new one has none |

## `[build]`

| Setting | Default | |
|---|---|---|
| `pdf` | `false` | a [PDF](templates.md#pdf-versions-pdftyp) of every page. A page can decide for itself with `pdf: true` or `false` |
| `og_images` | `false` | draws a [sharing picture](templates.md#sharing-pictures-ogtyp) for pages without an `image` |
| `search` | `true` | the site's own [search](templates.md#search) |
| `math` | `"mathml"` | formulas as text, or `"svg"` as drawings. [Math](content.md#math) |
| `drafts` | `false` | publish drafts |
| `future` | `false` | publish pages dated in the future |
| `related` | `{ limit = 3 }` | how many [related pages](collections.md#what-pages-know-about-each-other), `0` for none; `by` names the groupings that count (all but `series`) |
| `reading_speed` | `200` | words a minute; also for each language: `{ en = 230, tr = 180 }` |
| `minify` | `true` | smaller HTML and CSS |
| `sitemap` | `true` | writes `sitemap.xml` |
| `robots` | `true` | writes `robots.txt`, unless you have one in `static/` or the site lives in a folder |
| `not_found` | `true` | makes a 404 page for languages without their own |

## `[images]`

| Setting | Default | |
|---|---|---|
| `widths` | `[480, 800, 1200, 1600, 2000]` | widths of the copies in pixels, 16 to 8192. A picture is never enlarged |
| `avif` | `true` | also as AVIF, which is much smaller |
| `quality` | `70` | of the AVIF, 1 to 100 |

Copies are kept in `.typeset/cache/images/`, so only new pictures take time.

## `[feeds]`

For [collections](collections.md) and groupings with `feed = true`.

| Setting | Default | |
|---|---|---|
| `formats` | `["atom", "rss", "json"]` | gives `atom.xml`, `rss.xml`, `feed.json` |
| `limit` | `20` | the newest so many |

## `[seo]`

How a link to your site looks in a chat or on social media.

| Setting | |
|---|---|
| `image` | the picture for pages without one, 1200×630 pixels works best. A `/` path (`static/images/card.png` is `/images/card.png`) or a full address. With `og_images` on, only lists, tags and 404 pages use it |
| `twitter` | the site's X handle, `@handle` |

Titles, summaries, authors, dates and tags are added by themselves.

## `[scripts]`

For the [scripts](scripts.md) in `assets/`.

| Setting | Default | |
|---|---|---|
| `minify` | as in `[build]` | smaller scripts |
| `typecheck` | `"auto"` | when a type mistake stops you: `"auto"` in `build` and `check` but not in `dev`, `"always"` everywhere, `"off"` never |
| `env` | `{}` | values your scripts read as `import.meta.env.NAME`: text, numbers, true or false |
| `budget_kb` | none | warns when a page loads more script than this, compressed. With `--strict` it stops the build. [Script report](commands.md#script-report) |
| `integrity` | `false` | adds a checksum (`integrity="sha384-…"`) that browsers verify |

`TYPESET_ENV`, `DEV` and `BASE_URL` are always there, so you cannot use those names. Everything in `env` ends up in the published scripts: **no secrets here.** Compiler options belong in `tsconfig.json`, where your editor finds them too.

## `[hooks]`

Your own programs, before and after a build. [Extending Typeset](extending.md) shows what they can do.

```toml
[hooks]
pre_build = ["hooks/fetch-data.sh"]
post_build = ["hooks/stats.ts"]
```

| Setting | Default | |
|---|---|---|
| `pre_build` | `[]` | run in this order before any page is read |
| `post_build` | `[]` | run after a build without errors, before `dist/` is written |
| `timeout` | `60` | seconds one may take before it is stopped and the build fails |
| `runtime` | `"auto"` | what runs `.ts` and `.js`: the first of Node.js, Bun and Deno that is there, or `"node"`, `"bun"`, `"deno"` |

An entry is a program (`"hooks/build.sh"`) or a program with its arguments (`["node", "hooks/stats.mjs"]`). With a `/` it is looked for in the site, without one on your path. A script has to be executable: `chmod +x`.

## `[extra]`

Anything of your own. Templates read it as `{{ site.extra.github }}`, pages as `site.extra.github`.

## Profiles: `[env.<name>]`

The same site under different circumstances. A profile changes only what it names:

```toml
[env.development]
build = { drafts = true, future = true }

[env.staging]
base_url = "https://staging.example.com"
```

`typeset dev` uses `development`, `typeset build` uses `production`; neither has to be written down. For another: `typeset build --env staging`, or `TYPESET_ENV=staging`. A profile that does not exist is an error, and mistakes in an unused one are found as well. In `dev`, `base_url` is always the local address.

## Environment variables

Any setting, with `TYPESET_` in front and `__` between the levels:

```sh
TYPESET_BASE_URL=https://staging.example.com typeset build
TYPESET_BUILD__MINIFY=false typeset build
```

Values are read as TOML (`true`, `3`, `["a", "b"]`), otherwise as text.

**Who wins?** An option on the command line, then an environment variable, then the profile, then `site.toml`, then the default. An error message names the one it came from.

## Collection settings: `_collection.toml`

In a folder of pages. [Collections](collections.md) explains them.

| Setting | Default | |
|---|---|---|
| `title` | the folder's name | the list page's title |
| `sort_by` | `"date"` | or `"weight"`, `"title"` |
| `order` | newest first for dates, otherwise `"asc"` | or `"desc"` |
| `paginate` | one long page | posts on one list page |
| `feed` | `false` | feeds for the collection |
| `template` | `collection.html` | the list page's template |
| `[schema]` | | [rules for the pages' fields](data.md#a-schema-for-a-collection) |

Its sibling `_from_data.toml` [makes pages from data](data.md#pages-from-data).

---

[← `@typeset/web`](web-package.md) · [The guide](README.md) · next: [Themes →](themes.md)
