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
    const list = blocks();
    if (!list.length) return;
    quiet = performance.now() + 200;
    // Before the first block is the top of the page.
    if (line < list[0].line) return window.scrollTo({ top: 0, behavior: "instant" });
    window.scrollBy({ top: between(list, "line", "top", line) - EDGE, behavior: "instant" });
  };

  let waiting = false;
  addEventListener(
    "scroll",
    () => {
      // Only a reader who is here scrolls.
      const isHere = document.hasFocus() || document.documentElement.matches(":hover");
      if (waiting || !isHere || performance.now() < quiet) return;
      waiting = true;
      requestAnimationFrame(() => {
        waiting = false;
        const list = blocks().sort((a, b) => a.top - b.top);
        const line = list[0]?.top > EDGE ? 0 : between(list, "top", "line", EDGE);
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

  // Changes what the page shows from the version `was` to `next`, touching only
  // what is different between them: what scripts made of the rest stays.
  const become = (old, was, next) => {
    if (was.isEqualNode(next)) return;
    if (was.nodeType !== next.nodeType || was.nodeName !== next.nodeName || was.nodeName === "SCRIPT") {
      old.replaceWith(document.importNode(next, true));
      return;
    }
    if (was.nodeType !== Node.ELEMENT_NODE) {
      old.nodeValue = next.nodeValue;
      return;
    }
    for (const { name } of was.attributes) if (!next.hasAttribute(name)) old.removeAttribute(name);
    for (const { name, value } of next.attributes) {
      if (was.getAttribute(name) !== value) old.setAttribute(name, value);
    }
    const [now, from, to] = [[...old.childNodes], [...was.childNodes], [...next.childNodes]];
    // A script made something else of it.
    if (now.length !== from.length || now.some((node, i) => node.nodeName !== from[i].nodeName)) {
      old.replaceChildren(...to.map((node) => document.importNode(node, true)));
      return;
    }
    // What is the same at both ends stays, so that one new paragraph is one
    // new element.
    let end = 0;
    while (
      end < Math.min(from.length, to.length) &&
      from[from.length - 1 - end].isEqualNode(to[to.length - 1 - end])
    ) {
      end += 1;
    }
    const [olds, news] = [from.length - end, to.length - end];
    const rest = now[olds] ?? null;
    for (let i = 0; i < news; i += 1) {
      if (i < olds) become(now[i], from[i], to[i]);
      else old.insertBefore(document.importNode(to[i], true), rest);
    }
    for (const node of now.slice(news, olds)) node.remove();
  };

  // The version that is shown, as it is read before its own scripts run.
  let was;
  document.addEventListener("readystatechange", () => (was ??= document.cloneNode(true)));

  const HEAD = "link[rel=stylesheet], style, script";
  const head = (page) => [...page.head.querySelectorAll(HEAD)].map((it) => it.outerHTML).join("\n");
  const scripts = (page) =>
    [...page.body.querySelectorAll("script[src], [data-island], typeset-island")].map((it) => it.outerHTML).join("\n");
  const update = async () => {
    const answer = await fetch(location.href, { cache: "no-store" });
    if (!answer.ok) return;
    const next = new DOMParser().parseFromString(await answer.text(), "text/html");
    // Scripts only run when a page loads.
    if (head(next) !== head(was) || scripts(next) !== scripts(was)) {
      location.reload();
      return;
    }
    // What moves now, no reader moved.
    quiet = performance.now() + 300;
    document.title = next.title;
    become(document.body, was.body, next.body);
    was = next;
    tell({ typeset: "updated" });
  };

  // The page as with the other setting of the system: the queries about it are
  // answered here, for a frame cannot be given another setting.
  const queries = new Map();
  const answer = (media, scheme) => {
    if (!queries.has(media)) queries.set(media, media.mediaText);
    media.mediaText = queries
      .get(media)
      .replace(/\(\s*prefers-color-scheme\s*:\s*(dark|light)\s*\)/gi, (_, wanted) =>
        wanted.toLowerCase() === scheme ? "(min-width: 0)" : "(max-width: 0)",
      );
  };
  const theme = (scheme) => {
    const { style, dataset } = document.documentElement;
    style.colorScheme = scheme;
    dataset.theme = scheme;
    const walk = (rules) => {
      for (const rule of rules) {
        if (rule.media) answer(rule.media, scheme);
        if (rule.styleSheet) walk(rule.styleSheet.cssRules);
        else if (rule.cssRules) walk(rule.cssRules);
      }
    };
    for (const sheet of document.styleSheets) {
      answer(sheet.media, scheme);
      try {
        walk(sheet.cssRules);
      } catch {
        // The sheet of another site cannot be read.
      }
    }
  };

  let updates = Promise.resolve();
  addEventListener("message", ({ source, data }) => {
    if (source !== editor || !data) return;
    if (data.typeset === "update") updates = updates.then(update).catch(() => {});
    if (data.typeset === "line") show(data.line);
    if (data.typeset === "theme") theme(data.dark ? "dark" : "light");
  });
  tell({ typeset: "ready" });
})();
