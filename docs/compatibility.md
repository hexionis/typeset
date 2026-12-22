**English** · [Türkçe](tr/compatibility.md)

# What will not break

Your site should still build in a few years. This page says what you can count on when a new version of Typeset comes out.

Since 1.0.0 the version number is a promise ([SemVer](https://semver.org)):

| | For example | What it means for you |
|---|---|---|
| **last number** | 1.0.0 → 1.0.1 | Something was fixed. Just upgrade |
| **middle number** | 1.0.0 → 1.1.0 | Something was added. Your site keeps working |
| **first number** | 1.x → 2.0.0 | Something you use may have changed. The [changelog](../CHANGELOG.md) shows you how to move, step by step, and the old way goes on working, with a warning, for at least one such version |

## What the promise covers

Everything marked `stable` in the [public surface](reference/surface.md): commands and their options, exit codes, environment variables, folder names, every setting in `site.toml`, `theme.toml`, `_collection.toml`, `_from_data.toml` and `typeset.lock`, frontmatter, `@typeset/web`, what templates know, hooks, and the TypeScript modules. Tests watch over that list.

Not covered, and free to change any day: the wording of messages, what is inside `.typeset/`, the fingerprints in file names under `/assets/`, and the HTML inside Typeset's own templates.

## What may look different anyway

- **A new Typst** comes with a middle number. If Typst itself sets something differently, the changelog says so.
- **New TypeScript and bundler versions** too, as long as they are compatible.
- **New warnings** are not a break. If you build with `--strict`, an upgrade can show you one you have not seen before.

## Themes

A theme names the versions it works with: `typeset = ">=1.0, <2.0"`. No 1.x version breaks such a theme.

## Where it runs

Linux, on `x86_64` and `ARM64`. The programs and the Docker image `ghcr.io/hexionis/typeset` are built and tested for both. macOS and Windows are not supported.

## Reading the changelog

[CHANGELOG.md](../CHANGELOG.md) is in Turkish. Each version has the sections it needs: **Eklenen** (added), **Değişen** (changed), **Kullanımdan kalkan** (still works, will go), **Kaldırılan** (gone), **Düzeltilen** (fixed), and **Geçiş** (what you have to do).

---

[← Public surface](reference/surface.md) · [The guide](README.md)
