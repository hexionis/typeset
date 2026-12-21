// The pages of the site: as a list, by language, by day, and the deleted ones.

import type { ComponentChildren } from "preact";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "preact/hooks";

import type { Page } from "./_api";
import { Calendar } from "./_calendar";
import { type Act, Asked, type Asking, canChange, Menu, prepare } from "./_changes";
import { lookName, Peek } from "./_overview";
import { Pop } from "./_parts";
import { type Facts, type Look, newest, titleOf, useFacts } from "./_site";
import { get, go, set, t, useStore } from "./_store";
import { compare, day, digits, language, low, many } from "./_text";
import { Translations } from "./_translations";
import { Trash } from "./_trash";

export function Content() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const [asking, setAsking] = useState<Asking>();
  const act: Act = (kind, pages, lang) => setAsking({ kind, pages, lang });
  const tabs = [
    ["/content", t("Liste", "List")],
    ["/content/translations", t("Çeviriler", "Translations")],
    ["/content/calendar", t("Takvim", "Calendar")],
    ["/content/trash", t("Çöp kutusu", "Trash")],
  ] as const;
  const tab = tabs.find(([href]) => href === at)?.[0] ?? "/content";
  return (
    <div class="pad content">
      <header class="head">
        <h1>{t("İçerik", "Content")}</h1>
        <nav class="order tabs" aria-label={t("Görünüş", "View")}>
          {tabs.map(([href, name]) => (
            <a key={href} href={href} aria-current={tab === href ? "page" : undefined}>
              {name}
            </a>
          ))}
        </nav>
        <button
          class="btn first"
          disabled={!facts?.seen.folders.length}
          onClick={() => set({ dialog: "new" })}
        >
          {t("Yeni yazı", "New page")} <kbd>N</kbd>
        </button>
      </header>
      {!facts ? (
        <p class="soft">{t("Site derleniyor.", "The site is being built.")}</p>
      ) : tab === "/content/translations" ? (
        <Translations facts={facts} act={act} />
      ) : tab === "/content/calendar" ? (
        <Calendar facts={facts} act={act} />
      ) : tab === "/content/trash" ? (
        <Trash />
      ) : (
        <List facts={facts} act={act} />
      )}
      {asking && facts && (
        <Asked
          {...asking}
          // The files may have changed since it was asked.
          pages={asking.pages.map((it) => facts.seen.pages.find((p) => p.path === it.path) ?? it)}
          facts={facts}
          close={() => setAsking(undefined)}
        />
      )}
    </div>
  );
}

// ---- What is listed. ----

interface Filter {
  /** Filters of one kind widen each other; those of different kinds narrow. */
  kind: string;
  value: string;
  label: string;
}

/** What is asked for stays while other screens are open. */
let kept: { text: string; filters: Filter[]; place: string; order: Order } = {
  text: "",
  filters: [],
  place: "",
  order: { by: "date", down: true },
};

interface Order {
  /** `title`, `date`, `words`, `look` or `field:…`. */
  by: string;
  down: boolean;
}

const LOOKS: Look[] = ["live", "changed", "draft", "later", "bad"];

/** All that the pages can be filtered by, group by group. */
function choices({ seen, look }: Facts): [group: string, filters: Filter[]][] {
  const looks = new Set(seen.pages.map(look));
  const years = new Set(seen.pages.flatMap((page) => page.date?.slice(0, 4) ?? []));
  const groups: [string, Filter[]][] = [
    [
      t("Durum", "State"),
      LOOKS.filter((it) => looks.has(it)).map((it) => ({
        kind: "look",
        value: it,
        label: lookName(it),
      })),
    ],
    [
      t("Dil", "Language"),
      seen.languages.length > 1
        ? seen.languages.map((it) => ({ kind: "lang", value: it, label: language(it) }))
        : [],
    ],
    ...seen.taxonomies.map(({ name, titles }): [string, Filter[]] => [
      titles[get().lang] ?? titles[seen.lang] ?? name,
      [...new Set(seen.pages.flatMap((page) => page.terms[name] ?? []))]
        .sort(compare)
        .map((it) => ({ kind: `term:${name}`, value: it, label: it })),
    ]),
    [
      t("Yıl", "Year"),
      [...years]
        .sort()
        .reverse()
        .map((it) => ({ kind: "year", value: it, label: it })),
    ],
  ];
  return groups.filter(([, filters]) => filters.length);
}

