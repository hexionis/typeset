// Writing: the details and the text on the left, the page on the right.

import {
  closeBrackets,
  closeBracketsKeymap,
  completionKeymap,
  nextSnippetField,
} from "@codemirror/autocomplete";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import {
  bracketMatching,
  codeFolding,
  foldEffect,
  foldGutter,
  foldKeymap,
  indentOnInput,
  indentUnit,
  unfoldEffect,
} from "@codemirror/language";
import {
  highlightSelectionMatches,
  search,
  searchKeymap,
  searchPanelOpen,
} from "@codemirror/search";
import { EditorState, StateField } from "@codemirror/state";
import {
  crosshairCursor,
  Decoration,
  type DecorationSet,
  drawSelection,
  dropCursor,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
  rectangularSelection,
} from "@codemirror/view";
import { useEffect, useRef, useState } from "preact/hooks";

import {
  ApiError,
  type FormField,
  formOf,
  openFile,
  type Page,
  pictures,
  proof,
  type Proof,
  saveFile,
  type TextFile,
  withField,
} from "./_api";
import { type Act, Asked, type Asking, canChange, Menu, missing, translate } from "./_changes";
import { Form, type Values } from "./_form";
import * as margin from "./_margin";
import { Pop, Said, useSlow } from "./_parts";
import { FormulaPicker, PagePicker, PicturePicker, TablePicker } from "./_pickers";
import { type Follower, Preview } from "./_proof";
import { editing, type Facts, pathFrom, titleOf, useFacts } from "./_site";
import { explain, get, go, say, set, t, useStore } from "./_store";
import { clock, digits, language, many } from "./_text";
import { completion, missingImport, typst } from "./_typst";
import { hasFiles, takeIn } from "./_upload";

/** A text that is not saved, and the version it was made from. */
interface Text {
  text: string;
  base: string;
}

/** What was written waits here while other screens are open. */
const unsaved = new Map<string, Text>();

addEventListener("beforeunload", (event) => {
  if (unsaved.size) event.preventDefault();
});

/** Chosen once, for every page. */
const chosen = { form: true };
const AUTOSAVE = "typeset-autosave";
const savesItself = () => localStorage.getItem(AUTOSAVE) !== "off";

export function Editor() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const path = at
    .slice("/edit/".length)
    .split("/")
    .map((part) => decodeURIComponent(part))
    .join("/");
  const page = facts?.seen.pages.find((it) => it.path === path);
  const [file, setFile] = useState<TextFile>();
  const [wrong, setWrong] = useState("");
  useEffect(() => {
    setFile(undefined);
    setWrong("");
    let isLast = true;
    openFile(path).then(
      (file) => isLast && setFile(file),
      (error: unknown) => isLast && setWrong(explain(error)),
    );
    return () => {
      isLast = false;
    };
  }, [path]);
  if (facts && page && file?.path === path && canChange(page)) {
    return <Desk key={path} page={page} facts={facts} file={file} />;
  }
  const isWaiting = !facts || (!wrong && (page ? !file && canChange(page) : file));
  return (
    <div class="pad">
      {isWaiting ? (
        <p class="soft">{t("Yazı açılıyor.", "The page is being opened.")}</p>
      ) : (
        <>
          <h1 class="state">
            {page && !canChange(page)
              ? t("Bu sayfa bir veri dosyasından üretiliyor.", "This page is made from a data file.")
              : t("Bu yazı yok.", "There is no such page.")}
          </h1>
          <div class="acts">
            <a class="btn first" href="/content">
              {t("İçeriğe dön", "Back to the content")}
            </a>
            <a class="btn" href="/content/trash">
              {t("Çöp kutusuna bak", "Look in the trash")}
            </a>
          </div>
        </>
      )}
    </div>
  );
}

// ---- The text. ----

/** The paragraph around the cursor, for the focus view. */
const paragraph = StateField.define<DecorationSet>({
  create: around,
  update: (deco, tr) => (tr.docChanged || tr.selection ? around(tr.state) : deco),
  provide: (field) => EditorView.decorations.from(field),
});

function around({ doc, selection }: EditorState): DecorationSet {
  let { number: first } = doc.lineAt(selection.main.head);
  let last = first;
  const isText = (n: number) => n >= 1 && n <= doc.lines && doc.line(n).text.trim() !== "";
  while (isText(first) && isText(first - 1)) first -= 1;
  while (isText(last) && isText(last + 1)) last += 1;
  const here = Decoration.line({ class: "cm-here" });
  return Decoration.set(
    Array.from({ length: last - first + 1 }, (_, i) => here.range(doc.line(first + i).from)),
  );
}

