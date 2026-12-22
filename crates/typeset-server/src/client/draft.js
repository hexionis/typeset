// A draft in the editor's frame. The editor sends `{ typeset: "update" }`
// when there is a new version, `{ typeset: "line", line }` to show a line of
// the text and `{ typeset: "theme", dark }`. The draft tells it
// `{ typeset: "ready" }`, `{ typeset: "at", line }` when its reader scrolls and
// `{ typeset: "go", line }` when a block is clicked. With write.js, somebody
// can write on the draft itself; `writer` is what it wants to know from here.
const typesetDraft = { writer: undefined };
(() => {
  const LINE = "data-typeset-line";
  const PLACE = "data-typeset-at";
  const editor = window.parent;
  if (editor === window) return;
  // Whoever speaks first from the window around this one is the editor.
  let origin;
  const tell = (message) => editor.postMessage(message, origin ?? "*");
  Object.assign(typesetDraft, { LINE, PLACE, tell });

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
      if (typesetDraft.writer?.isOn()) return;
      const block = event.target.closest(`[${LINE}]`);
      if (block) tell({ typeset: "go", line: Number(block.getAttribute(LINE)) });
    },
    true,
  );
  addEventListener("submit", (event) => event.preventDefault(), true);

  // Whether two elements show the same, wherever they are in the text.
  const isSame = (a, b) => {
    if (a.isEqualNode(b)) return true;
    if (a.nodeType !== Node.ELEMENT_NODE || a.nodeName !== b.nodeName) return false;
    const looks = ({ attributes }) =>
      [...attributes]
        .filter(({ name }) => name !== LINE && name !== PLACE)
        .map(({ name, value }) => `${name}=${value}`)
        .sort()
        .join("\n");
    const [from, to] = [a.childNodes, b.childNodes];
    return from.length === to.length && looks(a) === looks(b) && [...from].every((it, i) => isSame(it, to[i]));
  };
  const imported = (node) => document.importNode(node, true);

  // Changes what the page shows from the version `was` to `next`, touching only
  // what is different between them: what scripts made of the rest stays.
  const become = (old, was, next) => {
    const { writer } = typesetDraft;
    if (writer?.isGone(old)) return old.replaceWith(imported(next));
    if (was.isEqualNode(next) && !writer?.hasGone(old)) return;
    if (was.nodeType !== next.nodeType || was.nodeName !== next.nodeName || was.nodeName === "SCRIPT") {
      old.replaceWith(imported(next));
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
    if (writer?.become(old, was, next)) return;
    const own = [...old.childNodes].filter((node) => !writer?.isExtra(node));
    becomeList(old, own, [...was.childNodes], [...next.childNodes], null);
  };

  // The same for the nodes `all` in `parent`; new ones come before `end`.
  const becomeList = (parent, all, from, to, end) => {
    const { writer } = typesetDraft;
    // What scripts put at the end stays there.
    const now = all.slice(0, from.length);
    const after = all[from.length] ?? end;
    // A script made something else of it.
    if (now.length !== from.length || now.some((node, i) => node.nodeName !== from[i].nodeName)) {
      for (const node of now) node.remove();
      for (const node of to) {
        if (!writer?.adopt(parent, node, after)) parent.insertBefore(imported(node), after);
      }
      return;
    }
    // What is the same at both ends stays, so that one new paragraph is one
    // new element.
    let same = 0;
    while (
      same < Math.min(from.length, to.length) &&
      isSame(from[from.length - 1 - same], to[to.length - 1 - same])
    ) {
      same += 1;
      become(now[now.length - same], from[from.length - same], to[to.length - same]);
    }
    const [olds, news] = [from.length - same, to.length - same];
    const rest = now[olds] ?? after;
    let i = 0;
    for (const node of to.slice(0, news)) {
      if (writer?.adopt(parent, node, i < olds ? now[i] : rest)) continue;
      if (i < olds) {
        become(now[i], from[i], node);
        i += 1;
      } else parent.insertBefore(imported(node), rest);
    }
    for (const node of now.slice(i, olds)) node.remove();
  };
  typesetDraft.becomeList = becomeList;

  // The version that is shown, as it is read before its own scripts run.
  let was;
  document.addEventListener("readystatechange", () => (was ??= document.cloneNode(true)));

  const HEAD = "link[rel=stylesheet], style, script";
  const head = (page) => [...page.head.querySelectorAll(HEAD)].map((it) => it.outerHTML).join("\n");
  const scripts = (page) =>
    [...page.body.querySelectorAll("script[src], [data-island], typeset-island")].map((it) => it.outerHTML).join("\n");
  const update = async (version) => {
    const answer = await fetch(location.href, { cache: "no-store" });
    if (!answer.ok) throw answer;
    const next = new DOMParser().parseFromString(await answer.text(), "text/html");
    const { writer } = typesetDraft;
    // Scripts only run when a page loads.
    if (scripts(next) !== scripts(was) || (head(next) !== head(was) && !writer?.isOn())) {
      if (!writer?.isOn()) return location.reload();
      writer.reload();
    }
    if (writer?.isOn()) {
      await writer.isStill();
      // A new style must not cost the place somebody writes in.
      const known = new Set([...was.head.querySelectorAll(HEAD)].map((it) => it.outerHTML));
      for (const it of next.head.querySelectorAll(HEAD)) {
        if (it.nodeName !== "SCRIPT" && !known.has(it.outerHTML)) document.head.append(imported(it));
      }
      writer.before(version);
    }
    // What moves now, no reader moved.
    quiet = performance.now() + 300;
    document.title = next.title;
    become(document.body, was.body, next.body);
    was = next;
    writer?.after();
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
  addEventListener("message", (event) => {
    const { source, data } = event;
    if (source !== editor || !data?.typeset || (origin ?? event.origin) !== event.origin) return;
    origin = event.origin;
    typesetDraft.writer?.hear(data);
    if (data.typeset === "update") {
      updates = updates.then(() => update(data.version)).catch(() => tell({ typeset: "updated" }));
    }
    if (data.typeset === "line") show(data.line);
    if (data.typeset === "theme") theme(data.dark ? "dark" : "light");
  });
  // After write.js.
  queueMicrotask(() => tell({ typeset: "ready" }));
})();
