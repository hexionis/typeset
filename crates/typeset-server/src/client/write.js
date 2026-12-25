// Writing on the draft itself (21.3). The editor holds the text; here is what
// somebody sees and types in. A text that is clicked goes into a field of its
// own in the same place, and what is done in it is sent as an edit
// (`typeset_typst::writing::Edit`). The compiler's page follows a little
// later and takes over without touching the open field.
//
// The editor sends `{ typeset: "write", version, blocks, log, words }` to
// start, `{ typeset: "written", n, version, change, refused, blocks }` as the
// answer to an edit, `{ typeset: "changed", version, change, blocks, caret }`
// when the text changed there, and `{ typeset: "flush", n }`. The draft sends
// `{ typeset: "edit", n, version, edit }`, `{ typeset: "undo" | "redo", n }`,
// `{ typeset: "save" }`, `{ typeset: "caret", place }`, `{ typeset: "refused" }`
// and `{ typeset: "flushed", n }`.
//
// The buttons are the editor's: it sends `{ typeset: "do", name, value }` for
// one that is pressed, and gets `{ typeset: "looks", looks, version }` about what is
// selected, `{ typeset: "ask", name }` when a key asks for one of its menus.
//
// Pictures that are pasted or dropped go to it as `{ typeset: "files", files,
// after }`, with the start of the block they were dropped below.
//
// `{ typeset: "away" }` says that somebody writes in one of its own fields.
//
// For its map and margin it gets `{ typeset: "places", spots, version, y,
// height }`, from where to where each block is on the page, and `{ typeset:
// "scroll", y, height }`; it sends `{ typeset: "show", start }` to go to one.
// With `{ typeset: "read", blocks, marks }` in place of "write" the page is only
// looked at, and the blocks that start at `marks` stand out; Esc there is
// `{ typeset: "leave" }`.
//
// Three things keep the page and the compiler's next version apart: what is
// here only until the compiler shows it (`extras`), what is deleted and still
// shown by it (`gone`), and the fields, which stand for the nodes they hide
// (`fields`). Whoever compares two versions leaves them alone.
(() => {
  const { LINE, PLACE, tell } = typesetDraft;
  if (!tell) return;

  let isOn = false;
  let isRead = false;
  /** Somebody writes in a field of the editor: the cursor stays there. */
  let isAway = false;
  addEventListener("focus", () => {
    isAway = false;
  });
  let words = {};
  /** What the text is made of, in its last version. */
  let blocks = [];
  let version = 0;
  /** The version whose blocks these are; until they come they are a guess. */
  let blocksOf = 0;
  /** The version the page shows, and the changes since. */
  let shown = 0;
  let log = [];
  /** Where each element is in the text now. */
  const places = new Map();
  /** The elements that can be written in, with their field and its block. */
  let hosts = new Map();
  /** The fields that stand in the page, by the element they are in. */
  const fields = new Map();
  const extras = new Set();
  const gone = new Map();
  let open;
  let mustReload = false;

  const isElement = (node) => node?.nodeType === Node.ELEMENT_NODE;
  const imported = (node) => document.importNode(node, true);

  // ---- Places in the text. ----

  const moved = (place, { start, end, text }) => {
    if (place <= start) return place;
    return place >= end ? place + text.length - (end - start) : start;
  };
  const isBefore = (a, b) => a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING;
  const marked = (root) => [
    ...(isElement(root) && root.hasAttribute(PLACE) ? [root] : []),
    ...(root.querySelectorAll?.(`[${PLACE}]`) ?? []),
  ];
  const placeOf = (element) =>
    log.reduce((place, it) => moved(place, it.change), Number(element.getAttribute(PLACE)));

  /** Everything in the page that has a place gets it. */
  const locate = () => {
    places.clear();
    for (const element of marked(document)) {
      if (!extras.has(element) && !gone.has(element)) places.set(element, placeOf(element));
    }
    for (const field of fields.values()) {
      for (const node of field.under) for (const it of marked(node)) places.set(it, placeOf(it));
      if (extras.has(field.host) && field.start !== null) places.set(field.host, field.start);
    }
    link();
  };

  const TAGS = {
    heading: /^H[1-6]$/, text: /^P$/, list: /^(LI|P)$/, terms: /^(DT|DD|P)$/,
    quote: /^(BLOCKQUOTE|P)$/, box: /^P$/,
  };
  const isTable = (block) => block?.kind === "table" || block?.kind === "grid";
  /** The element of some blocks is where their command is, not their text. */
  const isAhead = (block) => block.kind === "heading" || block.align === "justify";
  const isOwn = (place, { block, field }) =>
    isAhead(block) ? place >= block.start && place <= field.start : place === field.start;
  /** The outermost elements of a block. */
  const outerOf = (block) => {
    const inner = [...places].filter(([it, at]) => it.isConnected && at >= block.start && at < block.end).map(([it]) => it);
    return inner.filter((it) => !inner.some((other) => other !== it && other.contains(it)));
  };
  let willMeasure = false;
  /** Tells the editor where the blocks are on the page. */
  const sayPlaces = () => {
    if (willMeasure) return;
    willMeasure = true;
    requestAnimationFrame(() => {
      willMeasure = false;
      if (!isOn && !isRead) return;
      const spots = blocks.map((block) => {
        const boxes = outerOf(block).map((it) => it.getBoundingClientRect()).filter((it) => it.height);
        if (!boxes.length) return null;
        return [Math.min(...boxes.map((it) => it.top)) + scrollY, Math.max(...boxes.map((it) => it.bottom)) + scrollY];
      });
      tell({ typeset: "places", spots, version: blocksOf, y: scrollY, height: innerHeight });
    });
  };
  new ResizeObserver(sayPlaces).observe(document.body);
  addEventListener("scroll", () => (isOn || isRead) && tell({ typeset: "scroll", y: scrollY, height: innerHeight }), { passive: true });
  /** Scrolls to the block at `start`, below what stays at the top. */
  const showBlock = (start) => {
    const block = blocks.find((it) => it.start === start);
    const el = block && outerOf(block)[0];
    if (!el) return;
    const { top } = el.getBoundingClientRect();
    // It stands out for a moment.
    const line = (colour) => ({ outline: `3px solid ${colour}`, outlineOffset: "6px" });
    el.animate([line("#ffbe0b"), line("#ffbe0b"), line("transparent")], 2400);
    const isStill = matchMedia("(prefers-reduced-motion: reduce)").matches;
    scrollTo({ top: top + scrollY - Math.min(110, innerHeight / 6), behavior: isStill ? "instant" : "smooth" });
  };
  /** The cells of a table or grid in their order, which is the text's. */
  const cellsOf = (block) => {
    const name = block.kind === "table" ? "table" : ".grid";
    const root = outerOf(block)[0];
    const it = root?.matches(name) ? root : root?.querySelector(name);
    const cells = block.kind === "table" ? [...(it?.rows ?? [])].flatMap((row) => [...row.cells]) : [...(it?.children ?? [])];
    // Its only paragraph is where its text is.
    return cells.map((cell) => (cell.children.length === 1 && cell.firstElementChild.nodeName === "P" ? cell.firstElementChild : cell));
  };
  /** Finds the element of each field. */
  const link = () => {
    const found = [...places].filter(([it]) => it.isConnected).sort((a, b) => a[1] - b[1]);
    const before = hosts;
    hosts = new Map();
    let first = 0;
    for (const block of blocks) {
      const tag = TAGS[block.kind];
      if (isTable(block)) {
        const cells = cellsOf(block);
        for (const field of block.fields) if (cells[field.cell]) hosts.set(cells[field.cell], { block, field });
        continue;
      }
      while (first < found.length && found[first][1] < block.start) first += 1;
      if (!tag) continue;
      let at = first;
      for (const field of block.fields) {
        const start = isAhead(block) ? block.start : field.start;
        while (at < found.length && found[at][1] < start) at += 1;
        let host;
        for (let i = at; i < found.length && (found[i][1] < field.end || found[i][1] === start); i += 1) {
          const [it] = found[i];
          // The compiler's own, if there is one.
          if (tag.test(it.nodeName) && (!host || extras.has(host) || !extras.has(it))) host = it;
        }
        if (host && !hosts.has(host)) hosts.set(host, { block, field });
      }
    }
    for (const host of before.keys()) if (!hosts.has(host)) host.removeAttribute("data-typeset-can");
    if (isOn) for (const host of hosts.keys()) host.setAttribute("data-typeset-can", "");
    sayPlaces();
  };
  const hostAt = (start) => [...hosts].find(([, { field }]) => field.start === start)?.[0];
  const fieldAt = (start) => {
    for (const block of blocks) {
      const field = block.fields.find((it) => it.start === start);
      if (field) return { block, field };
    }
    return undefined;
  };
  /** The block a new one can come after to be before `start`. */
  const blockBefore = (start) => blocks.findLast((block) => block.end <= start)?.start ?? null;

  // ---- Letters and their looks. ----

  const element = (name, props = {}, style = {}) => {
    const made = Object.assign(document.createElement(name), props);
    Object.assign(made.style, style);
    return made;
  };
  /** From the outside to the inside. */
  const LOOKS = {
    link: (to) => element("a", { href: to.startsWith("<") ? `#${to.slice(1, -1)}` : to }),
    color: (color) => element("span", {}, { color }),
    size: (size) => element("span", {}, { fontSize: `${size}em` }),
    highlight: (color) => element("mark", {}, color ? { backgroundColor: color, color: "#000" } : {}),
    underline: () => element("span", { className: "underline" }),
    overline: () => element("span", { className: "overline" }),
    strike: () => element("s"),
    smallcaps: () => element("span", { className: "smallcaps" }),
    super: () => element("sup"),
    sub: () => element("sub"),
    strong: () => element("strong"),
    emph: () => element("em"),
    code: () => element("code"),
  };
  const BREAK = "\\";
  const QUOTES = /["']/;
  const SHOWN_QUOTES = /["'“”„‟‘’‚‛«»‹›]/;

  /** What the compiler made of the atoms among `under`. */
  const atomsUnder = (runs, under) => {
    const all = under.flatMap(marked);
    return runs.map(({ atom, at }) =>
      atom && at ? all.find((it) => places.get(it) >= at[0] && places.get(it) < at[1]) : undefined,
    );
  };

  /** The quotation marks of `runs` as the page shows them. */
  const quotesUnder = (runs, under, atoms) => {
    const skip = new Set(atoms.filter(Boolean));
    let there = "";
    const walk = (node) => {
      if (skip.has(node)) return;
      if (node.nodeType === Node.TEXT_NODE) there += node.data;
      else node.childNodes.forEach(walk);
    };
    under.forEach(walk);
    const letters = [...there].filter((c) => c.trim());
    const quotes = [];
    let i = 0;
    for (const { text = "", marks } of runs) {
      for (const c of text) {
        if (!c.trim()) continue;
        const it = letters[i];
        i += 1;
        if (QUOTES.test(c) && !marks?.code && it && SHOWN_QUOTES.test(it)) quotes.push(it);
        else if (it !== c) return [];
      }
    }
    return quotes;
  };

  /** `runs` as nodes that `read` reads. */
  const draw = (runs, under = [], atoms = atomsUnder(runs, under), quotes = quotesUnder(runs, under, atoms)) =>
    runs.map(({ text = "", atom, marks = {} }, i) => {
      const inner = document.createDocumentFragment();
      if (atom === BREAK) inner.append(element("br"));
      else if (atom) {
        const it = element("span", { contentEditable: "false", className: "typeset-atom" });
        it.dataset.typesetAtom = atom;
        if (atoms[i]) it.append(atoms[i].cloneNode(true));
        else it.append(element("code", { textContent: atom.replace(/^#/, "").slice(0, 60) }));
        it.querySelectorAll("[id]").forEach((node) => node.removeAttribute("id"));
        inner.append(it);
      } else {
        for (const part of marks.code ? [text] : text.split(/(["'])/)) {
          const quote = QUOTES.test(part) && !marks.code && part.length === 1 ? quotes.shift() : undefined;
          if (quote && quote !== part) {
            const it = element("span", { textContent: quote });
            it.dataset.typesetQuote = part + quote;
            inner.append(it);
          } else if (part) inner.append(part);
        }
      }
      return Object.keys(LOOKS)
        .filter((name) => marks[name] || (name === "highlight" && marks[name] === ""))
        .reverse()
        .reduce((node, name) => {
          const outer = LOOKS[name](marks[name]);
          outer.dataset.typesetMark = JSON.stringify({ [name]: marks[name] });
          outer.append(node);
          return outer;
        }, inner);
    });

  const NAMES = {
    STRONG: "strong", B: "strong", EM: "emph", I: "emph", CODE: "code", TT: "code", KBD: "code",
    U: "underline", INS: "underline", S: "strike", STRIKE: "strike", DEL: "strike", SUP: "super", SUB: "sub",
  };
  /** The looks an element gives; `isPasted` if it comes from elsewhere. */
  const looksOf = (it, isPasted) => {
    if (it.dataset?.typesetMark && !isPasted) return JSON.parse(it.dataset.typesetMark);
    const looks = {};
    const name = NAMES[it.nodeName];
    const { fontWeight, fontStyle, textDecoration = "", textDecorationLine = "" } = it.style ?? {};
    // Google Docs puts everything in a <b> that is not bold.
    const isPlain = /^(normal|[1-4]00)$/.test(fontWeight);
    if (name && !(name === "strong" && isPlain)) looks[name] = true;
    if (/^(bold|bolder|[6-9]00)$/.test(fontWeight)) looks.strong = true;
    if (/italic|oblique/.test(fontStyle)) looks.emph = true;
    const line = textDecoration + textDecorationLine;
    if (/underline/.test(line) && it.nodeName !== "A") looks.underline = true;
    if (/line-through/.test(line)) looks.strike = true;
    if (it.nodeName === "MARK") looks.highlight = "";
    const to = it.nodeName === "A" ? it.getAttribute("href") : "";
    if (/^(https?:|mailto:|tel:)/i.test(to ?? "")) looks.link = to;
    return looks;
  };
  /** The letters in `root` with their looks. */
  const read = (root, isPasted = false) => {
    const runs = [];
    const walk = (node, marks) => {
      if (node.nodeType === Node.TEXT_NODE) {
        const text = node.data.replace(/\u200b/g, "");
        if (text) runs.push({ text, marks });
        return;
      }
      if (node.nodeName === "BR") return runs.push({ atom: BREAK });
      if (!isElement(node) || /^(STYLE|SCRIPT|TITLE|META)$/.test(node.nodeName)) return;
      const { typesetAtom: atom, typesetQuote: quote } = node.dataset;
      if (atom && !isPasted) return runs.push({ atom, marks });
      if (quote && !isPasted) {
        const text = node.textContent.replace(quote.slice(1), quote[0]);
        if (text) runs.push({ text, marks });
        return;
      }
      const inner = { ...marks, ...looksOf(node, isPasted) };
      // Two of them cannot be one in the other.
      if (marks.link) inner.link = marks.link;
      node.childNodes.forEach((child) => walk(child, inner));
    };
    root.childNodes.forEach((child) => walk(child, {}));
    return runs;
  };
  const isLook = (marks, name) => Boolean(marks[name]) || marks[name] === "";
  const looksAsText = (marks = {}) =>
    Object.keys(LOOKS)
      .filter((name) => isLook(marks, name))
      .map((name) => `${name}=${marks[name]}`)
      .join();
  const isEmpty = (runs) => !runs.some(({ text, atom, marks }) => (atom && atom !== BREAK) || text?.trim() || (text && marks?.code));
  /** For comparing: the letters with their looks, with one space between
      words. */
  const keysOf = (runs) => {
    const keys = [];
    for (const { text, atom, marks } of runs) {
      if (atom) keys.push(atom === BREAK ? atom : `${atom}\0${looksAsText(marks)}`);
      for (const c of atom ? "" : text) {
        if (!/[^\S\u00a0]/.test(c)) keys.push(`${c}\0${looksAsText(marks)}`);
        else if (keys.length && keys.at(-1) !== " ") keys.push(" ");
      }
    }
    if (keys.at(-1) === " ") keys.pop();
    return keys;
  };

  /** What a cursor can be beside, in `nodes`: letters and atoms. */
  const leaves = (nodes, atoms = new Set()) => {
    const found = [];
    const walk = (node) => {
      if (node.nodeType === Node.TEXT_NODE) found.push({ node, size: node.data.length });
      else if (node.nodeName === "BR" || atoms.has(node) || node.dataset?.typesetAtom) {
        found.push({ node, size: 1, isAtom: true });
      } else node.childNodes.forEach(walk);
    };
    nodes.forEach(walk);
    return found;
  };
  /** How many letters are before a place in the page. */
  const offsetOf = (list, node, offset) => {
    let count = 0;
    for (const leaf of list) {
      if (leaf.node === node) return count + (leaf.isAtom ? 0 : offset);
      if (leaf.node.contains(node)) return count + 1;
      const next = isElement(node) ? node.childNodes[offset] : undefined;
      if (next && (next === leaf.node || next.contains(leaf.node) || isBefore(next, leaf.node))) return count;
      if (isElement(node) && !next && !node.contains(leaf.node) && isBefore(node, leaf.node)) return count;
      count += leaf.size;
    }
    return count;
  };
  const spotAt = (list, offset, root) => {
    let left = offset;
    for (const leaf of list) {
      if (left <= leaf.size && !(leaf.isAtom && left === 1)) {
        if (!leaf.isAtom) return [leaf.node, left];
        return [leaf.node.parentNode, [...leaf.node.parentNode.childNodes].indexOf(leaf.node)];
      }
      left -= leaf.size;
    }
    return [root, root.childNodes.length];
  };

  // ---- Fields. ----

  const BLOCKS = /^(P|UL|OL|DL|TABLE|PRE|FIGURE|DIV|BLOCKQUOTE|H[1-6]|HR|SECTION|DETAILS|NAV|ASIDE)$/;
  /** The words of an element: from its number to the first block in it. */
  const wordsIn = (nodes) => {
    let from = 0;
    while (isElement(nodes[from]) && nodes[from].classList.contains("heading-number")) from += 1;
    let to = from;
    const ends = (it) => BLOCKS.test(it.nodeName) || (it.nodeName === "A" && /anchor|permalink/.test(it.className));
    while (to < nodes.length && !ends(nodes[to])) to += 1;
    return [from, to];
  };

  const makeField = (host, from) => {
    const it = element("span", { spellcheck: true });
    it.dataset.typesetField = from ? "inline" : "";
    const field = {
      host,
      el: it,
      /** What the compiler shows here. */
      under: [],
      /** Where it is in the text; null if nothing in it is written yet. */
      start: null,
      item: undefined,
      /** For a new one: the block and the field it comes after. */
      after: null,
      of: undefined,
      kind: "next",
      /** The version with what is in it; -1 if nothing was typed. */
      edited: -1,
      isDead: false,
    };
    fields.set(host, field);
    return field;
  };

  /** Puts the text of `host` into a field. */
  const wrap = (host) => {
    const there = fields.get(host);
    if (there) return there;
    const { field: source } = hosts.get(host);
    const nodes = [...host.childNodes].filter((node) => !extras.has(node));
    const [from, to] = wordsIn(nodes);
    const field = makeField(host, from);
    field.under = nodes.slice(from, to);
    field.start = source.start;
    field.item = source.item;
    field.el.append(...draw(source.runs, field.under));
    host.insertBefore(field.el, nodes[from] ?? null);
    for (const node of field.under) node.remove();
    return field;
  };
  /** The compiler's text comes back, if it is the one that was written. */
  const unwrap = (field) => {
    if (field === open || field.isDead) return;
    if (field.start === null) {
      if (!isEmpty(read(field.el)) || isBusyWith(field)) return;
      forget(field);
      if (extras.delete(field.host)) field.host.remove();
      return;
    }
    if (field.edited > shown || extras.has(field.host) || isBusyWith(field) || isHeld(field)) return;
    field.el.replaceWith(...field.under);
    fields.delete(field.host);
  };
  /** Something in it is selected, and it would not be afterwards. */
  const isHeld = (field) => !selection().isCollapsed && selection().getRangeAt(0).intersectsNode(field.el);
  const forget = (field) => {
    if (fields.get(field.host) === field) fields.delete(field.host);
    field.isDead = true;
  };
  const runsOf = (field) =>
    fields.get(field.host) === field ? read(field.el) : (fieldAt(field.start)?.field.runs ?? []);

  /** A new place to write in, that the compiler does not know. */
  const add = (name, where, nodes = []) => {
    const host = element(name);
    where(host);
    extras.add(host);
    const field = makeField(host, 0);
    field.el.append(...nodes);
    host.append(field.el);
    return field;
  };
  /** Hides what is no longer in the text until the compiler knows it: the
      version `since`, or the one after all that waits. */
  const hide = (node, since = Infinity) => {
    if (extras.delete(node)) return node.remove();
    gone.set(node, since);
    node.setAttribute("data-typeset-gone", "");
    places.delete(node);
    hosts.delete(node);
  };
  /** Its text is empty: it is no part of the page any more, but it is still
      open. */
  const release = (field, after) => {
    field.start = null;
    field.after = after;
    field.of = undefined;
    field.kind = "text";
    field.item = undefined;
    field.isItem = false;
    field.host.toggleAttribute("data-typeset-plain", field.host.nodeName === "LI");
    if (extras.has(field.host)) return;
    const stand = field.host.cloneNode(false);
    field.host.before(stand);
    places.delete(field.host);
    hosts.delete(field.host);
    extras.add(field.host);
    hide(stand, version);
  };

  // ---- The cursor. ----

  const selection = () => document.getSelection();
  const caretIn = (field) => {
    const { focusNode, focusOffset } = selection();
    if (!focusNode || !field.el.contains(focusNode)) return undefined;
    return offsetOf(leaves([...field.el.childNodes]), focusNode, focusOffset);
  };
  const setCaret = (field, offset) => {
    const list = leaves([...field.el.childNodes]);
    const [node, at] = spotAt(list, offset, field.el);
    selection().collapse(node, at);
  };
  const sizeOf = (field) => leaves([...field.el.childNodes]).reduce((sum, leaf) => sum + leaf.size, 0);
  const spotFrom = (x, y) => {
    const spot = document.caretPositionFromPoint?.(x, y);
    if (spot) return [spot.offsetNode, spot.offset];
    const range = document.caretRangeFromPoint?.(x, y);
    return range ? [range.startContainer, range.startOffset] : undefined;
  };
  const enter = (field, spot) => {
    wanted = undefined;
    unpick();
    if (open !== field) {
      leave();
      open = field;
      field.el.contentEditable = "true";
      field.el.setAttribute("role", "textbox");
      field.el.setAttribute("aria-label", words.field ?? "");
    }
    // Nobody was here yet: the browser would refuse it.
    const mayFocus = document.hasFocus() || navigator.userActivation?.hasBeenActive !== false;
    if (document.activeElement !== field.el && mayFocus) field.el.focus({ preventScroll: true });
    if (typeof spot === "number") setCaret(field, spot);
    else if (spot) {
      const at = spotFrom(spot.x, spot.y);
      if (at && field.el.contains(at[0])) selection().collapse(...at);
      else setCaret(field, spot.isStart ? 0 : sizeOf(field));
    }
    hint(field);
    if (field.start !== null) tell({ typeset: "caret", place: field.start });
  };
  const leave = () => {
    if (!open) return;
    const field = open;
    open = undefined;
    for (const name of ["contenteditable", "role", "aria-label"]) field.el.removeAttribute(name);
    unwrap(field);
    reloadIfQuiet();
  };
  /** An empty field says what it is for. */
  const hint = (field) => {
    const isBlank = !field.el.textContent && !field.el.querySelector("[data-typeset-atom], br + br");
    if (isBlank && !isComposing) field.el.replaceChildren();
    if (isBlank) field.el.dataset.hint = words.hint ?? "";
    else delete field.el.dataset.hint;
  };

  // ---- What is done, one after the other. ----

  const waiting = [];
  let busy;
  let count = 0;
  const flushes = [];
  const isBusyWith = (field) => [busy, ...waiting].some((op) => op?.fields.includes(field));

  const push = (op) => {
    waiting.push(op);
    next();
  };
  const next = () => {
    if (busy || !isOn) return;
    while (waiting.length) {
      const op = waiting.shift();
      const message = op.message();
      if (!message) continue;
      count += 1;
      busy = op;
      op.n = count;
      tell({ ...message, n: count, version });
      return;
    }
    for (const [node, since] of gone) if (since === Infinity) gone.set(node, version);
    for (const n of flushes.splice(0)) tell({ typeset: "flushed", n });
    reloadIfQuiet();
  };
  /** Not while something is written, or a part is chosen (its panel is open),
      and only once what is going on now is done: an edit may be on its way. */
  const reloadIfQuiet = () => {
    if (!mustReload) return;
    setTimeout(() => {
      if (!open && !picked && wanted === undefined && !busy && !waiting.length) location.reload();
    });
  };

  /** `field` and what comes after it are written; `last` is the end of what
      they take the place of. */
  const write = (field, more = [], last = undefined, isLook = false) => {
    const isTyping = !more.length && !last;
    field.edited = Infinity;
    for (const it of more) it.edited = Infinity;
    if (isTyping && waiting.some((op) => op.typing === field)) return;
    let sent;
    let before;
    push({
      fields: [field, ...more, ...(last ? [last] : [])],
      typing: isTyping ? field : undefined,
      message() {
        if (field.isDead) return undefined;
        let first = field;
        let all = [field, ...more.filter((it) => !it.isDead)];
        // A new one goes after the one it was made from.
        if (first.start === null && first.of && !first.of.isDead && first.of.start !== null) {
          first = first.of;
          all = [first, ...all];
        }
        sent = all.map((it) => ({ field: it, runs: runsOf(it) }));
        const isKept = (it) => !isEmpty(it.runs) || (it.field.item && it.field.start !== null) || it.field.isItem;
        const part = ({ field: { kind }, runs }) => ({ kind, runs });
        if (first.start === null) {
          sent = sent.filter(isKept);
          if (!sent.length) return undefined;
          const parts = sent.map(part);
          return { typeset: "edit", isLook, edit: { do: "insert", after: first.after, parts } };
        }
        before = blockBefore(first.start);
        const parts = [{ runs: sent[0].runs }, ...sent.slice(1).filter(isKept).map(part)];
        sent = sent.filter((it, i) => !i || isKept(it));
        return { typeset: "edit", isLook, edit: { do: "replace", first: first.start, last: (last ?? first).start, parts } };
      },
      done(change) {
        // A paragraph without a text is none.
        const kept = sent.length === change.fields.length ? sent : sent.filter(({ runs }) => !isEmpty(runs));
        for (const { field } of sent) {
          const i = kept.findIndex((it) => it.field === field);
          if (i >= 0 && i < change.fields.length) settle(field, change.fields[i]);
          else if (field.start !== null) release(field, before);
          if (field.isPlain && !isEmpty(runsOf(field))) {
            field.isPlain = false;
            shift(field, "back");
          }
        }
      },
      refused(why) {
        if (why === "nothing") return;
        tell({ typeset: "refused" });
        if (!isTyping) mustReload = true;
      },
    });
  };
  const settle = (field, start) => {
    field.start = start;
    field.item = fieldAt(start)?.field.item;
    if (extras.has(field.host)) places.set(field.host, start);
    if (!waiting.some((op) => op.fields.includes(field))) field.edited = version;
  };
  /** An edit that leaves the letters of the open field alone. */
  const shift = (field, name) =>
    push({
      fields: [field],
      message: () => (field.isDead || field.start === null ? undefined : { typeset: "edit", edit: { do: name, field: field.start } }),
      done(change) {
        if (change.fields.length) settle(field, change.fields[0]);
        // After what is left of its list, whatever that is wrapped in.
        else release(field, blocks.findLast((it) => it.start < field.start)?.start ?? null);
        field.edited = Math.max(field.edited, version);
      },
      refused() {
        // Among others, an empty item is a paragraph once something is in it.
        if (name !== "back" || field.start === null || !field.item) return;
        field.isPlain = true;
        field.host.setAttribute("data-typeset-plain", "");
      },
    });
  const travel = (name) =>
    push({ fields: [], isTravel: true, message: () => ({ typeset: name }), done() {}, refused() {} });
  /** Letters typed while the text goes back wait for it. */
  const isTravelling = () => busy?.isTravel || waiting.some((op) => op.isTravel);
  const typeMeanwhile = () => {
    if (!typedMeanwhile || !open || isTravelling()) return;
    const letters = typedMeanwhile;
    typedMeanwhile = "";
    document.execCommand("insertText", false, letters);
  };

  const apply = (change, now) => {
    if (change) {
      for (const [it, place] of places) places.set(it, moved(place, change));
      if (picked) picked.start = moved(picked.start, change);
      const all = new Set([...fields.values(), ...[busy, ...waiting].flatMap((op) => op?.fields ?? [])]);
      for (const field of [...all]) if (field.of) all.add(field.of);
      for (const field of all) {
        if (field.start !== null) field.start = moved(field.start, change);
        if (field.after !== null) field.after = moved(field.after, change);
      }
      log.push({ version: now, change });
      // Until the editor says what they are now.
      const shift = (it) => ({ ...it, start: moved(it.start, change), end: moved(it.end, change) });
      blocks = blocks.map((block) => ({ ...shift(block), fields: block.fields.map(shift) }));
    }
    version = now;
  };

  /** The text changed in the editor: fields that say something else follow. */
  const follow = (caret) => {
    for (const field of [...fields.values()]) {
      if (field.start === null || isBusyWith(field)) continue;
      const source = fieldAt(field.start)?.field;
      if (!source) {
        // It is another text now; the compiler shows it soon.
        const isOpen = field === open;
        if (isOpen) open = undefined;
        forget(field);
        if (isOpen) wanted = caret;
        hide(field.host, version);
        continue;
      }
      field.item = source.item;
      const [was, now] = [keysOf(read(field.el)), keysOf(source.runs)];
      if (was.join() === now.join()) continue;
      field.el.replaceChildren(...draw(source.runs, field.under));
      field.edited = version;
      if (field !== open) continue;
      // After what is another now.
      let end = 0;
      while (end < Math.min(was.length, now.length) && was.at(-1 - end) === now.at(-1 - end)) end += 1;
      setCaret(field, now.length - end);
      hint(field);
    }
    if (caret !== undefined && !open) wanted = caret;
  };
  /** Where the cursor goes as soon as there is something; null while that is
      not known. */
  let wanted;
  let typedMeanwhile = "";
  const goWanted = () => {
    if (isAway) wanted = undefined;
    if (typeof wanted !== "number" || open) return;
    const found = blocks.flatMap((block) => block.fields).findLast((field) => field.start <= wanted);
    const host = found && hostAt(found.start);
    if (!host || (log.length && !fields.has(host))) return;
    wanted = undefined;
    const field = wrap(host);
    enter(field, sizeOf(field));
    typeMeanwhile();
  };

  // ---- A new version of the page. ----

  let isComposing = false;
  const still = [];
  const isSpace = (node) => node?.nodeType === Node.TEXT_NODE && !node.data.trim();
  /** Puts `host` before `before`. If only space is between them the space
      moves: an element that moves loses the cursor. */
  const place = (host, parent, before) => {
    const between = [];
    let it = host.nextSibling;
    while (it && it !== before && (isSpace(it) || extras.has(it))) {
      if (isSpace(it)) between.push(it);
      it = it.nextSibling;
    }
    if (it === before) for (const space of between) parent.insertBefore(space, host);
    else if (isSpace(before) && host.nextSibling !== before) place(host, parent, before.nextSibling);
    else if (it !== before) parent.insertBefore(host, before);
  };

  Object.assign(typesetDraft, {
    writer: {
      isOn: () => isOn,
      isExtra: (node) => extras.has(node),
      isGone: (node) => gone.get(node) <= shown,
      hasGone: (root) => [...gone].some(([node, since]) => since <= shown && root.contains(node)),
      /** While a phone's keyboard makes a word, the page waits. */
      isStill: () => (isComposing && fields.size > 1 ? new Promise((done) => still.push(done)) : undefined),
      reload() {
        mustReload = true;
      },
      before(now) {
        shown = now;
        log = log.filter((it) => it.version > now);
      },
      become(old, was, next) {
        const field = fields.get(old);
        if (!field || field.el.parentNode !== old) return false;
        const now = [...old.childNodes].filter((node) => !extras.has(node));
        const at = now.indexOf(field.el);
        const [from, to] = [[...was.childNodes], [...next.childNodes]];
        const [a, b] = [wordsIn(from), wordsIn(to)];
        typesetDraft.becomeList(old, now.slice(0, at), from.slice(0, a[0]), to.slice(0, b[0]), field.el);
        typesetDraft.becomeList(old, now.slice(at + 1), from.slice(a[1]), to.slice(b[1]), null);
        field.under = to.slice(b[0], b[1]).map(imported);
        return true;
      },
      /** The compiler shows something that is already here. */
      adopt(parent, node, before) {
        if (!isElement(node)) return undefined;
        for (const field of fields.values()) {
          const { host } = field;
          if (!extras.has(host) || host.parentNode !== parent || field.start === null) continue;
          if (host.nodeName !== node.nodeName) continue;
          const nodes = [...node.childNodes];
          const source = fieldAt(field.start);
          if (!node.hasAttribute(PLACE) || !source || !isOwn(placeOf(node), source)) continue;
          keepCaret(field, () => place(host, parent, before));
          for (const { name, value } of node.attributes) host.setAttribute(name, value);
          const [from, to] = wordsIn(nodes);
          host.prepend(...nodes.slice(0, from).map(imported));
          host.append(...nodes.slice(to).map(imported));
          field.under = nodes.slice(from, to).map(imported);
          extras.delete(host);
          return host;
        }
        return undefined;
      },
      after() {
        for (const [node, at] of gone) if (!node.isConnected || at <= shown) gone.delete(node);
        locate();
        for (const field of [...fields.values()]) dock(field);
        for (const field of [...fields.values()]) unwrap(field);
        link();
        goWanted();
        markPicked();
        if (again && !isRough()) {
          const { x, y } = again;
          again = undefined;
          press = undefined;
          clickAt(document.elementFromPoint(x, y), x, y);
        }
        sayLooks();
      },
      hear,
    },
  });

  /** A field whose element is no longer the one of its text moves there. */
  const dock = (field) => {
    if (field.start === null) {
      // It is nowhere in the text: it stays where it was.
      if (!field.host.isConnected) {
        const near = field.of && !field.of.isDead ? field.of.host : hostAt(fieldNear(field.after));
        if (near?.isConnected) keepCaret(field, () => near.after(field.host));
        else (document.querySelector("article") ?? document.body).append(field.host);
      }
      return;
    }
    const isLate = field.edited > shown;
    const others = [...hosts].filter(([host, it]) => it.field.start === field.start && host !== field.host);
    let target = others[0]?.[0];
    if (!target && !field.host.isConnected) {
      target = [...places].find(([it, place]) => it.isConnected && place === field.start && /^(P|LI|H[1-6]|DT|DD)$/.test(it.nodeName))?.[0];
    }
    if (field.host.isConnected && hosts.has(field.host) && !extras.has(field.host)) return;
    if (!target) {
      if (field.host.isConnected || !isLate) return;
      const near = hostAt(fieldNear(blockBefore(field.start)));
      extras.add(field.host);
      keepCaret(field, () => (near ? near.after(field.host) : document.body.append(field.host)));
      return;
    }
    if (fields.has(target)) return;
    const old = field.host;
    const nodes = [...target.childNodes].filter((node) => !extras.has(node));
    const [from, to] = wordsIn(nodes);
    keepCaret(field, () => {
      field.under = nodes.slice(from, to);
      field.el.dataset.typesetField = from ? "inline" : "";
      target.insertBefore(field.el, nodes[from] ?? null);
      for (const node of field.under) node.remove();
    });
    fields.delete(old);
    field.host = target;
    fields.set(target, field);
    if (extras.delete(old)) old.remove();
  };
  const fieldNear = (start) => blocks.find((block) => block.start === start)?.fields.at(-1)?.start;
  const keepCaret = (field, move) => {
    const at = field === open ? caretIn(field) : undefined;
    move();
    if (field !== open || (document.activeElement === field.el && caretIn(field) === at)) return;
    // Not while somebody writes in one of the editor's own fields.
    if (document.hasFocus()) field.el.focus({ preventScroll: true });
    setCaret(field, at ?? sizeOf(field));
  };

  // ---- From the editor. ----

  function hear(data) {
    if (data.typeset === "write") {
      ({ version, blocks, blocksOf, words } = data);
      shown = data.shown;
      log = data.log.map((it) => ({ ...it }));
      isOn = true;
      document.documentElement.setAttribute("data-typeset-writing", "");
      locate();
      if (typeof data.caret === "number") {
        wanted = data.caret;
        log.length || goWanted();
      }
      next();
    }
    if (data.typeset === "written" && data.n === busy?.n) {
      const op = busy;
      apply(data.change, data.version);
      ({ blocks, version: blocksOf } = data);
      busy = undefined;
      if (data.change) op.done(data.change);
      else if (data.refused === "later") waiting.unshift(op);
      else if (data.refused) op.refused(data.refused);
      link();
      if (data.caret !== undefined) follow(data.caret);
      typeMeanwhile();
      next();
      for (const field of [...fields.values()]) unwrap(field);
      sayLooks();
    }
    if (data.typeset === "changed") {
      apply(data.change, data.version);
      if (!data.blocks) return;
      ({ blocks, version: blocksOf } = data);
      link();
      follow(data.caret);
      sayLooks();
    }
    if (data.typeset === "read") {
      isRead = true;
      ({ blocks } = data);
      locate();
      for (const it of document.querySelectorAll("[data-typeset-changed]")) it.removeAttribute("data-typeset-changed");
      for (const block of blocks) {
        if (data.marks.includes(block.start)) for (const it of outerOf(block)) it.setAttribute("data-typeset-changed", "");
      }
    }
    if (data.typeset === "show") showBlock(data.start);
    if (data.typeset === "away") isAway = true;
    if (data.typeset === "do" && isOn) {
      isAway = false;
      act(data.name, data.value);
    }
    if (data.typeset === "flush") {
      flushes.push(data.n);
      next();
    }
  }

  // ---- Keys. ----

  const range = () => (selection().rangeCount ? selection().getRangeAt(0) : undefined);
  const isAtStart = (field) => selection().isCollapsed && caretIn(field) === 0;
  const isAtEnd = (field) => selection().isCollapsed && caretIn(field) === sizeOf(field);
  const cutTail = (field) => {
    const it = range();
    if (!it.collapsed) it.deleteContents();
    const tail = document.createRange();
    tail.setStart(it.startContainer, it.startOffset);
    tail.setEnd(field.el, field.el.childNodes.length);
    return tail.extractContents();
  };
  const typed = (field) => {
    hint(field);
    write(field);
  };

  /** The element the next paragraph or item stands after. */
  const beside = (field) => {
    if (!field.item) return field.host;
    return field.host.closest("li") ?? field.host;
  };
  const blockOf = (field) => (field.start === null ? field.after : (fieldAt(field.start)?.block.start ?? null));

  const split = (field) => {
    if (field.start === null && !isBusyWith(field) && isEmpty(read(field.el))) {
      // An empty paragraph at the end of a quotation or a box goes out of it,
      // as soon as the one before it is written.
      push({
        fields: [],
        message() {
          const block = field.of?.start == null ? undefined : fieldAt(field.of.start)?.block;
          if (!block || !(block.kind === "quote" || block.kind === "box" || block.align)) return;
          Object.assign(field, { of: undefined, after: block.start, kind: "text" });
          const outer = outerOf(block).at(-1) ?? field.host.parentElement?.closest("blockquote, div");
          if (outer?.contains(field.host)) keepCaret(field, () => outer.after(field.host));
        },
        done() {},
        refused() {},
      });
      return;
    }
    const tail = cutTail(field);
    // No line starts with a space.
    const [first] = leaves([...tail.childNodes]);
    if (first && !first.isAtom && !first.node.parentElement?.closest("code")) {
      first.node.data = first.node.data.trimStart();
    }
    const [isHeadEmpty, isTailEmpty] = [isEmpty(read(field.el)), isEmpty(read(tail))];
    const isItem = field.item !== undefined || field.isItem;
    if (isItem && isHeadEmpty && isTailEmpty) {
      if (field.start !== null || isBusyWith(field)) shift(field, "back");
      return;
    }
    if (isHeadEmpty && !isItem) {
      // An empty paragraph before this one.
      field.el.append(tail);
      const above = field.host.previousElementSibling;
      if (!extras.has(above)) {
        const made = add("p", (host) => field.host.before(host));
        made.after = field.start === null ? field.after : blockBefore(field.start);
        made.kind = "text";
        keep(made);
      }
      setCaret(field, 0);
      return;
    }
    const near = beside(field);
    const made = add(isItem ? "li" : "p", (host) => near.after(host), [...tail.childNodes]);
    made.of = field;
    made.after = blockOf(field);
    made.isItem = isItem;
    if (!isTailEmpty || isItem) write(field, [made]);
    enter(made, 0);
  };
  /** An empty one that is not open stays until something else is done. */
  let kept;
  const keep = (field) => {
    const before = kept;
    kept = field;
    if (before && before !== open) unwrap(before);
    hint(field);
  };

  const join = (field, second) => {
    const nodes = [...second.el.childNodes];
    const at = sizeOf(field);
    field.el.append(...nodes);
    const isNew = second.start === null;
    const { host } = second;
    if (open === second) open = undefined;
    forget(second);
    if (!isNew || extras.has(host)) hide(host);
    enter(field, at);
    write(field, [], isNew ? undefined : second);
  };
  const back = (field) => {
    if (field.start === null) {
      if (!isEmpty(read(field.el))) return;
      const order = inOrder();
      const before = order[order.indexOf(field.host) - 1];
      open = undefined;
      forget(field);
      hide(field.host);
      if (before) enterHost(before, Infinity);
      return;
    }
    const { block } = fieldAt(field.start) ?? {};
    if (isTable(block)) return;
    const i = block?.fields.findIndex((it) => it.start === field.start);
    const isIn = block?.kind === "quote" || block?.kind === "box" || block?.align;
    if (field.item || block?.kind === "heading" || (isIn && i === 0)) return shift(field, "back");
    const last = blocks[blocks.indexOf(block) - 1];
    const before = i > 0 ? block.fields[i - 1] : last?.fields.at(-1);
    if (i === 0 && last && !last.fields.length) return pick(last.start);
    const host = before && hostAt(before.start);
    const above = field.host.previousElementSibling;
    if (extras.has(above) && fields.get(above)?.start === null) {
      forget(fields.get(above));
      hide(above);
    } else if (host && i === 0 && isTable(last)) enterHost(host, Infinity);
    else if (host) join(wrap(host), field);
  };
  const joinNext = (field) => {
    if (field.start === null) return;
    const order = inOrder();
    const host = order[order.indexOf(field.host) + 1];
    if (!host) return;
    // Nothing but these two may be there.
    const { block } = fieldAt(field.start) ?? {};
    const other = hosts.get(host);
    if (!other) return hide(host);
    if (isTable(block) || isTable(other.block)) return;
    if (other.block !== block && blocks.indexOf(other.block) !== blocks.indexOf(block) + 1) return;
    join(field, wrap(host));
  };

  const inOrder = () =>
    [...new Set([...hosts.keys(), ...[...fields.values()].map((it) => it.host)])]
      .filter((it) => it.isConnected && !gone.has(it))
      .sort((a, b) => (isBefore(a, b) ? -1 : 1));
  const enterHost = (host, spot) => {
    const field = fields.get(host) ?? wrap(host);
    enter(field, spot === Infinity ? sizeOf(field) : spot);
  };
  /** The lines of a field: where the cursor's one is, the first and the last. */
  const linesOf = (field) => {
    const all = document.createRange();
    all.selectNodeContents(field.el);
    const rects = [...all.getClientRects()].filter((it) => it.height);
    const box = field.el.getBoundingClientRect();
    const own = [...(range()?.getClientRects() ?? [])][0] ?? rects[0] ?? box;
    return {
      own,
      top: Math.min(...rects.map((it) => it.top), box.bottom),
      bottom: Math.max(...rects.map((it) => it.bottom), box.top),
    };
  };
  const step = (field, key, isLine) => {
    const order = inOrder();
    const isBack = key === "ArrowUp" || key === "ArrowLeft";
    const host = order[order.indexOf(field.host) + (isBack ? -1 : 1)];
    if (!host) return false;
    if (!isLine) {
      if (!(isBack ? isAtStart(field) : isAtEnd(field))) return false;
      enterHost(host, isBack ? Infinity : 0);
      return true;
    }
    const { own, top, bottom } = linesOf(field);
    if (isBack ? own.top - top > own.height * 0.6 : bottom - own.bottom > own.height * 0.6) return false;
    const { left } = own;
    const target = fields.get(host) ?? wrap(host);
    enter(target, isBack ? sizeOf(target) : 0);
    const there = linesOf(target);
    const y = isBack ? there.bottom - own.height / 2 : there.top + own.height / 2;
    enter(target, { x: left, y, isStart: !isBack });
    target.el.scrollIntoView({ block: "nearest" });
    return true;
  };

  const hostOf = (node) => {
    let up = node;
    while (up && !hosts.has(up)) up = up.parentNode;
    return up;
  };
  const offsetIn = (host, node, offset) => {
    const field = fields.get(host);
    if (field) return offsetOf(leaves([...field.el.childNodes]), node, offset);
    const nodes = [...host.childNodes];
    const under = nodes.slice(...wordsIn(nodes));
    const atoms = atomsUnder(hosts.get(host).field.runs, under);
    return offsetOf(leaves(under, new Set(atoms.filter(Boolean))), node, offset);
  };
  /** Deletes what is selected across several texts. Returns whether it did. */
  const cross = () => {
    const it = range();
    if (!it || it.collapsed) return false;
    const [a, b] = [hostOf(it.startContainer), hostOf(it.endContainer)];
    if (!a || !b || (a === b && fields.get(a) === open && open)) return false;
    if (a !== b && (isTable(hosts.get(a).block) || isTable(hosts.get(b).block))) {
      // Cells stay: only what is in them goes.
      if (hosts.get(a).block !== hosts.get(b).block) return false;
      const spots = spotsNow();
      const first = spots.map(({ host, from, to }) => {
        const field = wrap(host);
        show(field, unitsOf(field).toSpliced(from, to - from));
        write(field);
        return field;
      })[0];
      enter(first, spots[0].from);
      return true;
    }
    const from = offsetIn(a, it.startContainer, it.startOffset);
    const to = offsetIn(b, it.endContainer, it.endOffset);
    leave();
    const [first, second] = [wrap(a), wrap(b)];
    const cut = document.createRange();
    if (a === b) {
      const list = leaves([...first.el.childNodes]);
      cut.setStart(...spotAt(list, from, first.el));
      cut.setEnd(...spotAt(list, to, first.el));
      cut.deleteContents();
      enter(first, from);
      typed(first);
      return true;
    }
    cut.setStart(...spotAt(leaves([...first.el.childNodes]), from, first.el));
    cut.setEnd(first.el, first.el.childNodes.length);
    cut.deleteContents();
    cut.setStart(second.el, 0);
    cut.setEnd(...spotAt(leaves([...second.el.childNodes]), to, second.el));
    cut.deleteContents();
    for (const node of document.querySelectorAll(`[${LINE}]`)) {
      const isBetween = isBefore(a, node) && isBefore(node, b) && !node.contains(b) && !a.contains(node);
      if (isBetween && !node.closest("[data-typeset-gone]")) {
        const inner = fields.get(node);
        if (inner) forget(inner);
        hide(node);
      }
    }
    join(first, second);
    return true;
  };

  addEventListener(
    "keydown",
    (event) => {
      if (!isOn || event.isComposing) return;
      const { key, shiftKey, altKey } = event;
      const isCommand = event.ctrlKey || event.metaKey;
      const letter = key.toLowerCase();
      // The site's own shortcuts, such as Ctrl K for its search, stay out.
      if (open) event.stopImmediatePropagation();
      const stop = () => {
        event.preventDefault();
        event.stopImmediatePropagation();
      };
      if (isCommand && !altKey) {
        if (letter === "z" || letter === "y") {
          stop();
          travel(letter === "y" || shiftKey ? "redo" : "undo");
        } else if (/^[biuk]$/.test(letter) && !shiftKey) {
          stop();
          if (letter === "k") tell({ typeset: "ask", name: "link" });
          else act({ b: "strong", i: "emph", u: "underline" }[letter]);
        } else if (letter === "s") {
          stop();
          push({ fields: [], message: () => void tell({ typeset: "save" }), done() {}, refused() {} });
        }
        return;
      }
      if (isTravelling() && key.length === 1) {
        stop();
        typedMeanwhile += key;
        return;
      }
      if (key === "Escape") {
        wanted = undefined;
        leave();
        unpick();
        selection().removeAllRanges();
        return stop();
      }
      const isIn = open?.el.contains(selection().focusNode);
      if (picked && !open) {
        if (key === "Backspace" || key === "Delete") act("remove");
        else if (key === "Enter") act("start", "text");
        else if (key === "ArrowUp" || key === "ArrowDown") {
          const at = blocks.findIndex((block) => block.start === picked.start);
          const isUp = key === "ArrowUp";
          const other = isUp ? blocks.slice(0, at).findLast((it) => it.fields.length) : blocks.slice(at + 1).find((it) => it.fields.length);
          const host = other && hostAt(other.fields.at(isUp ? -1 : 0).start);
          if (host) enterHost(host, isUp ? Infinity : 0);
        } else return;
        return stop();
      }
      if (!isIn) {
        if (wanted !== undefined && key.length === 1) {
          stop();
          typedMeanwhile += key;
        } else if ((key.length === 1 || /^(Backspace|Delete|Enter)$/.test(key)) && cross()) {
          if (key.length > 1) stop();
          if (key === "Enter") split(open);
        }
        return;
      }
      const field = open;
      const { block, field: source } = (field.start !== null && fieldAt(field.start)) || {};
      if (key === "Tab" && isTable(block)) {
        stop();
        const cell = block.fields[block.fields.indexOf(source) + (shiftKey ? -1 : 1)];
        const host = cell && hostAt(cell.start);
        if (host) enterHost(host, Infinity);
        else if (!shiftKey && block.kind === "table") act("cells", "row-after");
      } else if (key === "Tab" && field.item) {
        stop();
        if (!shiftKey) shift(field, "indent");
        else if (field.item.depth) shift(field, "back");
      } else if (key === "Backspace" && isAtStart(field)) {
        stop();
        back(field);
      } else if (key === "Delete" && isAtEnd(field)) {
        stop();
        joinNext(field);
      } else if (/^Arrow/.test(key) && !shiftKey && !altKey) {
        if (step(field, key, key === "ArrowUp" || key === "ArrowDown")) stop();
      }
    },
    true,
  );

  addEventListener(
    "beforeinput",
    (event) => {
      if (!isOn || !open?.el.contains(event.target)) return;
      const field = open;
      const { inputType } = event;
      const stop = () => event.preventDefault();
      // What a term means is one text, and so is a cell.
      const isWhole = /^D[TD]$/.test(field.host.nodeName) || isTable(hosts.get(field.host)?.block);
      if (inputType === "insertText" && event.data === "/" && field.start === null && !field.el.textContent) {
        stop();
        tell({ typeset: "ask", name: "add" });
        return;
      }
      if (inputType === "insertParagraph" && !isWhole) {
        stop();
        split(field);
      } else if (inputType === "insertLineBreak" || inputType === "insertParagraph") {
        stop();
        const it = range();
        it.deleteContents();
        const line = element("br");
        it.insertNode(line);
        // The last one shows no new line.
        const last = leaves([...field.el.childNodes]).findLast((leaf) => leaf.size);
        if (last.node === line) line.after(element("br"));
        it.setStartAfter(line);
        it.collapse(true);
        typed(field);
      } else if (inputType === "historyUndo" || inputType === "historyRedo") {
        stop();
        travel(inputType === "historyUndo" ? "undo" : "redo");
      } else if (/^insertFrom(Drop|Paste)/.test(inputType)) stop();
      else if (/^delete.*Backward$/.test(inputType) && isAtStart(field)) {
        stop();
        back(field);
      } else if (/^delete.*Forward$/.test(inputType) && isAtEnd(field)) {
        stop();
        joinNext(field);
      }
    },
    true,
  );
  addEventListener("input", (event) => {
    if (isOn && open?.el.contains(event.target)) typed(open);
  });
  addEventListener("compositionstart", () => (isComposing = true));
  addEventListener("compositionend", () => {
    isComposing = false;
    if (open) typed(open);
    for (const done of still.splice(0)) done();
  });

  // ---- The pointer. ----

  let press;
  /** A button of the mouse is down: what is selected still changes. */
  let isDown = false;
  for (const name of ["pointerup", "pointercancel"]) {
    addEventListener(name, () => {
      isDown = false;
      sayLooks();
    });
  }
  addEventListener(
    "pointerdown",
    (event) => {
      isDown = true;
      press = isOn && event.button === 0 && open?.el.contains(event.target) ? { x: event.clientX, y: event.clientY } : undefined;
    },
    true,
  );
  // Dragged out of its text, a selection goes on over the page.
  addEventListener("pointermove", (event) => {
    if (!press || !(event.buttons & 1) || event.pointerType === "touch") return;
    const at = spotFrom(event.clientX, event.clientY);
    if (!at) return;
    if (press.anchor) return selection().setBaseAndExtent(...press.anchor, ...at);
    if (!open || open.el.contains(at[0]) || !document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-typeset-can]")) return;
    const { host } = open;
    const start = spotFrom(press.x, press.y);
    if (!start) return;
    const offset = offsetOf(leaves([...open.el.childNodes]), ...start);
    leave();
    const nodes = fields.has(host) ? [...fields.get(host).el.childNodes] : [...host.childNodes].slice(...wordsIn([...host.childNodes]));
    press.anchor = spotAt(leaves(nodes), offset, host);
  });

  addEventListener(
    "click",
    (event) => {
      if (!isOn || event.button !== 0) return;
      const wasDragged = !selection().isCollapsed && !open?.el.contains(selection().anchorNode);
      press = undefined;
      if (wasDragged) return;
      if (isRough() && !open?.el.contains(event.target)) again = { x: event.clientX, y: event.clientY };
      else clickAt(event.target, event.clientX, event.clientY);
    },
    true,
  );
  /** After a part changed its place or kind, clicks wait for the page that
      shows it. */
  let rough = { version: -1, at: 0 };
  let again;
  const isRough = () => rough.version > shown && performance.now() - rough.at < 3000;
  const clickAt = (target, x, y) => {
    const atom = () => document.elementFromPoint(x, y)?.closest("[data-typeset-atom]");
    if (open?.el.contains(target)) return atom() && pickAtom(atom());
    let host = target;
    while (host && !hosts.has(host) && !(extras.has(host) && fields.has(host))) host = host.parentNode;
    if (host) {
      enterHost(host, { x, y });
      if (open?.el.contains(atom())) pickAtom(atom());
      return;
    }
    leave();
    unpick();
    // A picture, a formula: it is chosen as a whole.
    for (let up = target; up; up = up.parentElement) {
      const at = places.get(up);
      const block = at === undefined ? undefined : blocks.find((it) => at >= it.start && at < it.end);
      if (block && !block.fields.length && block.kind !== "rule") return pick(block.start);
    }
    if (!target?.closest("a, button, input, select, textarea, summary")) startBelow(y);
  };
  const pickAtom = (atom) => {
    const { parentNode } = atom;
    const at = [...parentNode.childNodes].indexOf(atom);
    selection().setBaseAndExtent(parentNode, at, parentNode, at + 1);
  };
  // Links are words here.
  addEventListener("click", (event) => (isOn || isRead) && event.target.closest?.("a") && event.preventDefault(), true);
  addEventListener("keydown", (event) => isRead && event.key === "Escape" && tell({ typeset: "leave" }));
  addEventListener("dragstart", (event) => isOn && event.preventDefault(), true);

  const room = () => document.querySelector("article") ?? document.querySelector("main") ?? document.body;
  /** A new paragraph below everything, if `y` is there; in a page without a
      text, anywhere. */
  const startBelow = (y) => {
    const shown = [...places].filter(([it]) => it.isConnected && !gone.has(it) && it.matches(`[${LINE}]`));
    let last = shown.sort((a, b) => a[1] - b[1]).at(-1)?.[0];
    for (let up = last; up; up = up.parentElement?.closest(`[${LINE}]`)) last = up;
    if (last && y < last.getBoundingClientRect().bottom) return;
    const made = add("p", (host) => (last ? last.after(host) : room().append(host)));
    made.after = blocks.at(-1)?.start ?? null;
    made.kind = "text";
    enter(made, 0);
  };

  // Tab from the editor leads to the text, not to the site's links: they are
  // words here. Esc and then Tab goes on from there.
  let isOutside = true;
  addEventListener("blur", (event) => event.target === window && (isOutside = true));
  addEventListener("pointerdown", () => (isOutside = false), true);
  addEventListener("focusin", (event) => {
    const isFirst = isOutside;
    isOutside = false;
    if (!isFirst || !isOn || open?.el.contains(event.target)) return;
    const host = open?.host ?? inOrder()[0];
    if (host) enterHost(host, 0);
    else startBelow(Infinity);
  });

  // ---- What the buttons do. ----

  /** A part without a text of its own that is chosen. */
  let picked;
  const pick = (start) => {
    leave();
    selection().removeAllRanges();
    picked = { start, el: undefined };
    markPicked();
    sayLooks();
  };
  const unpick = () => {
    picked?.el?.removeAttribute("data-typeset-picked");
    picked = undefined;
  };
  const markPicked = () => {
    if (!picked) return;
    const block = blocks.find((it) => it.start === picked.start);
    if (!block) return unpick();
    const [el] = outerOf(block);
    if (el === picked.el && el?.hasAttribute("data-typeset-picked")) return;
    picked.el?.removeAttribute("data-typeset-picked");
    picked.el = el;
    el?.setAttribute("data-typeset-picked", "");
  };

  /** Each letter and atom of a field with its looks, one for each offset. */
  const unitsOf = (field) =>
    leaves([...field.el.childNodes]).flatMap(({ node, isAtom }) => {
      if (node.nodeName === "BR") return [{ atom: BREAK, marks: {} }];
      const marks = {};
      let quote;
      for (let up = node.parentNode; up !== field.el; up = up.parentNode) {
        quote ??= up.dataset.typesetQuote;
        for (const [name, value] of Object.entries(looksOf(up))) {
          if (!(name in marks) || name === "link") marks[name] = value;
        }
      }
      if (isAtom) return [{ atom: node.dataset.typesetAtom, el: node.firstChild, marks }];
      return node.data.split("").map((c) => (quote?.slice(1) === c ? { c: quote[0], shown: c, marks } : { c, marks }));
    });
  const unitsFrom = (runs) =>
    runs.flatMap(({ text = "", atom, marks = {} }) => (atom ? [{ atom, marks }] : text.split("").map((c) => ({ c, marks }))));
  /** `units` are what is in the field now. */
  const show = (field, units) => {
    const [runs, atoms, quotes] = [[], [], []];
    for (const { c, shown: seen, atom, el, marks } of units) {
      const last = runs.at(-1);
      if (atom) atoms[runs.push({ atom, marks }) - 1] = el;
      else if (last?.text && looksAsText(last.marks) === looksAsText(marks)) last.text += c;
      else runs.push({ text: c, marks });
      if (!atom && QUOTES.test(c) && !marks.code) quotes.push(seen ?? c);
    }
    field.el.replaceChildren(...draw(runs, [], atoms, quotes));
  };

  /** What is selected: a range of each text it goes through. */
  const spotsNow = () => {
    const it = range();
    if (!it) return [];
    if (open?.el.contains(it.startContainer) && open.el.contains(it.endContainer)) {
      const list = leaves([...open.el.childNodes]);
      return [{ host: open.host, from: offsetOf(list, it.startContainer, it.startOffset), to: offsetOf(list, it.endContainer, it.endOffset) }];
    }
    if (it.collapsed) return [];
    const inside = inOrder().filter((host) => hosts.has(host) && it.intersectsNode(host));
    const [a, b] = [hostOf(it.startContainer), hostOf(it.endContainer)];
    return inside
      .map((host) => ({
        host,
        from: host === a ? offsetIn(host, it.startContainer, it.startOffset) : 0,
        to: host === b ? offsetIn(host, it.endContainer, it.endOffset) : unitsIn(host).length,
      }))
      .filter(({ from, to }) => from < to);
  };
  const unitsIn = (host) => {
    const field = fields.get(host);
    return field ? unitsOf(field) : unitsFrom(hosts.get(host)?.field.runs ?? []);
  };
  const isLetter = ({ c, atom }) => (atom ? atom !== BREAK : c.trim() && c !== "\u200b");

  /** The looks that all that is selected has; those of the next letter if
      nothing is. */
  const looksNow = (spots) => {
    if (spots.length === 1 && spots[0].from === spots[0].to) {
      const units = unitsIn(spots[0].host);
      return (units[spots[0].from - 1] ?? units[0])?.marks ?? {};
    }
    const units = spots.flatMap(({ host, from, to }) => unitsIn(host).slice(from, to)).filter(isLetter);
    const common = { ...units[0]?.marks };
    for (const { marks } of units) for (const name in common) if (marks[name] !== common[name]) delete common[name];
    return common;
  };

  const boxOf = ({ left, top, right, bottom }) => ({ left, top, right, bottom });
  let saidLooks = "";
  let willSay = false;
  /** Tells the editor what is selected, if that is something else now. */
  const sayLooks = () => {
    if (willSay || !isOn) return;
    willSay = true;
    requestAnimationFrame(() => {
      willSay = false;
      const looks = lookAt();
      const text = JSON.stringify([looks, blocksOf]);
      if (text === saidLooks) return;
      saidLooks = text;
      tell({ typeset: "looks", looks, version: blocksOf });
    });
  };
  const lookAt = () => {
    if (picked) {
      const block = blocks.find((it) => it.start === picked.start);
      if (!block) return null;
      const { kind, name, start, end, align } = block;
      const box = picked.el ? boxOf(picked.el.getBoundingClientRect()) : undefined;
      return { kind, name, start, end, align, marks: {}, isPicked: true, box, part: box };
    }
    const spots = spotsNow();
    if (!spots.length) return null;
    const [{ host, from, to }] = spots;
    const field = fields.get(host);
    const source = hosts.get(host) ?? (field?.start == null ? undefined : fieldAt(field.start));
    const { kind = "text", name, start, end, level, align, fill, lines, numbering } = source?.block ?? {};
    const isRange = spots.length > 1 || from < to;
    const units = unitsIn(host).slice(from, to);
    const box = isRange ? range().getBoundingClientRect() : (field?.el ?? host).getBoundingClientRect();
    const part = source && !isRange ? outerOf(source.block)[0] : undefined;
    const made = field?.start == null ? field?.kind : undefined;
    return {
      kind: made?.heading ? "heading" : made?.item ? "list" : made?.box ? "box" : made === "quote" ? "quote" : kind,
      name, start, end, align, fill, lines, numbering,
      level: made?.heading ?? level,
      item: source?.field.item ?? made?.item,
      cell: source?.field.cell,
      span: source?.field.span,
      isNew: !source,
      isBlank: !source && isEmpty(read(field.el)),
      marks: looksNow(spots),
      isRange,
      isHeld: isDown,
      atom: spots.length === 1 && units.length === 1 && units[0].atom !== BREAK ? units[0].atom : undefined,
      box: boxOf(box),
      part: boxOf((part ?? host).getBoundingClientRect()),
    };
  };
  document.addEventListener("selectionchange", () => {
    if (!isOn) return;
    if (!isComposing) for (const field of [...fields.values()]) if (field.start !== null) unwrap(field);
    sayLooks();
  });
  addEventListener("scroll", sayLooks, { capture: true, passive: true });
  addEventListener("resize", sayLooks);

  const without = (marks, ...names) => Object.fromEntries(Object.entries(marks).filter(([name]) => !names.includes(name)));
  const dress = (marks, name, value) => {
    if (name === "clear") return {};
    const rest = without(marks, name, ...(name === "super" ? ["sub"] : name === "sub" ? ["super"] : []));
    return value === null ? rest : { ...rest, [name]: value };
  };
  const select = (first, from, last, to) => {
    if (document.activeElement !== first.el && first === open) first.el.focus({ preventScroll: true });
    const [a, b] = [spotAt(leaves([...first.el.childNodes]), from, first.el), spotAt(leaves([...last.el.childNodes]), to, last.el)];
    selection().setBaseAndExtent(...a, ...b);
  };
  /** Gives what is selected a look, or takes it if `value` is null; without a
      `value` it is the other of the two. */
  const format = (name, value) => {
    const spots = spotsNow();
    if (!spots.length) return;
    const all = spots.map(({ host, from, to }) => {
      const field = fields.get(host) ?? wrap(host);
      const units = unitsOf(field);
      const isGone = ({ c }) => c === "\u200b";
      const less = (end) => end - units.slice(0, end).filter(isGone).length;
      const before = units[from - 1]?.marks ?? units[from]?.marks ?? {};
      return { field, units: units.filter((it) => !isGone(it)), from: less(from), to: less(to), before };
    });
    const [first] = all;
    const isCursor = all.length === 1 && first.from === first.to;
    const marks = looksNow(spots);
    const now = value !== undefined ? value : isLook(marks, name) ? null : name === "highlight" ? "" : true;
    if (isCursor && (name === "link" || name === "upper" || name === "lower")) {
      const { units } = first;
      if (name !== "link") {
        const isWord = (unit) => unit?.c && /[\p{L}\p{N}'’]/u.test(unit.c);
        while (isWord(units[first.from - 1])) first.from -= 1;
        while (isWord(units[first.to])) first.to += 1;
      } else if (first.before.link) {
        // The whole link the cursor is in.
        const isIt = (unit) => unit?.marks.link === first.before.link;
        while (isIt(units[first.from - 1])) first.from -= 1;
        while (isIt(units[first.to])) first.to += 1;
      } else if (now) {
        const letters = String(now.text ?? now.to).split("").map((c) => ({ c, marks: { ...first.before, link: now.to } }));
        units.splice(first.from, 0, ...letters);
        show(first.field, units);
        write(first.field, [], undefined, true);
        return select(first.field, first.from + letters.length, first.field, first.from + letters.length);
      }
      if (first.from === first.to) return;
    } else if (isCursor) {
      // It waits for the next letter.
      first.units.splice(first.from, 0, { c: "\u200b", marks: dress(first.before, name, now) });
      show(first.field, first.units);
      select(first.field, first.from + 1, first.field, first.from + 1);
      return sayLooks();
    }
    const lang = document.documentElement.lang || undefined;
    for (const it of all) {
      const chosen = it.units.slice(it.from, it.to).flatMap((unit) => {
        if (unit.atom === BREAK || (unit.atom && name === "code")) return [unit];
        if (name === "upper" || name === "lower") {
          if (unit.atom) return [unit];
          const c = name === "upper" ? unit.c.toLocaleUpperCase(lang) : unit.c.toLocaleLowerCase(lang);
          return c.split("").map((c) => ({ ...unit, c }));
        }
        return [{ ...unit, marks: dress(unit.marks, name, name === "link" && now ? now.to : now) }];
      });
      it.units.splice(it.from, it.to - it.from, ...chosen);
      it.to = it.from + chosen.length;
      show(it.field, it.units);
      write(it.field, [], undefined, true);
    }
    const last = all.at(-1);
    select(first.field, isCursor ? last.to : first.from, last.field, last.to);
  };
  /** Puts Typst among the words, or in the place of what is selected. */
  const putAtom = (atom) => {
    const field = open;
    const [spot] = spotsNow();
    if (!field || !spot) return;
    const units = unitsOf(field);
    const marks = without(units[spot.from - 1]?.marks ?? {}, "code");
    units.splice(spot.from, spot.to - spot.from, ...(atom ? [{ atom, marks }] : []));
    show(field, units);
    select(field, spot.from + (atom ? 1 : 0), field, spot.from + (atom ? 1 : 0));
    write(field, [], undefined, true);
  };

  /** A new empty text looks like what it becomes. */
  const become = (field, kind) => {
    const name = kind.heading ? `h${kind.heading + 1}` : kind.item ? "li" : kind.box ? "div" : kind === "quote" ? "blockquote" : "p";
    const host = element(name);
    if (kind.item?.ordered) host.style.listStyleType = "decimal";
    if (kind.box) Object.assign(host.style, { background: `${kind.box}33`, padding: "1em", borderRadius: "6pt" });
    fields.delete(field.host);
    extras.delete(field.host);
    field.host.replaceWith(host);
    host.append(field.el);
    extras.add(host);
    Object.assign(field, { host, kind, isItem: Boolean(kind.item) });
    if (field.of && kind !== "next") {
      const block = field.of.start === null ? undefined : fieldAt(field.of.start)?.block;
      if (block) Object.assign(field, { of: undefined, after: block.start });
    }
    fields.set(host, field);
    enter(field, 0);
  };
  const isFresh = (field) => field && field.start === null && !isBusyWith(field) && isEmpty(read(field.el));
  /** A new text of this kind after what is chosen. */
  const start = (kind) => {
    if (isFresh(open)) return become(open, kind);
    const from = open;
    const block = picked ? blocks.find((it) => it.start === picked.start) : from ? (from.start === null ? undefined : fieldAt(from.start)?.block) : blocks.at(-1);
    const near = (block && outerOf(block).at(-1)) ?? from?.host;
    const made = add("p", (host) => (near ? near.after(host) : room().append(host)));
    if (block || !from) made.after = block?.start ?? null;
    else made.of = from;
    become(made, kind);
  };

  /** The block that is chosen, at the time it is asked. */
  const target = () => {
    const it = picked ?? open;
    if (it) return () => (it === open || it.el?.dataset.typesetField !== undefined ? it.start !== null && fieldAt(it.start)?.block : blocks.find((block) => block.start === it.start));
    const [spot] = spotsNow();
    const start = spot && hosts.get(spot.host)?.block.start;
    return start === undefined ? undefined : () => blocks.find((block) => block.start === start);
  };
  /** An edit of whole parts. The texts of those the change names go along. */
  const change = (edit, { isDropped = false, done } = {}) => {
    let along = [];
    let from;
    let wasPicked;
    push({
      fields: open ? [open] : [],
      message() {
        const it = edit();
        if (!it) return undefined;
        const { first = it.block ?? it.field, last = first } = it;
        from = first;
        const starts = blocks.flatMap((block) => {
          const isWhole = it.block === block.start;
          return block.fields.map((field) => field.start).filter((at) => isWhole || (at >= first && at <= last));
        });
        along = starts.map((at) => [...fields.values()].find((field) => field.start === at));
        wasPicked = picked?.start === first ? picked : undefined;
        if (isDropped) {
          const block = blocks.find((block) => block.start === it.block || block.fields.some((field) => field.start === it.field));
          for (const field of [...fields.values()]) {
            if (field.start === null || !block || field.start < block.start || field.start > block.end) continue;
            if (field === open) {
              open = undefined;
              wanted = null;
            }
            field.el.replaceWith(...field.under);
            forget(field);
            if (extras.has(field.host)) hide(field.host);
          }
        }
        return { typeset: "edit", edit: it };
      },
      done(change) {
        rough = { version, at: performance.now() };
        if (isDropped) return done?.(change);
        along.forEach((field, i) => field && !field.isDead && i < change.fields.length && settle(field, change.fields[i]));
        if (wasPicked && wasPicked === picked && change.fields.length) picked.start = change.fields[0];
        done?.(change);
      },
      refused(why) {
        if (wanted === null) wanted = from;
        goWanted();
        if (why !== "nothing") tell({ typeset: "refused" });
      },
    });
  };
  /** The cursor goes into what is new; what has no text is chosen. */
  const goTo = (start) => {
    wanted = undefined;
    if (start === undefined) return;
    if (fieldAt(start)) wanted = start;
    else pick(start);
  };
  /** The first and the last text of what is selected. */
  const ends = () => {
    if (picked) return () => ({ first: picked.start, last: picked.start });
    const spots = spotsNow();
    const [a, b] = [spots[0], spots.at(-1)].map((spot) => spot && (fields.get(spot.host) ?? { start: hosts.get(spot.host).field.start }));
    return () => (a && a.start !== null && b.start !== null ? { first: a.start, last: b.start } : undefined);
  };

  function act(name, value) {
    if (open && document.activeElement !== open.el) open.el.focus({ preventScroll: true });
    const of = target();
    const block = () => of?.() || undefined;
    if (name in LOOKS || /^(clear|upper|lower)$/.test(name)) format(name, value);
    else if (name === "atom") putAtom(value);
    else if (name === "type") document.execCommand("insertText", false, value);
    else if (name === "start") start(value);
    else if (name === "turn") {
      if (isFresh(open)) return become(open, value);
      const both = ends();
      change(() => both() && { do: "turn", ...both(), to: value });
    } else if (name === "align") {
      const both = ends();
      change(() => both() && { do: "align", ...both(), to: value });
    } else if (name === "indent" && open?.item) shift(open, "indent");
    else if (name === "outdent" && open?.item?.depth) shift(open, "back");
    else if (name === "move") change(() => block() && { do: "move", block: block().start, up: value === "up" });
    else if (name === "remove") {
      if (isFresh(open)) return back(open);
      change(() => block() && { do: "remove", block: block().start }, {
        isDropped: true,
        done() {
          wanted = undefined;
          unpick();
        },
      });
    } else if (name === "write") {
      // Its panel may say so when something else is chosen already.
      const { start, text } = value;
      let isHere = false;
      change(
        () => {
          isHere = block()?.start === start;
          return blocks.some((it) => it.start === start) && { do: "write", block: start, text };
        },
        { isDropped: true, done: (it) => isHere && goTo(it.fields[0]) },
      );
    } else if (name === "cells") {
      const cell = open;
      change(() => cell?.start != null && { do: "cells", field: cell.start, what: value }, { isDropped: true, done: (it) => goTo(it.fields[0]) });
    } else if (name === "numbers") {
      const item = open;
      change(() => item?.start != null && { do: "numbers", field: item.start, ...value }, { isDropped: true, done: (it) => goTo(it.fields[0]) });
    } else if (name === "insert" || name === "copy") {
      // An empty paragraph makes room for it.
      const isRoom = isFresh(open);
      const after = isRoom ? open : undefined;
      const place = () => {
        if (!after) return block()?.start ?? blocks.at(-1)?.start ?? null;
        return after.of && after.of.start !== null ? (fieldAt(after.of.start)?.block.start ?? null) : after.after;
      };
      change(
        () => {
          const at = place();
          const edit = { do: "insert", after: at, parts: value };
          if (name === "copy") edit.copy = block()?.start;
          if (isRoom) {
            open = undefined;
            forget(after);
            hide(after.host);
          } else leave();
          unpick();
          wanted = null;
          return edit;
        },
        { done: (it) => goTo(it.fields[0]) },
      );
    }
    sayLooks();
  }

  // ---- The clipboard. ----

  /** `{ kind, runs }` for each block of what was copied elsewhere. */
  const fromHtml = (html) => {
    const page = new DOMParser().parseFromString(html, "text/html");
    const parts = [];
    let loose = [];
    const tidy = (runs) => runs.map((run) => (run.text ? { ...run, text: run.text.replace(/[^\S\u00a0]+/g, " ") } : run));
    const put = (kind, runs) => {
      if (!isEmpty(runs)) parts.push({ kind, runs: tidy(runs) });
    };
    const flush = () => {
      put("next", loose);
      loose = [];
    };
    const list = (it, depth) => {
      const isOrdered = it.nodeName === "OL";
      for (const child of it.children) {
        if (/^(UL|OL)$/.test(child.nodeName)) list(child, depth + 1);
        else {
          const own = child.cloneNode(true);
          own.querySelectorAll("ul, ol").forEach((inner) => inner.remove());
          put({ item: { depth, ordered: isOrdered } }, read(own, true));
          for (const inner of child.querySelectorAll(":scope > ul, :scope > ol")) list(inner, depth + 1);
        }
      }
    };
    const walk = (root) => {
      for (const node of root.childNodes) {
        const name = node.nodeName;
        if (node.nodeType === Node.TEXT_NODE) loose.push(...read({ childNodes: [node] }, true));
        else if (!isElement(node) || /^(STYLE|SCRIPT|META|LINK|TITLE)$/.test(name)) continue;
        else if (/^H[1-6]$/.test(name)) {
          flush();
          put({ heading: Math.min(3, Math.max(1, Number(name[1]) - 1)) }, read(node, true));
        } else if (/^(UL|OL)$/.test(name)) {
          flush();
          list(node, 0);
        } else if (name === "PRE") {
          flush();
          if (node.textContent.trim()) parts.push({ kind: "code", runs: [{ text: node.textContent.replace(/\n$/, "") }] });
        } else if (name === "TABLE") {
          flush();
          for (const row of node.rows) {
            const cells = [...row.cells].map((cell) => read(cell, true));
            put("next", cells.flatMap((runs, i) => (i ? [{ text: " | " }, ...runs] : runs)));
          }
        } else if (name === "P" || BLOCKS.test(name) || node.querySelector("p, div, ul, ol, h1, h2, h3, table, pre")) {
          flush();
          walk(node);
          flush();
        } else loose.push(...read({ childNodes: [node] }, true));
      }
    };
    walk(page.body);
    flush();
    return parts;
  };
  const fromText = (text) =>
    text
      .replace(/\r\n?/g, "\n")
      .split(/\n[^\S\n]*\n\s*/)
      .filter((part) => part.trim())
      .map((part) => ({
        kind: "next",
        runs: part
          .trim()
          .split("\n")
          .flatMap((line, i) => (i ? [{ atom: BREAK }, { text: line }] : [{ text: line }])),
      }));

  const paste = (parts) => {
    const field = open;
    if (!parts.length || !field) return;
    const isSimple = parts.length === 1 && (parts[0].kind === "next" || !isEmpty(read(field.el)));
    if (isSimple && parts[0].kind !== "code") {
      const it = range();
      it.deleteContents();
      const nodes = draw(parts[0].runs);
      const end = element("span");
      it.insertNode(end);
      end.before(...nodes);
      it.setStartBefore(end);
      it.collapse(true);
      const at = caretIn(field);
      end.remove();
      field.el.normalize();
      setCaret(field, at);
      return typed(field);
    }
    const tail = cutTail(field);
    const isTailEmpty = isEmpty(read(tail));
    const all = [...parts];
    // A paragraph that is not written yet can become anything.
    if (field.start === null && isEmpty(read(field.el))) field.kind = all[0].kind === "next" ? "text" : all[0].kind;
    const isFirst = field.start === null || all[0].kind === "next";
    if (isFirst && all[0].kind !== "code") field.el.append(...draw(all.shift().runs));
    let near = beside(field);
    const isItem = field.item !== undefined;
    const more = all.map(({ kind, runs }) => {
      const name = kind.heading ? `h${kind.heading + 1}` : kind === "code" ? "pre" : kind.item || (isItem && kind === "next") ? "li" : "p";
      const made = add(name, (host) => near.after(host), draw(runs));
      made.kind = kind;
      made.isItem = Boolean(kind.item) || (isItem && kind === "next");
      near = made.host;
      return made;
    });
    let last = more.at(-1) ?? field;
    const at = sizeOf(last);
    if (!isTailEmpty && last.kind === "code") {
      last = add("p", (host) => near.after(host), [...tail.childNodes]);
      last.kind = "text";
      more.push(last);
      write(field, more);
      return enter(last, 0);
    }
    last.el.append(tail);
    write(field, more);
    enter(last.kind === "code" ? field : last, last.kind === "code" ? sizeOf(field) : at);
  };
  addEventListener(
    "paste",
    (event) => {
      if (!isOn) return;
      const data = event.clipboardData;
      // A table copied from a program is a picture too: its text is meant.
      if (data.files.length && !data.types.includes("text/plain")) {
        event.preventDefault();
        return tell({ typeset: "files", files: [...data.files] });
      }
      if (!open?.el.contains(selection().focusNode) && !cross()) return;
      event.preventDefault();
      const html = data.getData("text/html");
      const isCode = open.el.contains(selection().focusNode) && selection().focusNode.parentElement?.closest("code");
      const text = data.getData("text/plain");
      paste(html && !isCode ? fromHtml(html) : fromText(text));
    },
    true,
  );
  // Pictures go after the part they are dropped on.
  const hasFiles = (event) => event.dataTransfer?.types.includes("Files");
  addEventListener("dragover", (event) => hasFiles(event) && event.preventDefault(), true);
  addEventListener(
    "drop",
    (event) => {
      if (!hasFiles(event)) return;
      event.preventDefault();
      if (!isOn) return;
      const topOf = (block) => outerOf(block)[0]?.getBoundingClientRect().top ?? Infinity;
      const after = blocks.findLast((block) => topOf(block) <= event.clientY)?.start;
      tell({ typeset: "files", files: [...event.dataTransfer.files], after });
    },
    true,
  );
  addEventListener(
    "cut",
    (event) => {
      if (!isOn || open?.el.contains(selection().focusNode)) return;
      const copy = element("div");
      copy.append(range()?.cloneContents() ?? "");
      event.clipboardData.setData("text/html", copy.innerHTML);
      event.clipboardData.setData("text/plain", selection().toString());
      if (cross()) event.preventDefault();
    },
    true,
  );

  // ---- How it looks. ----

  const sheet = new CSSStyleSheet();
  sheet.replaceSync(`
    [data-typeset-field] { display: block; white-space: pre-wrap; min-height: 1lh; outline: none; border-radius: 2px; }
    [data-typeset-field="inline"] { display: inline-block; min-width: 1ch; margin-inline-start: 0.3em; }
    [data-typeset-field][contenteditable] {
      position: relative; caret-color: currentColor; cursor: text;
      background: color-mix(in srgb, #ffbf1f 13%, transparent);
      box-shadow: 0 0 0 6px color-mix(in srgb, #ffbf1f 13%, transparent);
    }
    [data-typeset-field][contenteditable]::after {
      content: ""; position: absolute; inset: -6px auto -6px -9px; width: 3px;
      border-radius: 2px; background: #d99a00;
    }
    [data-typeset-field][data-hint]:empty::before { content: attr(data-hint); opacity: 0.5; }
    [data-typeset-writing] [data-typeset-can] { cursor: text; }
    [data-typeset-writing] [data-typeset-can] a { cursor: text; }
    @media (hover: hover) {
      [data-typeset-can]:hover:not(:has([data-typeset-can]:hover, [contenteditable])) {
        background: color-mix(in srgb, #ffbf1f 8%, transparent);
      }
    }
    [data-typeset-plain] { list-style: none; }
    [data-typeset-gone] { display: none !important; }
    .typeset-atom { cursor: pointer; border-radius: 3px; }
    [data-typeset-changed] { box-shadow: -14px 0 0 -10px #d99a00; background: color-mix(in srgb, #ffbf1f 13%, transparent); }
    [data-typeset-picked] { outline: 3px solid #d99a00; outline-offset: 5px; border-radius: 2px; }
    [data-typeset-writing] :is(td, th)[data-typeset-can] { min-width: 3em; height: 2.2em; }
    [data-typeset-writing] .grid > [data-typeset-can] {
      min-height: 1.6em; outline: 1px dashed color-mix(in srgb, currentColor 35%, transparent); outline-offset: 4px;
    }
    .typeset-atom:hover { box-shadow: 0 0 0 0.15em color-mix(in srgb, #ffbf1f 35%, transparent); }
  `);
  document.adoptedStyleSheets.push(sheet);
})();
