**English** · [Türkçe](CHANGELOG.tr.md)

# Changes

What each version of Typeset brought, newest first. Up to 0.4 the program was called `tfw`.

Version numbers follow [SemVer](https://semver.org). Since 1.0 there is a [promise about what will not break](docs/compatibility.md). If you have to do something after an upgrade, it stands under **Moving over**.

## Unreleased

## 1.2.1 - 2026-12-26

A small release: newer parts inside, some with security fixes. Your site and what it looks like stay the same.

### Changed

- The panel on a server takes the newest version when it is restarted (`pull_policy: always` in `deploy/admin/compose.yaml`). If yours is older, add that line.
- The `Dockerfile` for a site uses Caddy 2.11, which has security fixes. If your site has its own copy, write `FROM caddy:2.11-alpine` in it.
- The libraries Typeset is made of are up to date. Downloads over HTTPS (themes, npm packages, Typst packages) use a newer encryption library.

## 1.2.0 - 2026-12-25

The admin panel is new: you write on the page itself. Nothing has to be done after the upgrade.

### Added

- **A new admin panel.** You write on the page itself, as your site shows it. Buttons for everything common in Typst: text, colours, lists, tables, pictures, shapes, formulas, code, notes, sources. Nobody needs to know Typst for it, and what you do not touch in a file stays as it was, to the letter.
  - A map of the page beside it: go to a section, or drag it elsewhere.
  - Every time you worked on a page is kept. See it as it was, take back one paragraph or all of it.
  - Notes to yourself in the margin. They are never published.
  - PDF of any page from its **⋯** menu; the original beside a translation; the page as wide as on a phone.
  - New screens, in light and dark. Lists show the look of each page.
  - All of it works with the keyboard alone. [Tour of the panel](docs/admin.md)
- `pages(named: …)` finds the page a frontmatter field points at, whether it was written as a short name, an address or a file. In Typst and in templates.

### Changed

- Texts a schema requires are now empty in a new page. They used to say "TODO", which could be published.
- **Colours and lines you give a table now show on the site:** `fill` and `stroke` of `table` and `table.cell`, `table.hline` and `table.vline`. Tables without `stroke` look as before. Tables with `stroke: none` no longer get the theme's lines.

### Fixed

- Code boxes that scroll sideways can now be scrolled with the keyboard.
- `pages(where: …)`, sorting and grouping stopped the build for a field that the collection's schema describes but no page uses yet.
- The colour of `#highlight(fill: …)` was lost.
- The colour of grid cells, `grid(fill: …)`, was lost.
- Drawings and other parts shown as a picture now stand where `#align(…)` puts them.
- `#par(justify: true)[…]` did not justify, although `#set par(justify: true)` did.
- Admin panel: if the connection broke for a moment, a page stayed "not saved" until the next key. It is saved again by itself now, and lists and previews are asked for again.

## 1.1.0 - 2026-12-22

The admin panel: run your site from the browser, and from a server or your phone if you like. It also closes a security hole, so please upgrade.

### Added

- **The admin panel.** `typeset admin` lets you write with a live preview, add pictures, edit data, tags and menus, change the theme and `site.toml`, publish with one button and return to an earlier release. In English and Turkish. It edits the site's files and has no database. [Guide](docs/admin.md)
- **The panel on a server.** `typeset admin --address … --site-address …` asks for a password and a one-time code. The Docker image has a `typeset-admin` command, and there is a compose file for Coolify. [Guide](docs/admin-server.md)
- A renamed tag can send its old address to the new one: `tags = { renamed = { old = "new" } }` in `[taxonomies]`.

### Changed

- The repository is now `github.com/hexionis/typeset`, the Docker image `ghcr.io/hexionis/typeset`. **If your Dockerfile says `ghcr.io/efe-clk/typeset`, change it:** the old address no longer works.
- The Docker image includes `git` and `openssh-client`, which the panel needs on a server.

### Fixed

- **Security:** With `import` or `new URL(…, import.meta.url)`, a script could bring a hidden file, or one from outside the site, into the published site. A page could read `.git/config`. Both are build errors now. Sites you wrote yourself were not at risk; a theme you should not have trusted could have used it.
- Titles are sorted by the alphabet of their language. Ç, İ, Ö, Ş and Ü no longer come after Z. This holds for collections (`sort_by = "title"`), menus, `pages(sort: "title")` and `sections` in templates.
- `typeset dev` stops with Ctrl+C even while the site is open in a browser tab.
- `typeset dev` no longer misses a change saved during the first build, and changes in `node_modules/` no longer rebuild the site.
- The files in `include` of `tsconfig.json` are not searched any more. A typing mistake there could make a build look through the whole disk. Now the mistake is shown at once, with its line.

## 1.0.0 - 2026-12-12

The first stable version. The [public surface](docs/reference/surface.md) is fixed and guarded by tests, and the [compatibility promise](docs/compatibility.md) begins.

### Added

- **Data files.** TOML, JSON, YAML and CSV files in `data/` can be read by name everywhere: `data-file("team")` in a page, `data.team` in a template, `import team from "typeset/data/team"` in TypeScript, with types. A theme can bring data too; the site's file of the same name wins. A broken file is shown with its line. [Guide](docs/data.md)
- **Schemas** say which fields the pages of a collection or the records of a data file have: kind, required, default, limits. They stand in `[schema]` of `_collection.toml` or in `data/<name>.schema.toml`. Mistakes are shown with their line, and `typeset check` lists them all at once. A `ref` points to another page or record, which has to exist. `typeset new page` writes the required fields, and TypeScript gets its types from the schema. [Guide](docs/data.md#schemas)
- **Pages from data.** `_from_data.toml` and `_item.typ` make a page for each record: a profile for everybody in the team, a page for every product. They take part in everything else pages do. [Guide](docs/data.md#pages-from-data)
- **Related pages.** Every page knows pages with the same tags, its series, the one before and after it, those that link to it, and how long it takes to read. The `default` and `docs` themes show this. Settings: `[build] related` and `reading_speed`. [Guide](docs/collections.md)
- **Queries.** `pages(collection: "posts", where: …, sort: "-date", limit: 5)` filters, sorts and limits; `group-by(…, "year")` makes groups for an archive. The same in templates. [Guide](docs/web-package.md)
- **Menus.** A page can join a menu by itself: `menu: "main"`, or `menu: (name: "main", weight: 10, parent: "/guide/")`. Entries in `site.toml` can have `weight` and `children`, and each knows whether it is the open page (`current`, `active`). The themes show submenus.
- Mistakes in the frontmatter show the line of the field, those in `_collection.toml` line and column.
- Hooks, themes, `typeset.lock`, theme options, island props, data files and schemas are tested with random input, and a crash in one of them no longer ends the whole build. New: the compatibility promise, the [contributing guide](CONTRIBUTING.md) and the [security policy](SECURITY.md). The Docker image has the tags `:1`, `:1.0`, `:1.0.0` and `:latest`.
- **English documentation,** and an example documentation site in two languages, [`examples/docs/`](examples/docs/).

### Changed

- Saving is faster in `typeset dev`: 273 ms until the browser has refreshed, in 95 of 100 cases, on a site of 1,000 pages with a theme, a hook, islands and data. `TYPESET_DIST` is updated only where something changed, and only source folders are watched.
- The included themes ask for `typeset = ">=1.0, <2.0"`.

### Fixed

- A page can use its own date, title or series from `page()` directly. `#page().date.display()` used to fail with "cannot access fields on type none".
- `datetime` in a schema also accepts a date without a time, and a collection can mix both.
- On sites below a path (`https://example.com/blog/`), `#link(page.url)` wrote the path twice, and so did the address at the bottom of PDFs.
- Files saved while a `post_build` hook ran, or just after, are no longer missed by `typeset dev`.

### Moving over

- `data` in templates now means the data files. Your own `{% set data = … %}` still works.
- If you upgrade an included theme and have your own `page.html`, add `partials/series.html`, `partials/related.html` and `partials/pager.html` to it for the new boxes.
- `series_order` in the frontmatter is now a known field and has to be a whole number.
- Addresses from `@typeset/web` (`page().url`, `pages()`, `terms()`) no longer include the path the site is under; `link` adds it. This matters only if your site is below a path and you had worked around the mistake. Templates are not affected.
- `menu` in the frontmatter now puts the page into that menu. If you used the name for something else, rename it.
- If you have your own `header.html`, use `item.children` for submenus and `item.current` and `item.active` for the open page. The old comparison `url(item.url) == page.url` still works.
- If you already had a folder `data/` for something else, its `.toml`, `.json`, `.yaml` and `.csv` files are read now, and a broken one stops the build. `data/` cannot be the output folder.

## 0.8.0 - 2026-12-12

### Added

- **Interactive parts.** `#island("islands/counter.tsx", props: (start: 3), load: "visible")[…]` connects a TypeScript file to a place on the page; `{{ island(…) }}` does so in templates. It loads at once, when the browser has time, when it comes into view, at the first touch, for a screen width, or when you say so. Pages without one get nothing extra. [Guide](docs/islands.md)
- **Preact, React, Solid, Vue, Svelte and Web Components.** `mount()` from `typeset/islands/<name>` turns a component into an interactive part. `.vue` and `.svelte` files can be used directly. The compilers of Vue, Svelte and Solid come from the site's npm packages and need Node.js, Bun or Deno; the others do not.
- **Values are checked.** If `props` does not fit what the script expects, `typeset check` and `typeset build` show it at the `island()` line in your Typst file. In `typeset dev` it is a warning; `[scripts] typecheck = "off"` switches it off.
- **Parts can talk to each other:** `import { channel } from "typeset"`, then `channel("cart").send(3)` and `.listen(…)`. `.last` gives the latest value to a part that loads later.
- In `typeset dev`, a changed part is replaced alone. The page, its forms and the other parts stay.
- `typeset build --report` shows how much script each page loads. `[scripts] budget_kb = 50` warns above a limit; there is none unless you set it.

## 0.7.0 - 2026-12-12

### Added

- **Themes can be installed.** `typeset theme add` takes one from a git repository, a folder or a `.tar.gz`; `theme list` and `theme remove` do what they say. The version is written to `typeset.lock`, and builds check that the files are unchanged. [Guide](docs/themes.md)
- **Two included themes,** without a network: `default` for a blog and guides, and the new `docs` with a side menu. `typeset create my-site --theme docs`
- **Theme options.** A theme declares them in `theme.toml`, the site sets them in `[theme.options]`. A wrong name or kind is shown with its line. They can be read in templates, Typst, TypeScript and CSS. `default` now has options for colours, fonts, contents and lists.
- **Upgrades.** `typeset theme upgrade` shows what will change, also in files you keep your own copy of, and asks before it does. `--dry-run` only shows. `typeset theme eject` copies one of the theme's files into your site.
- **A theme can build on another** (`extends`, up to three).
- **Typst helpers from a theme:** `#import "@typeset/theme:0.1.0"`.
- **For theme authors:** `typeset theme new`, `theme check` and `theme info`.
- `typeset dev` watches the theme's files and options as well.
- `sections` in templates: the tree of collections in a language.

### Fixed

- Some words in code were unreadable in the dark: colours of the light look leaked into the dark one.

### Moving over

Nothing is required. Themes placed in `themes/` by hand keep working without `theme.toml` or `typeset.lock`, and so does `theme = "name"`.

1. If you have a `_code.css` made with `typeset util highlight-css`, or copied from the old `default` theme, and use both light and dark, make it again to get the fix.
2. To use `default` with its new options: move your changes to the theme into the site, delete `themes/default/`, and run `typeset theme add default`.

## 0.6.1 - 2026-12-11

### Fixed

- The Docker image of 0.6.0 was never published, because the test that checks it did not fit the example site's hook. The program is the same; `ghcr.io/efe-clk/typeset:0.6` starts with 0.6.1.

## 0.6.0 - 2026-12-11

### Breaking

- The old names that 0.5 still accepted with a warning are gone: the program `tfw`, the package `@tfw/web`, the variables `TFW_ENV`, `TFW_BASE_URL` and `TFW_<KEY>`, the templates `tfw/head.html` and `tfw/search.html`, and the automatic move of `.tfw/` to `.typeset/`.
- Names in the finished site changed too: the module `"tfw"` is `"typeset"`, `/assets/tfw/` is `/assets/typeset/`, the attributes `tfw-data-…` are `typeset-data-…`.
- The Docker image no longer contains `tfw`.

### Moving over

If you have not followed the steps of 0.5 below, do so now. Then:

1. In scripts, write `from "typeset"` instead of `from "tfw"`.
2. Change your own code that mentions `/assets/tfw/` or `tfw-data-`.
3. Docker: `ghcr.io/efe-clk/typeset:0.6`.

### Added

- **Hooks:** `[hooks]` runs commands before and after the build, as separate processes. Those in TypeScript run with Node.js, Bun or Deno. [Guide](docs/extending.md)
- Templates can extend the theme's version (`@theme/<name>`) or the built-in one (`@typeset/<name>`) by name.

## 0.5.0 - 2026-12-11

### Breaking

- The program is now called **`typeset`**. All old names keep working until 0.6, each with a warning that tells the new one.
- The Docker image is `ghcr.io/efe-clk/typeset`. The old `ghcr.io/efe-clk/tfw` gets no new versions.
- Commands are in groups: `new <folder>` → `create <folder>`, `new-page` → `new page`, `new-page --collection` → `new collection`, `render` → `util render`, `highlight-css` → `util highlight-css`.

### Moving over

None of it is urgent; until you do it, you only get warnings.

1. **Program:** Run the installer again. It installs to `~/.typeset/bin`. You can delete `~/.tfw/bin` and `~/.cache/tfw`; TypeScript and npm packages are then fetched once more. Write `typeset` instead of `tfw` in scripts and CI.
2. **Docker:** In your `Dockerfile`, `ghcr.io/efe-clk/tfw:0.4` → `ghcr.io/efe-clk/typeset:0.5`, `RUN tfw build` → `RUN typeset build`, `/usr/share/tfw/Caddyfile` → `/usr/share/typeset/Caddyfile`.
3. **Typst:** `#import "@tfw/web:0.1.0"` → `#import "@typeset/web:0.1.0"`. The warning shows the line.
4. **Environment variables:** `TFW_…` → `TYPESET_…`, for example in Coolify. If both are set, `TYPESET_` wins. In scripts, `import.meta.env.TFW_ENV` → `import.meta.env.TYPESET_ENV`.
5. **Templates:** `"tfw/head.html"` → `"typeset/head.html"`, `"tfw/search.html"` → `"typeset/search.html"`.
6. **Cache:** `.tfw/` becomes `.typeset/` with the first command. Add `/.typeset/` to `.gitignore`, and change `.tfw/scripts/env.d.ts` in `tsconfig.json` to `.typeset/scripts/env.d.ts`.

### Added

- `typeset preview` shows the finished `dist/` as a server would: old addresses redirect, missing pages show the 404 page of their language.
- `typeset info` prints versions, system and cache folders, also as JSON. Useful in bug reports.
- `typeset dev --open` uses `xdg-open` only, since Typeset is for Linux.

## 0.4.0 - 2026-12-07

### Moving over

- Docker: `ghcr.io/efe-clk/tfw:0.3` → `ghcr.io/efe-clk/tfw:0.4`. Nothing else.

### Added

- The search index is made anew only when a searchable page changed. In `tfw dev` the page refreshes without waiting for it.
- `tfw dev` is much faster: unchanged pages keep their finished HTML, pages that read others come from the cache too, and the work is spread over all cores. With 1,000 posts, a save shows after 0.22 seconds instead of 0.5.
- If only CSS changed, `tfw dev` swaps the style and leaves the page as it is, scrolled where it was.
- Titles for taxonomies: `tags = { title = "Labels" }`, or one for each language. `taxonomy.title` in templates.

### Fixed

- A crash inside tfw while it handles CSS, a picture, a script, a package, a template or search no longer stops the whole build. It is shown as a mistake of that file, with a request to report it.
- With `typecheck = "off"`, mistakes found while joining scripts were shown as unreadable internals.
- With several missing `@import`s in a style sheet, a different one could be reported each time. Now it is always the first.
- The browser did not refresh by itself in `tfw dev`.

## 0.3.1 - 2026-12-06

### Fixed

- Scripts could not be built when the site's folder was read-only, as in some Docker setups. Because of this the image of 0.3.0 was never published; `tfw:0.3` starts here.

## 0.3.0 - 2026-12-06

### Breaking

- `.ts` and `.tsx` files in `assets/` are no longer copied. They are compiled and published as `.js`, and type mistakes stop `tfw build`.
- The first build of a site with TypeScript downloads the compiler, about 28 MB. With `--offline` it has to be there already. The Docker image includes it.

**Moving over:** with Docker, `ghcr.io/efe-clk/tfw:0.2` → `ghcr.io/efe-clk/tfw:0.3`. Sites without `.ts` files need nothing else.

### Added

- **TypeScript,** without Node.js ([guide](docs/scripts.md)):
  - Microsoft's own compiler (`tsc` 7) checks and translates; tfw joins the files, drops unused code and makes the result small.
  - `{{ script('js/main.ts') }}` in a template writes the script and what should load ahead of it.
  - Shared files, later loading with `import()`, Web Workers, JSON, WebAssembly and TSX work.
  - Settings come from your `tsconfig.json`. Values in `[scripts] env` reach `import.meta.env`.
- **Scripts and values for one page:** `script("js/chart.ts")` from `@tfw/web`, or `scripts` in the frontmatter. `data("name", value)` hands a value from Typst to the script, with its type.
- **npm packages without Node.js:** `tfw add`, `tfw remove` and `tfw install` write npm's own `package-lock.json`. Packages are checked against their checksums, and install scripts never run. Licences are collected in `/assets/scripts-licenses.txt`.
- **Type checks:** `tfw check` and `tfw build` stop at a type mistake, `tfw dev` warns. `[scripts] typecheck` changes that. New sites get a `tsconfig.json`.
- **In `tfw dev`** only changed scripts are built again, the browser shows mistakes at the line of the `.ts` file, and build errors appear on the page.
- Scripts work under the ready-made `Content-Security-Policy`. `[scripts] integrity` adds checksums. The same files give the same bytes everywhere.
- The example site has a copy button on code and a chart drawn from Typst data.

## 0.2.0 - 2026-12-05

### Breaking

- Ready-made programs are for Linux only (x86_64, ARM64). Those for macOS and Windows are gone.
- `#set text(...)` at the top of a page now applies to all of its text.

**Moving over:** with Docker, `ghcr.io/efe-clk/tfw:0.1` → `ghcr.io/efe-clk/tfw:0.2`.

### Added

- PDFs can be used as pictures: `image("diagram.pdf")`. So can raw pixels.
- Typst's `html` module works: `html.elem`, `html.div`, `html.frame`.
- Bold, italic, coloured, underlined or highlighted text, links, boxes and slanted fractions no longer turn a whole formula into a picture. The colour of the text around it reaches the formula.
- Background, border, rounded corners, padding and size of `block`, `box` and `pad` are kept. Text in `stack` and `place` stays text.
- Alignment is kept: `#align(center)`, justified paragraphs, cells of tables and grids.
- Text styles from Typst reach the page: bold, italic, colour, size, font, language. Typst's own defaults, such as the size of headings, are left to the theme.
- Numbers and bullets of lists look as in Typst: `numbering: "a)"`, `"I."`, `marker: [→]`.

### Fixed

- Lists, tables or code inside bold or coloured text gave invalid HTML, and a link in a heading gave a link within a link in the contents.
- Content that contains itself, such as `#outline()` in a heading, crashed tfw or hung it. It is a clear error now.
- Pages with many headings of the same name were slow.
- Carriage returns (`\r`) in text were read differently by browsers.
- A crash in Typst or tfw while compiling one page is shown as a mistake of that page. `tfw dev` keeps going afterwards.
- `default` theme: a needless scroll bar beside tall formulas.
- Borders of shapes were cut in half at the edge of the picture.
- `#hide[...]` and `#pdf.attach(...)` split their paragraph in two.
- `#pdf.artifact[...]` became a picture. It is text now, hidden from screen readers.
- Lines with nothing but space left an empty paragraph.

## 0.1.1 - 2026-12-04

- `tfw` is licensed under MIT or Apache-2.0, and the texts are in the archives.

### Fixed

- A page that failed in the first pass because it read site data, for example to format the dates of listed posts, silently disappeared from lists.

## 0.1.0 - 2026-12-04

The first version.

- **Install** with one command on Linux, macOS or Windows, or use the Docker image `ghcr.io/efe-clk/tfw`.
- **Meaningful HTML from Typst:** headings, lists, tables, figures, footnotes, quotations, bibliography, contents. What HTML has no element for becomes an accessible SVG.
- **Formulas as MathML,** in Typst's font, or as SVG where MathML cannot do it.
- **A site from folders:** collections, pages of lists, tags, categories and groupings of your own, drafts and future posts.
- **`@tfw/web`:** site data, links between pages and HTML markers inside a page.
- **Templates** (minijinja) and the `default` theme, with interface words in `i18n/`.
- **Several languages:** `hreflang`, links between translations, feeds and menus for each.
- **Feeds** (Atom, RSS, JSON), site map, `robots.txt`, Open Graph, Twitter cards, JSON-LD, 404 pages, redirects from old addresses.
- **Pictures** in smaller copies and AVIF, processed CSS, file names with checksums, small HTML.
- **Search** within the site (Pagefind).
- **Sharing pictures** drawn from a Typst template, and a PDF of every page.
- **`tfw dev`** with live preview and errors in the browser; a cache on disk; checks for broken links and accessibility; `tfw check`, `tfw doctor`, `tfw vendor`.
