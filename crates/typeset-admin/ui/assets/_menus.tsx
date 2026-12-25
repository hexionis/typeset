// The menus of the site, a tree for each language.

import { useEffect, useState } from "preact/hooks";

import { type MenuItem, type MenuOf, menus, type Overview, saveMenu, undoFiles } from "./_api";
import { SaveBar, useDraft } from "./_draft";
import { lookTabs } from "./_keys";
import { Pop, Tabs, useFlip } from "./_parts";
import { PagePicker } from "./_pickers";
import { editing, type Facts, titleOf, useFacts } from "./_site";
import { done, explain, say, t, useStore } from "./_store";
import { language, upper } from "./_text";

/** An item in the order it is shown, and how deep it is. */
interface Row {
  key: string;
  depth: number;
  from: number | null;
  title: string;
  url: string;
  weight: number;
}

/** Under an item there can be others; deeper ones only where there are some. */
const DEEPEST = 1;

let fresh = 0;

const flat = (items: MenuItem[], depth = 0, above = ""): Row[] =>
  items.flatMap(({ children, ...item }) => {
    const key = `${above}/${item.from}`;
    return [{ ...item, key, depth }, ...flat(children, depth + 1, key)];
  });

function tree(rows: Row[]): MenuItem[] {
  const top: MenuItem[] = [];
  const way = [top];
  const parents: string[] = [""];
  for (const { key, depth, title, url, weight, from } of rows) {
    const level = Math.min(depth, way.length - 1);
    // Below another item it is a new one there.
    const isAtHome = key === `${parents[level]}/${from}`;
    const item: MenuItem = { from: isAtHome ? from : null, title, url, weight, children: [] };
    way[level]?.push(item);
    way.length = level + 1;
    parents.length = level + 1;
    way.push(item.children);
    parents.push(key);
  }
  return top;
}

/** Where the rows below row `i` end. */
function end(rows: Row[], i: number): number {
  const depth = rows[i]?.depth ?? 0;
  const next = rows.findIndex((row, at) => at > i && row.depth <= depth);
  return next < 0 ? rows.length : next;
}

/** No row is deeper than one below the row above it. */
function settled(rows: Row[]): Row[] {
  let above = -1;
  return rows.map((row) => {
    const depth = Math.min(row.depth, above + 1);
    above = depth;
    return depth === row.depth ? row : { ...row, depth };
  });
}

const isAddress = (url: string) => /^(\/|https?:\/\/[^/])/.test(url.trim());

/** Whether the site has something at an address of its own. A file of
    `static/` is not known here. */
