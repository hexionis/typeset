// The panel's JSON API (`src/api.rs`), typed.

/** A place in a file. Lines and columns start at 1, columns count characters. */
export interface Place {
  file: string;
  line: number;
  column: number;
  line_text: string;
  length: number;
}

/** How the last builds went, the newest first. */
export interface Builds {
  state: "building" | "ready" | "failed";
  /** Whether one went well so far: the site shows that version. */
  served: boolean;
  builds: Build[];
}

export interface Build {
  /** When it ended, in milliseconds since 1970. */
  at: number;
  ms: number;
  /** How many pages the site has, with the lists typeset makes. */
  pages: number;
  /** How many of them were made again. */
  rebuilt: number;
  /** The first of the files that changed before it, and how many did. */
  changed: string[];
  changes: number;
  succeeded: boolean;
}

export interface Status {
  typeset: string;
  typst: string;
  site_url: string;
  build: Builds;
}

/** What the last build and the last check found (`src/overview.rs`). */
export interface Overview {
  /** The site could not be read: the pages are those of the build before. */
  unreadable: boolean;
  title: string;
  /** The language of pages that say none. */
  lang: string;
  languages: string[];
  base_url: string;
  collections: Collection[];
  /** `titles` is what it is called in each language. */
  taxonomies: { name: string; titles: Record<string, string>; terms: Term[] }[];
  folders: Folder[];
  pages: Page[];
  findings: Finding[];
  large_files: LargeFile[];
  hooks: HookRun[];
  /** A check of the site as it is published; `findings` are what only that found. */
  checked: { at: number; ms: number; pages: number; findings: Finding[]; hooks: HookRun[] } | null;
}

/** A term of a taxonomy in one language. */
export interface Term {
  lang: string;
  name: string;
  /** As pages write it. */
  spellings: string[];
  url: string;
}

export interface Collection {
  name: string;
  lang: string;
  title: string | null;
  /** The list of its pages. */
  url: string;
  /** The fields of its schema that a list can show. */
  fields: string[];
}

/** Where a new page can go; its file is `path/<name><suffix>.typ`. */
export interface Folder {
  collection: string | null;
  lang: string;
  path: string;
  suffix: string;
}

export interface Page {
  path: string;
  /** The data file it is made from, if it is: then `path` is no file. */
  from: string | null;
  url: string;
  lang: string;
  title: string | null;
  collection: string | null;
  date: string | null;
  updated: string | null;
  words: number;
  draft: boolean;
  /** Dated after today. */
  later: boolean;
  /** It does not compile: the site shows its last good version. */
  failed: boolean;
  noindex: boolean;
  has_summary: boolean;
  has_image: boolean;
  translations: string[];
  /** The same for a page and its translations. */
  group: string;
  /** By taxonomy. */
  terms: Record<string, string[]>;
  /** Where it puts itself in the menus. */
  menu?: { name: string; title?: string; weight: number; parent?: string }[];
  /** What it has in the `fields` of its collection. */
  fields: Record<string, unknown>;
  /** When a draft was last written to, in milliseconds since 1970. */
  modified: number | null;
}

/** Something to correct (an error) or to think about (a warning). */
export type Finding = {
  severity: "error" | "warning";
  /** Typeset's own words, in English. */
  message: string;
  hints: string[];
  /** Where it is written, as far as that is known. */
  places: Place[];
  /** The URLs of the pages that have it. */
  pages: string[];
} & What;

type What =
  | { kind: "failed" }
  | { kind: "other" }
  | { kind: "no_language" }
  | { kind: "image_alt"; written: string | null; image: string | null }
  | { kind: "broken_link" | "broken_page_link"; target: string; why: string }
  | { kind: "missing_alt"; src: string }
  | { kind: "heading_skip"; from: number; to: number; heading: string }
  | { kind: "nameless_link"; target: string };

/** The finding of one kind. */
export type FindingOf<K extends Finding["kind"]> = Extract<Finding, { kind: K }>;

export interface LargeFile {
  path: string;
  bytes: number;
  /** Smaller copies are published in its place. */
  resized: boolean;
}

export interface HookRun {
  stage: string;
  hook: string;
  ms: number;
  succeeded: boolean;
}

