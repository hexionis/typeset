// What the whole panel knows and does. Every action can be taken back.

import { useEffect, useReducer, useRef } from "preact/hooks";

import {
  ApiError,
  type Builds,
  type Edit,
  type Git,
  type Publication,
  type Overview,
  type Shape,
  type Preferences,
  isOurs,
  check,
  deleteFile,
  git,
  keepPreferences,
  listen,
  makeEdits,
  newPage,
  overview,
  status,
  undoFiles,
} from "./_api";

export type Lang = "tr" | "en";

export interface State {
  /** The address of the screen. */
  at: string;
  /** Where the site is served; empty until that is known. */
  site: string;
  builds?: Builds;
  /** `null` while the first build runs. */
  seen?: Overview | null;
  /** `null` without a repository. */
  git?: Git | null;
  /** Why the repository could not be read. */
  gitError?: string;
  /** The panel's program: does not answer, or was started again since. */
  lost?: "offline" | "restarted";
  checking: boolean;
  shapes: Record<string, Shape>;
  /** How the last publication goes, or went. */
  publication?: Publication;
  lang: Lang;
  /** None: as the system is. */
  theme?: "light" | "dark";
  letters: boolean;
  dialog?: "find" | "new" | "keys";
  /** What a new page is called, as far as that is known. */
  title?: string;
  /** The place on the screen an address names: `#s-images`, `#12`. */
  spot: string;
  /** The pages that were opened last, the last first. */
  recent: string[];
  toast?: { text: string; undo: boolean };
  /** Which pages the list is to show: a collection (`:blog`), or `-`. */
  place?: string;
  /** A picture to put into the page that is opened next. */
  putting?: string;
  /** The URL of a page whose correction is to be shown. */
  correct?: string;
}

// The server writes the preferences on <html>.
const root = document.documentElement;

/** The panel is on a server: with a password, and sessions that end. */
export const onServer = root.dataset.place === "server";
/** Whether it may do what can run programs there. */
export const runsPrograms = root.dataset.programs !== "off";

let state: State = {
  at: location.pathname,
  site: "",
  checking: false,
  shapes: {},
  lang: root.lang === "tr" ? "tr" : "en",
  theme: root.dataset.theme as State["theme"],
  letters: root.dataset.letters !== "off",
  spot: location.hash,
  recent: readRecent(),
};
const RECENT = "typeset-recent";

function readRecent(): string[] {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(RECENT) ?? "[]");
    return Array.isArray(kept) ? kept.filter((it) => typeof it === "string") : [];
  } catch {
    return [];
  }
}

/** The page at `path` was opened. */
export function opened(path: string) {
  if (state.recent[0] === path) return;
  const recent = [path, ...state.recent.filter((it) => it !== path)].slice(0, 12);
  localStorage.setItem(RECENT, JSON.stringify(recent));
  set({ recent });
}

const listeners = new Set<() => void>();

export const get = () => state;

export function set(change: Partial<State>) {
  state = { ...state, ...change };
  for (const listener of listeners) listener();
}

/** What `pick` gives of the state; the component is drawn again when that changes. */
export function useStore<T>(pick: (state: State) => T): T {
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  const value = pick(state);
  const shown = useRef(value);
  shown.current = value;
  useEffect(() => {
    const look = () => {
      if (!Object.is(pick(state), shown.current)) redraw(undefined);
    };
    listeners.add(look);
    look();
    return () => void listeners.delete(look);
  }, []);
  return value;
}

/** The text in the panel's language. */
export const t = <T = string>(tr: T, en: T) => (state.lang === "tr" ? tr : en);

/** Changes how the panel looks, from now on. */
export function prefer(change: Partial<Pick<State, "lang" | "theme" | "letters">>) {
  set(change);
  const { lang, theme, letters } = state;
  root.lang = lang;
  if (theme) root.dataset.theme = theme;
  root.dataset.letters = letters ? "on" : "off";
  // The language too: from then on it is this, whatever the browser says.
  const preferences: Preferences = { lang, theme: theme ?? null, letters };
  keepPreferences(preferences).catch((error: unknown) => say(explain(error)));
}

// ---- Where one is. ----

/** Goes to another screen of the panel. */
export function go(at: string, hash = "") {
  if (at !== state.at || hash) history.pushState(null, "", at + hash);
  set({ at, spot: hash });
}

