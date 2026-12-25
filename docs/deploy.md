**English** · [Türkçe](tr/deploy.md)

# Publishing

`typeset build` writes your whole site into one folder, `dist/`. Any web server can serve it. This page shows the way with the least to think about, Docker with Caddy, and how to put it on [Coolify](https://coolify.io).

**On this page:** [Before you publish](#before-you-publish) · [What is in `dist/`](#what-is-in-dist) · [With Docker](#with-docker) · [On Coolify](#on-coolify) · [Any other server](#any-other-server) · [What the ready-made server does](#what-the-ready-made-server-does) · [Building without a network](#building-without-a-network) · [The same site every time](#the-same-site-every-time)

## Before you publish

1. **Is `base_url` right?** Feeds, sharing cards and the site map are written with it.
2. **`typeset check --strict`** finds broken links, pictures without a description and the like.
3. **`typeset build`, then `typeset preview`** shows the site as a server would, old addresses and 404 pages included.

Drafts stay at home. A page dated in the future appears with the first build after its day.

## What is in `dist/`

| File | |
|---|---|
| `index.html`, `posts/first/index.html`, … | pages |
| `assets/…` | CSS, scripts, pictures, with a fingerprint in their names |
| `posts/atom.xml`, `rss.xml`, `feed.json` | feeds |
| `sitemap.xml`, `robots.txt` | for search engines |
| `404.html` | for addresses that lead nowhere |
| `pagefind/…` | the search |
| `_redirects.caddy` | old addresses, for Caddy. Not meant to be public |

A build is prepared elsewhere and put in place at the end. One that fails leaves the old `dist/` as it was.

## With Docker

Your site's repository needs two files, a `Dockerfile` and a `.dockerignore`. Typeset itself comes ready to use from `ghcr.io/hexionis/typeset`.

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/hexionis/typeset:1 AS typeset

FROM typeset AS site
# Only if the address differs from the one in site.toml.
ARG TYPESET_BASE_URL
COPY . /site
RUN typeset build --root /site --out /dist --env production \
    && if [ -f /dist/_redirects.caddy ]; then \
         mv /dist/_redirects.caddy /redirects.caddy; \
       else \
         : > /redirects.caddy; \
       fi

FROM caddy:2.11-alpine
COPY --from=typeset /usr/share/typeset/Caddyfile /etc/caddy/Caddyfile
COPY --from=site /redirects.caddy /etc/caddy/redirects.caddy
COPY --from=site /dist /srv
EXPOSE 80
HEALTHCHECK --interval=30s --timeout=3s \
    CMD wget -q --spider http://127.0.0.1/ || exit 1
```

```text
# .dockerignore
.git
dist
.typeset
node_modules
```

Try it:

```sh
docker build -t my-site .
docker run --rm -p 8080:80 my-site     # http://localhost:8080
```

**Which version?** `typeset:1` is the newest 1.x and [does not break your site](compatibility.md). `typeset:1.0` takes fixes only, `typeset:1.0.0` never changes, `typeset:latest` is whatever is newest.

**npm packages:** put `package.json` and `package-lock.json` in git, `node_modules/` not. The build installs them. Node.js, for hooks, and the TypeScript compiler are in the image.

## On Coolify

1. New resource, from your site's git repository. For a private one, use the GitHub app or a deploy key.
2. **Build pack:** Dockerfile. **Port:** 80.
3. Enter the domain. Coolify takes care of HTTPS.

With a webhook, every push publishes. If a build fails, the old site stays up.

Three things that cost people an evening:

- **Behind a Cloudflare tunnel,** write the domain with `http://` in Coolify. With `https://` the two send each other in circles.
- **Another address than in `site.toml`,** for a trial: set the build variable `TYPESET_BASE_URL`.
- **A repository made with SHA-256** (`git init --object-format=sha256`) confuses Coolify 4.7: it believes nothing ever changes. Use an ordinary one.

You can also [run the admin panel on the server](admin-server.md) and write from your phone.

## Any other server

Upload `dist/`. Then look after three things:

- Addresses end in `/` and mean the `index.html` in that folder.
- An address that is not there should give `404.html` with status 404; in a language folder, that language's: `/en/404.html`.
- Old addresses (`aliases`) also exist as small pages that forward the reader, so they work anywhere. Real redirects are in `_redirects.caddy`, for Caddy.

## What the ready-made server does

[`deploy/Caddyfile`](../deploy/Caddyfile) comes with the image.

| | |
|---|---|
| **Port** | 80, plain HTTP. HTTPS is for the proxy in front, such as Coolify's |
| **Compression** | zstd or gzip |
| **How long browsers keep things** | files with a fingerprint for a year, pictures for a day. Pages and feeds are asked for each time, so a new post is there at once |
| **Old addresses** | real 301 redirects |
| **404** | the right page, in the right language |
| **Security** | only your own files are loaded and no script in the page itself runs (`Content-Security-Policy`), plus `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy` and `Strict-Transport-Security`. One exception: Cloudflare's visitor counter, if your domain has it switched on |

**You embed a video from another site?** Then the policy has to allow it, or browsers will not show it. Copy the file into your site, add for example `frame-src https://www.youtube-nocookie.com;` to the policy, and in your Dockerfile replace the line that copies the Caddyfile with:

```dockerfile
COPY Caddyfile /etc/caddy/Caddyfile
```

## Building without a network

Pages that use packages from Typst Universe need the network the first time. Take the packages along instead:

```sh
typeset vendor
git add vendor/packages
typeset build --offline
```

`vendor` builds every page, drafts too, and collects what they use, and what that uses. Packages already there are left alone, unused ones are listed. Run it again after changing a version.

## The same site every time

The same files give the same site, byte for byte, on any computer. Two things to know:

- The date matters for drafts, future pages and feeds. To fix it, set `SOURCE_DATE_EPOCH` (seconds since 1970).
- `--system-fonts` uses the fonts of that one computer. Better put them in the site's `fonts/`.

<details>
<summary>Building Typeset itself from its source</summary>

The `Dockerfile` in this repository does that, then builds the example site. The first time takes a while.

```sh
docker build -t typeset-showcase .
docker build --build-arg SITE=path/to/site -t my-site .     # another site in the repository
docker build --build-arg JOBS=2 -t typeset-showcase .       # with little memory
```

</details>

---

[← Extending Typeset](extending.md) · [The guide](README.md) · next: [The admin panel →](admin.md)
