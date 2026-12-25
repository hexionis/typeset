// What is wrong in a text, under the line it is about, with its correction.

import { EditorState, StateEffect, StateField, type Text } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, WidgetType } from "@codemirror/view";

import type { Diagnostic, Page } from "./_api";
import { inWords } from "./_errors";
import { goals, known, pathFrom, resolved, similar } from "./_site";
import { t } from "./_store";
import { upper } from "./_text";
import { missingImport, OWN } from "./_typst";

export interface Remark {
  isError: boolean;
  from: number;
  to: number;
  text: string;
  hints: string[];
  /** A field of the frontmatter, written in the form. */
  field?: string;
  fix?: Fix;
}

/** What corrects it: a change, or an alternative text put in at `at`. */
type Fix = { name: string; changes: { from: number; to?: number; insert: string } } | { at: number };

const ALT = "image has no alternative text";

/** What was found in `doc`, the text of `page`; the rest is about other files. */
export function remarksOf(doc: Text, page: Page, found: Diagnostic[]) {
  const remarks: Remark[] = [];
  const others: Diagnostic[] = [];
  const text = doc.toString();
  for (const it of found) {
    const place = placeOf(doc, text, page.path, it);
    if (!place) {
      others.push(it);
      continue;
    }
    const field = /^frontmatter field `([^`.]+)/.exec(it.message)?.[1];
    remarks.push({
      ...place,
      isError: it.severity === "error",
      text: said(it.message),
      hints: field ? [] : it.hints,
      field,
      fix: fixOf(text, page, it, place),
    });
  }
  return { remarks: remarks.sort((a, b) => a.from - b.from), others };
}

function placeOf(doc: Text, text: string, path: string, { location, message }: Diagnostic) {
  if (location?.file === path && location.line <= doc.lines) {
    const line = doc.line(location.line);
    // Columns count characters, not halves of them.
    const units = (n: number) => [...line.text].slice(0, n).join("").length;
    const from = line.from + units(location.column - 1);
    const to = line.from + units(location.column - 1 + location.length);
    return { from, to: Math.max(from, Math.min(to, line.to)) };
  }
  const target = /page-link to `([^`]+)`/.exec(message)?.[1];
  const at = target ? text.indexOf(`"${target}"`) : -1;
  return target && at >= 0 ? { from: at + 1, to: at + 1 + target.length } : undefined;
}

export function said(message: string): string {
  if (message === ALT) {
    return t("Bu görselin alt metni yok.", "This picture has no alternative text.");
  }
  const target = /page-link to `([^`]+)`/.exec(message)?.[1];
  if (target) {
    return t(`\`${target}\` adında bir sayfa yok.`, `There is no page \`${target}\`.`);
  }
  const field = /^frontmatter field `[^`]+`:? (.*)$/s.exec(message)?.[1];
  const words = inWords(field ?? message) ?? field ?? message;
  return /[.!?]$/.test(words) ? upper(words) : `${upper(words)}.`;
}

function fixOf(
  text: string,
  page: Page,
  { message }: Diagnostic,
  { from, to }: { from: number; to: number },
): Fix | undefined {
  if (message === ALT) {
    const end = text.indexOf(")", Math.max(from, to - 1));
    return end < 0 ? undefined : { at: end };
  }
  const replaced = (insert: string): Fix => ({
    name: t(`\`${insert}\` yap`, `Make it \`${insert}\``),
    changes: { from, to, insert },
  });
  const target = /page-link to `([^`]+)`/.exec(message)?.[1];
  const facts = known();
  if (target && facts) {
    // By their files, not their addresses.
    const files = goals(facts.seen).flatMap((it) => (it.path ? [{ ...it, url: it.path }] : []));
    const goal = similar(resolved(page.path, target), files);
    return goal?.path ? replaced(pathFrom(page.path, goal.path, target)) : undefined;
  }
  const name = /^unknown variable: (.+)$/.exec(message)?.[1];
  if (name) {
    const line = OWN.includes(name) ? missingImport(text, name) : undefined;
    if (line) {
      return {
        name: t("Typeset'ten al", "Take it from Typeset"),
        changes: { from: 0, insert: line },
      };
    }
    const names = [...text.matchAll(/#let\s+([\p{L}_][\p{L}\p{N}_-]*)/gu)].flatMap(([, it]) => it ?? []);
    const best = [...names, ...COMMON, ...OWN].find((it) => isNear(it, name));
    return best && best !== name ? replaced(best) : undefined;
  }
  if (message === "unclosed delimiter") {
    const sign = text[from] ?? "";
    const close = { "(": ")", "[": "]", "{": "}", $: "$", "*": "*", _: "_" }[sign];
    const line = text.indexOf("\n", from);
    const at = line < 0 ? text.length : line;
    return close
      ? {
          name: t(`Satırın sonuna \`${close}\` koy`, `Put \`${close}\` at the end of the line`),
          changes: { from: at, insert: close },
        }
      : undefined;
  }
  return undefined;
}

const COMMON =
  "image figure link footnote quote table strong emph underline strike highlight sub super outline bibliography heading list enum terms raw math align block box grid text par cite ref label columns stack rect circle line datetime".split(
    " ",
  );

/** One letter more, less, other, or two swapped. */
function isNear(a: string, b: string): boolean {
  if (Math.abs(a.length - b.length) > 1 || Math.max(a.length, b.length) < 3) return false;
  let i = 0;
  while (i < a.length && a[i] === b[i]) i += 1;
  const [x, y] = [a.slice(i), b.slice(i)];
  return (
    x.slice(1) === y.slice(1) ||
    x.slice(1) === y ||
    x === y.slice(1) ||
    (x.slice(2) === y.slice(2) && x[0] === y[1] && x[1] === y[0])
  );
}

