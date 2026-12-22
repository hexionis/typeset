**English** · [Türkçe](tr/scripts.md)

# Scripts

A copy button, a chart, a map: things that need code in the reader's browser. You write TypeScript in `assets/`; Typeset checks it, bundles it and makes it small. Node.js is not needed.

**On this page:** [The first one](#the-first-one) · [On one page only](#on-one-page-only) · [Data files](#data-files) · [Files and imports](#files-and-imports) · [Type mistakes](#type-mistakes) · [`tsconfig.json`](#tsconfigjson) · [`import.meta.env`](#importmetaenv) · [npm packages](#npm-packages) · [Good to know](#good-to-know)

> For a part of a page that people *use*, such as a quiz or a calculator, look at [interactive parts](islands.md) first.

## The first one

```ts
// assets/js/main.ts
const year = new Date().getFullYear();
document.querySelector("footer")?.append(` · ${year}`);
```

```jinja
{# templates/base.html, inside <head> #}
{{ script('js/main.ts') }}
```

`typeset dev` reloads the page, and the year is there.

You always name the `.ts` file. What gets published is `/assets/js/main.4f1c2a9b7d.js`, loaded once however often you ask for it. Only want the address? `{{ asset('js/main.ts') }}`. If site and theme have the same file, the site's is used.

A larger example: [`examples/showcase/`](../examples/showcase/) has a copy button on every code block and a chart fed by Typst.

## On one page only

A chart belongs to its page, and so do its numbers. Pass them straight from Typst:

```typst
#import "@typeset/web:0.1.0": script, data

#data("chart", (title: "Sales", values: (3, 1, 4)))
#script("js/chart.ts")

#html.elem("div", attrs: (id: "chart"))[#table(columns: 2, [January], [3])]
```

```ts
// assets/js/chart.ts
import { data } from "typeset";

const chart = data<{ title: string; values: number[] }>("chart");
```

The table stays for everyone whose browser runs no scripts, and in the PDF.

- **`script`** may appear anywhere on the page. `scripts: "js/chart.ts"` in the frontmatter does the same.
- **`data`** takes texts, numbers, true and false, `none`, lists and dictionaries. Text with formatting becomes plain; dates become `"2026-12-01"`. A name (letters, digits, `-`, `_`) is used once per page.
- A script that does not exist, or a name used twice, stops the build. `data("…")` for a name that is not on the page is an error in the browser. It does not work in a worker.
- Feeds leave scripts out.

**Whole pages, with types.** Give a script a collection, and TypeScript knows its fields from the [schema](data.md#a-schema-for-a-collection):

```typst
#data("posts", collection("posts"))
```

```ts
import { data, type CollectionPage } from "typeset";

const posts = data<CollectionPage<"posts">[]>("posts");
console.log(posts[0]?.title, posts[0]?.frontmatter.level);
```

Without a schema the fields are `unknown`. For pages outside a collection there is `PageData`.

**The theme's options** are there too: `import { theme } from "typeset"`, then `theme.options.sidebar`. Without a theme, `theme` is `null`.

## Data files

```ts
import team from "typeset/data/team"; // data/team.toml

const names = team.members.map((member) => member.name);
```

TypeScript knows what is in the file, so `member.nmae` is caught while building. Subfolders: `typeset/data/org/units`. Dates are texts, `"2024-03-01"`.

The whole file goes to the reader. If a page needs three lines of a large one, pick them in Typst and pass them with [`data`](#on-one-page-only).

## Files and imports

| Write | What happens |
|---|---|
| `_helper.ts` | a part, never published alone |
| `import { x } from "./_helper"` | with or without `.ts` |
| `await import("./_heavy.ts")` | loaded only when it runs |
| `import settings from "./_settings.json"` | included, with types |
| `new Worker(new URL("./_worker.ts", import.meta.url), { type: "module" })` | a worker, built separately |
| `new URL("../wasm/_add.wasm", import.meta.url)` | the address, for `WebAssembly.instantiateStreaming(fetch(url))` |
| `app.tsx` | JSX; how is set by `jsx` and `jsxImportSource` in `tsconfig.json` |

What several scripts share is split off and loaded once. Plain `.js` files are copied like any other file, neither checked nor bundled.

## Type mistakes

```text
assets/js/main.ts:2:24: Argument of type 'number' is not assignable to parameter of type 'string'. (TS2345)
```

They stop `typeset build` and `typeset check`. In `typeset dev` they are warnings, so you can keep trying things. [`[scripts] typecheck`](configuration.md#scripts) changes that. Broken syntax and missing imports always stop the build.

## `tsconfig.json`

Sites made with `typeset create` have one, so your editor sees what Typeset sees. If yours does not:

```jsonc
{
  "compilerOptions": {
    "target": "es2022",
    "lib": ["es2023", "dom", "dom.iterable"],
    "module": "esnext",
    "moduleResolution": "bundler",
    "resolveJsonModule": true,
    "rewriteRelativeImportExtensions": true,
    "noEmit": true,
    "strict": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "types": []
  },
  "include": ["assets", "themes/*/assets", ".typeset/scripts/env.d.ts"]
}
```

- Without the file, Typeset uses `strict`, `es2022` and the browser's libraries.
- Short names work: `"paths": { "@/*": ["./assets/js/*"] }`.
- Settings about where output goes (`noEmit`, `outDir`, `module` and the like) are for your editor; Typeset ignores them. `"jsx": "preserve"` is not possible.
- `.typeset/scripts/env.d.ts` is written on each build. It teaches your editor your data files, theme options and `import.meta.env`.

## `import.meta.env`

```ts
if (import.meta.env.DEV) {
  console.log("Running in typeset dev");
}
const apiUrl = import.meta.env.API_URL;
```

| Name | |
|---|---|
| `TYPESET_ENV` | the [profile](configuration.md#profiles-envname) |
| `DEV` | `true` in the `development` profile |
| `BASE_URL` | `/`, or the folder the site lives in |
| yours | from [`[scripts] env`](configuration.md#scripts) |

The values are put in while building, and code that can never run is left out. Another value while developing:

```toml
[env.development.scripts.env]
API_URL = "http://localhost:8080"
```

## npm packages

```sh
typeset add canvas-confetti
typeset add -D @types/canvas-confetti
```

```ts
import confetti from "canvas-confetti";
```

Typeset fetches them itself and keeps `package.json` and `package-lock.json` in order. A `node_modules/` made by npm, pnpm, yarn or bun works just as well. The licences of everything you publish are collected in `/assets/scripts-licenses.txt`. [Commands](commands.md#packages)

## Good to know

- **The TypeScript compiler** is Microsoft's own. It is downloaded once, about 28 MB, when a site first has a script. With `--offline` it has to be there already; the Docker image has it.
- **Finding mistakes:** in `typeset dev` the browser's tools show your `.ts` lines. Published sites carry no such maps.
- **Strict servers:** your scripts work under a strict Content-Security-Policy. A `<script>` you write into the page yourself, with `raw-html` or `html.elem`, is blocked by the [ready-made server](deploy.md). `[scripts] integrity = true` adds checksums.
- **Speed:** scripts are only built again if they changed. The same input gives exactly the same files, on any computer.
- **Size:** `typeset build --report` shows [what each page loads](commands.md#script-report).

---

[← Writing a theme](theme-authoring.md) · [The guide](README.md) · next: [Interactive parts →](islands.md)
