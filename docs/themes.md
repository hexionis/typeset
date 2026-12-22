**English** · [Türkçe](tr/themes.md)

# Themes

A theme decides how your site looks. It sits in a folder, `themes/<name>/`, and one line chooses it:

```toml
# site.toml
theme = "default"
```

**On this page:** [The two included](#the-two-included) · [Install](#installing-a-theme) · [Adjust](#adjusting-a-theme) · [Change one file](#changing-one-file) · [Upgrade](#upgrading-a-theme)

Making your own? [Writing a theme](theme-authoring.md).

## The two included

```sh
typeset create my-site --theme docs    # a new site
typeset theme add default              # a site you have
```

### `default`, for blogs and small sites

Menu and search at the top, one comfortable column of text. Lists with tags and pages, reading time, a box for series, related pages and the way to the next post.

| Option | Default | |
|---|---|---|
| `accent`, `accent_dark` | `"#0b5cad"`, `"#7cb7ff"` | colour of links and buttons, in light and in dark |
| `font` | `"sans"` | or `"serif"`, `"mono"`; the reader's own fonts, nothing to download |
| `toc` | `false` | a table of contents on every page |
| `list` | `"list"` | or `"cards"`, for lists of posts |

### `docs`, for documentation

A sidebar with all your collections, a wide search box, the page's contents on the right, and previous and next at the foot. On a small screen the sidebar folds away.

| Option | Default | |
|---|---|---|
| `accent`, `accent_dark` | `"#0f6b63"`, `"#5fd6c6"` | colour of links and of your place in the sidebar |
| `font` | `"sans"` | or `"serif"`, `"mono"` |
| `sections` | `[]` | which collections the sidebar shows, in this order; empty means all. With several languages, name those of each |
| `toc` | `true` | the page's contents on the right |
| `repository` | | a link to your project's code |
| `edit_url` | | adds "Edit this page" to each page: `https://github.com/user/repo/edit/main` |

The sidebar orders sections by the `weight` of their `index.typ`, then by title. Pages outside a collection are not in it; put them in the [menu](configuration.md#menu).

Three boxes for your pages come with it:

```typst
#import "@typeset/theme:0.1.0": note, tip, warning
#warning(title: [Back up first])[This command deletes files.]
```

In both themes, a page can decide for itself with `toc: true` or `toc: false`.

## Installing a theme

```sh
typeset theme add https://github.com/alice/docs-theme.git#v1.2.0
```

| Source | For example |
|---|---|
| included | `default`, `docs` |
| git; after `#` a tag, branch or commit | `https://…/docs-theme.git#v1.2.0`, `git@github.com:alice/docs-theme.git` |
| a folder | `../docs-theme`; `./docs` if it has the name of an included one |
| an archive | `docs-theme-1.2.0.tar.gz`, `https://…/docs-theme-1.2.0.tar.gz` |

Typeset checks the theme and whether it suits your version, puts it in `themes/`, and asks two things: should the site use it, and may it add the npm packages the theme needs? `--yes` agrees to both. If the theme builds on another one, it tells you which to install as well.

**A theme is code from somebody else.** Its scripts run in your readers' browsers. Install the ones you trust. Archives that try to write outside their folder are refused, and so is anything over 50 MB or 10,000 files.

### `typeset.lock`

A note of what you installed: source, version and a checksum. Put it in git together with `themes/`, and everyone builds exactly the same site. You never need to edit it.

On every build Typeset compares. A theme file changed by hand gives a warning; a missing theme stops the build and tells you the command that brings it back. A folder you put in `themes/` yourself works without a note.

### See and remove

```sh
typeset theme list
typeset theme remove docs-theme
```

## Adjusting a theme

`typeset theme info docs` lists the options. Set them in `site.toml`:

```toml
[theme]
name = "docs"

[theme.options]
accent = "#8a3ffc"
repository = "https://github.com/alice/project"
```

A misspelled option stops the build and points to the line. In [the panel](admin.md) you can try colours and fonts with your site beside you.

## Changing one file

Do not edit inside `themes/`: the next upgrade would replace your work. Put a file of the same name in your site instead. **Yours always wins.**

```sh
typeset theme eject docs-theme assets/css/style.css
typeset theme eject docs-theme templates/page.html --extend
```

The first copies the file, and from then on it is yours to look after. The second is better for templates: you write only the part you change, and improvements to the rest still reach you. [Templates](templates.md#changing-a-part) shows how.

## Upgrading a theme

```sh
typeset theme upgrade docs-theme --dry-run      # only look
typeset theme upgrade docs-theme                # look, agree, install
typeset theme upgrade docs-theme --to v2.0.0    # another version from git
```

Before anything changes, you see:

- files that are new, different or gone,
- changes to files you have your own version of, so you can take them over,
- options that were renamed (your `site.toml` is updated for you, comments included), that are new and required, or that no longer exist. If you still use one of those, remove it first.

Changed the theme's files by hand? The upgrade stops. Move your changes into the site as above, then repeat with `--force`.

A theme on a branch moves with it; one on a tag stays until you say `--to`. A new Typeset release may bring newer `default` and `docs`: `typeset theme upgrade docs`.

---

[← Configuration](configuration.md) · [The guide](README.md) · next: [Templates and styling →](templates.md)