/** The site's repository (`src/git.rs`). */
export interface Git {
  branch: string | null;
  /** The remote branch it is published to. */
  upstream: string | null;
  /** The remote repositories it knows. */
  remotes: string[];
  ahead: number;
  behind: number;
  /** What differs from there; without one, from the last commit. */
  changes: Change[];
  /** The last commits that are there, the newest first. */
  releases: { id: string; at: number; note: string; files: number }[];
}

export interface Change {
  path: string;
  kind: "added" | "modified" | "deleted" | "renamed";
  from: string | null;
  /** All of it is in a commit already. */
  committed: boolean;
}

/** A text file; `hash` says which version of it this is. */
export interface TextFile {
  path: string;
  text: string;
  hash: string;
}

/** One correction (`src/edits.rs`). */
export type Edit =
  | { kind: "field"; path: string; name: string; value: string }
  | { kind: "alt"; path: string; image: string; line: number; column: number; was?: string | null; value: string }
  | { kind: "text"; path: string; from: string; to: string }
  | { kind: "draft"; path: string; value: boolean }
  /** `2026-12-24` or `2026-12-24T09:30`. */
  | { kind: "date"; path: string; value: string }
  | { kind: "terms"; path: string; taxonomy: string; add?: string[]; remove?: string[] };

/** A file that was changed: `null` is none, now (`hash`) or `before`. */
export interface Edited {
  path: string;
  hash: string | null;
  before: string | null;
}

/** What a move does (`src/pages.rs`). */
export interface Moved {
  path: string;
  to: string;
  url: string;
  to_url: string;
  /** The old address leads to the new one. */
  alias: boolean;
  /** The other files that link to it. */
  links: Links[];
}

export interface Links {
  file: string;
  count: number;
}

/** A page in the trash (`src/trash.rs`). */
export interface Deleted {
  id: string;
  path: string;
  title: string | null;
  at: number;
  text: string;
  is_picture: boolean;
}

/** How the panel looks (`src/preferences.rs`); `null`: as the browser says. */
export interface Preferences {
  lang: "tr" | "en" | null;
  theme: "light" | "dark" | null;
  /** Whether single letters are shortcuts. */
  letters: boolean;
}

/** A refused request; `code` is one of `src/api.rs`, or `offline`. */
export class ApiError extends Error {
  constructor(
    readonly code: string,
    message: string,
    /** With `conflict`: the file as it is on disk, `null` if it is gone. */
    readonly current: TextFile | null = null,
  ) {
    super(message);
  }
}

const TOKEN = 'meta[name="typeset-token"]';
let token = document.querySelector<HTMLMetaElement>(TOKEN)?.content ?? "";

/** After the owner came in again in another tab, this page has the token of
    a session that ended. Gives whether there is another one now. */
async function renew(): Promise<boolean> {
  const before = token;
  const page = await (await fetch("/")).text();
  const now = new DOMParser().parseFromString(page, "text/html");
  token = now.querySelector<HTMLMetaElement>(TOKEN)?.content ?? before;
  return token !== before;
}

type Method = "GET" | "PUT" | "POST" | "DELETE";

/** When the panel last asked for something that may change files. */
let wrote = 0;
let writing = 0;

/** Whether what changed just now can be the panel's own doing. */
export const isOurs = () => writing > 0 || Date.now() - wrote < 3000;

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms));

/**
 * `body` is sent as JSON, a file as it is. A question (`isQuestion`) changes
 * nothing, so it is asked again if the browser gets no answer.
 */
async function request<T>(
  method: Method,
  path: string,
  body?: unknown,
  isQuestion = method === "GET",
  tries = 2,
): Promise<T> {
  const headers: Record<string, string> = { "x-typeset-token": token };
  const isFile = body instanceof Blob;
  if (body !== undefined) {
    headers["content-type"] = isFile ? "application/octet-stream" : "application/json";
  }
  let response: Response;
  let answer;
  if (method !== "GET") writing++;
  try {
    response = await fetch(`/api/v1/${path}`, {
      method,
      headers,
      body: isFile ? body : JSON.stringify(body),
    });
    answer = await response.json();
  } catch (error) {
    if (isQuestion && tries > 0) {
      await pause(400);
      return request(method, path, body, isQuestion, tries - 1);
    }
    throw new ApiError("offline", String(error));
  } finally {
    if (method !== "GET") {
      writing--;
      wrote = Date.now();
    }
  }
  if (!response.ok) {
    const { code, message, current } = answer.error;
    if (code === "forged" && (await renew().catch(() => false))) {
      return request(method, path, body, isQuestion);
    }
    throw new ApiError(code, message, current);
  }
  return answer as T;
}

