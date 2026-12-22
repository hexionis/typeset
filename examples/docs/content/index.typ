#metadata((
  title: "Typeset",
  summary: "Write in Typst. Get a website.",
  translation_key: "home",
  toc: false,
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": tip

You write text files. Typeset turns them into a fast website that everybody can read, on a phone, with a screen reader, or printed. It is one program, and what it makes is plain files that any server can hold.

```sh
typeset create my-site
cd my-site
typeset dev --open
```

Three lines, and your site is open in the browser. Change a sentence, save, and watch it change.

= Start here

+ #page-link("guide/getting-started.typ")[Getting started]: from nothing to a site, in ten minutes.
+ #page-link("guide/content.typ")[Writing]: pages, blogs, lists, formulas.
+ #page-link("guide/templates-and-themes.typ")[Looks]: choose a theme and make it yours.
+ #page-link("guide/scripts-and-islands.typ")[Scripts]: things that move and answer.
+ #page-link("guide/deployment.typ")[Publishing]: put it online.

= Look something up

- #page-link("reference/configuration.typ")[Settings]
- #page-link("reference/commands.typ")[Commands]
- #page-link("reference/compatibility.typ")[What will not break]

#tip(title: [You are looking at an example])[
  This site is made with Typeset and its `docs` theme, to show what documentation can look like. It covers the essentials. The full guide is #link("https://github.com/hexionis/typeset/blob/main/docs/README.md")[on GitHub].
]
