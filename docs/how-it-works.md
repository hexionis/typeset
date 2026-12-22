**English** · [Türkçe](tr/how-it-works.md)

# How it works

You type a sentence, press save, and a page changes. This is what happens in between, and why it was built this way. You do not need any of it to use Typeset.

**On this page:** [The short version](#the-short-version) · [The parts](#the-parts) · [A build, step by step](#a-build-step-by-step) · [Why it is like this](#why-it-is-like-this) · [What it will not do](#what-it-will-not-do) · [Where to look in the code](#where-to-look-in-the-code)

## The short version

Typst was made for paper. It turns text into pages with fixed sizes. A website needs the opposite: text that knows it is a heading, a list or a quotation, and leaves the looks to the browser.

So Typeset lets Typst do what it is good at, understanding your file, and steps in just before the layout. At that point everything is still what it means: this is a heading, this is a table. Typeset writes that down as HTML. What has no meaning in HTML, a drawing for example, goes on to Typst's layout after all and comes back as a picture (SVG).

```mermaid
flowchart LR
    src[".typ files"] --> typst["Typst<br/>understands them"]
    typst --> conv["Typeset<br/>writes HTML"]
    typst -. "drawings" .-> svg["Typst's layout<br/>SVG"]
    svg -.-> conv
    conv --> tpl["Templates<br/>header, menu, footer"]
    tpl --> dist["dist/<br/>your site"]
    assets["CSS, scripts,<br/>pictures"] --> dist
```

## The parts

One program, made of seven parts. Each knows only what it has to.

| Part | Its job |
|---|---|
| `typeset-html` | Holds a page as a tree of elements and writes it as safe HTML. Knows nothing of Typst |
| `typeset-typst` | Talks to Typst: reads, converts, draws, colours code. The only part that does |
| `typeset-assets` | CSS, scripts, pictures, npm packages |
| `typeset-site` | Knows the whole site: addresses, collections, languages, templates, feeds, search. Leads the build |
| `typeset-server` | `typeset dev`: watches files and refreshes the browser |
| `typeset-admin` | `typeset admin`: the panel |
| `typeset-cli` | The commands you type |

## A build, step by step

1. **Look around.** Read `site.toml`, find every file in `content/`, give each an address.
2. **First pass.** Compile all pages at once, on all processor cores. The pages do not know each other yet. Typeset notes which of them asked about the others.
3. **Make the index.** From the frontmatter: collections, tags, translations, series.
4. **Second pass.** Only the pages that asked are compiled again, now with answers. That is how a home page can list posts.
5. **Finish the pages.** Addresses for headings, footnotes at the end, links between files turned into links between pages.
6. **Dress them.** Each page goes into its template. List pages, tag pages and feeds are made.
7. **Everything around it.** CSS and scripts, smaller copies of pictures, the site map, search, sharing pictures, PDFs.
8. **Check.** Every internal link has to lead somewhere. Pictures without a description and skipped heading levels are pointed out.
9. **Swap.** The site is written next to the old one, which is replaced at the very end. A build that fails leaves the old site alone.

What has not changed is taken from `.typeset/cache/`. That is why the second build is so much faster than the first, and why a save in `typeset dev` shows up in the browser almost at once.

The same files give the same site, byte for byte, on any computer.

## Why it is like this

<details>
<summary><b>Why not use Typst's own HTML export?</b></summary>

It is an experiment that may change with every version, and this tool has to carry sites for years. Typeset uses the settled core of Typst and does the last step itself. From the HTML part it borrows only the vocabulary, so that `html.elem` works in your files.
</details>

<details>
<summary><b>Why is the version of Typst fixed?</b></summary>

The parts of Typst that Typeset builds on are open, but nobody promises that they stay the same. So one exact version is used, in one part of the program, watched by tests that compare the HTML of every element. A new Typst arrives as a change of its own, after somebody has looked at the differences.
</details>

<details>
<summary><b>Why do the looks come from CSS?</b></summary>

A new theme should not mean new texts. Typst's page layout (margins, columns of a sheet, page numbers) stays behind. What you wrote yourself comes along: bold, a colour, the size of a word, the lines of a table.
</details>

<details>
<summary><b>Why MathML?</b></summary>

Browsers can read it, and so can screen readers and search. A formula MathML cannot express is drawn instead.
</details>

<details>
<summary><b>Why TypeScript without Node.js?</b></summary>

To build your site you should need one program. Typeset fetches Microsoft's own TypeScript compiler for the types and joins the files with rolldown, which is built in. Node.js, Bun or Deno are needed only for hooks written in TypeScript and for Vue, Svelte and Solid, whose compilers are JavaScript themselves.
</details>

<details>
<summary><b>Why no plugins?</b></summary>

A plugin runs inside the program, can break with every version, and makes "it works on my computer" possible. In Typeset everything is built in and switched on in `site.toml`. For your own steps there are [hooks](extending.md): separate programs that see files, never the inside of Typeset. Typst's own `plugin()` works, because it belongs to the language.
</details>

<details>
<summary><b>Why does the panel have no database?</b></summary>

Your site should outlive the panel. It edits the same files you would, and git keeps their history.
</details>

## What it will not do

- **Copy paper.** Page breaks and page numbers mean nothing in a browser. The PDFs have them.
- **Run on your server.** The result is files. Accounts, a shop or a forum need another program; you can link to one, or put it into a template.
- **Manage many authors.** The panel has one login, for one owner.
- **Run on Windows or macOS.** Typeset is made for Linux.

## Where to look in the code

| You wonder about | Look in |
|---|---|
| how an element becomes HTML | `crates/typeset-typst/src/convert/`, and what is expected in `crates/typeset-typst/tests/elements/` |
| what happens in a build | `crates/typeset-site/src/build.rs` |
| `@typeset/web` | `crates/typeset-typst/`, the package is a Typst file |
| the panel's screens | `crates/typeset-admin/ui/` |

The full design record, with every decision and what was weighed against it, is [ARCHITECTURE.md](ARCHITECTURE.md). It is a working paper in Turkish. To change something: [Contributing](../CONTRIBUTING.md).

---

[The guide](README.md)
