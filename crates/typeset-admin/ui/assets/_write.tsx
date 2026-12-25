// Writing on the page itself. The text is here, in CodeMirror, whose history
// is undo and redo; the page in the frame says what somebody does on it
// (`typeset-server/src/client/write.js`), and the program turns that into one
// changed range of the text (`typeset_typst::writing`). The compiler's page
// follows.

import { defaultKeymap, history, historyKeymap, indentWithTab, isolateHistory, redo, undo } from "@codemirror/commands";
import { EditorState } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import type { ComponentChildren } from "preact";
import { useEffect, useMemo, useRef, useState } from "preact/hooks";

import { About } from "./_about";
import {
  ApiError,
  type Bar,
  type Block,
  type Change,
  type Note,
  notesOf,
  openFile,
  type Page,
  pictures,
  proof,
  type Proof,
  savedText,
  saveFile,
  saveNotes,
  saves,
  sourcesOf,
  type TextFile,
  writeOn,
} from "./_api";
import { type Act, Asked, type Asking, canChange, Menu } from "./_changes";
import { foldDetails, keys, source as code } from "./_code";
import { type Parts, type Spot, TextMap } from "./_map";
import * as margin from "./_margin";
import { Dialog, Mark, Said } from "./_parts";
import { aboutPart, barInWords, compare, type Difference, PastPage, TimeStrip, whenIn, Words } from "./_past";
import { type Card, newNote, NoteCard, RemarkCard, settled, Side } from "./_side";
import { Lost } from "./_shell";
import { type Facts, pathFrom, titleOf, useFacts } from "./_site";
import { explain, get, go as goTo, say, set, t, useStore } from "./_store";
import { Bubble, type Looks, PartPanel, type Run, Strip, Tools } from "./_strip";
import { clock, language, many } from "./_text";
import { missingImport } from "./_typst";
import { hasFiles, takeIn } from "./_upload";

type View = "page" | "both" | "text";

/** What was written and is not saved waits here while other screens are open. */
const unsaved = new Map<string, { text: string; base: string }>();
/** Something written in a note is not kept yet. */
let isNoting = false;
addEventListener("beforeunload", (event) => {
  if (unsaved.size || isNoting) event.preventDefault();
});

const AUTOSAVE = "typeset-autosave";