/** A path as part of an address: a folder's name may hold anything but `/`. */
const encoded = (path: string) => path.split("/").map(encodeURIComponent).join("/");

/** Who is in the panel on a server, and what happened there. */
export interface Sessions {
  sessions: { id: string; browser: string; began: number; used: number; here: boolean }[];
  log: { at: number; what: string; about: string }[];
}

export const sessions = () => request<Sessions>("GET", "sessions");

/** Ends one session, or all. */
export const endSessions = (id?: string) => request<unknown>("POST", "sessions", { id: id ?? null });

export const leave = () => request<unknown>("POST", "leave");

export const status = () => request<Status>("GET", "status");

/** `null` before the first build ends. */
export const overview = () => request<Overview | null>("GET", "overview");

/** What a page, or a part of it, looks like from far away: SVG paths by the
    kind of what they show. */
export interface Shape {
  tall: number;
  drawn: [kind: string, path: string][];
}
/** By path. */
export const shapes = () => request<Record<string, Shape>>("GET", "shapes");

/** `null` if the site is in no repository. */
export const git = () => request<Git | null>("GET", "git");

export const openFile = (path: string) => request<TextFile>("GET", `files/${encoded(path)}`);

/**
 * Saves `text` over the version `base` of the file (a new file if `null`)
 * and gives the new version's hash. Fails with `conflict` if the file is
 * another version by now.
 */
export async function saveFile(path: string, text: string, base: string | null): Promise<string> {
  try {
    const saved = await request<{ hash: string }>("PUT", `files/${encoded(path)}`, { text, base });
    return saved.hash;
  } catch (error) {
    // It was written before, and only the answer got lost.
    if (error instanceof ApiError && error.code === "conflict" && error.current?.text === text) {
      return error.current.hash;
    }
    throw error;
  }
}

/** Saves of a page that are close to each other; `at` is the last of them. */
export interface Bar {
  at: number;
  words: number;
  added: number;
  removed: number;
}
/** What was saved of a page, the oldest first. */
export const saves = async (path: string) =>
  (await request<{ saves: Bar[] }>("GET", `saves/${encoded(path)}`)).saves;
/** The page as it was saved `at` then. */
export const savedText = async (path: string, at: number) =>
  (await request<{ text: string }>("POST", "saves", { path, at }, true)).text;

/** What somebody tells themselves about a part of a page. */
export interface Note {
  id: string;
  text: string;
  at: number;
  /** Where the part is, and how it begins. */
  start: number;
  near: string;
}
export const notesOf = async (path: string) =>
  (await request<{ notes: Note[] }>("GET", `notes/${encoded(path)}`)).notes;
export const saveNotes = (path: string, notes: Note[]) =>
  request<unknown>("PUT", `notes/${encoded(path)}`, { notes });

/** Deletes the version `base` of the file. */
export const deleteFile = (path: string, base: string) =>
  request<object>("DELETE", `files/${encoded(path)}`, { base });

// ---- For the editor (`src/desk.rs`). ----

/** What typeset or Typst says about a text. */
export interface Diagnostic {
  severity: "error" | "warning";
  message: string;
  hints: string[];
  location: Place | null;
}

/** A page with a text that is not saved. */
export interface Proof {
  /** Where it is shown, at the site's address; `null` if it cannot be. */
  shown: string | null;
  /** Its own URL. */
  url: string;
  errors: Diagnostic[];
  warnings: Diagnostic[];
  /** `null` if it cannot be read. */
  frontmatter: Record<string, unknown> | null;
  words: number;
  minutes: number;
  /** What can be written in on the page itself. */
  blocks: Block[];
}

