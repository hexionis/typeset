**English** · [Türkçe](SECURITY.tr.md)

# Security

## You found a hole

Please do not open a public issue. [Report it privately on GitHub](https://github.com/hexionis/typeset/security/advisories/new) (**Security → Advisories → Report a vulnerability**).

It helps a lot to know:

- the version: the output of `typeset info`,
- the smallest example that shows it: a `.typ` file, a `site.toml`, a theme,
- what happens, what should happen, and what somebody could do with it.

Fixes go into the newest 1.x version. Older ones do not get their own.

## Whom Typeset trusts

The rest of this page says what you can rely on, and what is up to you.

### You, completely

Your `site.toml`, templates, scripts and [hooks](docs/extending.md) are your own programs. Hooks run as separate processes, without a shell, in the site's folder and with your rights: they can do what you can. **Do not build a site you do not trust** without looking at its hooks first, or use `--no-hooks`.

### Themes and packages, as far as you do

They are other people's programs. A theme brings templates, CSS and scripts that end up on your site. What it cannot do:

- define hooks,
- put files outside its own folder: `typeset theme add` refuses archives with `../`, absolute paths or symbolic links, and those above 50 MB or 10,000 files.

npm packages are checked against their checksum (`sha512`, `sha1`). Their install scripts (`postinstall` and the like) **never run**.

### Pages, only inside the site

- A page can read the files in the site's folder, and nothing outside, not even through a symbolic link. `.typeset/admin/` and `.git/config` are closed too.
- Scripts can import files of the site and npm packages. Reaching outside, or for a hidden file, is a build error.

### The internet, not at all

- All text and every attribute is escaped before it becomes HTML. The exceptions carry it in their name: `raw-html` and `html.elem` write what you give them.
- The ready-made [`Caddyfile`](deploy/Caddyfile) comes with a strict `Content-Security-Policy`: only the site's own files, no scripts inside the HTML.
- `typeset build` refuses to write over a folder that contains the site, or over the root of the disk.

### The panel, whoever holds the key

Whoever is in the [panel](docs/admin.md) can do what the site's owner can.

- **On your computer** it listens to `127.0.0.1` only and wants a random key that is new at each start. Every request is checked for where it comes from. [More](docs/admin.md#how-it-is-protected)
- **On a server** it wants a password and a one-time code, opens with HTTPS only, and does not make changes that would run programs, unless you start it with `--allow-programs`. [More, and what is still missing](docs/admin-server.md#security)