function has(page: Page, { kind, value }: Filter, look: Facts["look"]): boolean {
  if (kind === "look") return look(page) === value;
  if (kind === "lang") return page.lang === value;
  if (kind === "year") return page.date?.startsWith(value) ?? false;
  return page.terms[kind.slice(5)]?.includes(value) ?? false;
}

const isIn = (page: Page, place: string) =>
  !place ||
  (place.startsWith("/")
    ? page.collection === null && page.path.startsWith(place.slice(1))
    : place === "-"
      ? page.collection === null
      : `:${page.collection}` === place);

/** The collections, and the folders of the other pages. */
function places({ seen }: Facts): { id: string; name: string; deep: number; count: number }[] {
  const names = [...new Set(seen.collections.map((it) => it.name))].filter(Boolean);
  const title = (name: string) =>
    (
      seen.collections.find((it) => it.name === name && it.lang === get().lang) ??
      seen.collections.find((it) => it.name === name)
    )?.title ?? name;
  const others = seen.pages.filter((page) => page.collection === null);
  const folders = new Set<string>();
  for (const { path } of others) {
    const parts = path.split("/").slice(0, -1);
    // The first is the folder of all pages.
    for (let n = 2; n <= parts.length; n++) folders.add(parts.slice(0, n).join("/"));
  }
  // A folder with only its own page is no place to look in.
  for (const path of folders) {
    if (others.filter((page) => page.path.startsWith(`${path}/`)).length < 2) folders.delete(path);
  }
  const all = [
    { id: "", name: t("Hepsi", "All"), deep: 0 },
    ...names.map((name) => ({ id: `:${name}`, name: title(name), deep: 0 })),
    { id: "-", name: t("Sayfalar", "Pages"), deep: 0 },
    ...[...folders].sort(compare).map((path) => ({
      id: `/${path}/`,
      name: path.split("/").at(-1) ?? path,
      deep: path.split("/").length - 1,
    })),
  ];
  return all.map((it) => ({ ...it, count: seen.pages.filter((page) => isIn(page, it.id)).length }));
}

/** A value of the frontmatter in a cell. */
const shown = (value: unknown): string =>
  value === null || value === undefined
    ? ""
    : Array.isArray(value)
      ? value.map(shown).join(", ")
      : typeof value === "boolean"
        ? value
          ? t("evet", "yes")
          : t("hayır", "no")
        : typeof value === "object"
          ? JSON.stringify(value)
          : String(value);

function sorted(pages: Page[], { by, down }: Order, look: Facts["look"]): Page[] {
  if (by === "date") {
    const all = [...pages].sort(newest);
    if (down) return all;
    // Those without a date stay last.
    return [...all.filter((page) => page.date).reverse(), ...all.filter((page) => !page.date)];
  }
  const less: (a: Page, b: Page) => number =
    by === "words"
      ? (a, b) => a.words - b.words
      : by === "look"
        ? (a, b) => LOOKS.indexOf(look(a)) - LOOKS.indexOf(look(b))
        : by === "title"
          ? (a, b) => compare(titleOf(a), titleOf(b))
          : (a, b) => {
              const [x, y] = [a.fields[by.slice(6)], b.fields[by.slice(6)]];
              return typeof x === "number" && typeof y === "number"
                ? x - y
                : compare(shown(x), shown(y));
            };
  return [...pages].sort((a, b) => (down ? less(b, a) : less(a, b)) || newest(a, b));
}

// ---- The list. ----