/** Where the details are written; the form shows them, so the text need not. */
function detailsIn(text: string): { from: number; to: number } | undefined {
  const from = /^#metadata\(/m.exec(text)?.index;
  const end = text.indexOf("<frontmatter>");
  return from === undefined || end < from ? undefined : { from, to: end + "<frontmatter>".length };
}

const extensions = (names: Parameters<typeof completion>[0], lang: string) => [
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
  history(),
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
  paragraph,
  typst,
  completion(names),
  margin.margin,
];

/** The smallest change that makes `before` into `after`. */
function difference(before: string, after: string) {
  let from = 0;
  const most = Math.min(before.length, after.length);
  while (from < most && before[from] === after[from]) from += 1;
  let end = 0;
  while (end < most - from && before.at(-1 - end) === after.at(-1 - end)) end += 1;
  return { from, to: before.length - end, insert: after.slice(from, after.length - end) };
}

/** A value of the form as it is read again. */
const read = (value: unknown): unknown => {
  if (Array.isArray(value)) return value.map(read);
  if (!value || typeof value !== "object") return value ?? undefined;
  if ("$date" in value) return value.$date;
  return Object.fromEntries(Object.entries(value).map(([name, it]) => [name, read(it)]));
};

type Tab = "text" | "preview" | "form";