/** Links between screens change the screen, not the page: what can be undone stays. */
export function followLinks() {
  addEventListener("popstate", () => set({ at: location.pathname, spot: location.hash }));
  document.addEventListener("click", (event) => {
    if (event.defaultPrevented || event.button) return;
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    const link = (event.target as Element).closest?.<HTMLAnchorElement>("a[href^='/']");
    if (!link || link.target) return;
    event.preventDefault();
    go(link.pathname, link.hash);
    document.querySelector<HTMLElement>(".sheet")?.scrollTo(0, 0);
  });
}

/** The list of pages shows only those of `place`. */
export const showIn = (place: string) => set({ place });

// ---- What is said. ----

let timer = 0;

export function say(text: string, undo = false) {
  set({ toast: { text, undo } });
  letGo();
}

/** Says what happened by itself; what can be undone stays on the screen. */
function mention(text: string) {
  if (!state.toast?.undo) say(text);
}

/** The notice stays while somebody reads or uses it. */
export const hold = () => clearTimeout(timer);

export function letGo() {
  clearTimeout(timer);
  timer = window.setTimeout(() => set({ toast: undefined }), state.toast?.undo ? 6000 : 4000);
}

/** What went wrong, and what to do about it. */
export function explain(error: unknown): string {
  if (!(error instanceof ApiError)) return String(error);
  switch (error.code) {
    case "offline":
      return t(
        "Program yanıt vermedi; bir şey değişmedi.",
        "The program did not answer; nothing was changed.",
      );
    case "locked":
      return t(
        "Bu, sunucudaki panelden değiştirilemez; bilgisayarınızda yapıp yayımlayın.",
        "The panel on a server does not change this; do it on your computer and publish it.",
      );
    case "no_session":
      if (onServer) {
        return t(
          "Oturumunuz bitmiş. Yukarıdaki bağlantıdan yeniden girin; yazdıklarınız burada duruyor.",
          "Your session has ended. Come in again with the link above; what you wrote is still here.",
        );
      }
      return t(
        "Program yeniden başlatılmış. Gösterdiği yeni bağlantıyı açın.",
        "The program was started again. Open the new link it shows.",
      );
    case "conflict":
      return t(
        "Dosya bu arada değişmiş; üstüne yazılmadı.",
        "The file has changed meanwhile; it was not overwritten.",
      );
    case "not_there":
      return t(
        "Düzeltilecek yer bulunamadı; dosya bu arada değişmiş.",
        "The place to correct was not found; the file has changed meanwhile.",
      );
    case "exists":
      return t("Orada bu adla bir dosya var.", "There is a file with this name there.");
    case "not_picture":
      return t(
        "Tarayıcıların gösterdiği bir görsel değil (JPEG, PNG, WebP, AVIF, GIF, SVG).",
        "It is not a picture that browsers show (JPEG, PNG, WebP, AVIF, GIF, SVG).",
      );
    case "too_large":
      return t("Dosya çok büyük (en çok 64 MB).", "The file is too large (64 MB at most).");
    case "missing":
      return t("Dosya artık yok.", "The file is gone.");
    case "taken":
      return t("Orada zaten bir sayfa var.", "There is already a page there.");
    case "index":
      return t(
        "Bir klasörün ana sayfası (`index.typ`) tek başına taşınamaz.",
        "The page of a folder (`index.typ`) cannot be moved by itself.",
      );
    case "language":
      return t("Orası başka bir dilin yeri.", "That place is for another language.");
    case "from_data":
      return t(
        "Bu sayfa bir veri dosyasından üretiliyor; orada değiştirilir.",
        "This page is made from a data file; it is changed there.",
      );
    case "frontmatter":
      return t(
        "Yazının bilgileri başka bir yerden geliyor; panel onları değiştiremez.",
        "The page's details come from elsewhere; the panel cannot change them.",
      );
    case "git":
      return t(`Git yapamadı. Dediği: ${error.message}`, `Git could not. It says: ${error.message}`);
    case "preview":
      return t("Önce siteyi derleyin.", "Build the site first.");
    case "install":
      return t(`Yapılamadı. ${error.message}`, `It did not work. ${error.message}`);
    case "settings":
      return t(
        "Sitenin ayarları okunamıyor; önce Site ekranındaki hata düzeltilmeli.",
        "The site's settings cannot be read; correct the error on the screen Site first.",
      );
    case "building":
      return t(
        "Site ilk kez derleniyor; bitince yeniden deneyin.",
        "The site is being built for the first time; try again when that is done.",
      );
    default:
      return error.message;
  }
}

// ---- What is done. ----

/** Takes one action back. */
type Back = () => Promise<unknown>;
const past: Back[] = [];

