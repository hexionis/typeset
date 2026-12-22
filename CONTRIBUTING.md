**English** · [Türkçe](CONTRIBUTING.tr.md)

# Contributing

Thank you for wanting to help. This page gets you from nothing to a change that can be merged.

**Before a large change,** describe it first. Some things are [left out on purpose](docs/how-it-works.md#what-it-will-not-do), and it would be a pity about your evening.

**Found a security hole?** Please [report it privately](SECURITY.md).

## Set up

You need Linux and [rustup](https://rustup.rs). The right version of Rust comes by itself.

```sh
git clone https://github.com/hexionis/typeset
cd typeset
cargo build -j 4
```

The first build takes a while and a lot of memory, because it includes all of Typst. If it is killed, try `-j 2`. Leave the output in `target/`; `/tmp` is often too small.

Look at it with the example site, which uses every feature once:

```sh
cargo run -- dev --open --root examples/showcase
```

Some tests need more, only when you touch those parts:

| For | You need |
|---|---|
| hooks in TypeScript; Vue, Svelte, Solid | Node.js, Bun or Deno |
| tests in a real browser | Chromium or Chrome |
| changed dependencies | `cargo-deny`, `cargo-about` |

## Find your way

[How it works](docs/how-it-works.md) explains the parts in ten minutes. Three rules hold it together, and a test guards the first:

1. **Only `typeset-typst` touches Typst,** in exact versions, and never through the `typst` crate itself.
2. **No code from outside runs inside the program.** No plugins. The way in is the [public surface](docs/reference/surface.md) and [hooks](docs/extending.md).
3. **What the public surface lists stays as it is** in all 1.x versions.

## Before you send it

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

All four without errors or warnings. And, if it applies:

- [ ] **A new or changed element** has a snapshot test: a `.typ` file and the HTML it should give.
- [ ] **A changed name or setting** is in [`docs/reference/surface.md`](docs/reference/surface.md), and its test in the `surface.rs` files knows it.
- [ ] **Changed behaviour** is in the guide and in [`CHANGELOG.md`](CHANGELOG.md), in English and, if you can, in Turkish. If you cannot, say so; we will.
- [ ] **Changed dependencies:** `cargo deny check` passes and `licenses/THIRD-PARTY.md` is made anew, with the command in `licenses/about.toml`.

Keep commits small, one thing each, and begin the message with what it is: `feat:`, `fix:`, `docs:`, `test:`, `chore:`, or the part it touches.

Code, comments, commit messages and file names are in English. The guides are in English in `docs/` and in Turkish in `docs/tr/`, with the same file names; each begins with a link to the other.

## Licence

Typeset is licensed under **MIT or Apache-2.0**, whichever the user prefers. What you contribute is too. ([MIT](LICENSE-MIT), [Apache](LICENSE-APACHE))
