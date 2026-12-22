**English** · [Türkçe](tr/getting-started.md)

# Getting started

In ten minutes you will have a site on your screen that changes while you write.

## 1. Install

On Linux (x86_64 or ARM64):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

The script picks the right program for your computer, puts it in `~/.typeset/bin` and adds that folder to your path. Open a **new** terminal and check:

```sh
typeset --version
```

To update later, run the same command again.

<details>
<summary>Install by hand</summary>

Download an archive from [Releases](https://github.com/hexionis/typeset/releases), take `typeset` out of it and put it in a folder on your path. A `.sha256` file beside each archive lets you check the download. `THIRD-PARTY.md`, `FONTS.md` and `ADMIN.txt` in the archive are the licences of what is inside the program.

</details>

<details>
<summary>Build it from source</summary>

For changes that are not released yet:

1. Install Rust from <https://rustup.rs>. The repository's `rust-toolchain.toml` picks the right version by itself.
2. Then:

   ```sh
   git clone https://github.com/hexionis/typeset
   cd typeset
   cargo install --path crates/typeset-cli --locked
   ```

The first build compiles Typst as well: it takes some minutes and a lot of memory. If it is stopped for lack of memory, add `-j 2`. To update, run `git pull` and the same `cargo install` again.

</details>

## 2. Make a site

```sh
typeset create my-site
cd my-site
```

This is all there is:

```text
my-site/
├── site.toml                  name, address, language, menu
├── content/                   your pages; folders become addresses
│   ├── index.typ              → /
│   ├── about.typ              → /about/
│   └── posts/                 a collection: here, the blog
│       ├── _collection.toml   its settings; the list page makes itself
│       └── first-post.typ     → /posts/first-post/
├── tsconfig.json              for editors, if you write scripts
└── .gitignore                 keeps dist/ and .typeset/ out of git
```

The sample texts are English. `--lang tr` makes a Turkish site; any other language code works too, with English samples.

## 3. Write

```sh
typeset dev --open
```

Your site is at <http://127.0.0.1:1111>. Open `content/index.typ` in a text editor, change a sentence, save. The browser has it before you look up.

- **Made a mistake?** The message appears on the page, with the file and the line. The last good version stays underneath until you fix it.
- **Drafts and future posts** are visible here, and only here.
- **Done?** Press `Ctrl+C` in the terminal.

Would you rather write in the browser? Run `typeset admin` instead: [the panel](admin.md).

## 4. Add a page

```sh
typeset new page posts/second-post
```

You get `content/posts/second-post.typ` with today's date, a title made from the file's name, and this line:

```typst
  // Remove this line to publish the page.
  draft: true,
```

Write below it, fix the title, and remove `draft: true` when the post is ready. For a whole new section, such as `notes/`: `typeset new collection notes`.

## 5. Build

First put your real address in `site.toml`; links in feeds, the site map and sharing cards are made with it:

```toml
base_url = "https://www.my-site.com"
```

Then:

```sh
typeset build
```

```text
built 4 pages: 0 errors, 0 warnings; left out: 1 drafts (--drafts), 0 future pages (--future); wrote 26 files to dist in 0.0 s
```

`dist/` is your website: plain files that any web server can hand out. If something is wrong, nothing is written and the last good `dist/` stays as it was. `typeset preview` shows the result as a server would, with redirects and the 404 page.

Next: [put it online](deploy.md).

## The other folders

Create one of these when you need it:

| Folder | For |
|---|---|
| `templates/` | your own page layouts ([Templates](templates.md)) |
| `themes/<name>/` | a theme ([Themes](themes.md)) |
| `assets/` | CSS, scripts and design pictures; processed and given names that can be cached |
| `data/` | tables and lists that pages read: TOML, JSON, YAML, CSV ([Data files](content.md#data-files-data-file)) |
| `i18n/` | the interface's words, one file for each language ([Interface words](templates.md#interface-words-i18n)) |
| `static/` | files copied as they are: `favicon.ico`, downloads |
| `fonts/` | more fonts for Typst's drawings and formulas |
| `vendor/packages/` | Typst packages kept with the site ([Deployment](deploy.md)) |

## When something is wrong

| Try | It tells you |
|---|---|
| `typeset check` | errors, broken links and accessibility problems, without writing anything. `--external` also tries links to other sites |
| `typeset doctor` | whether the settings, folders, fonts, packages and cache are in order |
| `typeset util render content/about.typ` | the HTML that one file becomes |
| `typeset clean` | nothing: it removes `dist/` and the cache, for a fresh start |

Messages point at the place:

```text
error: frontmatter field `date` must be a datetime, like `datetime(year: 2026, month: 12, day: 1)`, not str
 --> content/posts/first-post.typ:1:2
  |
1 | #metadata((
  |  ^^^^^^^^^^
```

---

[The guide](README.md) · next: [Writing content →](content.md)
