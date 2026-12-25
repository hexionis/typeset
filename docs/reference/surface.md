**English** · [Türkçe](../tr/reference/surface.md)

# Public surface

Every name you can rely on, in one place. This page is for looking things up; the guides explain them.

**Everything listed here is stable.** It keeps its name and its meaning in all 1.x versions, as [promised](../compatibility.md). What is *not* covered stands at the end, under [Not part of the promise](#not-part-of-the-promise). Tests compare these lists with the program, so they are complete.

**On this page:** [Commands](#commands) · [Exit codes](#exit-codes) · [Environment variables](#environment-variables) · [Folders and files](#folders-and-files) · [Hooks](#hooks) · [`site.toml`](#sitetoml) · [`theme.toml`](#themetoml) · [`typeset.lock`](#typesetlock) · [`_collection.toml`](#_collectiontoml) · [`_from_data.toml`](#_from_datatoml) · [Schemas](#schemas) · [Frontmatter](#frontmatter) · [`@typeset/web`](#typesetweb) · [Templates](#templates) · [Scripts](#scripts) · [Output](#output)

## Commands

[Guide](../commands.md)

| Command | |
|---|---|
| `typeset create <folder> [--lang] [--theme]` | makes a site |
| `typeset new page <path>`, `typeset new collection <path>` | adds to it |
| `typeset dev` | shows it while you work |
| `typeset admin [--port] [--site-port] [--no-open]` | opens the [panel](../admin.md) |
| `typeset admin [--address] [--site-address] [--host] [--allow-programs]`, `typeset admin password` | the panel [on a server](../admin-server.md) |
| `typeset check`, `typeset build`, `typeset preview` | checks, builds and shows the result |
| `typeset theme add`, `list`, `remove`, `upgrade`, `eject` | uses themes |
| `typeset theme new`, `check`, `info [--format md\|json]` | makes them |
| `typeset add`, `remove`, `install`, `vendor` | npm and Typst packages |
| `typeset info [--format json]`, `typeset doctor`, `typeset clean` | care |
| `typeset util render`, `typeset util highlight-css` | tools |

Also stable: the fields of `--format json`.

## Exit codes

| Code | |
|---|---|
| `0` | all is well |
| `1` | the build failed, or had warnings with `--strict` |
| `2` | a mistake in the settings or on the command line |

## Environment variables

| Name | |
|---|---|
| `TYPESET_ENV` | the [profile](../configuration.md#profiles-envname) |
| `TYPESET_<KEY>` | any setting: `TYPESET_BUILD__MINIFY` |
| `TYPESET_DEPLOY_HOOK` | the address the panel tells about a release. Not a setting |
| `SOURCE_DATE_EPOCH` | the moment of the build, fixed |
| `NO_COLOR` | no colours in the terminal |

## Folders and files

| Path | |
|---|---|
| `site.toml` | settings |
| `content/` | pages (`.typ`) and their pictures |
| `content/**/_collection.toml` | a collection |
| `content/**/_from_data.toml`, `_item.typ` | pages from data |
| `data/` | data files: `.toml`, `.json`, `.yaml`, `.yml`, `.csv` |
| `data/**/<name>.schema.toml` | the schema of one |
| `templates/` | your templates |
| `assets/` | CSS, TypeScript, pictures, fonts for the site |
| `static/` | files copied as they are |
| `i18n/` | interface words |
| `themes/<name>/` | themes: `theme.toml`, `templates/`, `assets/`, `i18n/`, `static/`, `data/`, `typst/lib.typ` |
| `typeset.lock` | which themes were installed |
| `fonts/` | fonts for Typst |
| `vendor/packages/` | Typst packages taken along |
| `package.json`, `package-lock.json`, `node_modules/` | npm packages |
| `tsconfig.json` | TypeScript settings |
| `dist/` | the finished site |

## Hooks

[Guide](../extending.md)

| Name | |
|---|---|
| `TYPESET_ROOT` | the site's folder, where the hook runs |
| `TYPESET_OUT` | an empty folder; what you put there joins the site |
| `TYPESET_DIST` | the finished site, to read. Only in `post_build` |
| `TYPESET_BASE_URL` | the site's address |
| `TYPESET_ENV` | the profile |
| `TYPESET_DEV` | `1` in `typeset dev`, otherwise `0` |
| `TYPESET_CHANGED` | in `typeset dev`, the changed files, one on each line; empty in a full build |
| `--no-hooks` | leaves hooks out |
| module `typeset/hooks` | `write`, `distFiles`, `readDist`, `changed`, `root`, `outDir`, `distDir`, `baseUrl`, `env`, `dev` |
| `.typeset/cache/hooks/typeset-hooks.d.ts` | its types, for your editor |

## `site.toml`

[Guide](../configuration.md). Each can also be set in a profile or by an environment variable.

| Key | Kind | |
|---|---|---|
| `schema_version` | whole number | `1` |
| `title` | text | the site's name |
| `author` | text | the usual author |
| `base_url` | address | where the site is |
| `default_lang` | text | main language |
| `languages` | texts | all languages |
| `theme` | text or table | the theme |
| `theme.name` | text | its name, in the table form |
| `theme.options` | table | its options |
| `menu` | table | menus, by name |
| `menu.<name>[].title` | text | what an entry says |
| `menu.<name>[].url` | text | where it goes |
| `menu.<name>[].weight` | whole number | its place |
| `menu.<name>[].children` | list | entries below it |
| `lang` | table | settings for one language |
| `lang.<lang>.title` | text | the site's name in it |
| `lang.<lang>.menu` | table | its menus |
| `taxonomies` | table | groupings |
| `taxonomies.<name>.feed` | yes/no | feeds for each term |
| `taxonomies.<name>.paginate` | whole number | posts on a page |
| `taxonomies.<name>.title` | text, or one for each language | the name people see |
| `taxonomies.<name>.renamed` | table | old term → new term |
| `build` | table | what is built |
| `build.minify` | yes/no | smaller HTML and CSS |
| `build.pdf` | yes/no | PDFs |
| `build.search` | yes/no | search |
| `build.og_images` | yes/no | sharing pictures |
| `build.drafts` | yes/no | publish drafts |
| `build.future` | yes/no | publish future pages |
| `build.sitemap` | yes/no | `sitemap.xml` |
| `build.robots` | yes/no | `robots.txt` |
| `build.not_found` | yes/no | 404 pages |
| `build.math` | `"mathml"`, `"svg"` | how formulas are written |
| `build.related` | table | `by`, `limit` |
| `build.reading_speed` | whole number, or one for each language | words a minute |
| `images` | table | pictures |
| `images.widths` | whole numbers | widths of the copies |
| `images.avif` | yes/no | AVIF copies |
| `images.quality` | 1 to 100 | their quality |
| `feeds` | table | feeds |
| `feeds.formats` | list | `atom`, `rss`, `json` |
| `feeds.limit` | whole number | how many posts |
| `seo` | table | sharing |
| `seo.image` | text | the usual picture |
| `seo.twitter` | text | the site's X handle |
| `scripts` | table | scripts |
| `scripts.minify` | yes/no | smaller scripts |
| `scripts.env` | table | values for `import.meta.env` |
| `scripts.typecheck` | `"auto"`, `"always"`, `"off"` | when type mistakes stop the build |
| `scripts.budget_kb` | whole number | warn above this size |
| `scripts.integrity` | yes/no | checksums |
| `hooks` | table | hooks |
| `hooks.pre_build` | commands | before the build |
| `hooks.post_build` | commands | after it |
| `hooks.timeout` | seconds | for each |
| `hooks.runtime` | `"auto"`, `"node"`, `"bun"`, `"deno"` | what runs `.ts` and `.js` |
| `extra` | table | your own values |
| `env` | table | profiles: `[env.<name>]` |

## `theme.toml`

[Guide](../theme-authoring.md#themetoml)

| Key | Kind | |
|---|---|---|
| `schema_version` | whole number | `1` |
| `name` | text | the same as the folder |
| `version` | version | `1.2.0` |
| `typeset` | versions | what it works with |
| `description`, `license`, `authors`, `homepage` | text; `authors` is a list | about it |
| `extends` | text | the theme it builds on |
| `languages` | texts | languages of `i18n/` |
| `npm` | table | packages it needs |
| `options` | table | its options, `[options.<name>]`, see [Schemas](#schemas) |

## `typeset.lock`

[Guide](../themes.md#typesetlock). Written by `typeset theme`; read it, do not edit it.

| Key | |
|---|---|
| `version` | `1` |
| `[[theme]]` | one for each installed theme, by name |
| `name`, `version` | which one |
| `source` | from where; `typeset:<name>` for an included one |
| `ref`, `commit` | the tag or branch you asked for, and the commit |
| `hash` | checksum, `blake3:…` |

## `_collection.toml`

[Guide](../configuration.md#collection-settings-_collectiontoml)

| Key | Kind | |
|---|---|---|
| `title` | text | the list page's title |
| `sort_by` | `"date"`, `"weight"`, `"title"` | order by |
| `order` | `"asc"`, `"desc"` | which way |
| `paginate` | whole number | posts on a page |
| `template` | text | the list page's template |
| `feed` | yes/no | feeds |
| `schema` | table | rules for the fields |

## `_from_data.toml`

[Guide](../data.md#pages-from-data)

| Key | Kind | |
|---|---|---|
| `data` | text | the data file; `{lang}` stands for the language |
| `items` | text | where the list is in it |
| `slug` | text | the field for the address, or `{field}` in a text |
| `lang` | text | the field with the language |
| `template` | text | the page's Typst file; normally `_item.typ` |
| `draft` | text | the field that marks a draft |
| `filter` | table | only records with these values |
| `fields` | table | page field = record field, or `{field}` in a text |

## Schemas

[Guide](../data.md#schemas). Used in `_collection.toml`, `data/<name>.schema.toml` and a theme's `[options]`.

| | |
|---|---|
| Kinds | `string`, `int`, `float`, `bool`, `date`, `datetime`, `enum`, `color`, `url`, `image`, `markup`, `list`, `object` |
| Kinds, not in theme options | `page`, `ref` |
| Keys | `type`, `required`, `default`, `min`, `max`, `pattern`, `values`, `items`, `fields`, `to`, `key`, `label`, `description`, `deprecated`, `renamed_from` |
| Only for pages and data | `strict` |
| Only for theme options | `css` |

## Frontmatter

[Guide](../content.md#about-the-page-frontmatter). Fields of your own are welcome; they are in `page.frontmatter`.

| Field | Kind | |
|---|---|---|
| `title` | text | |
| `summary` | text | one sentence about it |
| `date` | `datetime` | published on |
| `updated` | `datetime` | last changed |
| `draft` | yes/no | not published |
| `noindex` | yes/no | not found by search |
| `weight` | whole number | place in a collection |
| `series_order` | whole number | place in a series |
| `menu` | text, table or list | menus it joins: `name`, `weight`, `title`, `parent` |
| `tags` | text or list | |
| `categories` | text or list | |
| `aliases` | text or list | old addresses |
| `author` | text or list | |
| `template` | text | another template |
| `slug` | text | last part of the address |
| `lang` | text | language |
| `translation_key` | text | ties translations together |
| `image` | text | sharing picture |
| `canonical` | text | the original's address, if this is a copy |
| `pdf` | yes/no | has a PDF |
| `scripts` | text or list | scripts of this page |
| `islands_load` | text | when its [interactive parts](../islands.md#when-it-loads) load |

Every grouping in `[taxonomies]` is a field too: `series`, for example.

## `@typeset/web`

[Guide](../web-package.md). `#import "@typeset/web:0.1.0": …`

| Name | |
|---|---|
| `site` | settings of the site, and `site.theme` |
| `page` | `page()`: this page |
| `pages` | `pages(collection, lang, taxonomy, term, named, where, sort, limit, offset)` |
| `group-by` | groups with `name`, `date`, `url`, `pages` |
| `menu` | `menu("main", lang)`: `title`, `url`, `children`, `current`, `active` |
| `collection` | one collection, in order |
| `terms` | the terms of a grouping |
| `page-link` | a link by file |
| `class` | a `<div>` or `<span>` with a class |
| `raw-html` | HTML, unchecked |
| `as-svg` | content as a drawing |
| `script` | loads a script |
| `data` | gives it values |
| `data-file` | reads a data file |
| `item` | the record, in `_item.typ` |
| `island` | an interactive part: `props`, `load`, `margin`, `timeout`, `inline`, `id`, `class`, `tag` |
| `pdf-template` | the built-in PDF layout |

A theme's helpers: `@typeset/theme:0.1.0` for the one in use, `@typeset/theme-<name>:0.1.0` for one of those it builds on.

## Templates

[Guide](../templates.md)

**Names a template knows:** `site`, `theme`, `page`, `pages`, `lang`, `home`, `collections`, `sections`, `taxonomies`, `feeds`, `collection`, `paginator`, `taxonomy`, `term`, `data`, `search` (empty if search is off). [What is in them](../templates.md#what-a-template-knows) is stable as well, `page.related`, `page.series`, `page.previous`, `page.next` and `page.backlinks` included.

| Function | |
|---|---|
| `url(path, absolute=false)` | an address |
| `asset(path)` | the address of a file in `assets/` |
| `script(path)` | a script |
| `island(path, props={}, load="load", margin, timeout, id, class, tag, body)` | an interactive part |
| `pages(collection, lang, taxonomy, term, named, where, sort, limit, offset)` | some pages |
| `t(key)` | an interface word |
| `… \| date(format)` | a date, written out |
| `… \| group_by(key)` | pages in groups |

Everything minijinja brings (`length`, `items`, `default`, …) works too.

| File | |
|---|---|
| `base.html`, `page.html`, `collection.html`, `taxonomy.html`, `term.html`, `404.html` | Typeset's templates. `base.html` has the blocks `head` and `main` |
| `typeset/head.html` | what belongs in `<head>` |
| `typeset/search.html` | the search box |
| `@theme/<name>` | the theme's file |
| `@theme:<theme>/<name>` | that of one theme below it |
| `@typeset/<name>` | Typeset's file |

Names that begin with `@` are reserved.

**Built-in words:** `not_found.title`, `not_found.text`, `not_found.home`, `pdf.link`, `months.long`, `months.short`.

## Scripts

[Scripts](../scripts.md), [interactive parts](../islands.md)

| Module | |
|---|---|
| `"typeset"` | `data`, `theme`, `hydrate`, `channel`; types `Island`, `IslandContext`, `Channel`, `PageData`, `Collections`, `CollectionPage` |
| `"typeset/data/<name>"` | a data file, with types |
| `"typeset/islands/preact"`, `react`, `solid`, `vue`, `svelte` | `mount(component, mapProps?)` |
| `"typeset/islands/element"` | `mount(tag, mapProps?)`, `define(tag, init)` |

`.vue` and `.svelte` files in `assets/` are interactive parts, unless their name begins with `_`. For your CSS: `data-island`, `data-island-ready`, `data-island-error`.

## Output

- The addresses of pages, feeds, the site map and PDFs.
- [Class names](../templates.md#class-names): `math`, `frame`, `footnotes`, `hl-*`, …
- The format of `_redirects.caddy`.

## Not part of the promise

These may change any day. Do not build on them.

| | |
|---|---|
| Wording of messages | read the exit code or `--format json` instead |
| `.typeset/` | except the one file named under [Hooks](#hooks) |
| File names under `/assets/` | use `asset()` |
| `/assets/typeset/`, `data-typeset-script`, `typeset-data-<name>` | |
| The value of `data-island`; `data-load`, `data-margin`, `data-timeout`, `data-props`, `typeset-props-…` | |
| HTML inside Typeset's own templates | build on their blocks, or wrap them |
| Template variables that begin with `__`, names in `@typeset/web` that begin with `_` | |
| The panel's screens and its `/api/v1/` | |

---

[← Commands](../commands.md) · [The guide](../README.md) · next: [What will not break →](../compatibility.md)