/** A part of a page's text (`typeset_typst::writing::Block`). */
export interface Block {
  kind: string;
  start: number;
  end: number;
  /** The level of a heading. */
  level?: number;
  /** The function it calls, if it is one. */
  name?: string;
  fields: { start: number; end: number; runs: Letters[]; item?: { depth: number } }[];
  shape: Shape;
}
/** Letters with the same looks, or Typst among them (`atom`). */
export interface Letters {
  text?: string;
  atom?: string;
  marks?: Record<string, unknown>;
}

/** One range of a text that says something else, and where the new text can
    be written in. */
export interface Change {
  start: number;
  end: number;
  text: string;
  fields: number[];
  offset: number | null;
}

/** What `edit`, done on the page itself, changes in `text`; without it, only
    what the text is made of. */
export const writeOn = (text: string, edit?: object) =>
  request<{ change?: Change; refused?: string; blocks: Block[] }>("POST", "write", { text, edit }, true);

/** Something that pages cite (`typeset_typst::sources::Source`). */
export interface Source {
  key: string;
  kind: "book" | "article" | "web" | "other";
  title: string;
  authors: string[];
  date: string;
  publisher: string;
  container: string;
  volume: string;
  issue: string;
  pages: string;
  url: string;
  visited: string;
  /** The file says nothing else about it: a form can show all of it. */
  is_whole: boolean;
}
export interface SourceFile {
  path: string;
  /** The page has its sources from it. */
  is_read: boolean;
  /** Sources are written into it here. */
  is_own: boolean;
  sources: Source[];
  error?: string;
}
/** What a page with this text can cite. */
export const sourcesOf = async (path: string, text: string) =>
  (await request<{ files: SourceFile[] }>("POST", "sources", { path, text }, true)).files;
/** Writes a source; returns its key. The same one again is no other. */
export const saveSource = async (source: Partial<Source>, taken: string[]) =>
  (await request<{ key: string }>("PUT", "sources", { source, taken }, true)).key;

/** A field of a page's frontmatter; texts by language, `""` for any. */
export type FormField = {
  name: string;
  label: Record<string, string>;
  description: Record<string, string>;
  required: boolean;
  default: unknown;
  deprecated: string | null;
  /** From the schema of the collection. */
  own: boolean;
} & Input;

export type Input =
  | { type: "string"; min: number | null; max: number | null; pattern: string | null }
  | { type: "int" | "float"; min: number | null; max: number | null }
  | { type: "bool" | "color" | "url" | "date" | "datetime" | "image" | "markup" | "page" | "other" }
  | { type: "map"; items: Input }
  | { type: "enum" | "item"; options: string[] }
  | { type: "collected"; collection: string }
  | { type: "list"; items: Input; min: number | null; max: number | null }
  | { type: "object"; fields: FormField[] };

/** Shows the page with `text` as the draft `name`. */
export const proof = (path: string, text: string, name: string, pdf = false) =>
  request<Proof>("POST", "proof", { path, text, name, pdf }, true);

export const formOf = async (path: string) =>
  (await request<{ fields: FormField[] }>("GET", `form/${encoded(path)}`)).fields;

/** `text` with another value in its frontmatter; `null` takes the field out. */
export const withField = async (text: string, name: string, value: unknown) =>
  (await request<{ text: string }>("POST", "field", { text, name, value })).text;

/** Markup as HTML. */
export const snippet = async (markup: string) =>
  (await request<{ html: string }>("POST", "snippet", { markup }, true)).html;

/** The paths of the site's pictures. */
export const pictures = async () =>
  (await request<{ pictures: string[] }>("GET", "pictures")).pictures;

/** The address of a small copy of a picture of the site. */
export const thumbnail = (path: string) => `/api/v1/thumbnail/${encoded(path)}`;

/** The address of the picture itself. */
export const picture = (path: string) => `${thumbnail(path)}?full`;

// ---- Pictures (`src/media.rs`). ----

/** A place in a Typst source that uses a picture. */
export interface PictureUse {
  file: string;
  line: number;
  column: number;
  written: string;
  /** `none`: no call of `image`; `computed`: only known when it runs. */
  alt: { is: "none" | "missing" | "computed" } | { is: "text"; text: string };
}