function List({ facts, act }: { facts: Facts; act: Act }) {
  const { seen, look } = facts;
  const site = useStore((state) => state.site);
  const lang = useStore((state) => state.lang);
  const [{ text, filters, place, order }, setAsked] = useState(kept);
  const change = (it: Partial<typeof kept>) => {
    kept = { ...kept, ...it };
    setAsked(kept);
    setPeek(undefined);
  };
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set());
  const [selecting, setSelecting] = useState(false);
  const [at, setAt] = useState(0);
  const [peek, setPeek] = useState<{ page: Page; box: DOMRect }>();
  const last = useRef(0);
  const list = useRef<HTMLDivElement>(null);
  const search = useRef<HTMLInputElement>(null);

  const groups = useMemo(() => choices(facts), [facts, lang]);
  const tree = useMemo(() => places(facts), [facts, lang]);
  // A place or filter that is gone hides nothing.
  const here = tree.some((it) => it.id === place) ? place : "";
  const pages = useMemo(() => {
    const words = low(text).split(/\s+/).filter(Boolean);
    const kinds = [...new Set(filters.map((it) => it.kind))];
    const found = seen.pages.filter((page) => {
      if (!isIn(page, here)) return false;
      if (!kinds.every((kind) => filters.some((it) => it.kind === kind && has(page, it, look))))
        return false;
      const all = low([titleOf(page), page.path, ...Object.values(page.terms).flat()].join(" "));
      return words.every((word) => all.includes(word));
    });
    return sorted(found, order, look);
  }, [facts, lang, text, filters, here, order]);

  const chosen = pages.filter((page) => picked.has(page.path));
  const hints = text.trim()
    ? groups
        .flatMap(([group, its]) => its.map((it) => ({ ...it, group })))
        .filter((it) => low(it.label).includes(low(text.trim())))
        .filter((it) => !filters.some((has) => has.kind === it.kind && has.value === it.value))
        .slice(0, 5)
    : [];
  const add = (it: Filter) =>
    change({ filters: [...filters, { kind: it.kind, value: it.value, label: it.label }] });
  const drop = (it: Filter) =>
    change({ filters: filters.filter((o) => o.kind !== it.kind || o.value !== it.value) });

  /** Selects or lets go of a page; `range`: all from the one before to it. */
  const pick = (index: number, range: boolean) => {
    const page = pages[index];
    if (!page) return;
    const next = new Set(chosen.map((page) => page.path));
    const on = !next.has(page.path);
    const [from, to] = range ? [last.current, index].sort((a, b) => a - b) : [index, index];
    for (const { path } of pages.slice(from, (to ?? index) + 1)) {
      if (on) next.add(path);
      else next.delete(path);
    }
    last.current = index;
    setPicked(next);
  };
  const none = () => {
    setPicked(new Set());
    setSelecting(false);
  };

  const visit = (index: number) => {
    const to = Math.max(0, Math.min(pages.length - 1, index));
    setAt(to);
    setPeek(undefined);
    const stand = () => {
      const row = list.current?.querySelector<HTMLElement>(`[data-row="${to}"]`);
      row?.scrollIntoView({ block: "nearest" });
      row?.querySelector<HTMLElement>(".name")?.focus({ preventScroll: true });
      return row;
    };
    // At once: the next key may follow. A row far away has to be drawn first.
    if (!stand()) requestAnimationFrame(stand);
  };

  const down = useRef((_: KeyboardEvent) => {});
  down.current = (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (document.querySelector("dialog[open], .pop")) return;
    const on = event.target as HTMLElement;
    if (on.matches("textarea, input:not([type=checkbox])")) return;
    const row = on.closest<HTMLElement>("[data-row]");
    const key = event.key.toLowerCase();
    const isLetter = get().letters;
    const now = row ? Number(row.dataset.row) : -1;
    if (key === "escape") {
      if (peek) setPeek(undefined);
      else none();
    } else if ((key === "j" && isLetter) || (key === "arrowdown" && row)) visit(row ? now + 1 : at);
    else if ((key === "k" && isLetter) || (key === "arrowup" && row)) visit(row ? now - 1 : at);
    else if (key === "x" && isLetter && row) pick(now, event.shiftKey);
    else if (key === " " && row && on.matches(".name")) {
      const page = pages[now];
      setPeek(peek || !page ? undefined : { page, box: on.getBoundingClientRect() });
    } else if (key === "/" && isLetter) search.current?.focus();
    else return;
    event.preventDefault();
  };
  useEffect(() => {
    const listen = (event: KeyboardEvent) => down.current(event);
    document.addEventListener("keydown", listen);
    return () => document.removeEventListener("keydown", listen);
  }, []);

  // The columns: what every page has, and what the collection's schema adds.
  const fields = here.startsWith(":")
    ? [
        ...new Set(
          seen.collections.filter((it) => `:${it.name}` === here).flatMap((it) => it.fields),
        ),
      ].slice(0, 4)
    : [];
  const [taxonomy, ...others] = seen.taxonomies;
  const terms = others.length
    ? t("Etiketler", "Tags")
    : taxonomy && (taxonomy.titles[lang] ?? taxonomy.titles[seen.lang] ?? taxonomy.name);
  type Column = [by: string, name: string, least: number, share?: number];
  const columns: Column[] = [
    ["title", t("Başlık", "Title"), 170, 3],
    ["look", t("Durum", "State"), 118],
    ["date", t("Tarih", "Date"), 122],
    ...(terms ? [["terms", terms, 90, 1.6] as Column] : []),
    ...fields.map((name): Column => [`field:${name}`, name, 80, 1]),
    ["words", t("Sözcük", "Words"), 58],
  ];
  const sizes = columns.map(([, , least, share]) =>
    share ? `minmax(${least}px, ${share}fr)` : `${least}px`,
  );
  // The boxes, the menu and the gaps are the rest.
  const least = columns.reduce((sum, [, , least]) => sum + least + 12, 28 + 32 + 12);
  const isAll = chosen.length > 0 && chosen.length === pages.length;

  return (
    <div class="browse">
      <nav class="tree" aria-label={t("Nerede?", "Where?")}>
        <ul>
          {tree.map((it) => (
            <li key={it.id} style={`--deep:${it.deep}`}>
              <button
                aria-current={it.id === here ? "true" : undefined}
                onClick={() => change({ place: it.id })}
              >
                <span>{it.name}</span> <b>{digits(it.count)}</b>
              </button>
            </li>
          ))}
        </ul>
      </nav>
      <section class="found" aria-label={t("Sayfalar", "Pages")}>
        <div class="ask-for">
          <input
            ref={search}
            type="search"
            class="input"
            value={text}
            aria-label={t("Sayfalarda ara", "Search the pages")}
            placeholder={t("Başlık, dosya ya da etiket ara", "Search titles, files and tags")}
            onInput={(event) => change({ text: event.currentTarget.value })}
            onKeyDown={(event) => {
              if (event.key === "ArrowDown" || event.key === "Enter") {
                event.preventDefault();
                visit(0);
              }
            }}
          />
          <Pop kind="btn" end label={t("Süz", "Filter")}>
            {() => (
              <div class="slip filters">
                {groups.map(([group, its]) => (
                  <fieldset key={group}>
                    <legend>{group}</legend>
                    <div class="scroll">
                      {its.map((it) => {
                        const on = filters.some((o) => o.kind === it.kind && o.value === it.value);
                        return (
                          <label key={it.value} class="item check">
                            <input
                              type="checkbox"
                              checked={on}
                              onChange={() => (on ? drop(it) : add(it))}
                            />
                            {it.label}
                          </label>
                        );
                      })}
                    </div>
                  </fieldset>
                ))}
              </div>
            )}
          </Pop>
          <button
            class="btn select"
            aria-pressed={selecting}
            onClick={() => (selecting ? none() : setSelecting(true))}
          >
            {selecting ? t("Bitti", "Done") : t("Seç", "Select")}
          </button>
        </div>
        {(filters.length > 0 || hints.length > 0) && (
          <div class="chips">
            {filters.map((it) => (
              <button
                key={it.kind + it.value}
                class="chip on"
                aria-label={t(`${it.label} süzgecini kaldır`, `Remove the filter ${it.label}`)}
                onClick={() => drop(it)}
              >
                {it.label} <span aria-hidden="true">×</span>
              </button>
            ))}
            {hints.map((it) => (
              <button
                key={it.kind + it.value}
                class="chip"
                onClick={() => {
                  add(it);
                  change({ text: "" });
                }}
              >
                <span class="faint">{it.group}:</span> {it.label}
              </button>
            ))}
          </div>
        )}
        <p class="count soft" role="status">
          {many(pages.length, "sayfa", "page", "pages")}
        </p>
        {pages.length ? (
          <div
            ref={list}
            class={`table ${selecting ? "selecting" : ""}`}
            role="table"
            aria-rowcount={pages.length + 1}
            style={`--columns:28px ${sizes.join(" ")} 32px;--least:${least}px`}
          >
            <div role="rowgroup">
              <div class="line titles" role="row" aria-rowindex={1}>
                <span role="columnheader" class="tick">
                  <input
                    type="checkbox"
                    aria-label={t("Hepsini seç", "Select all")}
                    checked={isAll}
                    ref={(el) => {
                      if (el) el.indeterminate = chosen.length > 0 && !isAll;
                    }}
                    onChange={() =>
                      setPicked(new Set(isAll ? [] : pages.map((page) => page.path)))
                    }
                  />
                </span>
                {columns.map(([by, name]) => {
                  const isIt = order.by === by;
                  return (
                    <span
                      key={by}
                      role="columnheader"
                      class={by === "words" ? "number" : ""}
                      aria-sort={isIt ? (order.down ? "descending" : "ascending") : undefined}
                    >
                      {by === "terms" ? (
                        name
                      ) : (
                        <button
                          onClick={() =>
                            change({
                              order: {
                                by,
                                down: isIt ? !order.down : by === "date" || by === "words",
                              },
                            })
                          }
                        >
                          {name}
                          {isIt && <span aria-hidden="true">{order.down ? " ↓" : " ↑"}</span>}
                        </button>
                      )}
                    </span>
                  );
                })}
                <span role="columnheader" aria-label={t("İşlemler", "Actions")} />
              </div>
            </div>
            <Rows count={pages.length} height={[46, 88]} also={at}>
              {(index) => {
                const page = pages[index];
                if (!page) return null;
                const its = look(page);
                return {
                  key: page.path,
                  row: (
                    <>
                      <span role="cell" class="tick">
                        <input
                          type="checkbox"
                          aria-label={t(`Seç: ${titleOf(page)}`, `Select ${titleOf(page)}`)}
                          checked={picked.has(page.path)}
                          onClick={(event) => {
                            event.preventDefault();
                            const { shiftKey } = event;
                            // The browser puts the box back first.
                            setTimeout(() => pick(index, shiftKey));
                          }}
                        />
                      </span>
                      <span role="cell" class="what">
                        <a
                          class="name"
                          href={new URL(page.url, site || location.href).href}
                          target="_blank"
                          rel="noopener"
                          tabIndex={index === at ? 0 : -1}
                          lang={page.lang}
                          onFocus={() => setAt(index)}
                          onBlur={() => setPeek(undefined)}
                        >
                          {titleOf(page)}
                        </a>
                        <span class="mono faint">{page.path}</span>
                      </span>
                      <span role="cell" class={`look ${its}`}>
                        <i class={`pg ${its}`} aria-hidden="true" />
                        {its === "bad" ? (
                          <button
                            class="act"
                            onClick={() => {
                              set({ correct: page.url });
                              go("/");
                            }}
                          >
                            {lookName(its)}
                          </button>
                        ) : (
                          lookName(its)
                        )}
                      </span>
                      <span role="cell" class="soft when">
                        {page.date && day(page.date)}
                      </span>
                      {terms && (
                        <span role="cell" class="soft more">
                          {[...new Set(Object.values(page.terms).flat())].join(", ")}
                        </span>
                      )}
                      {fields.map((name) => (
                        <span key={name} role="cell" class="soft more">
                          {shown(page.fields[name])}
                        </span>
                      ))}
                      <span role="cell" class="soft number more">
                        {!page.failed && digits(page.words)}
                      </span>
                      <span role="cell" class="last">
                        <Menu page={page} facts={facts} act={act} />
                      </span>
                    </>
                  ),
                };
              }}
            </Rows>
          </div>
        ) : (
          <div class="nothing">
            <p>
              {seen.pages.length
                ? t("Aranana uyan sayfa yok.", "No page matches.")
                : t("Sitede henüz sayfa yok.", "The site has no pages yet.")}
            </p>
            {(text || filters.length > 0 || here) && (
              <button
                class="btn"
                onClick={() => change({ text: "", filters: [], place: "" })}
              >
                {t("Hepsini göster", "Show all")}
              </button>
            )}
          </div>
        )}
        {chosen.length > 0 && <Bulk pages={chosen} act={act} none={none} />}
      </section>
      {peek && <Peek {...peek} facts={facts} site={site} />}
    </div>
  );
}