export function Write() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const path = at.slice("/edit/".length).split("/").map(decodeURIComponent).join("/");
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
  if (facts && page && canChange(page) && file?.path === path) return <Desk key={path} page={page} facts={facts} file={file} />;
  // A page that is new is in the file before it is in the site.
  const isMissing = facts && (wrong || (page ? !canChange(page) : !file));
  return (
    <main class="write">
      <Lost />
      <div class="write-note">
        {!isMissing || (!page && !wrong) ? (
          <p>{t("Yazı açılıyor.", "The page is being opened.")}</p>
        ) : (
          <>
            <h1>
              {page && !canChange(page)
                ? t("Bu sayfa bir veri dosyasından üretiliyor.", "This page is made from a data file.")
                : t("Bu yazı yok.", "There is no such page.")}
            </h1>
            <p>
              <a href="/content">{t("Yazılara dön", "Back to the pages")}</a>{" "}
              <a href="/content/trash">{t("Çöp kutusuna bak", "Look in the trash")}</a>
            </p>
          </>
        )}
      </div>
    </main>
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

function Desk({ page, facts, file }: { page: Page; facts: Facts; file: TextFile }) {
  const { path } = page;
  const pages = facts.seen.pages.filter((it) => it.path !== path);
  const site = useStore((state) => state.site);
  const lang = useStore((state) => state.lang);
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
  /** What is known of the page; its words are those of the last that could be made. */
  const [seen, setSeen] = useState<Pick<Proof, "words" | "minutes" | "url" | "frontmatter">>({ url: page.url, words: page.words, minutes: 0, frontmatter: null });
  const [isAuto, setAuto] = useState(() => localStorage.getItem(AUTOSAVE) !== "off");
  const [asking, setAsking] = useState<Asking>();
  /** The width of the page, as on a phone; without one as wide as there is room. */
  const [width, setWidth] = useState<number>();
  /** The page this one is a translation of. */
  const original = page.lang === facts.seen.lang ? undefined : facts.seen.pages.find((it) => it.group === page.group && it.lang === facts.seen.lang);
  const [isBeside, setBeside] = useState(page.draft && original !== undefined && matchMedia("(min-width: 1000px)").matches);
  const [said, setSaid] = useState("");
  const [conflict, setConflict] = useState<TextFile | null>();
  /** What is selected on the page. */
  const [looks, setLooks] = useState<Looks | null>(null);
  const [looksOf, setLooksOf] = useState(0);
  /** The part whose Typst is open, or whose panel was closed. */
  const [panel, setPanel] = useState<{ start?: number; isSource: boolean }>();
  const isSmall = useMedia("(max-width: 860px)");
  const hasMap = useMedia("(min-width: 1000px)");
  const hasSide = useMedia("(min-width: 1240px)");
  /** What is in the text now, and where that is on the page. */
  const [parts, setParts] = useState<Parts>({ text: "", blocks: [] });
  const [spots, setSpots] = useState<Spot[]>([]);
  const [scroll, setScroll] = useState({ y: 0, height: 0 });
  const [sheet, setSheet] = useState<"map" | "side" | "time" | "about">();
  /** What was just done, with a way back. */
  const [told, setTold] = useState<{ text: string; undo: () => void }>();
  const room = useRef<HTMLDivElement>(null);
  const host = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const editor = useRef<EditorView>(null);
  const [draft] = useState(() => crypto.randomUUID().replaceAll("-", ""));
  /** The version the remarks are about. */
  const remarksOf = useRef(-1);
  const [notes, setNotes] = useNotes(path, setSaid);
  /** The note that is new. */
  const ownNote = useRef("");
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
  const live = useRef({ base: start.base, saved: saved.text, isDark, isReady: false, isSaving: false, sent: "", names: { pages: [] as [string, string][], pictures: [] as string[] }, leave: () => {}, bring: (_files: File[], _after?: number) => {} });
  live.current.isDark = isDark;
  live.current.names.pages = pages.filter(canChange).map((it) => [pathFrom(path, it.path, ""), titleOf(it)]);
  const [tries, setTries] = useState(0);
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
          know(now.blocks);
          const found = margin.remarksOf(doc, page, [...now.errors, ...now.warnings]);
          margin.show(v, found.remarks);
          remarksOf.current = version;
          setRemarks(found.remarks);
          setOthers(
            found.others
              .filter((it) => it.severity === "error")
              .map(({ message, location }) => (location ? `\`${location.file}\`, ${location.line}: ${margin.said(message)}` : margin.said(message))),
          );
          find(now.blocks, now.shown !== null);
        }
        setSeen((before) => {
          const { words, minutes } = now.shown ? now : before;
          return { words, minutes, url: now.url || before.url, frontmatter: now.frontmatter ?? before.frontmatter };
        });
        if (now.shown) {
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
  /** What is shown as soon as the page has it. */
  const toShow = useRef<number>(undefined);
  /** Goes to the line an address names, `/edit/content/a.typ#12`: on the page,
      or in the text if it is not to be seen there. */
  const line = useRef(Number(location.hash.slice(1)));
  const find = (blocks: Block[], isShown: boolean) => {
    const v = editor.current;
    const n = line.current;
    line.current = 0;
    if (!v || !n || n > v.state.doc.lines) return;
    const { from, to } = v.state.doc.line(n);
    const block = blocks.find((it) => it.start <= to && it.end >= from);
    if (isShown && block) toShow.current = block.start;
    else openAt(from);
  };
  /** Shows a place in the text. */
  const openAt = (place: number) => {
    setView((view) => (view === "page" ? (isSmall ? "text" : "both") : view));
    talk.current.caret = place;
    requestAnimationFrame(() => editor.current && margin.jump(editor.current, place));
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
    if (toShow.current !== undefined && it.version === version) {
      tell({ typeset: "show", start: toShow.current });
      toShow.current = undefined;
    }
  };

  // ---- What is done on the page. ----

  /** `blocks` are those of the text as it is. */
  const know = (blocks: Block[]) => {
    const it = talk.current;
    it.blocks = blocks;
    it.blocksOf = it.version;
    setParts({ text: editor.current?.state.doc.toString() ?? "", blocks });
  };
  const readBlocks = async () => {
    const v = editor.current;
    const { version, blocksOf } = talk.current;
    if (!v || blocksOf === version) return;
    const { blocks } = await writeOn(v.state.doc.toString());
    if (talk.current.version !== version) return;
    know(blocks);
  };
  /** The answer to what the page asked with `n`. */
  const answer = (n: number, more: object) =>
    tell({ typeset: "written", n, version: talk.current.version, blocks: talk.current.blocks, ...more });

  const doEdit = async (n: number, version: number, asked: Edit, isLook: boolean) => {
    const v = editor.current;
    if (!v) return;
    const { doc } = v.state;
    if (version !== talk.current.version) {
      await readBlocks();
      return answer(n, { refused: "later" });
    }
    // A link to a page needs its command; the edit is asked for again after it.
    const needs =
      JSON.stringify(asked.parts ?? "").includes('"typeset-page:') && missingImport(doc.toString(), "page-link");
    if (needs) {
      v.dispatch({ changes: { from: 0, insert: needs }, annotations: isolateHistory.of("full") });
      await readBlocks();
      return answer(n, { refused: "later" });
    }
    const { copy, ...edit } = asked;
    if (copy !== undefined) {
      const block = talk.current.blocks.find((it) => it.start === copy);
      // One name cannot stand for two.
      const text = block && doc.sliceString(block.start, block.end).replace(/\s*<[\p{L}\p{N}_:.-]+>$/u, "");
      edit.parts = [{ kind: "typst", runs: [{ text }] }];
    }
    const { change, refused, blocks } = await writeOn(doc.toString(), edit);
    if (v.state.doc !== doc) {
      await readBlocks();
      return answer(n, { refused: "later" });
    }
    if (!change) return answer(n, { refused });
    const isTyping = !isLook && edit.do === "replace" && edit.parts?.length === 1;
    talk.current.isQuiet = true;
    if (change.start !== change.end || change.text) {
      v.dispatch({
        changes: { from: change.start, to: change.end, insert: change.text },
        userEvent: isTyping ? "input.type" : "input",
        annotations: isTyping ? [] : isolateHistory.of("full"),
      });
    }
    talk.current.isQuiet = false;
    know(blocks);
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
          setLooks(null);
          tell({ typeset: "theme", dark: live.current.isDark });
          void readBlocks().then(() => {
            tell({
              typeset: "write",
              version: it.version,
              shown: it.shown,
              blocks: it.blocks,
              blocksOf: it.blocksOf,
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
          doEdit(data.n, data.version, data.edit, data.isLook).catch((error: unknown) => {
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
        case "places":
          setSpots(data.spots);
          setScroll({ y: data.y, height: data.height });
          break;
        case "scroll":
          setScroll({ y: data.y, height: data.height });
          break;
        case "looks":
          setLooks(data.looks);
          setLooksOf(data.version);
          break;
        case "ask":
          room.current?.parentElement?.querySelector<HTMLElement>(`.strip .opens.${data.name}`)?.click();
          break;
        case "files":
          live.current.bring(data.files, data.after);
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
          code(() => live.current.names, page.lang),
          history(),
          keymap.of([
            {
              key: "Mod-s",
              preventDefault: true,
              run: () => {
                void save();
                return true;
              },
            },
            ...keys,
            ...defaultKeymap,
            ...historyKeymap,
            // Esc and then Tab leaves the text.
            indentWithTab,
          ]),
          EditorView.domEventHandlers({
            paste({ clipboardData }) {
              const files = [...(clipboardData?.files ?? [])];
              // A table copied from a program is a picture too: its text is meant.
              if (!files.length || clipboardData?.types.includes("text/plain")) return false;
              live.current.bring(files);
              return true;
            },
            drop(event, view) {
              if (!hasFiles(event)) return false;
              event.preventDefault();
              const at = view.posAtCoords({ x: event.clientX, y: event.clientY });
              live.current.bring([...(event.dataTransfer?.files ?? [])], at ?? undefined);
              return true;
            },
          }),
          EditorView.updateListener.of((update) => {
            if (!update.docChanged) return;
            const it = talk.current;
            it.version += 1;
            const now = update.state.doc.toString();
            const change = difference(update.startState.doc.toString(), now);
            it.log.push({ version: it.version, change });
            setText(now);
            setSaid("");
            setTold(undefined);
            setNotes((notes) => notes.map((it) => ({ ...it, start: update.changes.mapPos(it.start, -1) })));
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
    foldDetails(v);
    editor.current = v;
    look(0);
    return () => v.destroy();
  }, [lang]);
  useEffect(
    () => () => {
      clearTimeout(looking.current.timer);
      live.current.leave();
      editor.current = null;
    },
    [],
  );
  useEffect(() => {
    pictures().then(
      (all) => {
        live.current.names.pictures = all.map((it) => pathFrom(path, it, ""));
      },
      () => {},
    );
  }, [facts.seen]);

  // ---- Saving. ----

  const keep = (now: string) => {
    if (now === live.current.saved) unsaved.delete(path);
    else unsaved.set(path, { text: now, base: live.current.base });
  };
  const save = async (over?: string) => {
    await flush();
    const it = live.current;
    const now = editor.current?.state.doc.toString();
    if (now === undefined || it.isSaving) return;
    if (now === it.saved && !over) return setSaid("");
    it.isSaving = true;
    it.sent = now;
    try {
      it.base = await saveFile(path, now.replaceAll("\n", ends), over ?? it.base);
      it.saved = now;
      setSaved({ text: now, at: Date.now() });
      setConflict(undefined);
      setSaid("");
      keep(editor.current?.state.doc.toString() ?? now);
    } catch (error) {
      if (error instanceof ApiError && error.code === "conflict") setConflict(error.current);
      else {
        setSaid(explain(error));
        setTries((tries) => tries + 1);
      }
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
    // Only what differs: the places of the notes go along.
    const { start, end, text } = difference(v?.state.doc.toString() ?? now, now);
    v?.dispatch({ changes: { from: start, to: end, insert: text } });
    unsaved.delete(path);
  };
  useEffect(() => {
    if (!isAuto || !isDirty || hasErrors || conflict !== undefined) return;
    const timer = setTimeout(() => void save(), 1500);
    return () => clearTimeout(timer);
    // `saved`: what was typed during a slow save is saved after it; `tries`:
    // a save that did not work is tried again.
  }, [text, saved, tries, isAuto, isDirty, hasErrors, conflict]);
  /** What was written last is saved also when another screen opens. */
  live.current.leave = () => {
    const last = unsaved.get(path);
    if (!last) return;
    const isKept = () =>
      say(t(`${titleOf(page)} kaydedilmedi, ama yazdıklarınız duruyor.`, `${titleOf(page)} is not saved, but what you wrote is kept.`));
    if (!isAuto || hasErrors || conflict !== undefined || live.current.isSaving) return isKept();
    saveFile(path, last.text.replaceAll("\n", ends), last.base).then(
      () => unsaved.get(path) === last && unsaved.delete(path),
      isKept,
    );
  };
  // Somebody else changed the file: without changes of one's own, that is it.
  const built = useStore((state) => state.builds?.builds[0]?.at);
  useEffect(() => {
    if (!built) return;
    const { base } = live.current;
    openFile(path).then(
      async (there) => {
        await flush();
        const now = editor.current?.state.doc.toString();
        // Saved meanwhile: what was read may be from before that.
        if (live.current.base !== base || live.current.isSaving) return;
        if (there.hash === base || now === undefined) return;
        const text = there.text.replaceAll("\r\n", "\n");
        if (text === live.current.sent || text === now) {
          // It is one's own save, whose answer got lost.
          Object.assign(live.current, { base: there.hash, saved: text });
          setSaved({ text, at: Date.now() });
          setSaid("");
          keep(now);
          return;
        }
        if (now === live.current.saved) take(there);
        else setConflict(there);
      },
      () => {},
    );
    look();
  }, [built]);

  // ---- The buttons. ----

  const run: Run = (name, value) => {
    // Somebody still writes in the panel of the part.
    if (name !== "write" || !looks?.isPicked) frame.current?.contentWindow?.focus();
    tell({ typeset: "do", name, value });
  };
  /** An edit that is not made on the page itself: why not, or where it is. */
  const make = async (edit: object): Promise<{ refused?: string; change?: Change }> => {
    const v = editor.current;
    if (!v) return { refused: "later" };
    const { doc } = v.state;
    const { change, refused } = await writeOn(doc.toString(), edit);
    if (editor.current !== v || v.state.doc !== doc) return { refused: "later" };
    if (change) {
      v.dispatch({
        changes: { from: change.start, to: change.end, insert: change.text },
        annotations: isolateHistory.of("full"),
      });
    }
    return { refused, change };
  };
  const folder = path.slice(0, path.lastIndexOf("/"));
  /** Puts pictures after the part where `place` is, else where somebody writes. */
  const putIn = async (list: string[], place = looks?.start) => {
    for (const picture of list.reverse()) {
      const text = `#image("${pathFrom(path, picture, "").replace(/["\\]/g, "\\$&")}", alt: "")`;
      for (let i = 0; i < 5; i += 1) {
        await flush();
        await readBlocks();
        const { blocks } = talk.current;
        const block = blocks.find((it) => place !== undefined && place >= it.start && place <= it.end) ?? blocks.at(-1);
        const { refused, change } = await make({ do: "insert", after: block?.start ?? null, parts: [{ kind: "typst", runs: [{ text }] }] });
        if (change) toShow.current = change.start;
        if (refused !== "later") break;
      }
    }
  };
  live.current.bring = (files, place) => void takeIn(files, folder).then((list) => putIn(list, place));
  useEffect(() => {
    const { putting } = get();
    if (!putting) return;
    set({ putting: undefined });
    void putIn([putting], Number.MAX_SAFE_INTEGER);
  }, []);
  const citing = {
    list: async () => {
      await flush();
      return sourcesOf(path, editor.current?.state.doc.toString() ?? "");
    },
    /** Without the file among the page's sources there is no such name. */
    cite: async (key: string, file: string): Promise<void> => {
      const { refused } = await make({ do: "cite", file });
      if (refused === "later") return editor.current ? citing.cite(key, file) : undefined;
      if (refused === "unsaid") {
        setSaid(t("Kaynakça Typst görünümünde yazılmış; dosyayı oraya ekleyin.", "The list of sources is written in Typst; add the file there."));
        return;
      }
      run("atom", `@${key}`);
    },
  };
  /** Its own text; the last one while the page and the text differ in version. */
  const own = useRef("");
  if (looks?.start === undefined || looks.end === undefined) own.current = "";
  else if (looksOf === talk.current.version) own.current = text.slice(looks.start, looks.end);
  const source = own.current;
  const isShowing = looks !== null && !looks.isHeld && (looks.isPicked || looks.atom !== undefined);
  const isSource = panel?.isSource === true && panel.start === looks?.start;
  const isClosed = panel?.isSource === false && panel.start === looks?.start;
  // What was closed opens again with the next click.
  const chosen = looks?.isPicked || looks?.atom ? looks.start : undefined;
  useEffect(() => {
    if (panel && !panel.isSource && panel.start !== chosen) setPanel(undefined);
  }, [chosen]);
  const area = room.current?.querySelector(".write-page")?.getBoundingClientRect();
  const part = looks?.part;
  /** A phone's keyboard takes its room from the page. */
  const [height, setHeight] = useState<number>();
  useEffect(() => {
    const seen = window.visualViewport;
    if (!seen) return;
    const fit = () => setHeight(seen.height < innerHeight - 1 ? seen.height : undefined);
    seen.addEventListener("resize", fit);
    return () => seen.removeEventListener("resize", fit);
  }, []);
  const strip = { looks, run, pages, path, folder, citing: { list: citing.list, cite: (key: string, file: string) => void citing.cite(key, file) } };

  /** Undo and redo from here: the page did not ask for them. */
  const act = (isUndo: boolean) => void flush().then(() => travel(-1, isUndo));
  const ownKeys = useRef<(event: KeyboardEvent) => void>(undefined);
  ownKeys.current = (event) => {
    if (!(event.ctrlKey || event.metaKey) || event.altKey || event.defaultPrevented) return;
    const key = event.key.toLowerCase();
    if (key === "s") {
      event.preventDefault();
      void save();
    }
    // In a field it is about that field.
    const isField = (event.target as Element).matches("input:not([type=range]), textarea, [contenteditable]");
    if (isField || document.querySelector("dialog[open]") || !/^[zy]$/.test(key)) return;
    event.preventDefault();
    act(key === "z" && !event.shiftKey);
  };
  useEffect(() => {
    const press = (event: KeyboardEvent) => ownKeys.current?.(event);
    addEventListener("keydown", press);
    return () => removeEventListener("keydown", press);
  }, []);
  /** What is done to the file is done to all that is written. */
  const ask: Act = async (kind, pages, lang) => {
    if (isDirty) await save();
    if (live.current.saved === editor.current?.state.doc.toString()) setAsking({ kind, pages, lang });
  };
  /** The text as a PDF, in a tab of its own: a browser shows none in a sandbox. */
  const print = async () => {
    const tab = open("", "_blank");
    try {
      await flush();
      const now = await proof(path, editor.current?.state.doc.toString() ?? "", `${draft.slice(0, 31)}p`, true);
      if (now.shown && site && tab) tab.location = new URL(now.shown, site).href;
      else {
        tab?.close();
        setSaid(t("Yazıda bir hata var; PDF'i düzelince açılır.", "There is an error in the text; the PDF opens once it is corrected."));
      }
    } catch (error) {
      tab?.close();
      setSaid(explain(error));
    }
  };

  // ---- The map. ----

  const go = (start: number) => {
    setSheet(undefined);
    if (past) setTarget({ start });
    else tell({ typeset: "show", start });
  };
  const carry = async (start: number, before: number | null) => {
    const old = parts.blocks;
    const [from, to] = [start, before].map((at) => old.findIndex((it) => it.start === at)) as [number, number];
    // What was typed last may have moved them.
    await flush();
    await readBlocks();
    const { blocks } = talk.current;
    const [block, next] = [blocks[from], blocks[to]];
    if (!block || blocks.length !== old.length) return;
    const { refused, change } = await make({ do: "carry", block: block.start, to: next?.start ?? null });
    if (refused === "unsaid") {
      setSaid(
        t(
          "Aradaki bir Typst ayarı altındakiler için geçerli; oraya taşınamıyor.",
          "A Typst setting in between holds for what is below it; it cannot be moved there.",
        ),
      );
    }
    if (!change) return;
    toShow.current = undefined;
    await readBlocks();
    toShow.current = talk.current.blocks.find((it) => it.start <= (change.fields[0] ?? 0) && it.end >= (change.fields[0] ?? 0))?.start;
    const text = block.level ? t("Bölüm taşındı.", "The section was moved.") : t("Parça taşındı.", "The part was moved.");
    setTold({ text, undo: () => act(true) });
  };

  // ---- The past. ----

  const [bars, setBars] = useState<Bar[]>([]);
  const [past, setPast] = useState<{ at: number; parts?: Parts }>();
  const [pastSpots, setPastSpots] = useState<Spot[]>([]);
  const [pastScroll, setPastScroll] = useState({ y: 0, height: 0 });
  const [target, setTarget] = useState<{ start: number }>();
  useEffect(() => {
    saves(path).then(setBars, () => {});
  }, [saved.at, built]);
  const wantedAt = useRef<number>(undefined);
  const goBack = async (at?: number) => {
    wantedAt.current = at;
    if (at === undefined) return setPast(undefined);
    if (!past) {
      await flush();
      // The keys are not for the page as it is now.
      if (document.activeElement === frame.current) document.querySelector<HTMLElement>(".time input")?.focus();
    }
    setView("page");
    setPast((past) => ({ ...past, at }));
    try {
      const text = (await savedText(path, at)).replaceAll("\r\n", "\n");
      const { blocks } = await writeOn(text);
      if (wantedAt.current === at) setPast({ at, parts: { text, blocks } });
    } catch (error) {
      setSaid(explain(error));
      if (wantedAt.current === at) setPast(undefined);
    }
  };
  const then = past?.parts;
  const differences = useMemo(() => (then ? compare(then, parts) : []), [then, parts]);
  /** The whole text as it was; what it is now stays in the past. */
  const restore = async () => {
    const v = editor.current;
    if (!v || !then) return;
    if (isDirty) await save();
    while (live.current.isSaving) await new Promise((done) => setTimeout(done, 50));
    const now = v.state.doc.toString();
    if (now !== live.current.saved) return;
    const change = difference(now, then.text);
    void goBack();
    if (change.start === change.end && !change.text) return;
    v.dispatch({
      changes: { from: change.start, to: change.end, insert: change.text },
      annotations: isolateHistory.of("full"),
    });
    setTold({ text: t("Yazı o hâline döndü.", "The text is as it was then."), undo: () => act(true) });
  };
  const bring = async ({ then: old, now, after }: Difference) => {
    if (!old || !then) return;
    const text = then.text.slice(old.start, old.end);
    const { refused } = await make(
      now ? { do: "write", block: now.start, text } : { do: "insert", after, parts: [{ kind: "typst", runs: [{ text }] }] },
    );
    if (refused) {
      setSaid(
        t(
          "Bu parça tek başına geri getirilemiyor. Yazının tamamı o hâline dönebilir.",
          "This part cannot come back alone. The whole text can.",
        ),
      );
    } else setTold({ text: t("Parça geri geldi.", "The part is back."), undo: () => act(true) });
  };
  useEffect(() => {
    if (!past) return;
    const leave = (event: KeyboardEvent) => event.key === "Escape" && !event.defaultPrevented && void goBack();
    addEventListener("keydown", leave);
    return () => removeEventListener("keydown", leave);
  }, [past !== undefined]);

  // ---- What stands beside the page. ----

  useEffect(() => setNotes((notes) => settled(notes, parts)), [parts, notes.length]);
  /** Corrects `remark`, once it is known where that is in the text as it is. */
  const solve = async (remark: margin.Remark, alt?: string) => {
    for (let i = 0; remarksOf.current !== talk.current.version && i < 100; i += 1) {
      await new Promise((done) => setTimeout(done, 50));
    }
    const v = editor.current;
    if (!v || remarksOf.current !== talk.current.version) return;
    const same = v.state.field(margin.remarks).filter((it) => it.text === remark.text);
    const far = (it: margin.Remark) => Math.abs(it.from - remark.from);
    const [now] = same.sort((a, b) => far(a) - far(b));
    if (alt && now?.fix && "at" in now.fix) margin.describe(v, now.fix.at, alt);
    else if (now) margin.solve(v, now);
  };
  const noteIn = (id: string, text: string) => setNotes((notes) => notes.map((it) => (it.id === id ? { ...it, text } : it)));
  const writeNote = () => {
    const note = newNote(parts, looks?.start);
    ownNote.current = note.id;
    setNotes((notes) => [...notes, note]);
    if (view !== "page") setView("page");
    if (!hasSide) setSheet("side");
  };
  const dropNote = (note: Note) => {
    setNotes((notes) => notes.filter((it) => it.id !== note.id));
    if (!note.text.trim()) return;
    setTold({ text: t("Not silindi.", "The note was deleted."), undo: () => setNotes((notes) => settled([...notes, note], parts)) });
  };
  const blockOf = (place: number) => parts.blocks.find((it) => it.kind !== "rule" && place >= it.start && place <= it.end)?.start;
  const cards: Card[] = then
    ? differences.map((it, i) => ({
        id: `${past.at}.${i}`,
        at: it.beside,
        kind: "changed",
        body: (
          <>
            <button type="button" class="side-say" onClick={() => it.beside !== undefined && go(it.beside)}>
              <b>
                {it.kind === "changed"
                  ? t("Sonradan değişti", "Changed since")
                  : it.kind === "gone"
                    ? t("Sonradan silindi", "Deleted since")
                    : t("Sonradan eklendi", "Added since")}
              </b>
            </button>
            {it.kind === "changed" ? <Words then={then} now={parts} of={it} /> : <p class="diff-words">{aboutPart(it)}</p>}
            {it.then && (
              <button type="button" class="side-do" onClick={() => void bring(it)}>
                {it.now ? t("Yalnız bu parçayı geri getir", "Bring back only this part") : t("Geri getir", "Bring it back")}
              </button>
            )}
          </>
        ),
      }))
    : [
        ...remarks.map((remark, i): Card => {
          const at = remark.field ? undefined : blockOf(remark.from);
          return {
            id: `${remark.text}.${i}`,
            at,
            kind: remark.isError ? "bad" : "hint",
            body: (
              <RemarkCard
                remark={remark}
                show={() => {
                  if (remark.field) setSheet("about");
                  else if (at !== undefined) go(at);
                }}
                solve={(alt) => void solve(remark, alt)}
              />
            ),
          };
        }),
        ...notes.map(
          (note): Card => ({
            id: note.id,
            at: note.start,
            kind: "own",
            body: (
              <NoteCard
                note={note}
                isNew={note.id === ownNote.current}
                change={(text) => noteIn(note.id, text)}
                remove={() => dropNote(note)}
              />
            ),
          }),
        ),
      ];
  if (!then && hasSide && looks?.start !== undefined && !looks.isRange && !notes.some((it) => it.start === looks.start)) {
    cards.push({
      id: "add",
      at: looks.start,
      kind: "add",
      body: (
        <button type="button" class="side-do" onClick={writeNote}>
          + {t("Kendine not", "Note to yourself")}
        </button>
      ),
    });
  }
  const map = (
    <TextMap
      parts={then ?? parts}
      marks={cards.flatMap(({ at, kind }) => (at === undefined || kind === "add" ? [] : [{ at, kind }]))}
      spots={then ? pastSpots : spots}
      scroll={then ? pastScroll : scroll}
      current={then ? undefined : looks?.start}
      go={go}
      move={then ? undefined : (start, before) => void carry(start, before)}
    />
  );
  const side = (isListed: boolean) => (
    <Side
      cards={cards}
      blocks={(then ?? parts).blocks}
      spots={isListed ? undefined : then ? pastSpots : spots}
      scroll={(then ? pastScroll : scroll).y}
    />
  );
  const bar = past && bars.find((it) => it.at === past.at);
  const sideName = then ? t("Farklar", "Differences") : t("Notlar", "Notes");

  // ---- The screen. ----

  const state = past
    ? t("Geçmişe bakıyorsunuz", "You are looking at the past")
    : conflict !== undefined
    ? t("Dosya başka yerde değişti", "The file changed elsewhere")
    : hasErrors && isDirty
      ? t("Hata düzelince kaydedilir", "Saved once the error is corrected")
      : isDirty
        ? isAuto
          ? t("Kaydediliyor", "Being saved")
          : t("Kaydedilmedi", "Not saved")
        : saved.at
          ? t(`Kaydedildi, ${clock(saved.at)}`, `Saved, ${clock(saved.at)}`)
          : t("Kayıtlı", "Saved");
  const widths: [size: number | undefined, name: string, d: string][] = [
    [390, t("Telefon", "Phone"), "M8 3h8v18H8zm3 15h2"],
    [768, t("Tablet", "Tablet"), "M5 3h14v18H5zm5 15h4"],
    [undefined, t("Geniş", "Wide"), "M3 5h18v11H3zm5 15h8"],
  ];
  const views: [View, string][] = [
    ["page", t("Sayfa", "Page")],
    ["both", t("Yan yana", "Side by side")],
    ["text", "Typst"],
  ];
  const [first] = errors;
  return (
    <main
      class="write"
      data-view={view}
      onFocusCapture={(event) => (event.target as Element).matches("textarea, input:not([type=range])") && tell({ typeset: "away" })}
      data-beside={isBeside && !past}
      style={height ? { height: `${height}px`, bottom: "auto" } : undefined}
    >
      <header class="write-top">
        <a class="write-back" href="/content" aria-label={t("Yazılara dön", "Back to the pages")}>
          <Arrow d="M19 12H5m6-6-6 6 6 6" />
        </a>
        <h1>{typeof seen.frontmatter?.title === "string" && seen.frontmatter.title ? seen.frontmatter.title : titleOf(page)}</h1>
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
        {original && (
          <button type="button" class="write-dark" aria-pressed={isBeside} onClick={() => setBeside(!isBeside)}>
            {t("Aslı", "Original")}
          </button>
        )}
        <div class="write-seg write-widths" role="group" aria-label={t("Sayfanın genişliği", "Width of the page")}>
          {widths.map(([size, name, d]) => (
            <button key={name} type="button" aria-pressed={width === size} aria-label={name} title={name} onClick={() => setWidth(size)}>
              <Arrow d={d} />
            </button>
          ))}
        </div>
        <button type="button" class="write-dark dark-page" aria-pressed={isDark} onClick={() => setDark(!isDark)}>
          {t("Koyu sayfa", "Dark page")}
        </button>
        <button type="button" class="write-about" aria-haspopup="dialog" onClick={() => setSheet("about")}>
          {t("Bilgiler", "Details")}
        </button>
        <Menu
          page={page}
          facts={facts}
          act={ask}
          more={(item) => (
            <>
              {item(t("PDF'ini aç", "Open its PDF"), () => void print())}
              {item(t("Yayımlanmış hâlleri", "Its published versions"), () => goTo(`/publish/history/${encodeURI(path)}`))}
              {item(isAuto ? t("Kendiliğinden kaydetmeyi kapat", "Stop saving by itself") : t("Kendiliğinden kaydet", "Save by itself"), () => {
                localStorage.setItem(AUTOSAVE, isAuto ? "off" : "on");
                setAuto(!isAuto);
              })}
            </>
          )}
        />
        <button type="button" class="write-save" disabled={!isDirty} onClick={() => void save()}>
          {t("Kaydet", "Save")}
        </button>
      </header>
      <Lost />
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
          {conflict ? (
            <>
              <button type="button" onClick={() => void save(conflict.hash)}>
                {t("Buradaki", "The one here")}
              </button>
              <button type="button" onClick={() => take(conflict)}>
                {t("Dosyadaki", "The one in the file")}
              </button>
            </>
          ) : (
            <button
              type="button"
              onClick={() => {
                unsaved.delete(path);
                goTo("/content");
              }}
            >
              {t("Yazılara dön", "Back to the pages")}
            </button>
          )}
        </div>
      )}
      {past ? (
        <div class="past-bar" role="group" aria-label={t("Geçmiş", "History")}>
          <p role="status">
            <b>{whenIn(past.at)}</b> {bar && <span>{barInWords(bar === bars[0] ? { ...bar, added: 0 } : bar)}</span>}
          </p>
          <button type="button" onClick={() => void goBack()}>
            {t("Şimdiye dön", "Back to now")}
          </button>
          <button type="button" class="main" disabled={!then} onClick={() => void restore()}>
            {t("Bu hâle dön", "Go back to this")}
          </button>
        </div>
      ) : (
        view !== "text" && <Strip {...strip} note={writeNote} isSmall={isSmall} />
      )}
      <div class="write-room" ref={room}>
        {view === "page" && hasMap && !(isBeside && !past) && map}
        {isBeside && !past && original && (
          <section class="write-original" aria-label={t(`Aslı, ${language(original.lang)}`, `Original, ${language(original.lang)}`)}>
            {site && <iframe title={t("Aslı", "Original")} src={new URL(original.url, site).href} sandbox="allow-same-origin allow-scripts" />}
          </section>
        )}
        <div class="write-page" aria-busy={!isReady} data-past={past !== undefined} style={width && view !== "text" ? { width: `${width}px` } : undefined}>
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
          {then && site && (
            <PastPage
              site={site}
              path={path}
              then={then}
              marks={differences.flatMap((it) => (it.then ? [it.then.start] : []))}
              isDark={isDark}
              target={target}
              leave={() => void goBack()}
              hear={({ spots, ...scroll }) => {
                if (spots) setPastSpots(spots);
                setPastScroll(scroll);
              }}
            />
          )}
        </div>
        <div class="write-text code" ref={host} />
        {view === "page" && hasSide && !(isBeside && !past) && side(false)}
      </div>
      {sheet === "map" && !hasMap && (
        <Sheet label={t("Yazının haritası", "Map of the text")} close={() => setSheet(undefined)}>
          {map}
        </Sheet>
      )}
      {sheet === "side" && !hasSide && (
        <Sheet label={sideName} close={() => setSheet(undefined)}>
          {cards.length ? side(true) : <p>{t("Burada bir şey yok.", "There is nothing here.")}</p>}
          {!then && (
            <button type="button" class="side-do" onClick={writeNote}>
              + {t("Kendine not", "Note to yourself")}
            </button>
          )}
        </Sheet>
      )}
      {sheet === "about" && (
        <Sheet label={t("Yazının bilgileri", "Details of the page")} close={() => setSheet(undefined)} kind="about">
          <About
            page={page}
            facts={facts}
            values={seen.frontmatter ?? {}}
            url={seen.url}
            remarks={remarks}
            text={() => editor.current?.state.doc.toString()}
            change={(after) => {
              const v = editor.current;
              const { start, end, text } = difference(v?.state.doc.toString() ?? after, after);
              v?.dispatch({ changes: { from: start, to: end, insert: text }, userEvent: "input.form" });
            }}
            act={ask}
          />
        </Sheet>
      )}
      {asking && <Asked {...asking} facts={facts} close={() => setAsking(undefined)} />}
      {view !== "text" && !past && area && !isSmall && (
        <>
          <Bubble {...strip} frame={area} />
          {part && !looks.isRange && part.bottom > 0 && part.top < area.height && (
            <div
              class="tools-at"
              style={{
                left: `${area.left + Math.min(part.right + 12, area.width - 58)}px`,
                top: `${area.top + Math.max(8, Math.min(part.top, area.height - 230))}px`,
              }}
            >
              <Tools looks={looks} run={run} source={() => setPanel({ start: looks.start, isSource: true })} />
            </div>
          )}
        </>
      )}
      {view !== "text" && !past && area && ((isShowing && !isClosed) || isSource) && (
        <Beside key={looks?.start} place={isSmall ? undefined : partPlace(looks?.box ?? part, area)}>
          <PartPanel
            {...strip}
            source={source}
            isSource={isSource}
            close={() => setPanel(isSource ? undefined : { start: looks?.start, isSource: false })}
          />
        </Beside>
      )}
      <footer class="write-foot">
        {said ? (
          <p role="alert">{said}</p>
        ) : hasErrors ? (
          <p role="alert" class="write-wrong">
            <Said text={first ? first.text : (others[0] ?? "")} />
            {first && (
              <button
                type="button"
                onClick={() => {
                  if (first.field) setSheet("about");
                  else openAt(first.from);
                }}
              >
                {t("Yerini göster", "Show where")}
              </button>
            )}
          </p>
        ) : told ? (
          <p role="status">
            {told.text}
            <button
              type="button"
              onClick={() => {
                setTold(undefined);
                told.undo();
              }}
            >
              {t("Geri al", "Undo")}
            </button>
          </p>
        ) : (
          <p>
            {past && t("Şimdi ", "Now ")}
            {many(seen.words, "sözcük", "word", "words")}
            {seen.minutes > 0 && t(`, ${seen.minutes} dk okuma`, `, ${seen.minutes} min read`)}
          </p>
        )}
        {(!isSmall || sheet === "time" || past) && <TimeStrip bars={bars} at={past?.at} go={(at) => void goBack(at)} />}
        <div class="foot-opens">
          {isSmall && !past && (
            <button type="button" aria-haspopup="dialog" onClick={() => setSheet("about")}>
              {t("Bilgiler", "Details")}
            </button>
          )}
          {isSmall && !past && original && (
            <button type="button" aria-pressed={isBeside} onClick={() => setBeside(!isBeside)}>
              {t("Aslı", "Original")}
            </button>
          )}
          {!hasMap && view === "page" && (
            <button type="button" aria-haspopup="dialog" onClick={() => setSheet("map")}>
              {t("Harita", "Map")}
            </button>
          )}
          {!hasSide && view === "page" && (
            <button type="button" aria-haspopup="dialog" onClick={() => setSheet("side")}>
              {sideName}
              {cards.length > 0 && ` ${cards.length}`}
            </button>
          )}
          {isSmall && !past && (
            <button type="button" aria-expanded={sheet === "time"} onClick={() => setSheet(sheet === "time" ? undefined : "time")}>
              {t("Geçmiş", "History")}
            </button>
          )}
        </div>
      </footer>
    </main>
  );
}

/** The notes about a page. What is written in them is kept at once. */
function useNotes(path: string, setSaid: (text: string) => void) {
  const [notes, setNotes] = useState<Note[]>([]);
  const it = useRef({ notes, sent: "[]", isLoaded: false });
  it.current.notes = notes;
  const [tries, setTries] = useState(0);
  const saysMore = () => {
    const said = (notes: Note[]) => JSON.stringify(notes.filter((it) => it.text.trim()).map((it) => [it.id, it.text]));
    return said(it.current.notes) !== said(JSON.parse(it.current.sent));
  };
  const send = async () => {
    const list = it.current.notes.filter((note) => note.text.trim());
    const text = JSON.stringify(list);
    if (!it.current.isLoaded || text === it.current.sent) return;
    const { sent } = it.current;
    it.current.sent = text;
    try {
      await saveNotes(path, list);
      isNoting = saysMore();
    } catch (error) {
      it.current.sent = sent;
      throw error;
    }
  };
  useEffect(() => {
    if (it.current.isLoaded) return;
    let isLast = true;
    let timer = 0;
    notesOf(path).then(
      (list) => {
        if (!isLast) return;
        it.current.isLoaded = true;
        it.current.sent = JSON.stringify(list);
        setNotes((notes) => [...list, ...notes]);
      },
      () => {
        timer = window.setTimeout(() => setTries(tries + 1), 2000);
      },
    );
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [tries]);
  const timer = useRef(0);
  useEffect(() => {
    if (it.current.isLoaded) isNoting = saysMore();
    // Not later with every letter.
    timer.current ||= window.setTimeout(() => {
      timer.current = 0;
      send().catch((error: unknown) => {
        setSaid(explain(error));
        setTimeout(() => setTries((tries) => tries + 1), 2000);
      });
    }, 300);
  }, [notes, tries]);
  useEffect(() => () => void send().catch(() => {}), []);
  return [notes, setNotes] as const;
}

type Edit = { do: string; parts?: unknown[]; copy?: number };

function useMedia(text: string) {
  const [query] = useState(() => matchMedia(text));
  // Whoever reads it between a change and its event takes the event away.
  const [isSmall, setSmall] = useState(() => query.matches);
  useEffect(() => {
    const follow = () => setSmall(query.matches);
    query.addEventListener("change", follow);
    // It may have changed since it was drawn.
    follow();
    return () => query.removeEventListener("change", follow);
  }, [query]);
  return isSmall;
}

/** What stands beside the page, over it where there is no room. */
const Sheet = ({ label, close, kind = "", children }: { label: string; close: () => void; kind?: string; children: ComponentChildren }) => (
  <Dialog kind={`write-sheet ${kind}`} label={label} close={close}>
    <div class="sheet-top">
      <h2>{label}</h2>
      <button type="button" aria-label={t("Kapat", "Close")} onClick={close}>
        <Mark name="cross" />
      </button>
    </div>
    {children}
  </Dialog>
);

/** Holds the panel of a part. It does not move away while it is in use. */
function Beside({ place, children }: { place?: ReturnType<typeof partPlace>; children: ComponentChildren }) {
  const panel = useRef<HTMLDivElement>(null);
  const held = useRef(place);
  if (!place || !panel.current?.matches(":hover, :focus-within")) held.current = place;
  return (
    <div class="part-at" ref={panel} style={held.current}>
      {children}
    </div>
  );
}

/** Beside what is chosen, below it or above it: where there is room. */
function partPlace(box: Looks["box"], view: DOMRect) {
  const [width, room] = [360, 300];
  const { left, top, right, bottom } = box ?? { left: 0, top: 0, right: 0, bottom: 0 };
  if (right + 76 + width < view.width) {
    const y = Math.max(8, Math.min(top, view.height - room - 10));
    return { left: `${view.left + right + 76}px`, top: `${view.top + y}px` };
  }
  const x = Math.max(10, Math.min(view.width - width - 70, left));
  const isBelow = bottom + 14 + room < view.height;
  const isAbove = top - 14 - room > 0;
  return {
    left: `${view.left + x}px`,
    ...(isBelow || !isAbove
      ? { top: `${view.top + Math.min(bottom + 14, view.height - room)}px` }
      : { bottom: `${innerHeight - view.top - top + 14}px` }),
  };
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