export interface Picture {
  path: string;
  bytes: number;
  modified: number;
  /** Only of JPEG and PNG. */
  size: [width: number, height: number] | null;
  uses: PictureUse[];
  /** Other files that name it: templates, styles, data. */
  named_in: string[];
}

/** A copy of a picture that is published. */
export interface Copy {
  format: string;
  width: number;
  bytes: number;
}

export const media = async () =>
  (await request<{ pictures: Picture[] }>("GET", "media")).pictures;

/** Takes in a picture and gives its path: another name if that one is taken. */
export const upload = async (path: string, file: File) =>
  (await request<{ path: string }>("PUT", `media/${encoded(path)}`, file)).path;

export const copies = async (path: string) =>
  (await request<{ copies: Copy[] }>("GET", `copies/${encoded(path)}`)).copies;

export const deletePicture = async (path: string) =>
  (await request<{ deleted: Deleted }>("POST", "trash/picture", { path })).deleted;

// ---- Data files (`src/data.rs`). ----

export interface DataFile {
  name: string;
  path: string;
  count: number | null;
  broken: boolean;
  used_in: string[];
}

/** Something wrong; `path` is the names and numbers on the way to it. */
export interface DataProblem {
  path: string[];
  message: string;
  line: number | null;
}

export interface OpenedData {
  path: string;
  text: string;
  hash: string;
  /** Its values can be written; else only its text. */
  writable: boolean;
  /** Dates are `{ $date }`; `null` if it cannot be read. */
  value: unknown;
  input: Input | null;
  problems: DataProblem[];
}

export const dataFiles = async () =>
  (await request<{ files: DataFile[] }>("GET", "data")).files;

export const openData = (path: string) => request<OpenedData>("GET", `data/${encoded(path)}`);

/** Writes all of the values, or the text; `files` is `null` if it is only
    tried (`dry`) or has problems. An item with `$from` is the one that was there. */
export const writeData = (
  path: string,
  base: string,
  to: Rewrite,
  dry: boolean,
) =>
  request<Written>("POST", "data", {
    path,
    base,
    ...to,
    dry,
  });

/** The pages that say all these words, and the first line that does. */
export const findWords = (text: string) =>
  request<{ path: string; line: number; text: string }[]>("POST", "find", { text });

// ---- Publishing (`src/publish.rs`, `src/git.rs`). ----

export interface Publication {
  running: boolean;
  at: number;
  files: number;
  note: string | null;
  /** How long each step that ended took: check, commit, send, tell. */
  ms: number[];
  pages: number;
  commit: string | null;
  sent: string | null;
  told: boolean;
  failed: {
    code: "behind" | "offline" | "errors" | "git" | "told";
    message: string;
    errors: Diagnostic[];
  } | null;
}

export const publication = () => request<Publication>("GET", "publish");

/** Publishes files, or the site as it was in a commit. */
export const publish = (order: { files?: string[]; back_to?: string; note: string }) =>
  request<Publication>("POST", "publish", order);

export const pull = () => request<null>("POST", "pull");

export interface Difference {
  hunks: { line: number; pieces: [kind: " " | "-" | "+", text: string][] }[][];
  binary: boolean;
  cut: boolean;
}

/** How a file differs from what is published, or from a commit. */
export const difference = (path: string, from: string | null, of: string | null) =>
  request<Difference>("POST", "difference", { path, from, of });

export interface Version {
  id: string;
  at: number;
  note: string;
  /** Where the file was then. */
  path: string;
  gone: boolean;
}

export const history = (path: string) =>
  request<Version[]>("GET", `history/${encoded(path)}`);

/** The files a commit changed. */
export const releaseFiles = (id: string) => request<string[]>("GET", `release/${id}`);

/** Writes a file as it is published, or as it was in a commit. */
export const toVersion = async (path: string, from: string | null, of: string | null) =>
  (await request<{ files: Edited[] }>("POST", "version", { path, from, of })).files;

/** What is told of a new version. */
export interface Server {
  host: string | null;
  has_token: boolean;
  fixed: boolean;
}

export const server = () => request<Server>("GET", "server");
export const keepServer = (to: { url: string; token: string | null } | null) =>
  request<Server>("PUT", "server", to);

