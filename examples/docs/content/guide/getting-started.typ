#metadata((
  title: "Getting started",
  summary: "Install, make a site, change something, build.",
  weight: 10,
  translation_key: "getting-started",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": note, tip

= Install

Typeset runs on Linux, on `x86_64` and `ARM64`:

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

Open a new terminal and ask it who it is:

```sh
typeset --version
```

= Make a site

```sh
typeset create my-site --theme docs
cd my-site
```

`docs` is the theme you are looking at. Leave `--theme` out for a simple blog.

#table(
  columns: (auto, 1fr),
  table.header([You get], [It is for]),
  [`site.toml`], [the name of the site, its languages, menus and other settings],
  [`content/`], [your pages, one `.typ` file each],
  [`themes/`], [the theme],
)

= See it

```sh
typeset dev --open
```

Leave this running. Open a file in `content/` in any text editor, change a word and save. The browser follows by itself. If you make a mistake, the page tells you the file, the line and what is wrong.

#tip(title: [Drafts in development])[
  A page with `draft: true`, or a date in the future, shows up here but not in the finished site. Write in peace.
]

= Build it

```sh
typeset build
```

The finished site is in `dist/`. That folder is all a server needs.

#note[
  With `--strict`, warnings count as mistakes: a picture without a description, for example. A good habit before you publish.
]

Next: #page-link("content.typ")[Writing].