function Desk({ page, facts, file }: { page: Page; facts: Facts; file: TextFile }) {
  const { path } = page;
  const folder = path.slice(0, path.lastIndexOf("/"));
  const lang = useStore((state) => state.lang);
  const builds = useStore((state) => state.builds);
  const [start] = useState<Text>(() => unsaved.get(path) ?? { text: file.text, base: file.hash });
  const [saved, setSaved] = useState({ text: file.text, at: 0 });
  const [text, setText] = useState(start.text);
  const [cursor, setCursor] = useState({ line: 1, column: 1 });
  const [seen, setSeen] = useState<Proof>();
  const [shown, setShown] = useState<string>();
  const [pdf, setPdf] = useState<string>();
  const [lost, setLost] = useState("");
  const [remarks, setRemarks] = useState<margin.Remark[]>([]);
  const [others, setOthers] = useState<string[]>([]);
  const [fields, setFields] = useState<FormField[]>();
  /** What was written in the form and is not in `seen` yet. */
  const [mine, setMine] = useState<Values>({});
  const [form, setForm] = useState(chosen.form);
  const [tab, setTab] = useState<Tab>("text");
  const [isFocus, setFocus] = useState(false);
  const [isAuto, setAuto] = useState(savesItself);
  const [conflict, setConflict] = useState<TextFile | null>();
  const [asking, setAsking] = useState<Asking>();
  const host = useRef<HTMLDivElement>(null);
  const source = useRef<HTMLDivElement>(null);
  const view = useRef<EditorView>(null);
  const follower = useRef<Follower>(null);
  const [draft] = useState(() => crypto.randomUUID().replaceAll("-", ""));
  const [tries, setTries] = useState(0);
  const isDirty = text !== saved.text;
  const hasErrors = remarks.some((it) => it.isError) || others.length > 0;
  const live = useRef({
    base: start.base,
    saved: file.text,
    page,
    facts,
    pictures: [] as string[],
    wantPdf: false,
    saving: false,
    save: () => {},
    bring: (_files: File[]) => {},
  });
  Object.assign(live.current, { page, facts });

  // ---- Saving. ----

  const save = async (over?: string) => {
    const now = view.current?.state.doc.toString();
    const { base, saving } = live.current;
    if (now === undefined || saving) return;
    if (now === live.current.saved && !over) return say(t("Hepsi kayıtlı.", "Everything is saved."));
    live.current.saving = true;
    try {
      live.current.base = await saveFile(path, now, over ?? base);
      live.current.saved = now;
      setSaved({ text: now, at: Date.now() });
      setConflict(undefined);
      // Also if another screen is open by now.
      if (unsaved.get(path)?.text === now) unsaved.delete(path);
      keep();
    } catch (error) {
      if (error instanceof ApiError && error.code === "conflict") setConflict(error.current);
      else {
        say(explain(error));
        setTries((tries) => tries + 1);
      }
    } finally {
      live.current.saving = false;
    }
  };
  live.current.save = () => void save();
  /** Keeps what is not saved for when this screen is opened again. */
  const keep = () => {
    const now = view.current?.state.doc.toString();
    if (now === undefined || now === live.current.saved) unsaved.delete(path);
    else unsaved.set(path, { text: now, base: live.current.base });
  };
  useEffect(() => {
    if (!isAuto || !isDirty || hasErrors || conflict !== undefined) return;
    const timer = setTimeout(() => void save(), 1500);
    return () => clearTimeout(timer);
    // `saved`: what was typed during a slow save is saved after it; `tries`:
    // a save that did not work is tried again.
  }, [text, saved, tries, isAuto, isDirty, hasErrors, conflict]);
  // Somebody else changed the file: without changes of one's own, that is it.
  const built = builds?.builds[0]?.at;
  useEffect(() => {
    if (!built) return;
    const { base } = live.current;
    openFile(path).then(
      (there) => {
        const now = view.current?.state.doc.toString();
        // Saved meanwhile: what was read may be from before that.
        if (live.current.base !== base || live.current.saving) return;
        if (there.hash === base || now === undefined) return;
        if (now === live.current.saved) take(there);
        else if (now === there.text) {
          live.current.base = there.hash;
          live.current.saved = now;
          setSaved({ text: now, at: Date.now() });
          keep();
        } else setConflict(there);
      },
      () => {},
    );
    look();
  }, [built]);
  /** Goes on with the file as it is on disk. */
  const take = (there: TextFile) => {
    live.current.base = there.hash;
    live.current.saved = there.text;
    setSaved({ text: there.text, at: 0 });
    setConflict(undefined);
    replace(there.text);
    keep();
  };

  // ---- How it will look. ----

  const looking = useRef({ timer: 0, isBusy: false, isAgain: false });
  /** Shows the text as it is now, soon; one request at a time. */
  const look = (after = 0) => {
    const it = looking.current;
    clearTimeout(it.timer);
    it.timer = window.setTimeout(async () => {
      if (it.isBusy) {
        it.isAgain = true;
        return;
      }
      const v = view.current;
      if (!v) return;
      it.isBusy = true;
      const { doc } = v.state;
      const { wantPdf } = live.current;
      try {
        const now = await proof(path, doc.toString(), draft);
        if (view.current !== v) return;
        setLost("");
        if (now.shown) {
          setShown(now.shown);
          follower.current?.update();
        }
        // What is about another text would be at the wrong places.
        if (v.state.doc.eq(doc)) {
          const found = margin.remarksOf(doc, live.current.page, [...now.errors, ...now.warnings]);
          margin.show(v, found.remarks);
          setRemarks(found.remarks);
          setOthers(
            found.others
              .filter(({ severity }) => severity === "error")
              .map(({ message, location }) =>
                location
                  ? `\`${location.file}\`, ${location.line}: ${margin.said(message)}`
                  : margin.said(message),
              ),
          );
          // Without a page there is nothing to count.
          const { words, minutes, frontmatter } = now;
          setSeen((before) => ({
            ...now,
            ...(now.shown || !before ? { words, minutes } : { words: before.words, minutes: before.minutes }),
            frontmatter: frontmatter ?? before?.frontmatter ?? null,
          }));
          if (!writing.current.size && now.frontmatter) setMine({});
        }
        if (wantPdf) {
          const printed = await proof(path, doc.toString(), `${draft.slice(0, 31)}p`, true);
          if (printed.shown) setPdf(`${printed.shown}?${Date.now()}`);
        }
      } catch (error) {
        setLost(explain(error));
      } finally {
        it.isBusy = false;
        if (it.isAgain) {
          it.isAgain = false;
          look();
        }
      }
    }, after);
  };

  // ---- The editor. ----

  useEffect(() => {
    if (!host.current) return;
    const names = () => {
      const { page, facts, pictures } = live.current;
      return {
        pages: facts.seen.pages
          .filter((it) => canChange(it) && it.path !== path)
          .map((it): [string, string] => [pathFrom(page.path, it.path, ""), titleOf(it)]),
        pictures: pictures.map((it) => pathFrom(page.path, it, "")),
      };
    };
    const v = new EditorView({
      parent: host.current,
      state: EditorState.create({
        doc: view.current?.state.doc ?? start.text,
        extensions: [
          extensions(names, page.lang),
          keymap.of([
            {
              key: "Mod-s",
              preventDefault: true,
              run: () => {
                live.current.save();
                return true;
              },
            },
            { key: "Mod-.", run: (it) => margin.correctHere(it) || nothing() },
            { key: "F8", run: (it) => margin.next(it) || nothing() },
            { key: "Tab", run: nextSnippetField },
            ...closeBracketsKeymap,
            ...completionKeymap,
            ...searchKeymap,
            ...foldKeymap,
            ...defaultKeymap,
            ...historyKeymap,
            // Esc and then Tab leaves the editor.
            indentWithTab,
          ]),
          EditorView.domEventHandlers({
            paste(event) {
              const files = [...(event.clipboardData?.files ?? [])];
              // A table copied from a program is a picture too: its text is meant.
              if (!files.length || event.clipboardData?.types.includes("text/plain")) return false;
              live.current.bring(files);
              return true;
            },
            drop(event, view) {
              if (!hasFiles(event)) return false;
              event.preventDefault();
              const at = view.posAtCoords({ x: event.clientX, y: event.clientY });
              if (at !== null) view.dispatch({ selection: { anchor: at } });
              live.current.bring([...(event.dataTransfer?.files ?? [])]);
              return true;
            },
          }),
          EditorView.updateListener.of((update) => {
            if (searchPanelOpen(update.state) && !searchPanelOpen(update.startState)) {
              v.dom.querySelector(".cm-panels")?.scrollIntoView({ block: "center" });
            }
            if (update.docChanged) {
              setText(update.state.doc.toString());
              keep();
              look(200);
            }
            if (update.docChanged || update.selectionSet) {
              const { head } = update.state.selection.main;
              const line = update.state.doc.lineAt(head);
              setCursor((at) => {
                if (at.line !== line.number && update.view.hasFocus) quietly(line.number);
                return { line: line.number, column: head - line.from + 1 };
              });
            }
          }),
        ],
      }),
    });
    view.current = v;
    if (chosen.form) fold(true);
    set({ spot: "" });
    look();
    return () => {
      keep();
      v.destroy();
      if (unsaved.has(path)) {
        say(
          t(
            `${titleOf(page)} kaydedilmedi, ama yazdıklarınız duruyor.`,
            `${titleOf(page)} is not saved, but what you wrote is kept.`,
          ),
        );
      }
    };
  }, [lang]);
  // The text waits a little for the form, which goes above it.
  const isLate = useSlow(!fields, 400);
  const isComing = !fields && !isLate;
  // The line an address names: `/edit/content/a.typ#12`.
  useEffect(() => {
    const v = view.current;
    const line = Number(location.hash.slice(1));
    if (v && !isComing && line && line <= v.state.doc.lines) {
      margin.jump(v, v.state.doc.line(line).from);
    }
  }, [lang, isComing]);
  useEffect(
    () => () => {
      clearTimeout(looking.current.timer);
      view.current = null;
    },
    [],
  );
  useEffect(() => {
    // It can fail for a moment, while the site's files change; a form that is
    // there stays.
    let again: number | undefined;
    const ask = (left: number) => {
      formOf(path).then(setFields, () => {
        if (left) again = setTimeout(() => ask(left - 1), 1000);
        else setFields((before) => before ?? []);
      });
    };
    ask(3);
    pictures().then(
      (all) => {
        live.current.pictures = all;
      },
      () => {},
    );
    return () => clearTimeout(again);
  }, [built]);
  const nothing = () => {
    say(t("Bu yazıda düzeltilecek bir şey yok.", "There is nothing to correct on this page."));
    return true;
  };

  /** Hides the details in the text while the form shows them. */
  const fold = (isFolded: boolean) => {
    const v = view.current;
    const range = v && detailsIn(v.state.doc.toString());
    if (!v || !range) return;
    // Its first words stay, to say what is there.
    const hidden = { from: range.from + "#metadata(".length, to: range.to };
    v.dispatch({ effects: (isFolded ? foldEffect : unfoldEffect).of(hidden) });
  };
  const showForm = (isShown: boolean) => {
    chosen.form = isShown;
    setForm(isShown);
    fold(isShown);
  };

  // ---- Text and page side by side: each follows the other. ----

  const quiet = useRef(0);
  /** Until when the cursor, not the scrolling, says what is shown. */
  const pointed = useRef(0);
  const quietly = (line: number) => {
    if (performance.now() < quiet.current) return;
    pointed.current = performance.now() + 200;
    follower.current?.line(line);
  };
  const EDGE = 80;
  const follow = () => {
    const [v, box] = [view.current, source.current];
    if (!v || !box || performance.now() < Math.max(quiet.current, pointed.current)) return;
    const y = box.getBoundingClientRect().top + EDGE - v.documentTop;
    if (y < 0) return follower.current?.line(0);
    const block = v.lineBlockAtHeight(y);
    const part = Math.min(1, (y - block.top) / block.height);
    follower.current?.line(v.state.doc.lineAt(block.from).number + part);
  };
  const lead = (line: number) => {
    const [v, box] = [view.current, source.current];
    if (!v || !box) return;
    quiet.current = performance.now() + 200;
    if (line < 1) return box.scrollTo({ top: 0 });
    const at = Math.max(1, Math.min(v.state.doc.lines, Math.floor(line)));
    const block = v.lineBlockAt(v.state.doc.line(at).from);
    const top = v.documentTop + block.top + (line - at) * block.height;
    box.scrollBy({ top: top - box.getBoundingClientRect().top - EDGE });
  };
  const toLine = (line: number) => {
    const v = view.current;
    if (!v || line > v.state.doc.lines) return;
    setTab("text");
    quiet.current = performance.now() + 300;
    // Once the text is shown, on a phone.
    requestAnimationFrame(() => margin.jump(v, v.state.doc.line(line).from));
  };

  // ---- The form writes into the text. ----

  const writing = useRef(new Map<string, unknown>());
  const isWriting = useRef(false);
  const setField = (name: string, value: unknown) => {
    setMine((mine) => ({ ...mine, [name]: read(value) }));
    writing.current.set(name, value);
    void write();
  };
  const write = async () => {
    if (isWriting.current) return;
    isWriting.current = true;
    try {
      for (;;) {
        const v = view.current;
        const [next] = writing.current;
        if (!v || !next) break;
        const [name, value] = next;
        const { doc } = v.state;
        const text = await withField(doc.toString(), name, value);
        // The text or the value changed meanwhile: once more.
        if (!v.state.doc.eq(doc) || writing.current.get(name) !== value) continue;
        writing.current.delete(name);
        v.dispatch({ changes: difference(doc.toString(), text), userEvent: "input.form" });
        if (chosen.form) fold(true);
      }
    } catch (error) {
      writing.current.clear();
      setMine({});
      say(explain(error));
    } finally {
      isWriting.current = false;
    }
  };

  // ---- What the buttons put in. ----

  const replace = (text: string) => {
    const v = view.current;
    if (!v) return;
    const before = v.state.doc.toString();
    if (before !== text) v.dispatch({ changes: difference(before, text) });
    if (chosen.form) fold(true);
  };
  const marked = () => {
    const v = view.current;
    return v ? v.state.sliceDoc(v.state.selection.main.from, v.state.selection.main.to) : "";
  };
  /** Puts something where the cursor is, `select` of it selected. A block goes
      after the paragraph, unless it is made of the marked text (`wraps`). */
  const insert = (
    text: string,
    {
      block = false,
      wraps = false,
      select = "",
      needs = "",
    }: { block?: boolean; wraps?: boolean; select?: string; needs?: string },
  ) => {
    const v = view.current;
    if (!v) return;
    v.focus();
    const { doc, selection } = v.state;
    // Not into the details.
    const details = detailsIn(doc.toString());
    const isInside = (at: number) => details && at >= details.from && at < details.to;
    let { from, to } = selection.main;
    if (details && (isInside(from) || isInside(to))) from = to = details.to;
    let line = doc.lineAt(to);
    if (block && !(wraps && from < to)) {
      while (line.text.trim() && line.number < doc.lines && doc.line(line.number + 1).text.trim()) {
        line = doc.line(line.number + 1);
      }
      from = to = line.to;
    }
    // An empty line between it and what is before.
    const before = doc.sliceString(Math.max(0, from - 2), from);
    const gap = "\n".repeat(from ? 2 - (/\n*$/.exec(before)?.[0].length ?? 0) : 0);
    const body = block ? `${gap}${text}\n` : text;
    const extra = needs && missingImport(doc.toString(), needs);
    const at = from + (extra ? extra.length : 0);
    const mark = select ? body.indexOf(select) : -1;
    v.dispatch({
      changes: [
        ...(extra ? [{ from: 0, insert: extra }] : []),
        { from, to, insert: body },
      ],
      selection:
        mark < 0
          ? { anchor: at + body.length - (block ? 1 : 0) }
          : { anchor: at + mark, head: at + mark + select.length },
      scrollIntoView: true,
      userEvent: "input.insert",
    });
  };
  const quoted = (text: string) => text.replace(/["\\]/g, "\\$&");
  const insertPicture = (picture: string) => {
    const alt = t("görselde ne var", "what is in the picture");
    const from = quoted(pathFrom(path, picture, ""));
    insert(`#image("${from}", alt: "${alt}")`, { block: true, select: alt });
  };
  /** Takes in pictures that were dropped or pasted, beside the page. */
  const bring = async (files: File[]) => {
    for (const picture of await takeIn(files, folder)) insertPicture(picture);
  };
  live.current.bring = (files) => void bring(files);
  useEffect(() => {
    const { putting } = get();
    const v = view.current;
    if (!putting || !v) return;
    set({ putting: undefined });
    v.dispatch({ selection: { anchor: v.state.doc.length } });
    insertPicture(putting);
  }, []);

  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "s") {
        const isOurs = event.defaultPrevented;
        event.preventDefault();
        if (!isOurs) live.current.save();
      }
      const isBusy = document.querySelector("dialog[open], .pop, .cm-tooltip, .cm-panel");
      if (event.key === "Escape" && !event.defaultPrevented && !isBusy) setFocus(false);
    };
    addEventListener("keydown", keys);
    return () => removeEventListener("keydown", keys);
  }, []);
  useEffect(() => {
    document.documentElement.toggleAttribute("data-focus", isFocus);
    return () => document.documentElement.removeAttribute("data-focus");
  }, [isFocus]);

  const values = { ...seen?.frontmatter, ...mine };
  const title = typeof values.title === "string" && values.title ? values.title : undefined;
  // What is done to the file is done to all that is written.
  const act: Act = async (kind, pages, lang) => {
    if (isDirty) await save();
    if (live.current.saved === view.current?.state.doc.toString()) setAsking({ kind, pages, lang });
  };
  const original =
    page.lang === facts.seen.lang
      ? undefined
      : facts.seen.pages.find((it) => it.group === page.group && it.lang === facts.seen.lang);
  const same = facts.seen.pages.filter((it) => it.group === page.group && it !== page);
  const errors = remarks.filter((it) => it.isError);
  const first = errors.find((it) => it.from >= 0);
  const stale =
    lost ||
    (seen && !seen.shown
      ? first
        ? t(
            `Önizleme son sağlam halinde duruyor: ${lineOf(text, first.from)}. satırda bir hata var.`,
            `The preview shows its last good state: there is an error in line ${lineOf(text, first.from)}.`,
          )
        : t(
            "Önizleme son sağlam halinde duruyor.",
            "The preview shows its last good state.",
          )
      : undefined);
  const tabs: [Tab, string][] = [
    ["text", t("Yazı", "Text")],
    ["preview", t("Önizleme", "Preview")],
    ["form", t("Bilgiler", "Details")],
  ];

  return (
    <div class="desk-edit" data-show={tab}>
      <div class="bar">
        <div class="crumb">
          <a href="/content">{t("Yazılar", "Pages")}</a>
          <span class="faint"> / </span>
          <h1>{title ?? titleOf(page)}</h1>
          {facts.seen.languages.length > 1 && <span class="faint"> · {language(page.lang)}</span>}
        </div>
        <span class={`mono saved ${isDirty ? "is-amber" : "faint"}`} role="status">
          {isDirty
            ? t("kaydedilmedi", "not saved")
            : saved.at
              ? t(`kayıtlı, ${clock(saved.at)}`, `saved, ${clock(saved.at)}`)
              : t("kayıtlı", "saved")}
        </span>
        <div class="end">
          {!isFocus && (
            <button
              type="button"
              class="btn quiet wide-only"
              aria-pressed={form}
              onClick={() => showForm(!form)}
            >
              {t("Bilgiler", "Details")}
            </button>
          )}
          <button
            type="button"
            class="btn quiet wide-only"
            aria-pressed={isFocus}
            onClick={() => setFocus(!isFocus)}
          >
            {isFocus ? t("Odaktan çık", "Leave focus") : t("Odak", "Focus")}
          </button>
          <button
            type="button"
            class={`btn ${isDirty ? "first" : ""}`}
            onClick={() => void save()}
          >
            {t("Kaydet", "Save")} <kbd>Ctrl S</kbd>
          </button>
          <Menu page={page} facts={facts} act={act} />
        </div>
      </div>
      <div class="seg" role="group" aria-label={t("Görünüm", "View")}>
        {tabs.map(([id, name]) => (
          <button key={id} type="button" aria-pressed={tab === id} onClick={() => setTab(id)}>
            {name}
          </button>
        ))}
      </div>
      <div class="writing">
        <div class={`source ${isComing ? "coming" : ""}`} ref={source} onScroll={follow}>
          {conflict !== undefined && (
            <Conflict
              there={conflict}
              take={take}
              keep={(hash) => void save(hash)}
              gone={() => {
                unsaved.delete(path);
                go("/content");
              }}
            />
          )}
          {(form || tab === "form") && fields && (
            <Form
              page={page}
              facts={facts}
              fields={fields}
              values={values}
              set={setField}
              remarks={remarks}
            >
              <span class="l">{t("Adres", "Address")}</span>
              <div class="v">
                <span class="mono">{seen?.url || page.url}</span>
                <button type="button" class="act" onClick={() => act("move", [page])}>
                  {t("Değiştir", "Change")}
                </button>
              </div>
              {facts.seen.languages.length > 1 && (
                <>
                  <span class="l">{t("Çeviri", "Translation")}</span>
                  <div class="v">
                    {same.map((it) => (
                      <a key={it.path} class="act" href={editing(it.path)}>
                        {language(it.lang)}
                      </a>
                    ))}
                    {missing(page, facts).map((code) => (
                      <button
                        key={code}
                        type="button"
                        class="act"
                        onClick={() => void translate(page, code)}
                      >
                        {t(`${language(code)}: başlat`, `${language(code)}: start`)}
                      </button>
                    ))}
                  </div>
                </>
              )}
            </Form>
          )}
          {fields && !detailsIn(text) && form && (
            <p class="hint lone">
              {t(
                "Bu yazının bilgileri henüz yok; ilk yazdığınızda metnin başına eklenir.",
                "This page has no details yet; the first you write is put at the top of the text.",
              )}
            </p>
          )}
          <div class="insert" role="toolbar" aria-label={t("Ekle", "Insert")}>
            <span class="faint">{t("Ekle", "Insert")}</span>
            <Pop kind="" label={t("Görsel", "Picture")}>
              {(close) => (
                <PicturePicker
                  folder={folder}
                  take={(picture) => {
                    close();
                    if (picture) insertPicture(picture);
                  }}
                />
              )}
            </Pop>
            <Pop kind="" label={t("Bağlantı", "Link")}>
              {(close) => (
                <PagePicker
                  pages={facts.seen.pages.filter((it) => canChange(it) && it.path !== path)}
                  take={(to) => {
                    const words = marked();
                    close();
                    const from = quoted(pathFrom(path, to.path, ""));
                    insert(`#page-link("${from}")[${words || titleOf(to)}]`, {
                      select: words ? "" : titleOf(to),
                      needs: "page-link",
                    });
                  }}
                  outside={(url) => {
                    const words = marked();
                    const name = t("bağlantı", "link");
                    close();
                    insert(`#link("${quoted(url)}")[${words || name}]`, {
                      select: words ? "" : name,
                    });
                  }}
                />
              )}
            </Pop>
            <Pop kind="" label={t("Tablo", "Table")}>
              {(close) => (
                <TablePicker
                  take={(columns, rows) => {
                    close();
                    insert(table(columns, rows), {
                      block: true,
                      select: `${t("Başlık", "Heading")} 1`,
                    });
                  }}
                />
              )}
            </Pop>
            <Pop kind="" label={t("Formül", "Formula")}>
              {(close) => (
                <FormulaPicker
                  take={(formula, block) => {
                    close();
                    insert(block ? `$ ${formula} $` : `$${formula}$`, { block });
                  }}
                />
              )}
            </Pop>
            <button
              type="button"
              onClick={() => {
                const words = marked() || t("kod", "code");
                insert(`\`\`\`typ\n${words}\n\`\`\``, { block: true, wraps: true, select: words });
              }}
            >
              {t("Kod", "Code")}
            </button>
            <button
              type="button"
              onClick={() => {
                const words = marked() || t("Alıntı", "Quote");
                insert(`#quote(block: true)[${words}]`, { block: true, wraps: true, select: words });
              }}
            >
              {t("Alıntı", "Quote")}
            </button>
            <button
              type="button"
              onClick={() => {
                const words = t("Dipnot", "Footnote");
                insert(`#footnote[${words}]`, { select: words });
              }}
            >
              {t("Dipnot", "Footnote")}
            </button>
          </div>
          {others.map((it) => (
            <p key={it} class="stale" role="alert">
              <span>
                <Said text={it} />
              </span>
            </p>
          ))}
          <div class="code" ref={host} />
        </div>
        <p class="foot mono">
          <span>{many(seen?.words ?? page.words, "sözcük", "word", "words")}</span>
          {seen && seen.minutes > 0 && (
            <span class="wide-only">{t(`${digits(seen.minutes)} dk okuma`, `${digits(seen.minutes)} min read`)}</span>
          )}
          <span class="wide-only where">
            {t(
              `satır ${cursor.line}, sütun ${cursor.column}`,
              `line ${cursor.line}, column ${cursor.column}`,
            )}
          </span>
          <label class="switch small">
            <input
              type="checkbox"
              role="switch"
              checked={isAuto}
              onChange={(event) => {
                const { checked } = event.currentTarget;
                localStorage.setItem(AUTOSAVE, checked ? "on" : "off");
                setAuto(checked);
              }}
            />{" "}
            {t("otomatik kaydet", "save automatically")}
          </label>
          <a class="act wide-only" href={`/publish/history/${encodeURI(page.path)}`}>
            {t("geçmişi", "its history")}
          </a>
          {remarks.length > 0 && (
            <button
              type="button"
              class={`act ${errors.length ? "is-red" : ""}`}
              onClick={() => {
                setTab("text");
                if (view.current && !margin.next(view.current)) showForm(true);
              }}
            >
              {errors.length
                ? many(errors.length, "hata", "error", "errors")
                : many(remarks.length, "öneri", "suggestion", "suggestions")}{" "}
              <kbd>F8</kbd>
            </button>
          )}
        </p>
      </div>
      <Preview
        shown={shown}
        pdf={pdf}
        wantPdf={(want) => {
          live.current.wantPdf = want;
          if (want) look();
        }}
        stale={stale}
        original={original}
        at={lead}
        go={toLine}
        follower={follower}
      />
      {asking && (
        <Asked
          {...asking}
          facts={facts}
          close={() => setAsking(undefined)}
        />
      )}
    </div>
  );
}