/** What can be done with all the selected pages. */
function Bulk({ pages, act, none }: { pages: Page[]; act: Act; none: () => void }) {
  const own = pages.filter(canChange);
  const drafts = own.filter((page) => page.draft);
  const others = own.filter((page) => !page.draft);
  return (
    <div class="bulk" role="group" aria-label={t("Seçilenler", "The selected pages")}>
      <b role="status">
        {t(`${digits(pages.length)} sayfa seçildi`, `${digits(pages.length)} selected`)}
      </b>
      {get().seen?.taxonomies.length ? (
        <button disabled={!own.length} onClick={() => act("terms", own)}>
          {t("Etiketle", "Tags")}
        </button>
      ) : null}
      {drafts.length > 0 && (
        <button onClick={() => void prepare(drafts, false)}>
          {t("Taslaktan çıkar", "No longer a draft")}
        </button>
      )}
      {others.length > 0 && (
        <button onClick={() => void prepare(others, true)}>
          {t("Taslak yap", "Make a draft")}
        </button>
      )}
      <button disabled={!own.length} onClick={() => act("move", own)}>
        {t("Taşı", "Move")}
      </button>
      <button disabled={!own.length} onClick={() => act("delete", own)}>
        {t("Sil", "Delete")}
      </button>
      <button class="quit" onClick={none}>
        {t("Seçimi bırak", "Clear")}
      </button>
    </div>
  );
}