/** The site as it was last written to its folder. */
export interface Report {
  at: number;
  ms: number;
  pages: number;
  files: number;
  bytes: number;
  pages_by_size: { url: string; html: number; scripts: number }[];
  largest: [path: string, bytes: number][];
}

export const report = () => request<Report | null>("GET", "report");
/** `null` if it has errors. */
export const build = () => request<Report | null>("POST", "build");
export const preview = async () => (await request<{ url: string }>("POST", "preview")).url;

export const doctor = () =>
  request<{ level: "ok" | "warning" | "error"; topic: string; message: string }[]>("GET", "doctor");

// ---- Settings (`src/settings.rs`), themes and packages. ----

/** What is written, or would be; `files` is `null` if nothing was. */
export interface Written {
  text: string;
  problems: DataProblem[];
  files: Edited[] | null;
}

/** What a file is to become: other values, or another text. */
export type Rewrite = { value: unknown } | { text: string };

export interface Settings {
  text: string;
  hash: string;
  /** `null` if it cannot be read. */
  value: Record<string, unknown> | null;
  fields: FormField[];
  problems: DataProblem[];
}

export const settings = () => request<Settings>("GET", "settings");

export const writeSettings = (base: string, to: Rewrite, dry: boolean) =>
  request<Written>("POST", "settings", { base, ...to, dry });

/** Shows a page with other settings as the draft `name`. */
export const look = (path: string, base: string, to: Rewrite, name: string) =>
  request<Proof>("POST", "look", { path, name, settings: { base, ...to } });

export interface Theme {
  name: string;
  version: string | null;
  description: string | null;
  homepage: string | null;
  /** Where it was installed from; `null` if it is the site's own. */
  source: string | null;
  /** Its files are not as they were installed. */
  changed: boolean;
  missing: boolean;
  base_of: string[];
  options: Extract<Input, { type: "object" }> | null;
}

export interface Themes {
  used: string | null;
  themes: Theme[];
  /** Those of the one in use, and whether the site has its own instead. */
  files: { path: string; own: boolean }[];
}

export const themes = () => request<Themes>("GET", "theme");

export const addTheme = (source: string) =>
  request<{
    name: string;
    version: string;
    missing_parent: string | null;
    missing_npm: string[];
  }>("POST", "theme/add", { source });

export const removeTheme = (name: string) => request<null>("POST", "theme/remove", { name });

export interface ThemeUpgrade {
  from: string;
  to: string;
  same: boolean;
  added: string[];
  changed: string[];
  removed: string[];
  /** Files the site has its own copy of, and how the theme's changed. */
  overridden: { path: string; diff: string }[];
  changed_by_hand: boolean;
  errors: string[];
  renames: [string, string][];
  notes: string[];
  done: boolean;
}

export const upgradeTheme = (name: string, to: string, dry: boolean, force = false) =>
  request<ThemeUpgrade>("POST", "theme/upgrade", { name, to: to || null, dry, force });

/** Copies a file of the theme into the site; a template can also only add to
    the theme's (`extend`). */
export const ejectFile = (name: string, file: string, extend: boolean) =>
  request<{ path: string }>("POST", "theme/eject", { name, file, extend });

export interface Package {
  name: string;
  range: string;
  dev: boolean;
  /** `null` if it is not installed. */
  version: string | null;
}

export interface Packages {
  packages: Package[];
  /** Another tool that manages them. */
  manager: string | null;
}

export const packages = () => request<Packages>("GET", "packages");

/** The latest version of each, by name. */
export const latestPackages = () => request<Record<string, string>>("GET", "packages/latest");

export const changePackages = (to: { add?: string[]; dev?: boolean; remove?: string[] }) =>
  request<Packages>("POST", "packages", to);

// ---- Menus (`src/menus.rs`) and terms (`src/terms.rs`). ----

export interface MenuItem {
  /** Its place in the file; `null` for a new one. */
  from: number | null;
  title: string;
  url: string;
  weight: number;
  children: MenuItem[];
}

export interface MenuOf {
  lang: string;
  name: string;
  /** It is the one of every language that has none of its own. */
  shared: boolean;
  items: MenuItem[];
}