const lineOf = (text: string, at: number) => text.slice(0, at).split("\n").length;

function table(columns: number, rows: number): string {
  const row = (cell: (i: number) => string) =>
    `  ${Array.from({ length: columns }, (_, i) => `[${cell(i)}]`).join(", ")},`;
  const head = row((i) => `${t("Başlık", "Heading")} ${i + 1}`);
  const rest = Array.from({ length: rows - 1 }, () => row(() => ""));
  return `#table(\n  columns: ${columns},\n  table.header(${head.trim().replace(/,$/, "")}),\n${rest.join("\n")}\n)`;
}

/** The file changed while it was written here too. */
function Conflict({
  there,
  take,
  keep,
  gone,
}: {
  /** As it is on disk; `null` if it is gone. */
  there: TextFile | null;
  take: (there: TextFile) => void;
  keep: (hash: string) => void;
  gone: () => void;
}) {
  return (
    <div class="stale" role="alert">
      <p>
        {there
          ? t(
              "Bu dosya bu arada başka bir yerde değişti. Hangisi kalsın?",
              "This file was changed elsewhere meanwhile. Which one stays?",
            )
          : t("Bu dosya bu arada silindi.", "This file was deleted meanwhile.")}
      </p>
      {there ? (
        <>
          <button type="button" class="act" onClick={() => keep(there.hash)}>
            {t("Buradaki", "The one here")}
          </button>
          <button type="button" class="act" onClick={() => take(there)}>
            {t("Dosyadaki", "The one in the file")}
          </button>
        </>
      ) : (
        <button type="button" class="act" onClick={gone}>
          {t("İçeriğe dön", "Back to the content")}
        </button>
      )}
    </div>
  );
}
