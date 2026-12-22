#metadata((
  title: "Settings",
  summary: "What goes into site.toml.",
  weight: 10,
  translation_key: "configuration",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

One file, `site.toml`, at the top of your site. A name that does not exist is a mistake with a line number, so a typing error cannot hide.

```toml
schema_version = 1
title = "My site"
base_url = "https://example.com"
default_lang = "en"
languages = ["en", "tr"]
```

= The parts

#table(
  columns: (auto, 1fr),
  table.header([Part], [What it sets]),
  [`[theme]`], [the theme and its options],
  [`[menu]`], [menus, with entries below entries],
  [`[lang.<code>]`], [name and menus for one language],
  [`[taxonomies]`], [tags, categories, or groupings of your own],
  [`[build]`], [what is made: search, PDFs, site map, sharing pictures],
  [`[images]`], [sizes and quality of pictures],
  [`[feeds]`], [Atom, RSS, JSON],
  [`[seo]`], [the usual sharing picture],
  [`[scripts]`], [how scripts are checked and built],
  [`[hooks]`], [your own programs, before and after a build],
  [`[extra]`], [anything your templates want to know],
)

= Different settings for different places

A profile changes some settings and leaves the rest. `typeset dev` uses `development`, `typeset build` uses `production`, and `--env staging` this one:

```toml
[env.staging]
base_url = "https://staging.example.com"
build = { drafts = true }
```

An environment variable can do it as well. Two underscores go one level down:

```sh
TYPESET_BUILD__MINIFY=false typeset build
```

If several say something, the command line wins, then the environment, then the profile, then `site.toml`.

= Your own steps

```toml
[hooks]
pre_build = ["scripts/fetch-data.sh"]
post_build = ["hooks/stats.ts"]
```

#note[
  Hooks are programs and may do what you may do. Before you build a site from somebody else, look at them, or use `--no-hooks`.
]

Every setting: #link("https://github.com/hexionis/typeset/blob/main/docs/configuration.md")[configuration].