export const menus = () => request<{ hash: string; menus: MenuOf[] }>("GET", "menus");

export const saveMenu = async (base: string, lang: string, name: string, items: MenuItem[]) =>
  (await request<{ files: Edited[] }>("POST", "menus", { base, lang, name, items })).files;

export interface TermChange {
  to: string | null;
  to_url: string | null;
  merges: boolean;
  redirects: boolean;
  pages: string[];
  /** Pages that have it from a data file or a computation. */
  skipped: string[];
}

/** Renames a term on its pages, or takes it off them (`to: null`). */
export const changeTerm = (
  it: { taxonomy: string; lang: string; term: string; to: string | null },
  dry: boolean,
) => request<{ change: TermChange; files: Edited[] | null }>("POST", "terms", { ...it, dry });

/** Makes a page, a draft, and gives its version. */
export async function newPage(path: string, title: string): Promise<string> {
  return (await request<{ hash: string }>("POST", "pages", { path, title })).hash;
}

/** Makes all the corrections or none, and gives each changed file as it was. */
export async function makeEdits(edits: Edit[]): Promise<Edited[]> {
  return (await request<{ files: Edited[] }>("POST", "edits", { edits })).files;
}

/** Puts files back as they were, all or none. */
export const undoFiles = (files: Edited[]) => request<object>("POST", "undo", { files });

type Move = { path: string; to: string };

/** Moves pages, all or none; `links` to them follow. */
export const movePages = (moves: Move[], links: boolean) =>
  request<{ moved: Moved[]; files: Edited[] }>("POST", "moves", { moves, links });

/** What moving the pages would do. */
export const tryMoves = async (moves: Move[]) =>
  (await request<{ moved: Moved[] }>("POST", "moves", { moves, links: true, dry: true })).moved;

export const copyPage = async (path: string, to: string, title: string) =>
  (await request<{ files: Edited[] }>("POST", "copies", { path, to, title })).files;

/** Starts a translation, a draft, where the pages of that language are. */
export const translatePage = (path: string, lang: string) =>
  request<{ path: string; files: Edited[] }>("POST", "translations", { path, lang, to: null });

/** The files that link to each of the pages. */
export const linksTo = async (paths: string[]) =>
  (await request<{ links: Links[][] }>("POST", "links", { paths })).links;

/** The deleted pages, the last one first. */
export const trash = async () => (await request<{ deleted: Deleted[] }>("GET", "trash")).deleted;

export const deletePages = async (paths: string[]) =>
  (await request<{ deleted: Deleted[] }>("POST", "trash", { paths })).deleted;

export const restorePages = (ids: string[]) => request<object>("POST", "trash/restore", { ids });

/** Deletes pages for good. */
export const emptyTrash = (ids: string[]) => request<object>("POST", "trash/empty", { ids });

/** Builds the site as it is published; `overview` then has what that found. */
export const check = () => request<object>("POST", "check");

export const keepPreferences = (preferences: Preferences) =>
  request<object>("PUT", "preferences", preferences);

/** What the panel is told as it happens. */
export interface News {
  build(builds: Builds): void;
  /** Files of the site changed, whoever changed them. */
  changed(paths: string[]): void;
  /** The site is being published, or was. */
  published(publication: Publication): void;
  /** Whether the panel's program can be reached; `false` with `gone` once
      it refuses: it was started again, and this page is of the time before. */
  connected(connected: boolean, gone?: boolean): void;
}

/** Listens until the returned function is called; reconnects by itself. */
export function listen(news: News): void {
  const events = new EventSource("/api/v1/events");
  events.addEventListener("open", () => news.connected(true));
  events.addEventListener("error", () => {
    const isGone = events.readyState === EventSource.CLOSED;
    news.connected(false, isGone);
    // The owner may have come in again, in another tab.
    if (isGone) addEventListener("focus", () => listen(news), { once: true });
  });
  events.addEventListener("build", (event) => news.build(JSON.parse(event.data)));
  events.addEventListener("changed", (event) => news.changed(JSON.parse(event.data)));
  events.addEventListener("published", (event) => news.published(JSON.parse(event.data)));
}
