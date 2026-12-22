// "Find or do": every page, setting and action from one field.

import { useEffect, useMemo, useRef, useState } from "preact/hooks";

import { findWords, type FormField, leave, type Page, settings } from "./_api";
import { titleOfScreen, SCREENS } from "./_keys";
import { lookName } from "./_overview";
import { Dialog } from "./_parts";
import { distance, editing, type Facts, newest, SECTIONS, titleOf, useFacts } from "./_site";
import { explain, get, go, inspect, onServer, prefer, say, set, t, undo, useStore } from "./_store";

interface Command {
  group: string;
  text: string;
  hint?: string;
  run: () => void;
}

type Spots = [from: number, to: number][];

interface Hit {
  command: Command;
  spots: Spots;
  snippet?: { text: string; spots: Spots };
}

const plain = (letter: string) =>
  (letter === "I" ? "i" : letter.toLowerCase()).normalize("NFD").charAt(0).replace("ı", "i");

/** The text without case and accents, letter for letter as long as it was. */
const fold = (text: string) => [...text].map(plain).join("");

const wordsOf = (query: string) => fold(query).split(/\s+/).filter(Boolean);

/** Where each word is in the text, or nothing. `isLoose`: a letter may be wrong. */
function match(text: string, words: string[], isLoose = false): Spots | undefined {
  const folded = fold(text);
  const spots: Spots = [];
  for (const word of words) {
    let at = -1;
    if (isLoose && word.length > 3) {
      for (const { index, 0: other } of folded.matchAll(/[\p{L}\p{N}]+/gu)) {
        const isNear = [-1, 0, 1].some(
          (more) => distance(word, other.slice(0, word.length + more)) < 2,
        );
        if (isNear) {
          at = index;
          break;
        }
      }
    } else {
      // The start of a word comes first.
      for (let from = 0; (from = folded.indexOf(word, from)) >= 0; from++) {
        if (at < 0) at = from;
        if (!from || !/[\p{L}\p{N}]/u.test(folded.charAt(from - 1))) {
          at = from;
          break;
        }
      }
    }
    if (at < 0) return undefined;
    spots.push([at, Math.min(at + word.length, folded.length)]);
  }
  return spots.sort((a, b) => a[0] - b[0]);
}

function Marked({ text, spots }: { text: string; spots: Spots }) {
  // As `fold` counts them.
  const letters = [...text];
  const parts = [];
  let at = 0;
  for (const [from, to] of spots) {
    if (from < at) continue;
    parts.push(
      letters.slice(at, from).join(""),
      <mark key={from}>{letters.slice(from, to).join("")}</mark>,
    );
    at = to;
  }
  return (
    <>
      {parts}
      {letters.slice(at).join("")}
    </>
  );
}

function commands(fields: FormField[]): Command[] {
  const doing = t("İşlemler", "Actions");
  const { theme, lang, seen, site } = get();
  const isDark = theme
    ? theme === "dark"
    : matchMedia("(prefers-color-scheme: dark)").matches;
  const actions: Command[] = [
    {
      group: doing,
      text: t("Yeni yazı", "New page"),
      hint: "N",
      run: () => seen?.folders.length && set({ dialog: "new", title: undefined }),
    },
    {
      group: doing,
      text: t("Siteyi denetle", "Check the site"),
      run: () => {
        go("/publish/build");
        void inspect();
      },
    },
    {
      group: doing,
      text: t("Siteyi aç", "Open the site"),
      run: () => void window.open(site, "_blank", "noopener"),
    },
    {
      group: doing,
      text: t("Son işlemi geri al", "Undo the last action"),
      hint: "Ctrl Z",
      run: () => void undo(),
    },
    {
      group: doing,
      text: isDark
        ? t("Açık görünüme geç", "Switch to light")
        : t("Koyu görünüme geç", "Switch to dark"),
      run: () => prefer({ theme: isDark ? "light" : "dark" }),
    },
    {
      group: doing,
      text: t("Paneli İngilizce yap (English)", "Show the panel in Turkish (Türkçe)"),
      run: () => prefer({ lang: lang === "tr" ? "en" : "tr" }),
    },
    {
      group: doing,
      text: t("Klavye kısayolları", "Keyboard shortcuts"),
      hint: "?",
      run: () => set({ dialog: "keys" }),
    },
  ];
  const parts: [href: string, name: string, of: string][] = [
    ["/content/translations", t("Çeviriler", "Translations"), "/content"],
    ["/content/calendar", t("Takvim", "Calendar"), "/content"],
    ["/content/trash", t("Çöp kutusu", "Trash"), "/content"],
    ["/publish/build", t("Derleme ve denetim", "Build and checks"), "/publish"],
    ["/settings/packages", t("Paketler", "Packages"), "/settings"],
    ["/settings/hooks", t("Kancalar", "Hooks"), "/settings"],
    ["/settings/file", "site.toml", "/settings"],
  ];
  if (onServer) {
    parts.push(["/settings/sessions", t("Oturumlar", "Sessions"), "/settings"]);
    actions.push({
      group: doing,
      text: t("Panelden çık", "Leave the panel"),
      run: () => void leave().then(() => location.assign("/login"), (error) => say(explain(error))),
    });
  }
  const screens = SCREENS.map((screen) => ({
    group: t("Yerler", "Places"),
    text: titleOfScreen(screen),
    hint: `G ${t(screen.tr[1], screen.en[1])}`,
    run: () => go(screen.href),
  }));
  const more = parts.map(([href, text, of]) => ({
    group: t("Yerler", "Places"),
    text,
    hint: SCREENS.filter((it) => it.href === of).map(titleOfScreen)[0],
    run: () => go(href),
  }));
  return [...actions, ...screens, ...more, ...fields.flatMap(settingsOf)];
}

