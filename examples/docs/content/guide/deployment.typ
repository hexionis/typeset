#metadata((
  title: "Publishing",
  summary: "A folder of files, and where to put it.",
  weight: 50,
  translation_key: "deployment",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": warning

= First, the address

Tell `site.toml` where the site will be. Feeds, the site map and sharing pictures need it:

```toml
base_url = "https://example.com"
```

A site below a path works too: `https://example.com/docs/`.

= Anywhere

```sh
typeset check
typeset build --strict
```

Upload `dist/`. Netlify, Cloudflare Pages, GitHub Pages, your own server: it is only files.

= With Docker

The image `ghcr.io/hexionis/typeset:1` has everything a build needs, and settings for the web server Caddy: compression, caching, redirects from old addresses, and strict security. This site is built with it, in the folder of the repository:

```sh
docker build --build-arg SITE=examples/docs -t typeset-docs .
docker run -p 8080:80 typeset-docs
```

Then open `http://localhost:8080`. The `Dockerfile` for a repository of your own, and the steps for Coolify, are #link("https://github.com/hexionis/typeset/blob/main/docs/deploy.md")[in the full guide].

= Without a network

Take the Typst packages you use along once. After that a build needs nothing from outside:

```sh
typeset vendor
typeset build --offline
```

#warning(title: [Scripts inside HTML do not run])[
  The included Caddy settings block them, for safety. Use files in `assets/`, as #page-link("scripts-and-islands.typ")[Scripts] shows, and there is nothing to worry about.
]
