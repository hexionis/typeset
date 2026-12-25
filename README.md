**English** · [Türkçe](README.tr.md)

# Typeset

**Write in Typst. Publish a website.**

Typst is a small language for beautiful documents. Typeset takes the same files and gives you a website instead of a stack of paper: headings stay headings, tables stay tables, formulas stay formulas. It is one program, with no database and nothing else to install.

```typst
#metadata((
  title: "Soldering, slowly",
  date: datetime(year: 2026, month: 12, day: 22),
)) <frontmatter>

Heat the *board* first, then bring the solder.

$ P = I^2 R $
```

Save that as `content/blog/soldering.typ`, and it is a page at `/blog/soldering/`. It is in the blog's list, the feed, the site map and the search too.

## Five minutes

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

Open a new terminal, then:

```sh
typeset create my-site
cd my-site
typeset dev --open
```

Change a file in `content/` and watch the browser follow. When you like what you see, `typeset build` writes the finished site to `dist/`, ready for any web server.

Ready-made programs are for Linux (x86_64 and ARM64). There is a Docker image, `ghcr.io/hexionis/typeset`, and you can [build from source](docs/getting-started.md#1-install).

## Rather not use a terminal?

```sh
typeset admin
```

![The panel's editor: the page as the site shows it, with its map on the left and the buttons above](docs/images/admin-editor.png)

The panel opens in your browser. Write on the page itself, add pictures, arrange menus, change colours, and publish with one button. It works on the site's own files, so you can move between the panel and your text editor whenever you like. [Tour of the panel](docs/admin.md)

## What you get

| | |
|---|---|
| **Pages people can read** | Real HTML elements, MathML formulas, drawings as SVG. Missing picture descriptions and skipped heading levels are reported on every build. |
| **Pages that load fast** | Smaller copies of pictures, AVIF, minified HTML and CSS, file names that can be cached for good. |
| **Everything around the page** | Atom, RSS and JSON feeds, site map, sharing pictures, redirects from old addresses, search without a server. |
| **A PDF of any page** | Set by Typst itself, from the same file. |
| **No broken links** | Every build checks the links inside the site. |
| **A look of your own** | Two themes included; adjust them, extend them, or write one. |
| **Room to grow** | TypeScript, npm packages without Node.js, and components in Preact, React, Solid, Vue or Svelte. |

Typeset suits blogs, documentation, project pages and course notes. It does not do memberships, shopping carts or forums: the result is plain files.

## Find your way

| I want to… | Read |
|---|---|
| make my first site | [Getting started](docs/getting-started.md) |
| write pages, blogs, tags, several languages | [Writing content](docs/content.md), [Collections](docs/collections.md) |
| keep lists and tables, and make pages from them | [Data](docs/data.md) |
| change a setting | [Configuration](docs/configuration.md) |
| manage the site from the browser | [The panel](docs/admin.md), also [on a server](docs/admin-server.md) |
| change how it looks | [Themes](docs/themes.md), [Templates](docs/templates.md), [writing a theme](docs/theme-authoring.md) |
| add scripts or interactive parts | [Scripts](docs/scripts.md), [Interactive parts](docs/islands.md) |
| run my own program during a build | [Extending Typeset](docs/extending.md) |
| put it online | [Publishing](docs/deploy.md) |
| look up a command | [Commands](docs/commands.md) |
| know what will not change under me | [Public surface](docs/reference/surface.md), [What will not break](docs/compatibility.md) |

Two sites to take apart: [`examples/showcase/`](examples/showcase/) uses every feature, and [`examples/docs/`](examples/docs/) is a documentation site in two languages.

## The project

[Changes](CHANGELOG.md) · [How it works](docs/how-it-works.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Roadmap](PLAN.md) (in Turkish)

Typeset is free under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), whichever you prefer. Sites made with it belong entirely to their owners. Licences of the software inside it are in [`licenses/`](licenses/).