// ---- Long lists: only what can be seen is drawn. ----

/**
 * Rows of one height (on wide screens and on phones) in the sheet's scroll.
 * The row `also` is drawn wherever it is: the keyboard may stand on it.
 */
export function Rows({
  count,
  height: [wide, small],
  also,
  children,
}: {
  count: number;
  height: [wide: number, small: number];
  also?: number;
  children: (index: number) => { key: string; row: ComponentChildren } | null;
}) {
  const box = useRef<HTMLDivElement>(null);
  const [{ from, to, height }, setSeen] = useState(() => ({
    from: 0,
    to: 30,
    height: innerWidth > 860 ? wide : small,
  }));
  useLayoutEffect(() => {
    const el = box.current;
    const sheet = el?.closest(".sheet");
    if (!el || !sheet) return;
    const look = () => {
      const height = innerWidth > 860 ? wide : small;
      const above = sheet.getBoundingClientRect().top - el.getBoundingClientRect().top;
      const from = Math.max(0, Math.floor(above / height) - 8);
      const to = Math.ceil((above + sheet.clientHeight) / height) + 8;
      setSeen((was) =>
        was.from === from && was.to === to && was.height === height ? was : { from, to, height },
      );
    };
    look();
    sheet.addEventListener("scroll", look, { passive: true });
    const size = new ResizeObserver(look);
    size.observe(sheet);
    size.observe(el);
    return () => {
      sheet.removeEventListener("scroll", look);
      size.disconnect();
    };
  }, [count]);
  const all: number[] = [];
  for (let n = from; n < Math.min(to, count); n++) all.push(n);
  if (also !== undefined && also < count && (also < from || also >= to)) all.push(also);
  return (
    <div ref={box} class="rows" role="rowgroup" style={`height:${count * height}px`}>
      {all.map((n) => {
        const it = children(n);
        return (
          it && (
            <div
              key={it.key}
              class="line"
              role="row"
              data-row={n}
              aria-rowindex={n + 2}
              style={`transform:translateY(${n * height}px);height:${height}px`}
            >
              {it.row}
            </div>
          )
        );
      })}
    </div>
  );
}
