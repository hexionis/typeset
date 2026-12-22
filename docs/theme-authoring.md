**English** · [Türkçe](tr/theme-authoring.md)

# Writing a theme

A theme is a folder of templates and styles that somebody else can use without reading them. This page takes you from an empty folder to a published theme.

**On this page:** [Start](#start) · [What is in it](#what-is-in-it) · [`theme.toml`](#themetoml) · [Options](#a-themes-settings) · [Building on another theme](#building-on-another-theme) · [Helpers for pages](#helpers-for-pages) · [npm packages](#npm-packages) · [Checking](#checking-before-publishing) · [Publishing](#publishing)

## Start

In a site:

```sh
typeset theme new mytheme
```

`themes/mytheme/` now holds a small theme that already works: two options, two templates that build on Typeset's, some CSS, English and Turkish words, and a README. Set `theme = "mytheme"` and run `typeset dev`.

Everything in it is watched. Change CSS and the page only changes its clothes; change a template and it reloads; break `theme.toml` and the message appears on the page. A linked folder (`ln -s ~/mytheme themes/mytheme`) works too, so the theme can live in its own repository while you try it on a real site.

## What is in it

```text
themes/mytheme/
├── theme.toml      name, version, options
├── templates/      the HTML, and og.typ and pdf.typ
├── assets/         CSS, TypeScript, fonts, pictures
├── i18n/           words: en.toml, tr.toml, …
├── static/         files copied as they are
├── data/           data files and their schemas
└── typst/lib.typ   helpers that pages can import
```

You need none of these. What a theme leaves out comes from Typeset. For every file the order is: **the site, the theme, the theme it builds on, Typeset.** Words are looked up one by one, so a theme can change a single one.

How templates work: [Templates and styling](templates.md).

## `theme.toml`

```toml
schema_version = 1
name = "docs-theme"
version = "1.2.0"
typeset = ">=1.0, <2.0"
description = "A documentation theme with a sidebar"
license = "MIT"
authors = ["Alice Smith"]
homepage = "https://github.com/alice/docs-theme"
languages = ["en", "tr"]
```

| Key | | |
|---|---|---|
| `schema_version` | required | `1` |
| `name` | required | letters, digits, `_` and `-`; the same as the folder |
| `version` | required | `1.2.0` |
| `typeset` | | versions it works with. Outside them, people get a warning |
| `description`, `license`, `authors`, `homepage` | | about the theme |
| `extends` | | [the theme it builds on](#building-on-another-theme) |
| `languages` | | the languages `i18n/` covers |
| `[npm]` | | [packages its scripts need](#npm-packages) |
| `[options]` | | [its settings](#a-themes-settings) |

A folder without a `theme.toml` still works as a theme, as long as you do not want to share it.

## A theme's settings

What people may change without touching your files.

```toml
[options.accent]
type = "color"
default = "#6B3FE7"
label = { en = "Accent colour", tr = "Vurgu rengi" }
css = "--accent"

[options.sidebar]
type = "enum"
values = ["left", "right", "none"]
default = "left"

[options.columns]
type = "int"
min = 1
max = 4
default = 2

[options.socials]
type = "list"
items = "url"
default = []
```

If the kind says it all: `subtitle = "string"`, directly under `[options]`.

The kinds are those of [schemas](data.md#kinds-of-values): `string`, `int`, `float`, `bool`, `color`, `url`, `date`, `datetime`, `enum`, `image`, `markup`, `list`, `object`. Only `page` and `ref` are missing, since a theme does not know the site's pages.

| Key | |
|---|---|
| `default` | used if the site says nothing |
| `required` | the site has to say something; then there is no `default` |
| `label`, `description` | for people; one text, or one for each language. The panel shows them |
| `css` | makes the value a CSS variable |
| `renamed_from` | the old name. Old sites keep working, with a warning, and `theme upgrade` renames it for them |
| `deprecated` | a message for those who still use it |

### Reading them

Each option always has a value: the site's, the default, or nothing (`none`, `null`).

| In | Write |
|---|---|
| a template | `{{ theme.options.accent }}` |
| CSS | `var(--accent)`, with `css = "--accent"` |
| a page | `site.theme.options.accent`, from [`@typeset/web`](web-package.md) |
| a script | `import { theme } from "typeset"`, then `theme.options.accent`, with its type |

The CSS variables are in a small file that loads by itself and beats a `:root` in your CSS. So you can keep a fallback there:

```css
:root { --accent: #6B3FE7; }
a { color: var(--accent); }
```

Colours and numbers arrive as they are, `true` and `false` as `1` and `0`, texts in quotes.

## Building on another theme

```toml
# themes/docs/theme.toml
schema_version = 1
name = "docs"
version = "0.1.0"
extends = "base"
```

Now write only what differs. The other theme has to be in `themes/` as well, and there can be up to three steps.

You inherit all its options. You can add more, and change `default`, `label` and `css` of the old ones, but not their kind.

A template can build on the one it replaces:

```jinja
{# themes/docs/templates/page.html #}
{% extends "@theme:base/page.html" %}
{% block main %}<nav class="sidebar">…</nav>{{ super() }}{% endblock %}
```

Themes write `@theme:base/…`, with the name. Sites write `@theme/…`, whichever theme they use.

A working example: [`examples/showcase/themes/guide/`](../examples/showcase/themes/guide/) builds on `default`.

## Helpers for pages

```typst
// themes/docs/typst/lib.typ
#let note(body) = block(fill: luma(240), inset: 8pt, body)
```

```typst
// any page of the site
#import "@typeset/theme:0.1.0": note
#note[Worth knowing.]
```

This is the `lib.typ` of the theme in use, or of the nearest one below it that has one. For a particular one: `@typeset/theme-base:0.1.0`.

## npm packages

```toml
[npm]
preact = "^10.24"
```

Name what your scripts import. The packages belong to the *site*, in its `package.json`; `typeset theme add` offers to add them.

## Checking before publishing

```sh
typeset theme check          # in the theme's folder
typeset theme check mytheme  # in a site
```

It builds a demanding sample site with your theme, in each of its languages: headings, lists, code, formulas, tables, pictures, notes, tags, search, PDF, sharing pictures. Then it looks for

- mistakes in `theme.toml`, and options your templates use but it does not list,
- words missing from a language,
- templates that use Typeset's internal variables (`__…`),
- broken HTML, broken links and accessibility problems.

One warning is enough to fail. That is on purpose: the person who installs your theme cannot fix it.

## Publishing

There is no shop to apply to. A git repository with `theme.toml` at its top *is* a published theme.

1. `typeset theme check` finds nothing.
2. Raise `version`.
3. Paste the output of `typeset theme info` into the README: a table of your options.
4. Tag it:

   ```sh
   git tag v1.2.0
   git push origin main v1.2.0
   ```

People install it with `typeset theme add https://github.com/alice/mytheme.git#v1.2.0`. Never move a tag that is out; make a new version.

**Which number to raise**

| | When |
|---|---|
| last, `1.2.1` | something was fixed |
| middle, `1.3.0` | something was added, or an option was renamed with `renamed_from` |
| first, `2.0.0` | an option is gone, changed its kind or became required; a template or a block is gone |

Mark an option `deprecated` for at least one version before you remove it.

An archive (`.tar.gz`) works as well, only without `--to`.

---

[← Templates and styling](templates.md) · [The guide](README.md) · next: [Scripts →](scripts.md)