// ---- In the editor. ----

const setRemarks = StateEffect.define<Remark[]>();

/** The remarks, at their places while the text changes. */
export const remarks = StateField.define<Remark[]>({
  create: () => [],
  update(list, tr) {
    for (const effect of tr.effects) if (effect.is(setRemarks)) return effect.value;
    if (!tr.docChanged) return list;
    return list.map((it) => ({
      ...it,
      from: tr.changes.mapPos(it.from, 1),
      to: tr.changes.mapPos(it.to, -1),
      // It was made for the text before.
      fix: undefined,
    }));
  },
});

export const show = (view: EditorView, list: Remark[]) =>
  view.dispatch({ effects: setRemarks.of(list) });

/** Corrects one; an alternative text is asked for. */
export function solve(view: EditorView, { fix }: Remark): boolean {
  if (!fix) return false;
  if ("at" in fix) {
    view.dom.querySelector<HTMLElement>(".note input")?.focus();
  } else {
    view.dispatch({ changes: fix.changes, userEvent: "input.fix" });
    view.focus();
  }
  return true;
}

/** Puts in what a picture shows. */
export function describe(view: EditorView, at: number, alt: string) {
  const before = view.state.sliceDoc(0, at).trimEnd();
  const comma = before.endsWith(",") ? " " : ", ";
  view.dispatch({ changes: { from: at, insert: `${comma}alt: "${alt.replace(/["\\]/g, "\\$&")}"` } });
  view.focus();
}

class Note extends WidgetType {
  constructor(readonly remark: Remark) {
    super();
  }

  override eq({ remark: { text, isError, fix } }: Note) {
    const { remark } = this;
    return (
      text === remark.text &&
      isError === remark.isError &&
      JSON.stringify(fix) === JSON.stringify(remark.fix)
    );
  }

  override ignoreEvent() {
    return true;
  }

  toDOM(view: EditorView) {
    const { remark } = this;
    const { fix } = remark;
    const box = document.createElement("div");
    box.className = `note ${remark.isError ? "error" : "advice"}`;
    const say = document.createElement("i");
    say.append(...coded(remark.text));
    box.append(say, " ");
    if (fix && "at" in fix) {
      const form = document.createElement("form");
      const field = document.createElement("input");
      field.className = "input";
      field.placeholder = t("Görselde ne var?", "What is in the picture?");
      field.setAttribute("aria-label", t("Alt metin", "Alternative text"));
      const save = document.createElement("button");
      save.className = "btn small";
      save.textContent = t("Yaz", "Write");
      form.append(field, save);
      form.addEventListener("submit", (event) => {
        event.preventDefault();
        const alt = field.value.trim();
        if (!alt) return field.focus();
        describe(view, fix.at, alt);
      });
      box.append(form);
    } else if (fix) {
      const button = document.createElement("button");
      button.className = "act";
      button.append(...coded(fix.name));
      button.addEventListener("click", () => solve(view, remark));
      box.append(button);
    } else if (remark.hints[0]) {
      const hint = document.createElement("span");
      hint.className = "hint";
      hint.lang = "en";
      hint.append(...coded(remark.hints[0]));
      box.append(hint);
    }
    return box;
  }
}

const coded = (text: string) =>
  text.split("`").map((part, i) => {
    const el = document.createElement(i % 2 ? "code" : "span");
    el.textContent = part;
    return el;
  });

const drawn = (state: EditorState): DecorationSet => {
  const { doc } = state;
  const marks = state
    .field(remarks)
    .filter(({ to, field }) => to <= doc.length && !field)
    .flatMap((it) => {
      const kind = it.isError ? "error" : "advice";
      const line = doc.lineAt(it.from);
      const to = Math.max(it.to, Math.min(it.from + 1, line.to));
      return [
        ...(to > it.from ? [Decoration.mark({ class: `wrong ${kind}` }).range(it.from, to)] : []),
        Decoration.widget({ widget: new Note(it), block: true, side: 1 }).range(line.to),
      ];
    });
  return Decoration.set(marks, true);
};

export const margin = [
  remarks,
  StateField.define<DecorationSet>({
    create: drawn,
    update: (deco, tr) =>
      tr.docChanged || tr.effects.some((effect) => effect.is(setRemarks)) ? drawn(tr.state) : deco,
    provide: (field) => EditorView.decorations.from(field),
  }),
];

/** Goes to the next remark after the cursor; `false` without any. */
export function next(view: EditorView): boolean {
  const list = view.state.field(remarks).filter(({ field }) => !field);
  const to = list.find(({ from }) => from > view.state.selection.main.head) ?? list[0];
  if (!to) return false;
  jump(view, to.from);
  return true;
}

export function jump(view: EditorView, at: number) {
  view.dispatch({
    selection: { anchor: at },
    effects: EditorView.scrollIntoView(at, { y: "center" }),
  });
  view.focus();
}

/** Corrects what is in the cursor's line, or else goes to the next. */
export function correctHere(view: EditorView): boolean {
  const { from, to } = view.state.doc.lineAt(view.state.selection.main.head);
  const here = view.state.field(remarks).find((it) => it.from >= from && it.from <= to && it.fix);
  return here ? solve(view, here) : next(view);
}
