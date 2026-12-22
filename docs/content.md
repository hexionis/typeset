**English** · [Türkçe](tr/content.md)

# Writing content

One Typst file is one page. Whatever Typst can do, you can use; Typeset turns it into HTML that browsers, search engines and screen readers understand.

**On this page:** [A page](#a-page) · [Addresses](#files-become-addresses) · [About the page](#about-the-page-frontmatter) · [Links](#links) · [Pictures](#pictures) · [Code and maths](#code) · [Drafts](#drafts-and-dates) · [Menus](#putting-a-page-in-a-menu) · [Languages](#several-languages) · [Old addresses](#when-a-page-moves) · [What Typst becomes](#what-typst-becomes)

**Neighbours:** [Collections](collections.md) make a blog out of pages. [Data](data.md) makes pages out of tables. [`@typeset/web`](web-package.md) lets a page ask about the rest of the site.

## A page

```typst
#metadata((
  title: "How to solder",
  date: datetime(year: 2026, month: 12, day: 1),
  summary: "Heat the board first. That is most of it.",
  tags: ("electronics", "basics"),
)) <frontmatter>

The text starts here.

= What you need

Headings start with `=`. This one is *bold*, this one _italic_.

- a soldering iron
- some patience
```

The top part, the **frontmatter**, says things *about* the page: title, date, tags. You can leave it out. The rest is the page itself.

Two habits worth having:

- Put the page's title in `title`. The template shows it at the top, so your first heading in the text (`=`) is a section below it.
- Leave fonts, sizes and margins to the [theme](themes.md). Typst's page settings (`#set page(…)`) do not reach the web, but they do count in the page's [PDF](templates.md#pdf-versions-pdftyp). What you style yourself, such as a red word or a centred line, does show.

## Files become addresses

| File | Address |
|---|---|
| `content/index.typ` | `/` |
| `content/about.typ` | `/about/` |
| `content/posts/index.typ` | `/posts/` |
| `content/posts/first.typ` | `/posts/first/` |
| `content/Ünlü Yazılar/İlk.typ` | `/unlu-yazilar/ilk/` |

- Letters become plain ones and spaces become `-`.
- `index.typ` is the page of its folder.
- Names that start with `_` are not pages. Keep shared Typst code there: `#import "_lib.typ": note`.
- Other files, such as pictures, are published when a page uses them.
- Want another address? Set `slug`.
- Two pages with the same address stop the build, and it names both.

## About the page: frontmatter

| Field | Holds | What for |
|---|---|---|
| `title` | text | browser tab, lists, feeds, sharing cards |
| `summary` | text | a sentence for search engines, lists and sharing cards |
| `date` | `datetime` | orders the blog. A future date holds the page back |
| `updated` | `datetime` | last change, for feeds and the site map |
| `author` | text or list | otherwise the `author` in `site.toml` |
| `tags`, `categories` | text or list | [tag pages](collections.md#tags-and-other-groupings). Your own groupings work the same way |
| `image` | text | sharing picture: a file beside the page (`cover.jpg`), a path on the site (`/images/card.png`), or a full address |
| `draft` | `true` / `false` | [a draft](#drafts-and-dates) |
| `slug` | text | last part of the address: `slug: "hello"` → `/posts/hello/`. Not for `index.typ` |
| `aliases` | text or list | [old addresses](#when-a-page-moves) that lead here |
| `menu` | text, table or list | [menus](#putting-a-page-in-a-menu) the page is in |
| `weight` | whole number | place in a collection sorted by `weight`, small first |
| `series_order` | whole number | place in its [series](collections.md#series) |
| `template` | text | another template than `page.html`, such as `"wide.html"` |
| `pdf` | `true` / `false` | whether the page has a [PDF](templates.md#pdf-versions-pdftyp); otherwise `[build] pdf` decides |
| `noindex` | `true` / `false` | keeps the page out of search engines, the site map and the site's own search |
| `canonical` | text | the original's address, if this page first appeared elsewhere |
| `lang`, `translation_key` | text | [languages](#several-languages) |
| `islands_load` | text | when the page's [interactive parts](islands.md#when-it-loads) load |
| `scripts` | text or list | [scripts](scripts.md) for this page only: `"js/chart.ts"` |

- **Dates** are Typst's own: `datetime(year: 2026, month: 12, day: 1)`, with `hour: 9, minute: 30, second: 0` if you like. Times are UTC.
- **One value or several:** `tags: "typst"` and `tags: ("typst",)` are the same.
- **Your own fields** are welcome: `accent: "blue"`. Templates and pages can read them. In the `default` theme, `toc: true` shows a table of contents. To catch typos in them, use a [schema](data.md#schemas).
- A wrong kind of value stops the build and points to the line.

## Links

```typst
#link("https://typst.app")[Typst]        // another site
#link("/about/")[about us]               // this site: starts with /
#link(<intro>)[back to the start]        // a label on this page
```

Every link inside the site is checked on every build, and a missing target stops it. So your readers do not find broken links; you do. (`typeset check --external` also tries links to other sites.)

The most durable way names the *file*, not the address. It keeps working when the address changes:

```typst
#import "@typeset/web:0.1.0": page-link

#page-link("first-post.typ")[First post]          // same folder
#page-link("/content/about.typ")[About]           // from the site's folder
#page-link("first-post.typ#intro")[Introduction]  // a heading on that page
```

Headings get an address of their own: `= Getting started` is at `#getting-started`. Give it a label to choose the name: `= Getting started <start>`.

## Pictures

```typst
#figure(
  image("harbour.jpg", alt: "Fishing boats at sunrise"),
  caption: [Six in the morning.],
)
```

Put the picture beside the page. Then:

- **Describe it in `alt`.** Some readers only have that description. A missing one is a warning; for pure decoration write `alt: ""`.
- **Do not resize it.** Typeset makes smaller copies and AVIF versions of JPEG and PNG pictures, and each browser takes the one that fits. ([`[images]`](configuration.md#images))
- **Mind what is in it.** The copies lose the camera's data and location. The original is published too, *with* everything in it: clean it first if that matters.
- `width: 50%` does not carry over; the picture follows the page.
- `image("diagram.pdf")` shows a page of a PDF as a drawing (`page: 2` picks another). Raw pixels become PNG.

## Code

````typst
```rust
fn main() {
    println!("Hello");
}
```
````

Code is coloured by language, in the theme's colours, for light and dark. Without a language it stays plain. Inside a sentence: `` `typeset build` ``.

## Math

```typst
Pythagoras knew that $a^2 + b^2 = c^2$.

$ integral_0^1 x^2 dif x = 1/3 $ <integral>
```

Formulas are real text (MathML): they grow with the page, can be copied, and screen readers can read them. Pages with formulas also load Typst's maths font once, about 660 KB; other pages do not.

<details>
<summary>The finer points</summary>

- Formatting inside a formula stays: bold, italics, colour, underline, strike, highlight, small capitals, links, boxes and small drawings. Font and size do not. `frac(1, 2, style: "skewed")` gives 1⁄2.
- A formula with `cancel` has no equivalent in MathML and becomes a drawing (SVG). The others on the page stay text.
- `[build] math = "svg"` makes all of them drawings: no font to load, but nobody can select them.
- `#math.equation(alt: "…")` sets what a screen reader says. Drawings without it get a plain text version.
- Another font: `math { font-family: … }` in your CSS.

</details>

## Drafts and dates

- `draft: true`: the page is not published.
- A `date` in the future: not published until that day. **The day does not publish it by itself**; the site has to be built again then.
- `typeset dev` shows both. So does `typeset build --drafts --future`.
- A published page that links to a draft stops the build. Otherwise your readers would meet a missing page.

## Putting a page in a menu

```typst
menu: "main",
```

The page appears in its language's main menu, under its own title. To say more:

```typst
menu: (name: "main", weight: 10, title: "About", parent: "/company/"),
```

| Field | |
|---|---|
| `name` | which menu; required |
| `weight` | its place, small first; `0` unless you say otherwise, and may be negative |
| `title` | another label than the page's title |
| `parent` | the address of the item it goes under |

With equal weights, items from [`site.toml`](configuration.md#menu) come first, then pages by title. A list puts the page in several menus: `menu: ("main", (name: "footer", weight: 5))`. If the page is also written into `site.toml`, that entry wins and you get a warning. An unknown `parent` stops the build. Drafts stay out of menus.

## Several languages

```toml
# site.toml
default_lang = "en"
languages = ["en", "tr"]
```

The default language lives at the root, the others in folders: `content/tr/hakkinda.typ` → `/tr/hakkinda/`. You can also put the language in the name: `content/about.tr.typ`.

**How translations find each other**

- Same path, other language: `content/install.typ` and `content/tr/install.typ` are a pair already.
- Different names: give both the same `translation_key: "about"`. Within one language, a key is used once.
- List pages of collections, tags with the same name and their index pages pair up too. For a collection with another name, set `translation_key` in its `index.typ`.

Search engines are told about the pairs, and the `default` theme links them at the foot of the page.

**What each language has of its own:** collections, tags and feeds (`/tr/yazilar/atom.xml`), title and menus ([`[lang.tr]`](configuration.md#language-specific-settings-langcode)), and the interface's words ([`i18n/`](templates.md#interface-words-i18n)). Typst knows the page's language, so quotation marks and hyphens are right without `#set text(lang: …)`.

## When a page moves

List its old addresses:

```typst
aliases: ("/old/post/",),
```

Whoever comes to the old address lands on the new one; with the Docker image and Caddy, as a real 301 redirect.

`content/404.typ` is what people see when nothing is there; `content/tr/404.typ` does it for Turkish. Without one, each language gets a tidy page of its own.

## Typst packages

```typst
#import "@preview/cetz:0.4.2": canvas, draw
```

Packages from Typst Universe are downloaded when first used and then kept. Your `@local` packages work as well. To build without a network, take them along: [`typeset vendor`](deploy.md#building-without-a-network).

## What Typst becomes

| In Typst | On the page |
|---|---|
| `= Heading` | `<h2>` and below; the page's title is the `<h1>` |
| `*bold*`, `_italic_` | `<strong>`, `<em>` |
| `#text(…)` | weight, slant, colour, size, font and language stay. Sizes are relative to the theme's. A colour is the same in light and dark. A font the visitor does not have is replaced by theirs |
| `- `, `+ `, `/ Term: ` | lists. Your own `numbering` (`a)`, `I.`) and `marker` stay |
| `#table(…)` | a table. `table.header` is the head. `fill`, `stroke`, `table.hline` and `table.vline` stay; without a `stroke` the theme draws the lines, and `stroke: none` removes them |
| `#highlight[…]` | `<mark>`, in the theme's colour or your `fill` |
| `#figure(…)` | figure and caption, numbered by Typst |
| `#footnote[…]` | a note at the foot of the page, with a way back |
| `#quote(block: true, attribution: […])[…]` | a quotation with its source |
| `#outline()` | a table of contents |
| `#bibliography("refs.bib")`, `@key` | bibliography and citations, in Typst's styles |
| `#align(…)`, `#set par(justify: true)` | horizontal alignment. Vertical does not carry over |
| `#grid(…)`, `#columns(…)` | columns; one below the other on small screens. A grid cell's `fill` stays, its `stroke` does not |
| `#line(length: 100%)` | a rule, `<hr>` |
| `#block(…)`, `#box(…)`, `#pad(…)` | background, border, corners, padding and size |
| `#stack(…)` | a row or a column, still text |
| `rect`, `circle`, `curve`, CeTZ and other drawings | a drawing (SVG) |
| `#pagebreak()` | nothing: a web page has no pages |

Anything else without an equivalent becomes a drawing, and you get a warning. Curious about one file? `typeset util render content/about.typ`.

A `#set text(…)` at the top of a page colours or sizes all of its text. For the whole site, the theme's CSS is the better place.

---

[← Getting started](getting-started.md) · [The guide](README.md) · next: [Collections →](collections.md)