/** Says what was done, and how to take it back. */
export function done(text: string, back: Back) {
  past.push(back);
  say(text, true);
}

let undoing: Promise<void> = Promise.resolve();

export function undo(): Promise<void> {
  const run = undoing.then(async () => {
    const back = past.pop();
    if (!back) return say(t("Geri alınacak bir şey yok.", "There is nothing to undo."));
    try {
      await back();
      say(t("Geri alındı.", "Undone."));
    } catch (error) {
      say(explain(error));
    }
  });
  undoing = run.catch(() => {});
  return run;
}

/** Corrects the site's files, all of `edits` or none, and says `text`.
    Gives whether that worked. */
export async function correct(text: string, edits: Edit[]): Promise<boolean> {
  try {
    const files = await makeEdits(edits);
    done(text, () => undoFiles(files));
    return true;
  } catch (error) {
    say(explain(error));
    return false;
  }
}

/** Makes a page, a draft, and says `text`. Gives what went wrong, if so. */
export async function create(
  text: string,
  path: string,
  title: string,
): Promise<string | undefined> {
  try {
    const hash = await newPage(path, title);
    done(text, () => deleteFile(path, hash));
    return undefined;
  } catch (error) {
    const isTaken = error instanceof ApiError && error.code === "conflict";
    return isTaken
      ? t("Bu adda bir dosya zaten var.", "There is already a file of this name.")
      : explain(error);
  }
}

/** Checks the site as it is published; gives whether that worked. */
export async function inspect(): Promise<boolean> {
  set({ checking: true });
  try {
    await check();
    await refresh();
    return true;
  } catch (error) {
    say(explain(error));
    return false;
  } finally {
    set({ checking: false });
  }
}

// ---- What the program says. ----

/** The answers come in any order: only the last question counts. */
let asked = 0;

export async function refresh() {
  const question = ++asked;
  const [seen, repository] = await Promise.all([overview(), readGit()]);
  if (question === asked) set({ seen, ...repository });
}

/** `git status` can fail on its own, with the rest in order. */
async function readGit(): Promise<Pick<State, "git" | "gitError">> {
  try {
    return { git: await git(), gitError: undefined };
  } catch (error) {
    return { git: null, gitError: explain(error) };
  }
}

/** The last build failed, and that was seen. */
let hasFailed = false;

/** Follows the panel's program for as long as the page is open. */
export function follow() {
  const quietly = () => {};
  /** An answer that does not come is asked for again. */
  const renew = () => {
    refresh().catch(() => {
      const question = asked;
      setTimeout(() => question === asked && renew(), 2000);
    });
  };
  listen({
    build(builds) {
      const before = state.builds?.state;
      set({ builds });
      // The editor says it beside the line.
      if (before && !state.at.startsWith("/edit/")) {
        if (builds.state === "failed") {
          hasFailed = true;
          mention(t("Site derlenemedi; nedeni Site ekranında yazıyor.", "The site could not be built; the screen Site says why."));
        } else if (builds.state === "ready" && hasFailed) {
          hasFailed = false;
          mention(t("Hata giderildi, site yeniden derlendi.", "The error is gone; the site was built again."));
        }
      } else if (builds.state !== "building") hasFailed = builds.state === "failed";
      if (builds.state !== "building") renew();
      else if (state.seen === undefined) set({ seen: null });
    },
    changed(paths) {
      const [first] = paths;
      // The least of all notices: it takes the place of none.
      if (!first || state.toast || isOurs()) return;
      const name = first.split("/").at(-1);
      mention(
        paths.length > 1
          ? t(`${paths.length} dosya panelin dışında değişti.`, `${paths.length} files changed outside the panel.`)
          : t(`${name} panelin dışında değişti.`, `${name} changed outside the panel.`),
      );
    },
    published(publication) {
      set({ publication });
      if (!publication.running && state.at !== "/publish") {
        mention(
          publication.failed
            ? t("Yayımlama tamamlanamadı; nedeni Yayımla ekranında.", "Publishing did not finish; the publish screen says why.")
            : t("Site yayımlandı.", "The site is published."),
        );
      }
      if (!publication.running) readGit().then(set).catch(quietly);
    },
    connected(connected, gone) {
      set({ lost: connected ? undefined : gone ? "restarted" : "offline" });
      if (connected && !state.site) {
        status()
          .then((status) => set({ site: status.site_url }))
          .catch(quietly);
      }
    },
  });
  // Commits are made elsewhere, without a build.
  addEventListener("focus", () => {
    if (state.seen) readGit().then(set).catch(quietly);
  });
}