/** The settings of a part of `site.toml`, each with the place it has. */
function settingsOf(field: FormField): Command[] {
  const name = ({ label, name }: FormField) => label[get().lang] ?? label.en ?? name;
  const group = t("Ayarlar", "Settings");
  const section = SECTIONS[field.name];
  if (field.type === "object" && section) {
    return field.fields.map((it) => ({
      group,
      text: name(it),
      hint: t(...section),
      run: () => go("/settings", `#s-${field.name}/${it.name}`),
    }));
  }
  const place = field.type === "object" || field.type === "map" ? "more" : "site";
  return [
    { group, text: name(field), run: () => go("/settings", `#s-${place}/${field.name}`) },
  ];
}

function search(query: string, { seen, look }: Facts, all: Command[], inText: InText): Hit[] {
  const page = (it: Page, group: string): Command => {
    const collection = seen.collections.find(
      ({ name, lang }) => name === it.collection && lang === it.lang,
    );
    const its = look(it);
    return {
      group,
      text: titleOf(it),
      hint: [collection?.title ?? it.collection, its !== "live" && lookName(its)]
        .filter(Boolean)
        .join(", "),
      run: () => go(editing(it.path)),
    };
  };
  const own = seen.pages.filter((it) => !it.from);
  const words = wordsOf(query);
  if (!words.length) {
    const recent = get().recent.flatMap((path) => own.find((it) => it.path === path) ?? []);
    const [group, pages] = recent.length
      ? [t("Son açılanlar", "Opened last"), recent]
      : [t("Son yazılar", "Newest pages"), [...own].sort(newest)];
    return [...pages.slice(0, 5).map((it) => page(it, group)), ...all.slice(0, 7)].map(
      (command) => ({ command, spots: [] }),
    );
  }
  const rank = ({ spots, command }: Hit) => {
    const [first] = spots;
    if (!first?.[0]) return 0;
    return /[\s(]/.test([...command.text][first[0] - 1] ?? "") ? 1 : 2;
  };
  const best = (hits: Hit[], most: number) =>
    hits.sort((a, b) => rank(a) - rank(b)).slice(0, most);
  const found = (isLoose: boolean) => {
    const of = <T,>(list: T[], text: (it: T) => string, command: (it: T) => Command) =>
      list.flatMap((it): Hit[] => {
        const spots = match(text(it), words, isLoose);
        return spots ? [{ command: command(it), spots }] : [];
      });
    const pages = of([...own].sort(newest), titleOf, (it) => page(it, t("Sayfalar", "Pages")));
    return [...best(of(all, (it) => it.text, (it) => it), 6), ...best(pages, 6)];
  };
  let hits = found(false);
  const said = inText.query === query ? inText.found : [];
  const titled = new Set(hits.map((it) => it.command.text));
  const texts = said
    .flatMap((it) => {
      const its = own.find((page) => page.path === it.path);
      return its && !titled.has(titleOf(its)) ? [{ ...it, page: its }] : [];
    })
    .sort((a, b) => newest(a.page, b.page))
    .slice(0, 4)
    .map(({ page: its, line, text }) => ({
      command: {
        ...page(its, t("Metinde geçenler", "In the text")),
        run: () => go(editing(its.path), `#${line}`),
      },
      spots: [],
      snippet: { text, spots: match(text, words) ?? [] },
    }));
  if (!hits.length && !texts.length) hits = found(true);
  const title = query.trim();
  if (title.length > 2 && seen.folders.length && !own.some((it) => fold(titleOf(it)) === fold(title))) {
    texts.push({
      command: {
        group: t("Yeni", "New"),
        text: t(`“${title}” başlıklı yeni yazı`, `New page titled “${title}”`),
        run: () => set({ dialog: "new", title }),
      },
      spots: [],
      snippet: { text: "", spots: [] },
    });
  }
  return [...hits, ...texts];
}

interface InText {
  query: string;
  found: Awaited<ReturnType<typeof findWords>>;
}

export function Find() {
  const facts = useFacts();
  useStore((state) => state.lang);
  const [query, setQuery] = useState("");
  const [at, setAt] = useState(0);
  const [fields, setFields] = useState<FormField[]>([]);
  const [inText, setInText] = useState<InText>({ query: "", found: [] });
  const list = useRef<HTMLUListElement>(null);
  const close = () => set({ dialog: undefined });
  useEffect(() => {
    settings().then(
      (it) => setFields(it.fields),
      () => {},
    );
  }, []);
  useEffect(() => {
    if (query.trim().length < 3) return;
    let isLast = true;
    const wait = setTimeout(() => {
      findWords(query).then(
        (found) => isLast && setInText({ query, found }),
        () => {},
      );
    }, 120);
    return () => {
      isLast = false;
      clearTimeout(wait);
    };
  }, [query]);
  const all = useMemo(() => commands(fields), [fields]);
  const hits = useMemo(
    () => (facts ? search(query, facts, all, inText) : []),
    [query, facts, all, inText],
  );
  const now = Math.min(at, hits.length - 1);
  useEffect(() => {
    list.current?.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
  }, [now]);
  const run = (hit?: Hit) => {
    if (!hit) return;
    close();
    hit.command.run();
  };
  const keys = (event: KeyboardEvent) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step && hits.length) setAt((now + step + hits.length) % hits.length);
    else if (event.key === "Enter" && !event.isComposing) run(hits[now]);
    else return;
    event.preventDefault();
  };
  return (
    <Dialog close={close} label={t("Bul ya da yap", "Find or do")} kind="palette">
      <input
        data-first
        value={query}
        placeholder={t("Sayfa, ayar ya da işlem", "A page, a setting or an action")}
        autocomplete="off"
        spellcheck={false}
        role="combobox"
        aria-expanded="true"
        aria-controls="found"
        aria-activedescendant={hits.length ? `hit-${now}` : undefined}
        aria-label={t("Ne arıyorsunuz?", "What are you looking for?")}
        onInput={(event) => {
          setQuery(event.currentTarget.value);
          setAt(0);
        }}
        onKeyDown={keys}
      />
      <ul id="found" ref={list} role="listbox" aria-label={t("Sonuçlar", "Results")}>
        {hits.flatMap(({ command, spots, snippet }, i) => [
          command.group !== hits[i - 1]?.command.group && (
            <li key={`g-${command.group}`} class="g" role="presentation">
              {command.group}
            </li>
          ),
          <li
            key={i}
            id={`hit-${i}`}
            role="option"
            aria-selected={i === now}
            onPointerMove={() => i !== now && setAt(i)}
            onClick={() => run(hits[i])}
          >
            <b>
              <Marked text={command.text} spots={spots} />
            </b>
            <span class="mono faint">{command.hint}</span>
            {snippet?.text && (
              <span class="snippet soft">
                <Marked {...snippet} />
              </span>
            )}
          </li>,
        ])}
        {!hits.length && facts && (
          <li class="g" role="presentation">
            {t("Bir şey bulunamadı. Daha kısa yazmayı deneyin.", "Nothing found. Try a shorter word.")}
          </li>
        )}
      </ul>
      <p class="palette-foot mono faint" aria-hidden="true">
        <span>
          <kbd>↑</kbd> <kbd>↓</kbd> {t("gez", "move")}
        </span>
        <span>
          <kbd>Enter</kbd> {t("aç", "open")}
        </span>
        <span>
          <kbd>Esc</kbd> {t("kapat", "close")}
        </span>
      </p>
    </Dialog>
  );
}
