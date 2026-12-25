**English** · [Türkçe](tr/templates.md)

# Templates and styling

Typst gives you the text. A **template** puts it in a page: the header, the menu, the footer. **CSS** makes it look good. You need neither to begin, since Typeset brings plain, readable ones. This page is for when you want your own.

**On this page:** [Which file is used](#which-file-is-used) · [Changing a part](#changing-a-part) · [Writing one](#writing-a-template) · [What a template knows](#what-a-template-knows) · [Lists](#lists-of-pages) · [Menus](#menus) · [Data](#data-files-data) · [Words](#interface-words-i18n) · [Search](#search) · [Sharing pictures](#sharing-pictures-ogtyp) · [PDF](#pdf-versions-pdftyp) · [CSS and files](#css-and-other-files) · [Code colours](#code-colours) · [Class names](#class-names)

## Which file is used

Typeset looks in three places and takes the first it finds:

1. `templates/` in your site,
2. `templates/` in the [theme](themes.md),
3. its own.

| Template | Makes |
|---|---|
| `page.html` | an ordinary page, unless it names another in `template` |
| `collection.html` | the list of a collection |
| `taxonomy.html` | all tags (`/tags/`) |
| `term.html` | one tag (`/tags/typst/`) |
| `404.html` | "page not found" |
| `base.html` | the frame around all of these |
| `og.typ`, `pdf.typ` | [sharing pictures](#sharing-pictures-ogtyp) and [PDFs](#pdf-versions-pdftyp), in Typst |

So a file `templates/partials/footer.html` in your site replaces the theme's footer and nothing else.

## Changing a part

Copying a whole template means looking after it forever. Better: take the theme's and change one block.

```jinja
{# templates/page.html #}
{% extends "@theme/page.html" %}
{% block main %}
<p class="announcement">The new version is out!</p>
{{ super() }}
{% endblock %}
```

`{{ super() }}` is what was there before. When the theme improves, so does your page.

| Name | Whose file |
|---|---|
| `@theme/page.html` | your theme's |
| `@theme:base/page.html` | that of one particular theme below it |
| `@typeset/page.html` | Typeset's |

Typeset's `base.html` promises two blocks: `head`, at the end of `<head>`, and `main`, inside `<main>`. Themes may add more; `typeset theme eject … --extend` lists them for you.

To add something to a built-in part, wrap it:

```jinja
{# templates/typeset/head.html #}
{% include "@typeset/typeset/head.html" %}
<meta name="theme-color" content="#1a1a2e">
```

## Writing a template

Templates are [Jinja](https://jinja.palletsprojects.com/en/stable/templates/): HTML with holes.

```jinja
{% extends "base.html" %}
{% block main %}
<article>
  <h1>{{ page.title }}</h1>
  {% if page.date %}
  <time datetime="{{ page.date }}">{{ page.date | date("[day].[month].[year]") }}</time>
  {% endif %}
  {{ page.content }}
</article>
{% endblock %}
```

- What you insert is made safe: `<` becomes `&lt;`. `page.content` is HTML already and stays as it is.
- A name that does not exist stops the build, so typos do not hide. For things that may be missing: `{% if page.summary %}`, `x is defined`, `x | default("…")`.
- Mistakes are reported with file and line.

**Your own `base.html`** needs one line in its `<head>`, `typeset/head.html`. It brings the description, the address, sharing cards, feeds, languages and the math font:

```jinja
<head>
<meta charset="utf-8">
<title>{{ page.title }} · {{ site.title }}</title>
<link rel="stylesheet" href="{{ asset('css/main.css') }}">
{% include "typeset/head.html" %}
</head>
```

**Pieces you use again** go into a macro file or a partial, which are found the same way as templates:

```jinja
{# templates/macros.html #}
{% macro card(p) %}<a class="card" href="{{ p.url }}">{{ p.title }}</a>{% endmacro %}
```

```jinja
{% import "macros.html" as m %}
{% for p in collection.pages %}{{ m.card(p) }}{% endfor %}
```

In a theme, prefer small partials such as `partials/footer.html`. A site can replace one of those without taking on a whole macro file.

Names that begin with `__` belong to Typeset and may change any day; using one gives a warning. File names that begin with `@` are reserved.

## What a template knows

| Name | |
|---|---|
| `page` | this page, [below](#the-page) |
| `site` | `title`, `author`, `base_url`, `default_lang`, `languages`, `menus`, `extra`, `taxonomies`, `theme`; title and menus in the page's language |
| `theme` | `name`, `version`, `options`, `css`; empty without a theme |
| `pages` | all pages, and [a way to ask for some](#lists-of-pages) |
| `collections` | collections in this language, in order: `collections.posts` |
| `sections` | the same as a tree, for a sidebar: `name`, `title`, `url`, `pages`, `sections` |
| `taxonomies` | `taxonomies.tags.title` and `.terms`, each with `name`, `slug`, `url`, `count` |
| `data` | [your data files](#data-files-data) |
| `feeds` | feeds that suit this page: `title`, `type`, `format`, `url` |
| `search` | where the search files are; empty if search is off |
| `lang`, `home` | the page's language and that language's home page |
| `collection` | on a list: `name`, `title`, `url`, `pages` |
| `paginator` | on a list in parts: `number`, `total`, `pages`, `previous`, `next`, `urls` |
| `taxonomy`, `term` | on tag pages |

### The page

| `page.…` | |
|---|---|
| `title`, `summary`, `date`, `updated`, `authors`, `lang` | as you wrote them |
| `content` | the text, as HTML |
| `toc` | its headings, nested: `level`, `id`, `title`, `number`, `children` |
| `url`, `permalink`, `path` | `/posts/first/`, the full address, and the file |
| `terms`, `term_links` | its tags; the second with `name`, `slug`, `url`: `page.term_links.tags` |
| `related`, `series`, `previous`, `next`, `backlinks` | [its neighbours](collections.md#what-pages-know-about-each-other) |
| `reading_time`, `word_count` | |
| `translations` | `lang`, `url`, `title` |
| `pdf` | address of its PDF, if there is one |
| `frontmatter` | every field, your own included |
| `translation_key`, `alternates`, `canonical`, `seo`, `json_ld`, `math` | what `typeset/head.html` uses |

Pages in lists have the same fields, except `content`, `word_count` and the neighbours.

### Functions

| Write | Get |
|---|---|
| `url("/about/")` | the address, right also if the site lives in a folder: `/blog/about/` |
| `url("/about/", absolute=true)` | with `https://…` in front |
| `asset("css/main.css")` | the published file: `/assets/css/main.d784ff6b8f.css`. If it does not exist, the build stops |
| `script("js/main.ts")` | [a script](scripts.md) |
| `island("islands/quiz.tsx")` | [an interactive part](islands.md) |
| `t("next")` | [a word in the page's language](#interface-words-i18n) |
| `d \| date("[day].[month].[year]")` | `03.12.2026`; without a pattern `2026-12-03` |
| `d \| date("[day padding:none] [month repr:long] [year]")` | `3 December 2026`, months in the page's language |

Date patterns are [Typst's](https://typst.app/docs/reference/foundations/datetime/#format).

## Lists of pages

```jinja
{% for p in pages(collection="posts", limit=3) %}
  <a href="{{ p.url }}">{{ p.title }}</a>
{% endfor %}
```

The same questions as [in Typst](web-package.md#asking-for-pages): `collection`, `taxonomy`, `term`, `named`, `where`, `sort`, `limit`, `offset`, `lang`. One differs: here `where` is a list of values, not a function.

```jinja
{% for p in pages(where={"level": "intro", "tags": "typst"}, sort=["-date", "title"]) %}…{% endfor %}
```

If the page has several values, one match is enough. `none` finds pages without the field. For anything finer, Jinja has `selectattr` and `rejectattr`.

**In groups:**

```jinja
{% for year in pages(collection="posts") | group_by("year") %}
<h2>{{ year.name }}</h2>
<ul>{% for p in year.pages %}<li><a href="{{ p.url }}">{{ p.title }}</a></li>{% endfor %}</ul>
{% endfor %}
```

A group has `name`, `date`, `url` and `pages`. A month's heading: `{{ month.date | date("[month repr:long] [year]") }}`. Pages without a value come last, in a group whose `name` is `none`.

## Menus

`site.menus.main` holds the entries of [`site.toml`](configuration.md#menu) and the [pages that joined by themselves](content.md#putting-a-page-in-a-menu).

```jinja
{% for item in site.menus.main | default([]) %}
<li><a href="{{ url(item.url) }}"{% if item.current %} aria-current="page"{% elif item.active %} aria-current="true"{% endif %}>{{ item.title }}</a></li>
{% endfor %}
```

| Field | |
|---|---|
| `title`, `url` | send the address through `url(…)` |
| `children` | entries below, or an empty list |
| `current` | this very page |
| `active` | this page or one below it. The home page is only active on itself |

## Data files: `data`

```jinja
{% for member in data.team.members %}
  <li>{{ member.name }}, {{ member.joined | date("[month repr:long] [year]") }}</li>
{% endfor %}
```

`data/team.toml` is `data.team`, `data/org/units.yaml` is `data.org.units`. With a hyphen: `data["side-menu"]`. Looping over a folder gives the names in it. For a file that may not exist: `{% if data.banner is defined %}`. Dates are texts like `"2024-03-01"`, ready for `date`. More in [Data](data.md).

## Interface words: `i18n/`

"Next", "Contents", "3 posts": words that belong to the design, not to a page.

```toml
# i18n/en.toml
next = "Next"
count = "{n} posts"
date = "[day padding:none] [month repr:long] [year]"

[nav]
home = "Home"
```

```jinja
{{ t("next") }}  {{ t("nav.home") }}  {{ t("count", n=3) }}  {{ page.date | date(t("date")) }}
```

- Your site's file is asked first, then the theme's. To change one word of a theme, write just that one.
- `en-GB` falls back to `en`.
- A missing word stops the build and says which file it belongs in.
- English and Turkish month names and 404 texts are built in. For another language, add `months.long` and `months.short` with twelve names each, and `not_found.title`, `not_found.text`, `not_found.home`.

## Search

Every build makes a search index that works in the reader's browser, with no server and no outside service ([Pagefind](https://pagefind.app)). Put the box where you want it:

```jinja
{% include "typeset/search.html" %}
```

The included themes have it already. Each language searches its own pages.

- **What is found:** ordinary pages. Lists, tags, the 404 page and pages with `noindex: true` are not.
- **Which part of them:** the element with `data-pagefind-body`, or all of `<body>`. Leave something out with `data-pagefind-ignore`.
- **Its looks:** CSS variables that begin with `--pf-`, such as `--pf-text`, `--pf-background`, `--pf-border`.
- **None at all:** `[build] search = false`. The line above then produces nothing.

## Sharing pictures: `og.typ`

The picture people see when they share a link, drawn for each page.

```toml
[build]
og_images = true
```

Pages with their own `image` keep it. Lists, tags and 404 pages use [`[seo] image`](configuration.md#seo). There is a design built in; for your own, write `templates/og.typ`:

```typst
#import "@typeset/web:0.1.0" as typeset

#set page(fill: rgb("#16181d"))
#set text(fill: white, size: 14pt)

#text(weight: "bold", typeset.site.title)
#v(1fr)
#text(size: 34pt, weight: "bold", typeset.page().title)
```

The sheet is 600 × 315 pt and becomes 1200 × 630 pixels. Only its first page counts. `as typeset` is there because `page` is also Typst's own word. Pictures work too: `image("../assets/images/logo.svg")`. A picture is only drawn again if something in it changed.

## PDF versions: `pdf.typ`

Typst was made for paper, and your pages still know how.

```toml
[build]
pdf = true
```

Every page gets a PDF beside it: `/posts/first/first.pdf`. One page can say no with `pdf: false`, or yes with `pdf: true` while the setting is off. Lists you did not write yourself, tags and 404 pages have none.

Offer it in your template:

```jinja
{% if page.pdf %}<a href="{{ page.pdf }}" type="application/pdf">{{ t("pdf.link") }}</a>{% endif %}
```

The built-in layout is A4 with title, date, summary and page numbers. For your own, write `templates/pdf.typ` with a function called `template`:

```typst
#import "@typeset/web:0.1.0" as typeset

#let template(body) = {
  set page(paper: "a5", numbering: "1")
  set text(font: "New Computer Modern", size: 10pt)
  text(size: 18pt, weight: "bold", typeset.page().title)
  body
}
```

`typeset.pdf-template(body)` is the built-in layout, if you want to build on it.

- The PDF follows Typst's settings, `#set text`, `#set page` and so on, not the site's CSS.
- Links within the site become full addresses. A link to an unpublished page becomes plain text.
- Title, authors, keywords and date are filled in, and the PDF is tagged for screen readers.

## CSS and other files

`assets/` holds what needs work, in your site and in the theme. If both have a file, yours is used.

- Each file gets a fingerprint in its name, `/assets/css/main.d784ff6b8f.css`, so browsers can keep it forever and still notice a change. Use `asset(…)` for the address.
- `@import "_layout.css";` becomes part of the same file. Names that begin with `_` are only parts and are not published alone.
- `url(../images/logo.svg)` in CSS finds the right file; if it is missing, the build stops.
- Older browsers are looked after, and the result is made small.
- The `default` theme has an empty `_site.css`. Put your own rules in `assets/css/_site.css`.

TypeScript lives here too: [Scripts](scripts.md).

`static/` is for what must keep its name: `static/favicon.ico` is `/favicon.ico`.

## Code colours

Code is coloured by CSS. For another pair of colour schemes:

```sh
typeset util highlight-css --list
typeset util highlight-css --light InspiredGitHub --dark OneHalfDark > assets/css/_code.css
```

The dark one is used when the reader's device is set to dark.

## Class names

What your CSS can count on:

| HTML | Comes from |
|---|---|
| `.math` | formulas |
| `.frame` | drawings, and whatever became one |
| `.grid[data-columns="2"]` | `grid` |
| `.columns[data-count="2"]` | `columns` |
| `section.footnotes`, `section.bibliography` | footnotes, bibliography |
| `nav.toc` | `outline()` |
| `pre.hl-code`, `.hl-keyword`, … | code |
| `.smallcaps`, `.underline`, `.overline` | text decorations |
| your own | [`#class("name")`](web-package.md#marks-for-html) |

---

[← Themes](themes.md) · [The guide](README.md) · next: [Writing a theme →](theme-authoring.md)