function isKnown(url: string, { pages, collections, taxonomies }: Overview): boolean {
  const path = url.trim().replace(/[?#].*/, "");
  if (!path.startsWith("/") || /\.[^/]+$/.test(path)) return true;
  const same = (it: string) => it.replace(/\/$/, "") === path.replace(/\/$/, "");
  const terms = taxonomies.flatMap((it) => it.terms.map((term) => term.url));
  return (
    pages.some((page) => same(page.url)) ||
    collections.some((it) => same(it.url)) ||
    terms.some((it) => same(it) || same(it.replace(/[^/]+\/$/, "")))
  );
}

export function Menus() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const seen = useStore((state) => state.seen);
  const [all, setAll] = useState<{ hash: string; menus: MenuOf[] }>();
  const [wrong, setWrong] = useState("");
  const load = () =>
    menus().then(
      (it) => {
        setAll(it);
        setWrong("");
      },
      (error: unknown) => setWrong(explain(error)),
    );
  useEffect(() => void load(), [seen]);
  const [, , lang, name] = at.split("/").map(decodeURIComponent);
  const own = all?.menus.filter((it) => it.lang === (lang || facts?.seen.lang)) ?? [];
  const menu = own.find((it) => it.name === (name || "main")) ?? own[0];
  if (!facts || !all || !menu) {
    return (
      <div class="pad content lists">
        <header class="head">
          <h1>{t("Görünüm", "Look")}</h1>
          <Tabs tabs={lookTabs()} at="/menus" label={t("Bölüm", "Part")} />
        </header>
        {wrong && <p class="none">{wrong}</p>}
      </div>
    );
  }
  return (
    <Tree
      key={`${menu.lang}/${menu.name}`}
      menu={menu}
      isElsewhere={all.menus.some(
        (it) => it.shared && it.name === menu.name && it.lang !== menu.lang,
      )}
      hash={all.hash}
      names={own.map((it) => it.name)}
      facts={facts}
      load={load}
    />
  );
}

const nameOf = (name: string) =>
  name === "main"
    ? t("Ana menü", "Main menu")
    : name === "footer"
      ? t("Alt bilgi", "Footer")
      : upper(name);

function Tree({
  menu,
  isElsewhere,
  hash,
  names,
  facts,
  load,
}: {
  menu: MenuOf;
  /** Another language shows it too. */
  isElsewhere: boolean;
  hash: string;
  names: string[];
  facts: Facts;
  load: () => Promise<void>;
}) {
  const { seen } = facts;
  const { lang, name } = menu;
  const draft = useDraft(`menu ${lang}/${name}`, hash, flat(menu.items));
  const rows = draft.value;
  const [drag, setDrag] = useState<string>();
  const [over, setOver] = useState<{ key: string; after: boolean; depth: number }>();
  const [isBusy, setBusy] = useState(false);
  const [list, keep] = useFlip<HTMLUListElement>([rows]);
  const deepest = Math.max(DEEPEST, ...flat(menu.items).map((row) => row.depth));
  const stale = draft.dirty && draft.base !== hash;

  const put = (next: Row[]) => {
    keep();
    draft.set(settled(next));
  };
  const change = (key: string, part: Partial<Row>) =>
    draft.set(rows.map((row) => (row.key === key ? { ...row, ...part } : row)));
  const focus = (key: string) =>
    requestAnimationFrame(() =>
      list.current?.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"] input`)?.focus(),
    );
  /** The row changes places with the one before or after it, both with what is below them. */
  const step = (i: number, by: number) => {
    const row = rows[i];
    if (!row) return;
    const mine = rows.slice(i, end(rows, i));
    if (by > 0) {
      const next = i + mine.length;
      if (rows[next]?.depth !== row.depth) return;
      const after = end(rows, next);
      put([...rows.slice(0, i), ...rows.slice(next, after), ...mine, ...rows.slice(after)]);
    } else {
      let before = i - 1;
      while (before >= 0 && (rows[before]?.depth ?? 0) > row.depth) before--;
      if (before < 0 || rows[before]?.depth !== row.depth) return;
      put([
        ...rows.slice(0, before),
        ...mine,
        ...rows.slice(before, i),
        ...rows.slice(i + mine.length),
      ]);
    }
  };
  const canNest = (i: number) => {
    const row = rows[i];
    const above = rows[i - 1];
    if (!row || !above || above.depth < row.depth) return false;
    const mine = rows.slice(i, end(rows, i));
    return Math.max(...mine.map((it) => it.depth)) + 1 <= deepest;
  };
  const nest = (i: number, by: number) => {
    const row = rows[i];
    if (!row || (by > 0 ? !canNest(i) : row.depth === 0)) return;
    const until = end(rows, i);
    put(rows.map((it, at) => (at >= i && at < until ? { ...it, depth: it.depth + by } : it)));
  };
  const drop = () => {
    const i = rows.findIndex((row) => row.key === drag);
    const row = rows[i];
    if (!row || !over) return;
    const mine = rows.slice(i, end(rows, i));
    if (mine.some((it) => it.key === over.key)) return;
    const rest = rows.filter((it) => !mine.includes(it));
    let at = rest.findIndex((it) => it.key === over.key);
    const target = rest[at];
    if (!target) return;
    // After an item means after what is below it, unless it goes there.
    if (over.after) at = over.depth > target.depth ? at + 1 : end(rest, at);
    const by = Math.min(over.depth, (rest[at - 1]?.depth ?? -1) + 1) - row.depth;
    const deep = Math.max(...mine.map((it) => it.depth)) + by;
    const shift = by - Math.max(0, deep - deepest);
    const moved = mine.map((it) => ({ ...it, depth: Math.max(0, it.depth + shift) }));
    put([...rest.slice(0, at), ...moved, ...rest.slice(at)]);
  };
  const remove = (i: number) => {
    // What was below it moves up.
    const until = end(rows, i);
    put(
      rows
        .map((row, at) => (at > i && at < until ? { ...row, depth: row.depth - 1 } : row))
        .filter((_, at) => at !== i),
    );
  };
  const add = (title: string, url: string) => {
    const key = `new${++fresh}`;
    put([...rows, { key, depth: 0, from: null, title, url, weight: 0 }]);
    focus(key);
  };
  const save = async () => {
    if (isBusy) return;
    setBusy(true);
    try {
      const files = await saveMenu(draft.base, lang, name, tree(rows));
      draft.drop();
      await load();
      done(t("Menü kaydedildi.", "The menu was saved."), () => undoFiles(files));
    } catch (error) {
      say(explain(error));
      await load();
    }
    setBusy(false);
  };
  const keys = (event: KeyboardEvent, i: number, key: string) => {
    if (!event.altKey) return;
    const act = {
      ArrowUp: () => step(i, -1),
      ArrowDown: () => step(i, 1),
      ArrowRight: () => nest(i, 1),
      ArrowLeft: () => nest(i, -1),
    }[event.key];
    if (!act) return;
    event.preventDefault();
    act();
    focus(key);
  };

  const bad = rows.filter((row) => !row.title.trim() || !isAddress(row.url)).length;
  // Pages that put themselves here are not in `site.toml`.
  const guests = seen.pages.flatMap((page) =>
    page.lang === lang
      ? (page.menu ?? []).filter((it) => it.name === name).map((it) => ({ page, ...it }))
      : [],
  );
  const pages = seen.pages.filter((page) => page.lang === lang);
  const picker = (take: (url: string, title?: string) => void) => (
    <PagePicker
      pages={pages}
      take={(page) => take(page.url, titleOf(page))}
      outside={(url) =>
        url.startsWith("mailto:")
          ? say(
              t(
                "Menüye e-posta adresi konamaz; bir iletişim sayfası bağlayın.",
                "A menu cannot have an e-mail address; link to a contact page.",
              ),
            )
          : take(url)
      }
    />
  );
  return (
    <div class="pad content lists">
      <header class="head">
        <h1>{t("Görünüm", "Look")}</h1>
        <Tabs tabs={lookTabs()} at="/menus" label={t("Bölüm", "Part")} />
        <SaveBar
          dirty={draft.dirty}
          stale={stale}
          bad={bad}
          busy={isBusy}
          save={() => void save()}
          back={draft.drop}
        />
      </header>
      <div class="row kinds">
        {seen.languages.length > 1 && (
          <nav class="seg" aria-label={t("Dil", "Language")}>
            {seen.languages.map((it) => (
              <a
                key={it}
                href={`/menus/${it}/${encodeURIComponent(name)}`}
                aria-current={it === lang ? "page" : undefined}
              >
                {upper(language(it))}
              </a>
            ))}
          </nav>
        )}
        {names.length > 1 && (
          <nav class="seg" aria-label={t("Menü", "Menu")}>
            {names.map((it) => (
              <a
                key={it}
                href={`/menus/${lang}/${encodeURIComponent(it)}`}
                aria-current={it === name ? "page" : undefined}
              >
                {nameOf(it)}
              </a>
            ))}
          </nav>
        )}
      </div>
      <Look rows={rows} title={seen.title} lang={lang} open={focus} />
      {menu.shared && (lang !== seen.lang || isElsewhere) && (
        <p class="hint">
          {lang === seen.lang
            ? t(
                "Kendi menüsü olmayan diller de bunu gösterir.",
                "Languages without a menu of their own show this one too.",
              )
            : t(
                `Bu dilin kendi menüsü yok, ${language(seen.lang)} menüsü görünüyor. Burada değiştirip kaydedince kendi menüsü olur.`,
                `This language has no menu of its own and shows the ${language(seen.lang)} one. Change it here and save to give it one.`,
              )}
        </p>
      )}
      <ul class="menu-rows" ref={list}>
        {rows.map((row, i) => {
          const isLost = !isKnown(row.url, seen);
          const isWrong = !isAddress(row.url);
          const isOver = over?.key === row.key && drag !== row.key;
          return (
            <li
              key={row.key}
              data-key={row.key}
              style={{ "--depth": String(row.depth) }}
              class={`${row.depth ? "child" : ""} ${drag === row.key ? "held" : ""} ${isOver ? (over.after ? "after" : "before") : ""}`}
              onDragOver={(event) => {
                if (!drag) return;
                event.preventDefault();
                const box = event.currentTarget.getBoundingClientRect();
                const after = event.clientY > box.top + box.height / 2;
                // To the right: below that item.
                const isInside = after && event.clientX > box.left + 90;
                setOver({ key: row.key, after, depth: row.depth + Number(isInside) });
              }}
              onDrop={(event) => {
                event.preventDefault();
                drop();
                setDrag(undefined);
                setOver(undefined);
              }}
            >
              {isOver && <i class="line" style={{ "--in": String(over.depth - row.depth) }} />}
              <span
                class="grab"
                draggable
                aria-hidden="true"
                title={t(
                  "Sürükleyin; sağa bırakınca üsttekinin altına girer",
                  "Drag; dropped to the right it goes under the item above",
                )}
                onDragStart={(event) => {
                  setDrag(row.key);
                  event.dataTransfer?.setData("text/plain", row.title);
                }}
                onDragEnd={() => {
                  setDrag(undefined);
                  setOver(undefined);
                }}
              />
              <input
                class={`cell-in name-in ${row.title.trim() ? "" : "bad"}`}
                value={row.title}
                aria-label={t(`${i + 1}. satırın adı`, `Name of row ${i + 1}`)}
                aria-invalid={!row.title.trim()}
                placeholder={t("Adı", "Name")}
                autocomplete="off"
                onInput={(event) => change(row.key, { title: event.currentTarget.value })}
                onKeyDown={(event) => keys(event, i, row.key)}
              />
              <span class="to">
                <Pop
                  kind={`act mono ${isWrong || isLost ? "is-red" : ""}`}
                  label={
                    <>
                      <span class="sr">{t("Adresi:", "Address:")} </span>
                      {row.url || t("adres seçin", "choose an address")}
                    </>
                  }
                >
                  {(close) =>
                    picker((url) => {
                      close();
                      change(row.key, { url });
                    })
                  }
                </Pop>
                {isLost && !isWrong && (
                  <span class="is-red">{t("böyle bir sayfa yok", "no such page")}</span>
                )}
              </span>
              <Pop
                kind="dots"
                end
                label={
                  <>
                    ⋯<span class="sr">{t(`${row.title}: işlemler`, `${row.title}: actions`)}</span>
                  </>
                }
              >
                {(close) => {
                  const act = (f: () => void) => () => {
                    close();
                    f();
                  };
                  return (
                    <>
                      <button type="button" class="item" onClick={act(() => step(i, -1))}>
                        {t("Yukarı taşı", "Move up")} <kbd>Alt ↑</kbd>
                      </button>
                      <button type="button" class="item" onClick={act(() => step(i, 1))}>
                        {t("Aşağı taşı", "Move down")} <kbd>Alt ↓</kbd>
                      </button>
                      {canNest(i) && (
                        <button type="button" class="item" onClick={act(() => nest(i, 1))}>
                          {t("Üsttekinin altına al", "Put under the one above")} <kbd>Alt →</kbd>
                        </button>
                      )}
                      {row.depth > 0 && (
                        <button type="button" class="item" onClick={act(() => nest(i, -1))}>
                          {t("Bir üst sıraya çıkar", "Move one level up")} <kbd>Alt ←</kbd>
                        </button>
                      )}
                      <button type="button" class="item is-red" onClick={act(() => remove(i))}>
                        {t("Menüden kaldır", "Take out of the menu")}
                      </button>
                    </>
                  );
                }}
              </Pop>
            </li>
          );
        })}
      </ul>
      {!rows.length && (
        <p class="soft">{t("Bu menüde henüz bir şey yok.", "There is nothing in this menu yet.")}</p>
      )}
      <p>
        <Pop kind="btn" label={t("Menüye ekle", "Add to the menu")}>
          {(close) =>
            picker((url, title) => {
              close();
              add(title ?? "", url);
            })
          }
        </Pop>
      </p>
      {guests.length > 0 && (
        <section class="of-list">
          <h2>{t("Kendini bu menüye koyan yazılar", "Pages that put themselves here")}</h2>
          <p class="soft">
            {t(
              "Bunların yeri yazının kendi bilgilerinde belirleniyor; sitede yukarıdakilerle birlikte görünürler.",
              "Their place is set in the details of the page; the site shows them together with those above.",
            )}
          </p>
          <ul class="plain">
            {guests.map(({ page, title }) => (
              <li key={page.path}>
                <a class="act" href={editing(page.path)}>
                  {title ?? titleOf(page)}
                </a>{" "}
                <span class="mono faint">{page.url}</span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

/** The menu as a site shows it; a press on a name goes to its row. */
function Look({
  rows,
  title,
  lang,
  open,
}: {
  rows: Row[];
  title: string;
  lang: string;
  open: (key: string) => void;
}) {
  const tops = rows.flatMap((row, i) =>
    row.depth ? [] : [{ row, below: rows.slice(i + 1, end(rows, i)) }],
  );
  return (
    <div class="look-of" lang={lang} role="group" aria-label={t("Menünün görünüşü", "How the menu looks")}>
      <b>{title}</b>
      <ul>
        {tops.map(({ row, below }) => (
          <li key={row.key}>
            <button type="button" onClick={() => open(row.key)}>
              {row.title || "…"}
            </button>
            {below.length > 0 && (
              <ul>
                {below.map((it) => (
                  <li key={it.key}>
                    <button type="button" onClick={() => open(it.key)}>
                      {it.title || "…"}
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
