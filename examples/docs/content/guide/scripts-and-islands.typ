#metadata((
  title: "Scripts",
  summary: "Pages that move and answer, when you need them to.",
  weight: 40,
  translation_key: "scripts-and-islands",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

A page without scripts is the fastest page there is, and Typeset adds none on its own to your text. When you do want one, write TypeScript. You do not need Node.js for that.

= A script for one page

Put the file into `assets/js/` and name it in the page. Values can come along:

```typst
#import "@typeset/web:0.1.0": data, script

#data("chart", (labels: ("Mon", "Tue", "Wed"), values: (12, 19, 27)))
#script("js/chart.ts")
```

```ts
import { data } from "typeset";

const { labels, values } = data("chart");
```

Packages from npm: `typeset add chart.js`. A typing mistake in your script is shown with its line, before anybody sees it.

= An interactive part

A quiz, a calculator, a map: something in the middle of the text that people can use.

```typst
#import "@typeset/web:0.1.0": island

#island("islands/quiz.tsx", props: (level: 2), load: "visible")[
  A question will appear here.
]
```

What stands in the brackets is there from the beginning. The script takes over when it has loaded, and you decide when that is:

#table(
  columns: (auto, 1fr),
  table.header([`load`], [It loads]),
  [`"load"`], [with the page],
  [`"idle"`], [when the browser has nothing better to do],
  [`"visible"`], [when it scrolls into view],
  [`"interaction"`], [at the first touch, click or key],
  [`"media(…)"`], [when a CSS condition holds, such as a wide screen],
  [`"manual"`], [when your own script says so],
)

It can be plain TypeScript, or use Preact, React, Solid, Vue, Svelte or Web Components.

#note[
  Vue, Svelte and Solid need Node.js, Bun or Deno while building, because their compilers are written in JavaScript. The others do not.
]

More: #link("https://github.com/hexionis/typeset/blob/main/docs/scripts.md")[scripts], #link("https://github.com/hexionis/typeset/blob/main/docs/islands.md")[interactive parts].
