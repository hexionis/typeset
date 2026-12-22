// Writing on the page itself. The text is here, in CodeMirror, whose history
// is undo and redo; the page in the frame says what somebody does on it
// (`typeset-server/src/client/write.js`), and the program turns that into one
// changed range of the text (`typeset_typst::writing`). The compiler's page
// follows.

import { defaultKeymap, history, historyKeymap, indentWithTab, isolateHistory, redo, undo } from "@codemirror/commands";
import { search, searchKeymap } from "@codemirror/search";
import { EditorState } from "@codemirror/state";
import { drawSelection, EditorView, keymap, lineNumbers } from "@codemirror/view";
import { useEffect, useRef, useState } from "preact/hooks";

import {
  ApiError,
  type Block,
  type Change,
  openFile,
  type Page,
  proof,
  saveFile,
  type TextFile,
  writeOn,
} from "./_api";
import { canChange } from "./_changes";
import * as margin from "./_margin";
import { Said } from "./_parts";
import { titleOf, useFacts } from "./_site";
import { explain, t, useStore } from "./_store";
import { clock } from "./_text";
import { typst } from "./_typst";

type View = "page" | "both" | "text";

/** What was written and is not saved waits here while other screens are open. */
const unsaved = new Map<string, { text: string; base: string }>();
addEventListener("beforeunload", (event) => {
  if (unsaved.size) event.preventDefault();
});

export function Write() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const path = at.slice("/write/".length).split("/").map(decodeURIComponent).join("/");
  const page = facts?.seen.pages.find((it) => it.path === path);
  const [file, setFile] = useState<TextFile>();
  const [wrong, setWrong] = useState("");
  useEffect(() => {
    let isLast = true;
    setFile(undefined);
    setWrong("");
    openFile(path).then(
      (file) => isLast && setFile(file),
      (error: unknown) => isLast && setWrong(explain(error)),
    );
    return () => {
      isLast = false;
    };
  }, [path]);
  if (page && canChange(page) && file?.path === path) return <Desk key={path} page={page} file={file} />;
  const isMissing = facts && (wrong || !page || !canChange(page));
  return (
    <div class="write">
      <p class="write-note">
        {isMissing
          ? t("Bu yazı burada açılamıyor. ", "This page cannot be opened here. ")
          : t("Yazı açılıyor.", "The page is being opened.")}
        {isMissing && <a href="/content">{t("Yazılara dön", "Back to the pages")}</a>}
      </p>
    </div>
  );
}

/** What the page and the text agree on; it changes without drawing anything. */
interface Talk {
  /** Grows with every change of the text. */
  version: number;
  /** The text of this version, in blocks; of an older one while it is read. */
  blocks: Block[];
  blocksOf: number;
  /** The version the frame shows, and all changes since. */
  shown: number;
  log: { version: number; change: Range }[];
  /** Whose changes these are: the page knows its own. */
  isQuiet: boolean;
  /** The frame took over a new version. */
  updated?: () => void;
  /** Where somebody writes on the page. */
  caret: number;
  flushes: Map<number, () => void>;
}
type Range = Pick<Change, "start" | "end" | "text">;

