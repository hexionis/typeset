**English** · [Türkçe](tr/data.md)

# Data

A team, a price list, a programme of events: write it down once as a table, and use it everywhere. Typeset can check it for mistakes, and even make a page out of every row.

**On this page:** [Data files](#data-files) · [Pages from data](#pages-from-data) · [Schemas](#schemas) · [Kinds of values](#kinds-of-values)

## Data files

```toml
# data/team.toml
[[members]]
id = "ada"
name = "Ada Lovelace"
role = "Editor"
joined = 2024-03-01
bio = "Writer and *editor*."
```

```typst
#import "@typeset/web:0.1.0": data-file

#for member in data-file("team").members [
  - #member.name (#member.role), here since #member.joined.year()
]
```

The name is the path inside `data/`, without the ending: `data/org/units.yaml` is `"org/units"`. Three places read the same file:

| Where | How |
|---|---|
| a page | `data-file("team")` |
| a template | [`data.team`](templates.md#data-files-data) |
| a script | [`import team from "typeset/data/team"`](scripts.md#data-files) |

- **Formats:** `.toml`, `.json`, `.yaml` / `.yml`, `.csv`. Anything else in `data/` is ignored.
- **CSV:** the first line names the columns, every other line is one record. All values are text, unless a [schema](#a-schema-for-a-data-file) says otherwise (or you write `int(row.qty)`).
- **Dates** in TOML are real dates in pages (`.display()` works) and text such as `"2024-03-01"` in templates and scripts.
- **One name, one file:** `team.toml` beside `team.json`, or beside a folder `team/`, is an error.
- **Themes** can bring data. Your file with the same name replaces theirs entirely.
- A broken file stops the build, with line and column, even if nothing reads it.
- A change rebuilds only the pages that read the file.

Data from an API, fresh on every build? A [hook](extending.md) can fetch it.

> `data-file` reads a file. [`data`](web-package.md#scripts-and-their-values) is something else: it hands a value from a page to a script.

## Pages from data

One page for each member of the team, without writing any. Add two files to a folder in `content/`:

```toml
# content/team/_from_data.toml
data = "team"        # data/team.toml
items = "members"    # the list in it
slug = "id"          # the address: /team/ada/

[fields]             # field of the page = field of the record
title = "name"
date = "joined"
summary = "{name}, {role}"
```

```typst
// content/team/_item.typ
#import "@typeset/web:0.1.0": item

*Role:* #item().role

#eval(item().bio, mode: "markup")
```

Ada now has a page at `/team/ada/`, and so has everyone you add to the table.

| Key | |
|---|---|
| `data` | the data file's name; required |
| `items` | the way to the list in it, such as `"org.members"`. Leave out if the file *is* a list, as CSV is |
| `slug` | the field for the address; `slug` if you leave it out. `"Ada Lovelace"` becomes `ada-lovelace` |
| `[fields]` | what goes into the page's [frontmatter](content.md#about-the-page-frontmatter) |
| `[filter]` | only these records: `role = "Editor"`, or any of several: `city = ["Izmir", "Ankara"]` |
| `draft` | a yes/no field: `true` makes the page a draft |
| `lang` | the field with the page's language |
| `template` | the Typst file for the page; `_item.typ` if you leave it out. `"../_person.typ"` from this folder, `/…` from the site's |

- `slug` and `[fields]` can reach inside (`"address.city"`) and combine (`"{year}-{id}"`).
- These are pages like any other: tags, feeds, search, site map, sharing pictures and PDFs all work. With a `_collection.toml` in the folder they form a [collection](collections.md) and follow its schema.
- Pages you write by hand can live in the same folder. Link to made ones as if their file existed: `#page-link("/content/team/ada.typ")`.
- `_item.typ` can have frontmatter of its own; `[fields]` wins.
- If the records are named tables (`[ada]`, `[grace]`), the name is the address.
- Changing one record rebuilds one page.
- A record without its `slug`, a wrong kind of value or an address used twice stops the build and points into the data file. An empty list, or a field no record has, is a warning.

**In several languages,** either keep a file for each (`data = "team.{lang}"` reads `data/team.en.toml` and `data/team.tr.toml`; equal addresses are translations), or a language in each record (`lang = "lang"` in `_from_data.toml`). With different addresses, `translation_key = "id"` under `[fields]` pairs them. Otherwise the pages take the folder's language.

## Schemas

A schema says what a record must look like. A typo is then caught on your computer, and not by a reader:

```text
error: frontmatter field `level`: expected one of `intro`, `advanced`, found `"advnced"`; did you mean `advanced`?
 --> content/posts/first-post.typ:4:3
```

You never need one. Without a schema, anything goes.

### A schema for a collection

```toml
# content/posts/_collection.toml
title = "Posts"

[schema]
strict = true
title = { type = "string", required = true, max = 70 }
date = { type = "date", required = true }
level = { type = "enum", values = ["intro", "advanced"], default = "intro" }
cover = "image"
editor = { type = "ref", to = "data:team.members", key = "id" }
related_posts = { type = "list", items = { type = "ref", to = "collection:posts" } }
```

- Each line is a field: just its kind (`cover = "image"`), or a table with rules.
- It covers every page of the collection but `index.typ`. In a collection within a collection, the inner one counts. In a language's folder, it is for that language.
- `strict = true` refuses fields it does not know. Typeset's own fields and your groupings are always known.
- You can make Typeset's own fields required, or limit them. You cannot change their kind: `title` stays text.
- A missing field gets its `default`, or `none`.
- `typeset check` shows all mistakes on all pages at once, and `typeset new page` fills in what is required.

### A schema for a data file

It sits beside the file: `data/team.schema.toml` for `data/team.toml`.

```toml
[members]
type = "list"
required = true

[members.items]
type = "object"

[members.items.fields]
id = { type = "string", required = true }
name = { type = "string", required = true }
role = { type = "string", default = "Author" }
joined = "date"
bio = "markup"
```

- If the file is a list (CSV, or JSON that starts with `[`), the schema describes one record.
- In CSV, columns of kind `int`, `float` and `bool` become real numbers and yes/no values: `#row.price * 2`. An empty cell is a missing value.
- In JSON and YAML, text of kind `date` becomes a real date.
- Defaults are there for pages, templates and scripts alike.
- A theme's schema also checks your file of the same name, unless you bring your own. A schema without a file is an error.

[The panel](admin.md) uses the schema too: with one, you get a proper form.

## Kinds of values

| `type` | What it accepts |
|---|---|
| `string` | text. `min` / `max` limit the length, `pattern` is a regular expression |
| `int`, `float` | whole and decimal numbers. `min` / `max` limit the value |
| `bool` | `true`, `false` |
| `date`, `datetime` | a day; a day with an optional time. In data: `2026-12-01`, `2026-12-01T09:30:00` |
| `enum` | one of `values` |
| `color` | `#rgb`, `#rrggbb`, `#rrggbbaa` |
| `url` | an `https://…` address |
| `image` | a picture that exists: in `assets/`, beside the page, a `/` path on the site, or a full address |
| `page` | a page that exists: `"/about/"` or `"/content/about.typ"` |
| `ref` | something in another place, [see below](#pointing-at-something) |
| `markup` | text with Typst in it, checked when the site is built |
| `list` | several values, each like `items`. `min` / `max` limit how many. A single value counts as a list of one |
| `object` | fields within a field, described in `fields` |

All of them take `required`, `default`, `deprecated` and `renamed_from`, which work as they do for [theme settings](theme-authoring.md#a-themes-settings).

### Pointing at something

- `to = "collection:posts"`: a page there, by its path (`"2026/summary"`), slug or file.
- `to = "data:team.members"`: a record there, by its `slug`, or by another field with `key = "id"`. For a file that is a list: `to = "data:prices"`.

If the target does not exist, the build stops; if it is a draft or still in the future, it says so. The field keeps the text you wrote. To get the record behind it, look it up:

```jinja
{% for member in data.team.members if member.id == page.frontmatter.editor %}
  {{ member.name }}
{% endfor %}
```

For a page, `pages(named=…)` finds it, however it was written: by its path, slug, address or file. The panel writes the file, so that moving the page does not break the link.

```jinja
{% for project in pages(collection="projects", named=page.frontmatter.project) %}
  <a href="{{ project.url }}">{{ project.title }}</a>
{% endfor %}
```

`author` may be a `ref`, but feeds and sharing cards print it as written. If you store short names such as `ada`, use a field of your own, like `editor`.

### Text with Typst in it

A `markup` field is plain text until you evaluate it:

```typst
#eval(member.bio, mode: "markup")
```

---

[← Collections](collections.md) · [The guide](README.md) · next: [`@typeset/web` →](web-package.md)
