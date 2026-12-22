#metadata((
  title: "Looks",
  summary: "Choose a theme, set its colours, change one part.",
  weight: 30,
  translation_key: "templates-and-themes",
))<frontmatter>

#import "@typeset/theme:0.1.0": tip

Go only as far down this page as you have to. Most sites stop after the second step.

= Choose a theme

Two are included, and need no network:

- `default`, for a blog or a personal site,
- `docs`, for documentation, with a menu at the side. This site uses it.

```sh
typeset theme add docs
```

Themes from a git repository work the same way: give its address instead of the name.

= Turn its knobs

A theme says what can be set. `typeset theme info docs` lists it, and `site.toml` is where you set it:

```toml
[theme]
name = "docs"

[theme.options]
accent = "#0f6b63"
toc = true
```

= Add your own CSS

Put it into `assets/css/_site.css`. The included themes load that file last, so what you write there wins.

= Change one part

Templates decide what stands around your text. If a file in your `templates/` has the same name as one of the theme's, yours is used. You need not copy the whole thing; build on it:

```jinja
{% extends "@theme/page.html" %}
{% block main %}
  <p class="banner">We moved!</p>
  {{ super() }}
{% endblock %}
```

This very site does that, to put the link to the other language at the top of each page: look at `examples/docs/templates/`.

#tip(title: [Leave `themes/` alone])[
  Change files outside of it, and a new version of the theme can be installed without losing your work. `typeset theme upgrade docs --dry-run` shows what it would bring.
]

More: #link("https://github.com/hexionis/typeset/blob/main/docs/themes.md")[themes], #link("https://github.com/hexionis/typeset/blob/main/docs/templates.md")[templates and styling], #link("https://github.com/hexionis/typeset/blob/main/docs/theme-authoring.md")[writing a theme].
