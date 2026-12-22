**English** · [Türkçe](tr/islands.md)

# Interactive parts

A quiz in the middle of a lesson. A calculator under a recipe. The page around it stays plain, fast HTML; only that one part comes alive, and its code is loaded only when it is needed.

**On this page:** [The first one](#the-first-one) · [Is this what I need?](#is-this-what-i-need) · [`island()`](#island) · [When it loads](#when-it-loads) · [Values](#giving-it-values) · [Writing one](#writing-one) · [Preact, React, Solid, Vue, Svelte](#frameworks) · [Talking to each other](#talking-to-each-other) · [Making it pleasant](#making-it-pleasant) · [If it does not work](#if-it-does-not-work)

Working examples are in [`examples/showcase/`](../examples/showcase/), in `assets/islands/`.

## The first one

```ts
// assets/islands/counter.ts
import type { Island } from "typeset";

const init: Island<{ start: number }> = (el, props, { signal }) => {
  let count = props.start;
  const button = document.createElement("button");
  button.textContent = String(count);
  button.addEventListener("click", () => (button.textContent = String(++count)), { signal });
  el.replaceChildren(button);
};

export default init;
```

```typst
#import "@typeset/web:0.1.0": island

#island("islands/counter.ts", props: (start: 3), load: "visible")[
  Loading the counter…
]
```

Scroll to it, and it wakes up. Until then you see the text in the brackets. That text is also what people get without scripts, in the PDF and in feeds, so make it worth reading.

## Is this what I need?

| You want | Use |
|---|---|
| something small on every page | [a script in the template](scripts.md#the-first-one) |
| one script for one page | [a script on the page](scripts.md#on-one-page-only) |
| a part people use, placed in the text, perhaps several times | `island()` |
| something heavy that should wait | `island()` with `load: "visible"` or `"interaction"` |

Parts run only in the browser. Nothing of them is drawn while the site is built; that is what the text in the brackets is for.

## `island()`

```typst
#island(
  "islands/quiz.tsx",     // the file: .ts, .tsx, .vue, .svelte
  props: (level: 2),      // values for it
  load: "visible",        // when it wakes up
  margin: "200px",        // with "visible": this much before it comes into view
  timeout: 2000,          // with "idle": wait at most so many milliseconds
  id: "quiz",
  class: "box",
  tag: "section",         // the element, normally <div>
  inline: false,          // true: within a line, a <span>
)[What is shown until then]
```

In a template it is the same, with `tag="span"` instead of `inline`:

```jinja
{{ island("islands/search.tsx", props={"lang": page.lang}, load="idle") }}

{% set body %}<p>Loading…</p>{% endset %}
{{ island("islands/news.ts", load="visible", body=body) }}
```

Use one as often as you like; it is loaded once. One can sit inside another: the inner one waits for the outer. Pages without any load nothing extra, pages with some an extra 1.5 KB.

## When it loads

| `load` | | Good for |
|---|---|---|
| `"load"` | at once; this is the default | what people see first |
| `"idle"` | when the browser has a moment | what matters, but not this second |
| `"visible"` | when it comes into view | charts and anything further down |
| `"interaction"` | when somebody points at it, tabs to it or clicks. That click is not lost | buttons, things that unfold |
| `"media((min-width: 800px))"` | when the screen fits | large screens only |
| `"manual"` | when your code says `hydrate(el)`, from `"typeset"` | everything else |

For all parts of a page at once: `islands_load: "visible"` in its frontmatter.

## Giving it values

`props` takes numbers, texts, true and false, `none` (which becomes `null`), lists and dictionaries. Dates become `"2026-12-12"`, formatted text becomes plain. Functions are not possible.

Typeset checks them against what the part expects and points to the line in your `.typ` file. For that, say what you expect:

- `.ts`, `.tsx`: `Island<{ start: number }>`, or the component you give to `mount()`
- `.vue`: `defineProps<{ start: number }>()` with `lang="ts"`
- `.svelte`: `let { start }: { start: number } = $props()` with `lang="ts"`

In `typeset dev` a mismatch is a warning, in `build` and `check` an error.

## Writing one

The file exports one function, `init(el, props, ctx)`:

| | |
|---|---|
| `el` | your place on the page, with the waiting text still in it |
| `props` | the values, `{}` if there are none |
| `ctx.signal` | ends when the part is removed. Give it to `addEventListener`, `fetch` and `listen` |
| `ctx.lang`, `ctx.baseUrl`, `ctx.id` | the page's language, the site's folder, the `id` |
| `ctx.initialHtml` | the waiting text, as HTML |

It may be `async`. If it starts something that has to be stopped, return a function that stops it:

```ts
const init: Island = (el) => {
  const timer = setInterval(() => (el.textContent = new Date().toLocaleTimeString()), 1000);
  return () => clearInterval(timer);
};
```

If a part breaks, only that part breaks.

## Frameworks

| | Install | Needs Node.js, Bun or Deno to build |
|---|---|---|
| Preact | `typeset add preact` | no |
| React | `typeset add react react-dom`<br>`typeset add -D @types/react @types/react-dom` | no |
| Web Components | nothing | no |
| Solid 2 | `typeset add solid-js @solidjs/web`<br>`typeset add -D @solidjs/compiler` | yes |
| Solid 1 | `typeset add solid-js@1`<br>`typeset add -D @babel/core@7 babel-preset-solid@1` | yes |
| Vue | `typeset add vue` | yes |
| Svelte | `typeset add svelte` | yes |

Not sure? Plain TypeScript and Preact give the smallest files. The Docker image has Node.js.

<details>
<summary><b>Preact, React, Solid</b></summary>

```tsx
// assets/islands/counter.tsx
import { useState } from "preact/hooks";
import { mount } from "typeset/islands/preact";

function Counter({ start }: { start: number }) {
  const [count, setCount] = useState(start);
  return <button onClick={() => setCount(count + 1)}>{count}</button>;
}

export default mount(Counter);
```

React: `"react"` and `"typeset/islands/react"`. Solid: `"solid-js"` and `"typeset/islands/solid"`.

With one of them installed, JSX is understood by itself. With several, begin the file with `/** @jsxImportSource preact */` (or `react`, `solid-js`, and `@solidjs/web` for Solid 2), or set `jsxImportSource` in `tsconfig.json`.

</details>

<details>
<summary><b>Vue and Svelte</b></summary>

The component is the part; there is nothing to wrap.

```vue
<!-- assets/islands/Counter.vue -->
<script setup lang="ts">
import { ref } from "vue";
const props = defineProps<{ start: number }>();
const count = ref(props.start);
</script>
<template><button @click="count++">{{ count }}</button></template>
<style scoped>button { font-weight: bold; }</style>
```

```svelte
<!-- assets/islands/Counter.svelte -->
<script lang="ts">
  let { start }: { start: number } = $props();
  let added = $state(0);
</script>
<button onclick={() => added++}>{start + added}</button>
<style>button { font-weight: bold; }</style>
```

- Components used only by others begin with `_`: `_Label.vue`.
- Their styles go into a stylesheet of their own. For `lang="scss"`: `typeset add -D sass`.
- `url(…)` in a style finds files in `assets/`.
- `<script src>`, `<template src>` and `lang="tsx"` do not work in Vue files.
- The code inside `.vue` and `.svelte` files is not type-checked; the values you pass and the `.ts` files they import are. Vue's `defineProps({ … })` and Svelte's old `export let` are not checked either.

</details>

<details>
<summary><b>Web Components</b></summary>

```ts
// assets/islands/counter.ts
import { mount } from "typeset/islands/element";

class Counter extends HTMLElement {
  start = 0;
  connectedCallback() {
    const button = document.createElement("button");
    button.textContent = String(this.start);
    button.addEventListener("click", () => (button.textContent = String(++this.start)));
    this.append(button);
  }
}
customElements.define("my-counter", Counter);

export default mount<{ start: number }>("my-counter");
```

`mount` makes the element and sets the values as its properties. `define("my-note", init)` goes the other way: it turns an `init` function into an element that reads `data-*` attributes.

</details>

If a component wants something other than what Typst can send, translate in between:

```tsx
export default mount(Chart, (props: { day: string }, ctx) => ({
  day: new Date(props.day),
  lang: ctx.lang,
}));
```

## Talking to each other

```ts
// assets/islands/_cart.ts, used by both
import { channel } from "typeset";
export const cart = channel<number>("cart");
```

```ts
// one says
cart.send((cart.last ?? 0) + 1);

// the other hears
const show = (count: number) => (el.textContent = `${count} items`);
if (cart.last !== undefined) show(cart.last);
cart.listen(show, { signal });
```

`last` is the latest message, for a part that woke up late. `listen` gives you a function that stops it, and takes `{ once: true }`. All of it is forgotten when the page is closed.

## Making it pleasant

- **Say something while waiting.** The table behind the chart, the questions of the quiz. "Loading…" is the least you can do; then mark it:

  ```typst
  #island("islands/chart.ts", load: "visible")[
    #html.elem("p", attrs: ("aria-busy": "true"))[Loading the chart…]
  ]
  ```

- **Keep its place.** A `min-height` in your CSS stops the page from jumping.
- **Use real buttons and fields.** `<button>` and `<input>` work with a keyboard by themselves.
- **Tell screen readers** about changes with `role="status"`.

```css
[data-island]:not([data-island-ready], [data-island-error]) { opacity: 0.6; } /* asleep */
[data-island-error] { outline: 1px solid red; }                              /* broken */
```

In `typeset dev`, a saved change replaces just that part; the rest of the page keeps its place and what you typed. This works if the part can clean up after itself: with `ctx.signal`, a returned function, or `mount()`. Otherwise the page reloads.

## If it does not work

| You see | Look here |
|---|---|
| only the waiting text | Inspect the element. No `data-island-ready` means it is still asleep: check `load`. `data-island-error` means it broke |
| `data-island-error` | The browser's console names the file and the line |
| a `"manual"` part that sleeps on | Something on the page has to call `hydrate(el)` |
| "needs the npm package" | Run the command in the message |
| Node.js, Bun or Deno not found | Vue, Svelte and Solid need one |
| a page that became heavy | `typeset build --report`, and set a limit with [`budget_kb`](configuration.md#scripts) |

---

[← Scripts](scripts.md) · [The guide](README.md) · next: [Extending Typeset →](extending.md)
