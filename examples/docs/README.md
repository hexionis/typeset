**English** · [Türkçe](README.tr.md)

# A documentation site

A small site in two languages, made with the included `docs` theme. Copy it if you want to document something of your own.

```sh
typeset dev --open --root examples/docs
```

**What to look at**

| You want | Look at |
|---|---|
| a side menu, in your order | `sections` in `site.toml`, and `weight` at the top of each page |
| submenus at the top | `children` in `[menu]` |
| an "Edit this page" link | `edit_url` in `site.toml` |
| English at `/`, Turkish at `/tr/` | `content/` and `content/tr/`, tied together by `translation_key` |
| boxes for notes, tips and warnings | `#import "@typeset/theme:0.1.0": note, tip, warning` in the pages |
| one list used by several pages | `data/commands.toml` |
| a link to the other language at the top of each page | `templates/`, which changes two of the theme's templates |
| a theme installed with `typeset theme add docs` | `themes/docs/` and `typeset.lock` |

Build it with `typeset build --root examples/docs`. The result is in `examples/docs/dist/`.

The site is an example. The real guide to Typeset is in [`docs/`](../../docs/README.md).
