**English** · [Türkçe](tr/README.md)

# The Typeset guide

You write pages in Typst. Typeset makes a website of them. This guide takes you from the first page to a site that is online, and then answers the questions that come after.

You do not need to know Typst well: a heading is `= Heading`, a list item is `- item`, and the rest can wait.

## Read these first

1. **[Getting started](getting-started.md)**: install Typeset, make a site, see it change as you write. Ten minutes.
2. **[Writing content](content.md)**: everything that goes into a page. Then [Collections](collections.md), if you want a blog.
3. **[Deployment](deploy.md)**: put it online.

That is enough for a whole site. Everything below is for when you need it.

## Pick what you need

**You prefer buttons to files**
- [The panel](admin.md): write, add pictures, change settings and publish from the browser.
- [The panel on a server](admin-server.md): the same, from your phone.

**You want it to look different**
- [Themes](themes.md): install one, adjust it, write your own.
- [Templates and styling](templates.md): the HTML around your pages, CSS, sharing pictures, PDFs.

**You want it to do more**
- [Data](data.md): tables that pages read, and pages made from tables.
- [`@typeset/web`](web-package.md): pages that know the rest of the site.
- [Scripts](scripts.md): TypeScript in your pages, npm packages.
- [Islands](islands.md): interactive parts, in the framework you like or in none.
- [Extending Typeset](extending.md): your own programs, before and after a build.

**You want to look something up**
- [Configuration](configuration.md): every setting in `site.toml`.
- [Commands](commands.md): every command and option.
- [Public surface](reference/surface.md): every name you can rely on.
- [Compatibility](compatibility.md): what can change in a new version, and what cannot.

## Learn from working sites

- [`examples/showcase/`](../examples/showcase/) uses every feature once. [Its README](../examples/showcase/README.md) says where each one is.
- [`examples/docs/`](../examples/docs/) is a small documentation site in two languages, made with the `docs` theme.

Curious how it works inside? [ARCHITECTURE.md](ARCHITECTURE.md) explains the design and the reasons for it.