function Desk({ page, file }: { page: Page; file: TextFile }) {
  const { path } = page;
  const site = useStore((state) => state.site);
  const lang = useStore((state) => state.lang);
  const lost = useStore((state) => state.lost);
  // The text has the browser's line ends here, and its own in the file.
  const ends = file.text.includes("\r\n") ? "\r\n" : "\n";
  const [start] = useState(() => unsaved.get(path) ?? { text: file.text, base: file.hash });
  const [text, setText] = useState(() => start.text.replaceAll("\r\n", "\n"));
  const [saved, setSaved] = useState({ text: file.text.replaceAll("\r\n", "\n"), at: 0 });
  const [view, setView] = useState<View>("page");
  const [isDark, setDark] = useState(() => matchMedia("(prefers-color-scheme: dark)").matches);
  const [src, setSrc] = useState<string>();
  /** The page can be written on. */
  const [isReady, setReady] = useState(false);
  const [remarks, setRemarks] = useState<margin.Remark[]>([]);
  const [others, setOthers] = useState<string[]>([]);
  const [words, setWords] = useState(0);
  const [said, setSaid] = useState("");
  const [conflict, setConflict] = useState<TextFile | null>();
  const host = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const editor = useRef<EditorView>(null);
  const [draft] = useState(() => crypto.randomUUID().replaceAll("-", ""));
  const talk = useRef<Talk>({
    version: 0,
    blocks: [],
    blocksOf: -1,
    shown: -1,
    log: [],
    isQuiet: false,
    caret: 0,
    flushes: new Map(),
  });
  const live = useRef({ base: start.base, saved: saved.text, isDark, isReady: false, isSaving: false });
  live.current.isDark = isDark;
  const isDirty = text !== saved.text;
  const errors = remarks.filter((it) => it.isError);
  const hasErrors = errors.length > 0 || others.length > 0;

  const tell = (message: object) => {
    if (site && live.current.isReady) {
      frame.current?.contentWindow?.postMessage(message, new URL(site).origin);
    }
  };

  // ---- The page that follows the text. ----

  const looking = useRef({ timer: 0, isBusy: false, isAgain: false });
  const look = (after = 150) => {
    const it = looking.current;
    clearTimeout(it.timer);
    it.timer = window.setTimeout(async () => {
      if (it.isBusy) {
        it.isAgain = true;
        return;
      }
      const v = editor.current;
      if (!v) return;
      it.isBusy = true;
      const { doc } = v.state;
      const { version } = talk.current;
      try {
        const now = await proof(path, doc.toString(), draft);
        if (editor.current !== v) return;
        const isLast = talk.current.version === version;
        if (isLast) {
          talk.current.blocks = now.blocks;
          talk.current.blocksOf = version;
          const found = margin.remarksOf(doc, page, [...now.errors, ...now.warnings]);
          margin.show(v, found.remarks);
          setRemarks(found.remarks);
          setOthers(
            found.others.filter((it) => it.severity === "error").map((it) => margin.said(it.message)),
          );
        }
        if (now.shown) {
          setWords(now.words);
          await showVersion(version, now.shown);
        }
      } catch (error) {
        setSaid(explain(error));
      } finally {
        it.isBusy = false;
        if (it.isAgain) {
          it.isAgain = false;
          look(0);
        }
      }
    }, after);
  };
  /** The frame takes over `version`, before there is another one. */
  const showVersion = async (version: number, shown: string) => {
    const it = talk.current;
    const done = new Promise<void>((updated) => {
      it.updated = updated;
      setTimeout(updated, 8000);
    });
    const isFirst = it.shown < 0;
    if (isFirst) {
      it.shown = version;
      setSrc(shown);
    } else tell({ typeset: "update", version });
    await done;
    it.shown = version;
    it.log = it.log.filter((change) => change.version > version);
  };

  // ---- What is done on the page. ----

  const readBlocks = async () => {
    const v = editor.current;
    const { version, blocksOf } = talk.current;
    if (!v || blocksOf === version) return;
    const { blocks } = await writeOn(v.state.doc.toString());
    if (talk.current.version !== version) return;
    talk.current.blocks = blocks;
    talk.current.blocksOf = version;
  };
  /** The answer to what the page asked with `n`. */
  const answer = (n: number, more: object) =>
    tell({ typeset: "written", n, version: talk.current.version, blocks: talk.current.blocks, ...more });

  const doEdit = async (n: number, version: number, edit: { do: string; parts?: unknown[] }) => {
    const v = editor.current;
    if (!v) return;
    const { doc } = v.state;
    if (version !== talk.current.version) {
      await readBlocks();
      return answer(n, { refused: "later" });
    }
    const { change, refused, blocks } = await writeOn(doc.toString(), edit);
    if (v.state.doc !== doc) {
      await readBlocks();
      return answer(n, { refused: "later" });
    }
    if (!change) return answer(n, { refused });
    const isTyping = edit.do === "replace" && edit.parts?.length === 1;
    talk.current.isQuiet = true;
    if (change.start !== change.end || change.text) {
      v.dispatch({
        changes: { from: change.start, to: change.end, insert: change.text },
        userEvent: isTyping ? "input.type" : "input",
        annotations: isTyping ? [] : isolateHistory.of("full"),
      });
    }
    talk.current.isQuiet = false;
    talk.current.blocks = blocks;
    talk.current.blocksOf = talk.current.version;
    answer(n, { change });
  };
  const travel = async (n: number, isUndo: boolean) => {
    const v = editor.current;
    if (!v) return;
    const before = v.state.doc.toString();
    talk.current.isQuiet = true;
    const isDone = (isUndo ? undo : redo)(v);
    talk.current.isQuiet = false;
    if (!isDone) return answer(n, { refused: "nothing" });
    const change = difference(before, v.state.doc.toString());
    tell({ typeset: "changed", version: talk.current.version, change });
    await readBlocks();
    const caret = change.start + change.text.length;
    if (n >= 0) answer(n, { caret });
    else tell({ typeset: "changed", version: talk.current.version, blocks: talk.current.blocks, caret });
  };
  /** Everything typed on the page is in the text. */
  const flush = () =>
    new Promise<void>((done) => {
      if (!live.current.isReady) return done();
      const n = Date.now() + Math.random();
      talk.current.flushes.set(n, done);
      setTimeout(done, 3000);
      tell({ typeset: "flush", n });
    });

  useEffect(() => {
    if (!site) return;
    const hear = ({ source, origin, data }: MessageEvent) => {
      if (source !== frame.current?.contentWindow || origin !== new URL(site).origin) return;
      const it = talk.current;
      switch (data?.typeset) {
        case "ready": {
          live.current.isReady = true;
          tell({ typeset: "theme", dark: live.current.isDark });
          void readBlocks().then(() => {
            tell({
              typeset: "write",
              version: it.version,
              shown: it.shown,
              blocks: it.blocks,
              log: it.log,
              words: {
                field: t("Yazının bu bölümü", "This part of the page"),
                hint: t("Yazmaya başlayın", "Start writing"),
              },
            });
            it.updated?.();
            setReady(true);
          });
          break;
        }
        case "updated":
          it.updated?.();
          break;
        case "edit":
          doEdit(data.n, data.version, data.edit).catch((error: unknown) => {
            // It is still on the page and is sent again.
            setSaid(explain(error));
            setTimeout(() => answer(data.n, { refused: "later" }), 1000);
          });
          break;
        case "undo":
        case "redo":
          void travel(data.n, data.typeset === "undo");
          break;
        case "caret":
          it.caret = data.place;
          showCaret();
          break;
        case "save":
          void save();
          break;
        case "refused":
          setSaid(
            t(
              "Bu burada yazılamıyor. Typst görünümünde deneyebilirsiniz.",
              "This cannot be written here. You can try it in the Typst view.",
            ),
          );
          break;
        case "flushed":
          it.flushes.get(data.n)?.();
          it.flushes.delete(data.n);
          break;
      }
    };
    addEventListener("message", hear);
    return () => removeEventListener("message", hear);
  }, [site, lang]);
  useEffect(() => tell({ typeset: "theme", dark: isDark }), [isDark]);
  /** The text beside the page goes along with it. */
  const showCaret = () => {
    const v = editor.current;
    const place = Math.min(talk.current.caret, v?.state.doc.length ?? 0);
    v?.dispatch({ effects: EditorView.scrollIntoView(place, { y: "center" }) });
  };
  useEffect(() => {
    if (view === "both") showCaret();
  }, [view]);

  // ---- The text. ----

  useEffect(() => {
    if (!host.current) return;
    const v = new EditorView({
      parent: host.current,
      state: EditorState.create({
        doc: editor.current?.state.doc ?? text,
        extensions: [
          lineNumbers(),
          history(),
          drawSelection(),
          search({ top: true }),
          EditorView.lineWrapping,
          EditorView.cspNonce.of(
            document.querySelector<HTMLMetaElement>('meta[name="typeset-nonce"]')?.content ?? "",
          ),
          EditorView.contentAttributes.of({
            "aria-label": t("Typst metni", "Typst text"),
            spellcheck: "true",
            lang: page.lang,
          }),
          typst,
          margin.margin,
          keymap.of([
            {
              key: "Mod-s",
              preventDefault: true,
              run: () => {
                void save();
                return true;
              },
            },
            ...searchKeymap,
            ...defaultKeymap,
            ...historyKeymap,
            indentWithTab,
          ]),
          EditorView.updateListener.of((update) => {
            if (!update.docChanged) return;
            const it = talk.current;
            it.version += 1;
            const now = update.state.doc.toString();
            const change = difference(update.startState.doc.toString(), now);
            it.log.push({ version: it.version, change });
            setText(now);
            setSaid("");
            keep(now);
            look();
            if (it.isQuiet) return;
            const { version } = it;
            tell({ typeset: "changed", version, change });
            void readBlocks().then(() => {
              if (it.version === version) tell({ typeset: "changed", version, blocks: it.blocks });
            });
          }),
        ],
      }),
    });
    editor.current = v;
    look(0);
    return () => v.destroy();
  }, [lang]);
  useEffect(
    () => () => {
      clearTimeout(looking.current.timer);
      editor.current = null;
    },
    [],
  );

  // ---- Saving. ----

  const keep = (now: string) => {
    if (now === live.current.saved) unsaved.delete(path);
    else unsaved.set(path, { text: now, base: live.current.base });
  };
  const save = async (over?: string) => {
    await flush();
    const it = live.current;
    const now = editor.current?.state.doc.toString();
    if (now === undefined || it.isSaving || (now === it.saved && !over)) return;
    it.isSaving = true;
    try {
      it.base = await saveFile(path, now.replaceAll("\n", ends), over ?? it.base);
      it.saved = now;
      setSaved({ text: now, at: Date.now() });
      setConflict(undefined);
      keep(editor.current?.state.doc.toString() ?? now);
    } catch (error) {
      if (error instanceof ApiError && error.code === "conflict") setConflict(error.current);
      else setSaid(explain(error));
    } finally {
      it.isSaving = false;
    }
  };
  const take = (there: TextFile) => {
    const v = editor.current;
    const now = there.text.replaceAll("\r\n", "\n");
    Object.assign(live.current, { base: there.hash, saved: now });
    setSaved({ text: now, at: 0 });
    setConflict(undefined);
    if (v) v.dispatch({ changes: { from: 0, to: v.state.doc.length, insert: now } });
    unsaved.delete(path);
  };
  useEffect(() => {
    if (!isDirty || hasErrors || conflict !== undefined) return;
    const timer = setTimeout(() => void save(), 1500);
    return () => clearTimeout(timer);
  }, [text, isDirty, hasErrors, conflict]);

  // ---- The screen. ----

  /** Undo and redo from here: the page did not ask for them. */
  const act = (isUndo: boolean) => void flush().then(() => travel(-1, isUndo));
  const state = conflict !== undefined
    ? t("Dosya başka yerde değişti", "The file changed elsewhere")
    : hasErrors && isDirty
      ? t("Hata düzelince kaydedilir", "Saved once the error is corrected")
      : isDirty
        ? t("Kaydediliyor", "Being saved")
        : saved.at
          ? t(`Kaydedildi, ${clock(saved.at)}`, `Saved, ${clock(saved.at)}`)
          : t("Kayıtlı", "Saved");
  const views: [View, string][] = [
    ["page", t("Sayfa", "Page")],
    ["both", t("Yan yana", "Side by side")],
    ["text", "Typst"],
  ];
  const [first] = errors;
  return (
    <div class="write" data-view={view}>
      <header class="write-top">
        <a class="write-back" href="/content" aria-label={t("Yazılara dön", "Back to the pages")}>
          <Arrow d="M19 12H5m6-6-6 6 6 6" />
        </a>
        <h1>{titleOf(page)}</h1>
        <p class="write-state" role="status" data-dirty={isDirty}>
          {state}
        </p>
        <div class="write-group">
          <button type="button" aria-label={t("Geri al", "Undo")} onClick={() => act(true)}>
            <Arrow d="M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3" />
          </button>
          <button type="button" aria-label={t("Yinele", "Redo")} onClick={() => act(false)}>
            <Arrow d="m15 14 5-5-5-5m5 5H10a6 6 0 0 0 0 12h3" />
          </button>
        </div>
        <div class="write-seg" role="group" aria-label={t("Görünüm", "View")}>
          {views.map(([id, name]) => (
            <button key={id} type="button" aria-pressed={view === id} data-id={id} onClick={() => setView(id)}>
              {name}
            </button>
          ))}
        </div>
        <button type="button" class="write-dark" aria-pressed={isDark} onClick={() => setDark(!isDark)}>
          {t("Koyu sayfa", "Dark page")}
        </button>
        <button type="button" class="write-save" disabled={!isDirty} onClick={() => void save()}>
          {t("Kaydet", "Save")}
        </button>
      </header>
      {conflict !== undefined && (
        <div class="write-alert" role="alert">
          <p>
            {conflict
              ? t(
                  "Bu dosya bu arada başka bir yerde değişti. Hangisi kalsın?",
                  "This file was changed elsewhere meanwhile. Which one stays?",
                )
              : t("Bu dosya bu arada silindi.", "This file was deleted meanwhile.")}
          </p>
          {conflict && (
            <>
              <button type="button" onClick={() => void save(conflict.hash)}>
                {t("Buradaki", "The one here")}
              </button>
              <button type="button" onClick={() => take(conflict)}>
                {t("Dosyadaki", "The one in the file")}
              </button>
            </>
          )}
        </div>
      )}
      <main class="write-room">
        <div class="write-page" aria-busy={!isReady}>
          {site && src && (
            <iframe
              ref={frame}
              title={t("Sayfa", "Page")}
              src={new URL(src, site).href}
              sandbox="allow-same-origin allow-scripts"
              style={{ colorScheme: isDark ? "dark" : "light" }}
            />
          )}
          {!src && !hasErrors && (
            <p class="write-note">{t("Sayfa hazırlanıyor.", "The page is being made.")}</p>
          )}
        </div>
        <div class="write-text code" ref={host} />
      </main>
      <footer class="write-foot">
        {lost || said ? (
          <p role="alert">{said || t("Program yanıt vermiyor.", "The program does not answer.")}</p>
        ) : hasErrors ? (
          <p role="alert" class="write-wrong">
            <Said text={first ? first.text : (others[0] ?? "")} />
            {first && (
              <button
                type="button"
                onClick={() => {
                  if (view === "page") setView("both");
                  const v = editor.current;
                  if (v) requestAnimationFrame(() => margin.jump(v, first.from));
                }}
              >
                {t("Yerini göster", "Show where")}
              </button>
            )}
          </p>
        ) : (
          <p>{t(`${words} sözcük`, `${words} words`)}</p>
        )}
      </footer>
    </div>
  );
}

const Arrow = ({ d }: { d: string }) => (
  <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
    <path d={d} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
  </svg>
);

/** The smallest change that makes `before` into `after`. */
function difference(before: string, after: string): Range {
  const most = Math.min(before.length, after.length);
  let start = 0;
  while (start < most && before[start] === after[start]) start += 1;
  let end = 0;
  while (end < most - start && before.at(-1 - end) === after.at(-1 - end)) end += 1;
  return { start, end: before.length - end, text: after.slice(start, after.length - end) };
}
