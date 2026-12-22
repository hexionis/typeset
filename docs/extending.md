**English** · [Türkçe](tr/extending.md)

# Extending Typeset

Typeset has no plugins, on purpose. Everything it can do is inside, tested together, and will build your site the same way years from now.

Still, one day your site will want something Typeset has never heard of. For that there are **hooks**: your own programs, run before or after a build.

**On this page:** [Do I need one?](#do-i-need-one) · [A first hook](#a-first-hook) · [What a hook sees](#what-a-hook-sees) · [In TypeScript](#in-typescript) · [Ideas](#ideas) · [Good manners](#good-manners) · [The exact rules](#the-exact-rules)

## Do I need one?

Often there is a shorter way.

| You want to | Use |
|---|---|
| change how pages look or are built up | [templates and CSS](templates.md) |
| change one part of a theme | [its template, one block](templates.md#changing-a-part) |
| add something to `<head>` | [a wrapped `head.html`](templates.md#changing-a-part) |
| draw or calculate from data | Typst itself, with [`data-file`](data.md) |
| do something in the reader's browser | [scripts](scripts.md), [interactive parts](islands.md) |
| **fetch or make files before the build** | a `pre_build` hook |
| **check the finished site, or make something from it** | a `post_build` hook |

## A first hook

Publish which commit the site was built from:

```sh
#!/bin/sh
# hooks/version.sh
set -e
git rev-parse HEAD > "$TYPESET_OUT/version.txt"
```

```sh
chmod +x hooks/version.sh
```

```toml
# site.toml
[hooks]
post_build = ["hooks/version.sh"]
```

After the next `typeset build` there is a `dist/version.txt`. Whatever a hook writes into `TYPESET_OUT` becomes part of the site.

If a hook fails, nothing is published, and the error shows the last 20 lines it wrote to stderr. So `set -e` and a clear message are worth it.

## What a hook sees

- **`pre_build`** runs before Typeset reads the site. It may write files into it: a page in `content/`, a table in `data/`.
- **`post_build`** runs when the site is finished without errors but not yet in `dist/`. It finds the site in `TYPESET_DIST`.

A hook is a separate program. It runs in the site's folder with your rights, and talks to Typeset only through files and [`TYPESET_*` variables](reference/surface.md#hooks). It cannot look inside Typeset, and Typeset does not look inside it.

**A hook is a program on your computer.** Do not add one you do not trust.

There is no shell in between, so `"a.sh | b.sh"` does not work. Put that in a script.

## In TypeScript

No fan of shell? Typeset builds and checks `.ts` hooks and runs them with Node.js, Bun or Deno, whichever you have. (The Docker image has Node.js.)

```ts
// hooks/stats.ts
import { distFiles, readDist, write } from "typeset/hooks";

const pages = distFiles().filter((file) => file.endsWith(".html"));
let words = 0;
for (const page of pages) {
  words += readDist(page).replace(/<[^>]*>/g, " ").split(/\s+/).filter(Boolean).length;
}
write("stats.json", { pages: pages.length, words });
```

```toml
[hooks]
post_build = ["hooks/stats.ts"]
```

| From `typeset/hooks` | |
|---|---|
| `write(path, data)` | adds a file to the site. Texts and bytes as they are, anything else as JSON |
| `distFiles()` | all files of the finished site |
| `readDist(path)` | one of them, as text |
| `changed()` | in `typeset dev`, the files that changed; `null` in a full build |
| `root`, `outDir`, `distDir`, `baseUrl`, `env`, `dev` | the `TYPESET_*` variables, ready to use |

`distFiles` and `readDist` are for `post_build`.

- Import your own files (`./lib.ts`), packages added with `typeset add`, and what the runtime brings (`node:fs`).
- For the types of `node:fs` and friends: `typeset add -D @types/node`, or `@types/bun`.
- A type mistake stops the build, and is a warning in `dev`, as for [scripts](configuration.md#scripts).
- `.js`, `.mjs` and `.cjs` hooks run as they are.

<details>
<summary>So that your editor knows <code>typeset/hooks</code></summary>

```jsonc
// hooks/tsconfig.json
{
  "compilerOptions": {
    "target": "es2022",
    "lib": ["es2023"],
    "module": "esnext",
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "noEmit": true,
    "strict": true,
    "types": ["node"]
  },
  "include": [".", "../.typeset/cache/hooks/typeset-hooks.d.ts"]
}
```

</details>

The same hook at work: [`examples/showcase/hooks/stats.ts`](../examples/showcase/hooks/stats.ts).

## Ideas

**Fetch data before every build.**

```sh
#!/bin/sh
# hooks/fetch-data.sh, in pre_build
set -e
mkdir -p data
curl -fsS --max-time 20 https://api.example.com/projects.json > data/projects.json
```

From here on it is an ordinary [data file](data.md). If the answer is broken, the build stops instead of publishing half a site. Add the file to `.gitignore`.

**Refuse to publish placeholder text.**

```sh
#!/bin/sh
# hooks/no-lorem.sh, in post_build
if grep -rl "Lorem ipsum" "$TYPESET_DIST" --include='*.html' >&2; then
  echo "these pages still have placeholder text" >&2
  exit 1
fi
```

**Leave a slow one out while you write.**

```toml
[hooks]
pre_build = ["hooks/fetch-data.sh"]

[env.development.hooks]
pre_build = []
```

## Good manners

- **Same input, same output.** Then your builds stay repeatable. If you need the time, use `SOURCE_DATE_EPOCH` when it is set.
- **Write to `TYPESET_OUT`, never to `dist/`.** Typeset writes `dist/` afterwards.
- **Be quick.** After 60 seconds you are stopped; [`timeout`](configuration.md#hooks) changes that.
- **Think of `typeset dev`.** Hooks run on every change. `changed()` tells you whether it concerns you.
- **Say what went wrong,** on stderr.

## The exact rules

- Hooks run one after another, in the order you list them. The first that fails, or takes too long, ends the build; the others do not run and nothing is written.
- `.html` files you add count as pages: their links are checked. They are not made smaller.
- You cannot replace a file made by Typeset or by an earlier hook. That is an error.
- Programs a hook leaves running are stopped when it ends.
- What a hook writes while it runs does not start another build in `dev`.
- `--no-hooks` leaves them all out. `typeset doctor` and `typeset vendor` never run them.

Settings: [`[hooks]`](configuration.md#hooks). Variables: [Public surface](reference/surface.md#hooks).

---

[← Interactive parts](islands.md) · [The guide](README.md) · next: [Publishing →](deploy.md)
