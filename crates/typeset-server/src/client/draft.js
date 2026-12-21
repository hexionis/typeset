// A draft in the editor's frame. The editor sends `{ typeset: "update" }`
// when there is a new version, `{ typeset: "line", line }` to show a line of
// the text and `{ typeset: "theme", dark }`. The draft tells it
// `{ typeset: "ready" }`, `{ typeset: "at", line }` when its reader scrolls and
// `{ typeset: "go", line }` when a block is clicked.
(() => {
  const LINE = "data-typeset-line";
  const editor = window.parent;
  if (editor === window) return;
  const tell = (message) => editor.postMessage(message, "*");

  const blocks = () =>
    [...document.querySelectorAll(`[${LINE}]`)]
      .map((element) => ({ line: Number(element.getAttribute(LINE)), top: element.getBoundingClientRect().top }))
      .sort((a, b) => a.line - b.line || a.top - b.top);

  // The line shown a little below the top edge, between two blocks in
  // proportion, and the other way round.
  const EDGE = 80;
  const between = (list, from, to, value) => {
    let before = null;
    for (const block of list) {
      if (block[from] > value) {
        if (!before) return block[to];
        const part = (value - before[from]) / (block[from] - before[from] || 1);
        return before[to] + part * (block[to] - before[to]);
      }
      before = block;
    }
    return before && before[to];
  };

  let quiet = 0;
  const show = (line) => {
    const top = between(blocks(), "line", "top", line);
    if (top === null) return;
    quiet = performance.now() + 200;
    window.scrollBy({ top: top - EDGE, behavior: "instant" });
  };

  let waiting = false;
  addEventListener(
    "scroll",
    () => {
      if (waiting || performance.now() < quiet) return;
      waiting = true;
      requestAnimationFrame(() => {
        waiting = false;
        const list = blocks().sort((a, b) => a.top - b.top);
        const line = between(list, "top", "line", EDGE);
        if (line !== null) tell({ typeset: "at", line });
      });
    },
    { passive: true },
  );

  addEventListener(
    "click",
    (event) => {
      const link = event.target.closest("a[href]");
      // Links stay on this page: it is a draft, not the site.
      if (link && !link.getAttribute("href").startsWith("#")) event.preventDefault();
      const block = event.target.closest(`[${LINE}]`);
      if (block) tell({ typeset: "go", line: Number(block.getAttribute(LINE)) });
    },
    true,
  );
  addEventListener("submit", (event) => event.preventDefault(), true);

  // Makes `old` the same as `next`, touching only what is different.
  const become = (old, next) => {
    if (old.isEqualNode(next)) return;
    if (old.nodeType !== next.nodeType || old.nodeName !== next.nodeName || old.nodeName === "SCRIPT") {
      old.replaceWith(next);
      return;
    }
    if (old.nodeType !== Node.ELEMENT_NODE) {
      old.nodeValue = next.nodeValue;
      return;
    }
    for (const { name } of [...old.attributes]) if (!next.hasAttribute(name)) old.removeAttribute(name);
    for (const { name, value } of [...next.attributes]) {
      if (old.getAttribute(name) !== value) old.setAttribute(name, value);
    }
    const [from, to] = [[...old.childNodes], [...next.childNodes]];
    // What is the same at both ends stays, so that one new paragraph is one
    // new element.
    let end = 0;
    while (
      end < Math.min(from.length, to.length) &&
      from[from.length - 1 - end].isEqualNode(to[to.length - 1 - end])
    ) {
      end += 1;
    }
    const [olds, news] = [from.slice(0, from.length - end), to.slice(0, to.length - end)];
    const rest = from[from.length - end] ?? null;
    news.forEach((node, i) => (olds[i] ? become(olds[i], node) : old.insertBefore(node, rest)));
    olds.slice(news.length).forEach((node) => node.remove());
  };

  const HEAD = "link[rel=stylesheet], style, script";
  const head = (page) => [...page.head.querySelectorAll(HEAD)].map((it) => it.outerHTML).join("\n");
  const scripts = (page) =>
    [...page.body.querySelectorAll("script[src], [data-island], typeset-island")].map((it) => it.outerHTML).join("\n");
  let first = null;
  const update = async () => {
    const answer = await fetch(location.href, { cache: "no-store" });
    if (!answer.ok) return;
    const next = new DOMParser().parseFromString(await answer.text(), "text/html");
    first ??= { head: head(document), scripts: scripts(next) };
    // Scripts only run when a page loads.
    if (head(next) !== first.head || scripts(next) !== first.scripts) {
      location.reload();
      return;
    }
    document.title = next.title;
    become(document.body, next.body);
    tell({ typeset: "updated" });
  };

  let updates = Promise.resolve();
  addEventListener("message", ({ source, data }) => {
    if (source !== editor || !data) return;
    if (data.typeset === "update") updates = updates.then(update).catch(() => {});
    if (data.typeset === "line") show(data.line);
    if (data.typeset === "theme") {
      const { style, dataset } = document.documentElement;
      style.colorScheme = data.dark ? "dark" : "light";
      dataset.theme = data.dark ? "dark" : "light";
    }
  });
  tell({ typeset: "ready" });
})();
