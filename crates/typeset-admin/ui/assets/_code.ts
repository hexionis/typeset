// The Typst text of a page, for those who write it: an editor with
// suggestions, folding, search and what is wrong at its line.

import { closeBrackets, closeBracketsKeymap, completionKeymap, nextSnippetField } from "@codemirror/autocomplete";
import { bracketMatching, codeFolding, foldEffect, foldGutter, foldKeymap, indentOnInput, indentUnit } from "@codemirror/language";
import { highlightSelectionMatches, search, searchKeymap } from "@codemirror/search";
import { EditorState } from "@codemirror/state";
import {
  crosshairCursor,
  drawSelection,
  dropCursor,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  type KeyBinding,
  lineNumbers,
  rectangularSelection,
} from "@codemirror/view";

import * as margin from "./_margin";
import { get, say, t } from "./_store";
import { completion, type Names, typst } from "./_typst";

const nothing = () => {
  say(t("Bu yazıda düzeltilecek bir şey yok.", "There is nothing to correct on this page."));
  return true;
};

/** The keys that go before those of every editor. */
export const keys: KeyBinding[] = [
  { key: "Mod-.", run: (it) => margin.correctHere(it) || nothing() },
  { key: "F8", run: (it) => margin.next(it) || nothing() },
  { key: "Tab", run: nextSnippetField },
  ...closeBracketsKeymap,
  ...completionKeymap,
  ...searchKeymap,
  ...foldKeymap,
];

/** How the Typst text is written: what the browser and other editors give too,
    in the panel's language. */
export const source = (names: () => Names, lang: string) => [
  lineNumbers(),
  foldGutter({ openText: "▾", closedText: "▸" }),
  codeFolding({
    placeholderDOM(_view, onclick) {
      const button = document.createElement("button");
      button.className = "folded";
      button.type = "button";
      button.textContent = "…";
      button.setAttribute("aria-label", t("Aç", "Unfold"));
      button.addEventListener("click", onclick);
      return button;
    },
  }),
  drawSelection(),
  dropCursor(),
  EditorState.allowMultipleSelections.of(true),
  indentOnInput(),
  indentUnit.of("  "),
  bracketMatching(),
  closeBrackets(),
  rectangularSelection(),
  crosshairCursor(),
  highlightActiveLine(),
  highlightActiveLineGutter(),
  highlightSelectionMatches(),
  search({ top: true }),
  EditorView.lineWrapping,
  // What is said of a line is seen with it.
  EditorView.scrollMargins.of(() => ({ top: 40, bottom: 70 })),
  EditorView.cspNonce.of(
    document.querySelector<HTMLMetaElement>('meta[name="typeset-nonce"]')?.content ?? "",
  ),
  EditorView.contentAttributes.of({
    "aria-label": t("Typst metni", "Typst text"),
    spellcheck: "true",
    lang,
  }),
  EditorState.phrases.of(
    get().lang === "tr"
      ? {
          Find: "Bul",
          Replace: "Yerine",
          next: "sonraki",
          previous: "önceki",
          all: "hepsi",
          "match case": "büyük/küçük harf",
          regexp: "kalıp",
          "by word": "tam sözcük",
          replace: "değiştir",
          "replace all": "hepsini değiştir",
          close: "kapat",
          "current match": "şimdiki",
          "on line": "satır",
          "replaced $ matches": "$ yer değişti",
          "replaced match on line $": "$. satırda değişti",
          "Go to line": "Satıra git",
          go: "git",
          "Fold line": "Katla",
          "Unfold line": "Aç",
          "Folded lines": "Katlanan satırlar",
          "Unfolded lines": "Açılan satırlar",
          Completions: "Öneriler",
        }
      : {},
  ),
  typst,
  completion(names),
  margin.margin,
];

/** Where the details are written; the form shows them, so the text need not. */
function detailsIn(text: string): { from: number; to: number } | undefined {
  const from = /^#metadata\(/m.exec(text)?.index;
  const end = text.indexOf("<frontmatter>");
  return from === undefined || end < from ? undefined : { from, to: end + "<frontmatter>".length };
}

/** Hides the details of the page: they have a form. */
export function foldDetails(view: EditorView): void {
  const range = detailsIn(view.state.doc.toString());
  // Its first words stay, to say what is there.
  if (range) view.dispatch({ effects: foldEffect.of({ from: range.from + "#metadata(".length, to: range.to }) });
}
