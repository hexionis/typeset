**English** · [Türkçe](tr/commands.md)

# Commands

Run every command in the site's folder, the one with `site.toml`, or point to it with `--root path`. `--help` after any command lists its options.

**On most days:** [`dev`](#typeset-dev) while you write, [`build`](#typeset-build) when you are done.

| | |
|---|---|
| **Make** | [`create`](#typeset-create-folder) · [`new page`](#typeset-new-page-path) · [`new collection`](#typeset-new-collection-path) |
| **Work** | [`dev`](#typeset-dev) · [`admin`](#typeset-admin) |
| **Finish** | [`check`](#typeset-check) · [`build`](#typeset-build) · [`preview`](#typeset-preview) |
| **Look** | [`theme add`](#typeset-theme-add-source), [`list`](#typeset-theme-list), [`upgrade`](#typeset-theme-upgrade-name), [`remove`](#typeset-theme-remove-name), [`eject`](#typeset-theme-eject-name-file), [`new`](#typeset-theme-new-name), [`check`](#typeset-theme-check-theme), [`info`](#typeset-theme-info-theme) |
| **Packages** | [`add`](#typeset-add-package) · [`remove`](#typeset-remove-package) · [`install`](#typeset-install) · [`vendor`](#typeset-vendor) |
| **Care** | [`doctor`](#typeset-doctor) · [`info`](#typeset-info) · [`clean`](#typeset-clean) |
| **Tools** | [`util render`](#typeset-util-render-file) · [`util highlight-css`](#typeset-util-highlight-css) |

## Make

### `typeset create <folder>`

A new site: settings, a home page, an about page, and a collection with its first post. The folder must be new or empty.

| Option | What it does |
|---|---|
| `--lang tr` | the site's language. The samples are Turkish for `tr`, English for all others. Without it: `en` |
| `--theme <source>` | installs a theme and uses it: `default`, `docs`, or any source [`theme add`](#typeset-theme-add-source) takes |

### `typeset new page <path>`

Writes `content/<path>.typ` with a title from the file's name, today's date and `draft: true`. If the page's collection has a [schema](data.md#a-schema-for-a-collection), its required fields are filled in too: the first choice for `enum` and `ref` (the others are in a comment beside it), nothing yet for texts. It never replaces a file.

### `typeset new collection <path>`

Writes `content/<path>/_collection.toml` and an `index.typ` that lists the collection. It never replaces a file.

## Work

### `typeset dev`

Shows the site on your computer and keeps up with you: every save is built, the browser reloads, and errors appear on the page. When only CSS changed, the page stays where it is and just changes its clothes. [Theme](themes.md) files and settings are watched too. Nothing is written to `dist/`.

| Option | What it does |
|---|---|
| `--port 1111` | the port; `0` takes any free one |
| `--host 127.0.0.1` | the address to listen on. `0.0.0.0` lets you look from your phone, and lets everyone else on the network look as well |
| `--open` | opens the browser |

Uses the `development` profile. Most options of `build` work here: `--drafts`, `--future`, `--env`, `--offline`, `-j`.

### `typeset admin`

Opens [the panel](admin.md): pages, pictures, settings and publishing in the browser, with a live preview. It also serves the site, as `dev` does. Only this computer can open it, with the link shown in the terminal.

| Option | What it does |
|---|---|
| `--port 1112` | the panel's port; a free one if it is taken |
| `--site-port 1111` | the site's port; a free one if it is taken |
| `--no-open` | only prints the link |

`--env`, `--offline`, `--no-hooks` and `-j` work here too; `--base-url` does not. Without `--env`, the preview uses `development`, and checking and publishing use `production`.

[On a server](admin-server.md), a password and a one-time code open the panel:

| Option | What it does |
|---|---|
| `--address https://panel.example.com` | the panel's address in the browser; this switches to server mode |
| `--site-address https://preview.example.com` | the preview's address; goes together with `--address` |
| `--host 0.0.0.0` | the IP to listen on: `0.0.0.0` in a container, otherwise `127.0.0.1` |
| `--allow-programs` | runs hooks, and lets the panel change hooks, npm packages and themes |

`typeset admin password` sets that password and code. Everybody who is logged in is logged out.

## Finish

### `typeset check`

Builds everything and writes nothing. You get the errors, broken links, accessibility warnings, and type errors in your scripts ([`[scripts] typecheck`](configuration.md#scripts)). It takes `build`'s options, except `--out`.

| Option | What it does |
|---|---|
| `--external` | tries links to other sites too. It needs the network; links that work are remembered for a day |

A broken link to another site is a warning. With `--strict` it fails the check.

### `typeset build`

Writes the finished site to `dist/`. If there is an error, it writes nothing at all and leaves with code `1`.

| Option | What it does |
|---|---|
| `--env <name>` | the profile, `[env.<name>]`. Otherwise `TYPESET_ENV`, otherwise `production` |
| `--drafts`, `--future` | publish drafts, or pages dated in the future |
| `--base-url <address>` | another address than the one in `site.toml`, for a preview somewhere |
| `--out <folder>` | another folder than `dist` |
| `--strict` | warnings fail the build too |
| `--offline` | downloads no packages |
| `--no-hooks` | runs none of the site's [hooks](extending.md) |
| `--no-cache` | compiles every page again |
| `-j <number>` | how many pages at a time; otherwise one for each processor. Lower it if memory is short |
| `--timings` | which steps and pages took how long |
| `--report` | how much script each page loads: [below](#script-report) |
| `--format json` | the result as one line of JSON, for other programs |
| `--system-fonts` | also uses the computer's fonts. The result then depends on the computer |

#### Script report

`--report` names the ten pages that load the most script, in compressed (gzip) size, as a server sends it. With `--format json` you get every page and its files, under `scripts.pages`.

- **Counted:** scripts of the page and its template, scripts of islands whenever they load, and what all of those import. `later` is the part that belongs to islands that load afterwards.
- **Not counted:** what a script fetches later with `import()` or as a worker, and scripts from other sites.

You can set a limit with [`[scripts] budget_kb`](configuration.md#scripts).

### `typeset preview`

Shows `dist/` as the Caddy server on the internet would: a last look before publishing. It builds nothing, watches nothing and adds nothing to the pages.

- Old addresses (`aliases`) really redirect, with a 301.
- A missing page shows the 404 page of its language (`/en/…` → `en/404.html`), or else `404.html`.
- `/posts` goes to `/posts/`.
- Without a `dist/`, it asks you to build first and leaves with code `2`.

| Option | What it does |
|---|---|
| `--port 1111`, `--host 127.0.0.1`, `--open` | as in [`dev`](#typeset-dev) |
| `--out <folder>` | the folder to show |

Full addresses in feeds and sharing cards still name your real `base_url`. Links between pages work here.

## Look

### `typeset theme add <source>`

Installs a theme in `themes/<name>/` and notes it in `typeset.lock`. The source is `default` or `docs` (both come with Typeset), a git address, a folder or a `.tar.gz`. [More about installing](themes.md#installing-a-theme)

`--yes` (`-y`) agrees to the questions: the site uses the theme, and its npm packages are added.

### `typeset theme list`

The installed themes: name, version, where each came from, which one the site uses, and which were changed by hand.

### `typeset theme upgrade <name>`

Fetches the new version, shows what would change, and installs it when you agree. [More about upgrading](themes.md#upgrading-a-theme)

| Option | What it does |
|---|---|
| `--to <ref>` | a tag, branch or commit, for a theme from git: `--to v2.0.0` |
| `--dry-run` | only shows what would change |
| `--yes`, `-y` | does not ask |
| `--force` | goes ahead even if you changed the theme's files. **Those changes are lost** |

### `typeset theme remove <name>`

Takes the theme out of `themes/` and `typeset.lock`. It asks first if the site or another theme uses it; `--yes` does not ask.

### `typeset theme eject <name> <file>`

Copies one file of the theme, such as `templates/page.html`, to the same place in your site. From then on your copy counts. It never replaces a file you have.

`--extend` writes an almost empty template that extends the theme's instead, and lists the blocks you can fill.

### `typeset theme new <name>`

The start of a theme: `theme.toml`, two templates that extend Typeset's, a CSS file, English and Turkish words, a README. In a site it goes to `themes/<name>/`, elsewhere to `<name>/`. `--root <folder>` chooses the place. [Writing a theme](theme-authoring.md)

### `typeset theme check [theme]`

Tests a theme before you share it: a folder, or a name in `themes/`; without one, the folder you are in. Leaves with code `1` if there is an error or a warning. `--offline` downloads neither packages nor the TypeScript compiler. [What it tests](theme-authoring.md#checking-before-publishing)

### `typeset theme info [theme]`

The theme's settings as a table you can paste into its README, those of the themes it extends included.

| Option | What it does |
|---|---|
| `--format json` | everything about the settings, as JSON |
| `--lang tr` | the language of the descriptions; otherwise the theme's first one |

## Packages

Typeset installs npm packages itself. You do not need Node.js.

### `typeset add <package>…`

Adds packages to `package.json` and installs them.

```sh
typeset add canvas-confetti
typeset add preact@^11
typeset add -D @types/canvas-confetti
```

Without a version you get the newest, written as `^1.9.4`. `-D` puts it in `devDependencies`, for things you need only while developing, such as types.

### `typeset remove <package>…`

Takes packages out of `package.json`, the lock file and `node_modules/`.

### `typeset install`

Installs what `package.json` asks for and writes `package-lock.json`, npm's own lock file, so npm can work with it too. Versions in the lock file stay as long as they fit. Every package is checked against its hash and kept in `~/.cache/typeset/npm/`. Install scripts of packages (`postinstall` and the like) never run. `--offline` uses only what is already there.

`build` and `dev` never change the lock file. If `node_modules/` is missing or old, they install exactly what the lock file says. If `package.json` is newer than the lock file, they ask you to run this command.

With a `yarn.lock`, `pnpm-lock.yaml` or `bun.lock` in the site, that tool is in charge: Typeset uses `node_modules/` as it finds it.

### `typeset vendor`

Copies the Typst packages your pages use to `vendor/packages/`, so the site builds without a network. `--offline` copies only those already on the computer. [Building offline](deploy.md)

## Care

### `typeset doctor`

Looks at everything but the pages: `site.toml`, the content folder, templates, whether the output can be written, fonts, packages, the cache, and whether the themes match `typeset.lock`. The first thing to try when something is odd.

### `typeset info`

Versions of Typeset, Typst, TypeScript and rolldown, the kind of computer the program was built for, and the cache folders. Include it when you report a problem. `--format json` gives it as JSON.

### `typeset clean`

Removes `dist/` and `.typeset/` (the cache). It touches nothing outside the site's folder.

## Tools

### `typeset util render <file>`

Prints the HTML that one Typst file becomes. The quickest answer to "what does this turn into?".

### `typeset util highlight-css`

Prints the CSS for [code colours](templates.md#code-colours).

| Option | What it does |
|---|---|
| `--list` | names the colour schemes |
| `--light <scheme>`, `--dark <scheme>` | the schemes to use |
| `--light-only` | leaves the dark one out |

## Exit codes

| Code | Meaning |
|---|---|
| `0` | all went well |
| `1` | the build has an error, or a warning with `--strict` |
| `2` | something is wrong with the settings or the command itself |

## Environment variables

| Variable | What it does |
|---|---|
| `TYPESET_ENV` | the profile, if `--env` is not given |
| `TYPESET_<SETTING>` | a setting of `site.toml`: `TYPESET_BASE_URL`, `TYPESET_BUILD__MINIFY=false` ([how](configuration.md#environment-variables)) |
| `SOURCE_DATE_EPOCH` | a fixed time (Unix seconds) instead of now, for builds that repeat exactly |
| `NO_COLOR` | output without colours |

---

[← The panel on a server](admin-server.md) · [The guide](README.md) · next: [Public surface →](reference/surface.md)
