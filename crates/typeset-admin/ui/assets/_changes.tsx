// What can be done with pages: the menu of one, and what is asked before.

import type { ComponentChildren } from "preact";
import { useEffect, useMemo, useState } from "preact/hooks";

import {
  copyPage,
  deletePages,
  type Edit,
  type Folder,
  type Links,
  linksTo,
  type Moved,
  movePages,
  type Page,
  restorePages,
  translatePage,
  tryMoves,
  undoFiles,
} from "./_api";
import { Dialog, Pop } from "./_parts";
import { freePath, Picks } from "./_shell";
import { editing, type Facts, titleOf } from "./_site";
import { correct, done, explain, get, go, say, t, useStore } from "./_store";
import { compare, digits, language, many, slug } from "./_text";

type Kind = "move" | "copy" | "terms" | "date" | "delete";
export type Act = (kind: Kind, pages: Page[], lang?: string) => void;
export interface Asking {
  kind: Kind;
  pages: Page[];
  lang?: string;
}

/** Whether the page has a file of its own. */
export const canChange = (page: Page) => page.from === null;

/** "“A”", or "3 pages". */
const named = (pages: Page[]) =>
  pages.length === 1 && pages[0]
    ? `“${titleOf(pages[0])}”`
    : many(pages.length, "sayfa", "page", "pages");

/** Makes pages drafts, or drafts pages. */
export const prepare = (pages: Page[], draft: boolean) =>
  correct(
    draft
      ? t(`Taslak yapıldı: ${named(pages)}`, `Made a draft: ${named(pages)}`)
      : t(`Taslaktan çıktı: ${named(pages)}`, `No longer a draft: ${named(pages)}`),
    pages.map((page): Edit => ({ kind: "draft", path: page.path, value: draft })),
  );

/** Gives a page the day `to`; its time stays. */
export const giveDay = (page: Page, to: string) =>
  correct(
    t(`Tarihi değişti: ${named([page])}`, `The date was changed: ${named([page])}`),
    [{ kind: "date", path: page.path, value: to + (page.date?.slice(10, 16) ?? "") }],
  );

/** Somebody who writes on the page `from` goes on with `to`. */
function follow(from: string, to: string) {
  if (get().at === editing(from)) go(editing(to));
}

/** Starts a page's translation. */
export async function translate(page: Page, lang: string) {
  try {
    const { path, files } = await translatePage(page.path, lang);
    done(t(`Çeviri taslağı oluşturuldu: ${path}`, `Translation started: ${path}`), () =>
      undoFiles(files),
    );
    follow(page.path, path);
  } catch (error) {
    say(explain(error));
  }
}

/** The languages a page is missing in. */
export const missing = (page: Page, { seen }: Facts) => {
  const there = new Set(seen.pages.filter((it) => it.group === page.group).map((it) => it.lang));
  return seen.languages.filter((lang) => !there.has(lang));
};

type Item = (label: string, run: () => void) => ComponentChildren;

/** `more`: what can be done with it only where the menu is. */
export function Menu({ page, facts, act, more }: { page: Page; facts: Facts; act: Act; more?: (item: Item) => ComponentChildren }) {
  const site = useStore((state) => state.site);
  return (
    <Pop
      kind="dots"
      end
      label={
        <span role="img" aria-label={t(`İşlemler: ${titleOf(page)}`, `Actions: ${titleOf(page)}`)}>
          ⋯
        </span>
      }
    >
      {(close) => {
        const item = (label: string, run: () => void) => (
          <button
            class="item"
            onClick={() => {
              close();
              run();
            }}
          >
            {label}
          </button>
        );
        return (
          <>
            <a
              class="item"
              href={new URL(page.url, site || location.href).href}
              target="_blank"
              rel="noopener"
              onClick={close}
            >
              {t("Sitede aç", "Open on the site")} <span aria-hidden="true">↗</span>
            </a>
            {more?.(item)}
            {canChange(page) ? (
              <>
                {item(t("Taşı ya da yeniden adlandır", "Move or rename"), () =>
                  act("move", [page]),
                )}
                {item(t("Çoğalt", "Duplicate"), () => act("copy", [page]))}
                {facts.seen.taxonomies.length > 0 &&
                  item(t("Etiketle", "Tags"), () => act("terms", [page]))}
                {item(t("Tarihini değiştir", "Change the date"), () => act("date", [page]))}
                {item(
                  page.draft ? t("Taslaktan çıkar", "No longer a draft") : t("Taslak yap", "Make a draft"),
                  () => void prepare([page], !page.draft),
                )}
                {missing(page, facts).map((lang) => (
                  <div key={lang}>
                    {item(
                      t(
                        `Çevirisini başlat: ${language(lang)}`,
                        `Start the translation: ${language(lang)}`,
                      ),
                      () => void translate(page, lang),
                    )}
                  </div>
                ))}
                {item(t("Sil", "Delete"), () => act("delete", [page]))}
              </>
            ) : (
              <p class="hint in-menu">
                {t("Bir veri dosyasından üretiliyor:", "Made from a data file:")}{" "}
                <span class="mono">{page.from}</span>
              </p>
            )}
          </>
        );
      }}
    </Pop>
  );
}

export function Asked({
  kind,
  ...rest
}: Asking & { facts: Facts; close: () => void }) {
  const Form = { move: Move, copy: Copy, terms: Terms, date: When, delete: Delete }[kind];
  return <Form {...rest} />;
}

interface Props {
  pages: Page[];
  facts: Facts;
  close: () => void;
}

/** The buttons under a question. */
const End = ({ close, label, off }: { close: () => void; label: string; off?: boolean }) => (
  <div class="row end">
    <button type="button" class="btn quiet" onClick={close}>
      {t("Vazgeç", "Cancel")}
    </button>
    <button class="btn first" disabled={off}>
      {label}
    </button>
  </div>
);

const Wrong = ({ text }: { text?: string }) =>
  text ? (
    <p class="hint bad" role="alert">
      {text}
    </p>
  ) : null;

/** The folder, name and language ending of a page's file. */
function parts({ path, lang }: Page): { folder: string; name: string; suffix: string } {
  const cut = path.lastIndexOf("/");
  const file = path.slice(cut + 1).replace(/\.typ$/, "");
  const suffix = file.endsWith(`.${lang}`) ? `.${lang}` : "";
  return { folder: path.slice(0, cut), name: file.slice(0, file.length - suffix.length), suffix };
}

function Move({ pages, facts: { seen }, close }: Props) {
  const [first] = pages;
  const only = pages.length === 1 && first ? parts(first) : undefined;
  const [name, setName] = useState(only?.name ?? "");
  // None: each stays in its folder.
  const [place, setPlace] = useState<string>();
  const [links, setLinks] = useState(true);
  const [plan, setPlan] = useState<Moved[]>();
  const [wrong, setWrong] = useState<string>();
  const [busy, setBusy] = useState(false);

  const key = (folder: Folder) => folder.collection ?? "";
  const names = new Map<string, string>();
  for (const folder of seen.folders) {
    if (!pages.some((page) => page.lang === folder.lang)) continue;
    const title =
      folder.collection === null
        ? t("Sayfalar", "Pages")
        : seen.collections.find((it) => it.name === folder.collection && it.lang === folder.lang)
            ?.title;
    if (!names.has(key(folder))) names.set(key(folder), title ?? folder.collection ?? "");
  }
  const moves = pages.flatMap((page) => {
    const its = parts(page);
    const to =
      place === undefined
        ? { path: its.folder, suffix: its.suffix }
        : seen.folders.find((it) => key(it) === place && it.lang === page.lang);
    if (!to) return [];
    const path = `${to.path}/${only ? name.trim() : its.name}${to.suffix}.typ`;
    return path === page.path ? [] : [{ path: page.path, to: path }];
  });
  const asked = JSON.stringify(moves);
  useEffect(() => {
    setPlan(undefined);
    setWrong(undefined);
    if (!moves.length || (only && !name.trim())) return;
    let isLast = true;
    const timer = setTimeout(() => {
      tryMoves(moves).then(
        (plan) => isLast && setPlan(plan),
        (error: unknown) => isLast && setWrong(explain(error)),
      );
    }, 200);
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [asked]);

  const linking = new Map<string, number>();
  for (const { file, count } of plan?.flatMap((it) => it.links) ?? []) {
    linking.set(file, (linking.get(file) ?? 0) + count);
  }
  const save = async (event: Event) => {
    event.preventDefault();
    if (!plan || busy) return;
    setBusy(true);
    try {
      const { moved, files } = await movePages(moves, links);
      const [one] = moved;
      done(
        moved.length === 1 && one
          ? t(`Taşındı: ${one.to}`, `Moved: ${one.to}`)
          : t(`${digits(moved.length)} sayfa taşındı`, `${digits(moved.length)} pages moved`),
        () => undoFiles(files),
      );
      if (one) follow(one.path, one.to);
      close();
    } catch (error) {
      setWrong(explain(error));
      setBusy(false);
    }
  };
  const title = only
    ? t("Taşı ya da yeniden adlandır", "Move or rename")
    : t(`${digits(pages.length)} sayfayı taşı`, `Move ${digits(pages.length)} pages`);
  return (
    <Dialog close={close} label={title} kind="ask">
      <form onSubmit={save}>
        <h2 class="h2">{title}</h2>
        {only && (
          <label class="f">
            <span class="l">{t("Dosyanın adı", "Name of the file")}</span>
            <input
              class="input"
              data-first
              value={name}
              autocomplete="off"
              spellcheck={false}
              onInput={(event) => setName(event.currentTarget.value)}
            />
          </label>
        )}
        <Picks
          legend={t("Nereye?", "Where?")}
          items={[
            ...(only ? [["=", t("Şimdiki yerinde", "Where it is")] as [string, string]] : []),
            ...names,
          ]}
          at={place ?? "="}
          pick={(it) => setPlace(it === "=" ? undefined : it)}
        />
        {plan && (
          <div class="plan">
            <ul class="mono scroll">
              {plan.map((it) => (
                <li key={it.path}>
                  {it.url === it.to_url ? (
                    t(`${it.url} (adresi aynı kalır)`, `${it.url} (keeps its address)`)
                  ) : (
                    <>
                      <span class="del">{it.url}</span> <span class="ins">{it.to_url}</span>
                    </>
                  )}
                </li>
              ))}
            </ul>
            {plan.length < pages.length && (
              <p>
                {t(
                  `Öteki ${digits(pages.length - plan.length)} sayfa yerinde kalır: ya zaten orada ya da orası başka bir dilin yeri.`,
                  `The other ${digits(pages.length - plan.length)} stay where they are: they are there already, or it is a place for another language.`,
                )}
              </p>
            )}
            {plan.some((it) => it.alias) && (
              <p class="hint">
                {t(
                  "Eski adresi açanlar yenisine yönlendirilir.",
                  "Whoever opens the old address is led to the new one.",
                )}
              </p>
            )}
            {linking.size > 0 && (
              <>
                <label class="switch">
                  <input
                    type="checkbox"
                    role="switch"
                    checked={links}
                    onChange={(event) => setLinks(event.currentTarget.checked)}
                  />
                  {t(
                    `${digits(linking.size)} dosyadaki bağlantıları da güncelle`,
                    `Update the links in ${many(linking.size, "", "file", "files")} too`,
                  )}
                </label>
                <Files links={[...linking].map(([file, count]) => ({ file, count }))} />
              </>
            )}
          </div>
        )}
        <Wrong text={wrong} />
        <End close={close} label={t("Taşı", "Move")} off={!plan || busy} />
      </form>
    </Dialog>
  );
}

const Files = ({ links }: { links: Links[] }) => (
  <ul class="mono soft scroll files">
    {links.map(({ file, count }) => (
      <li key={file}>
        {file}
        {count > 1 && ` (${digits(count)})`}
      </li>
    ))}
  </ul>
);

function Copy({ pages: [page], facts: { seen }, close }: Props) {
  const [title, setTitle] = useState(
    page ? t(`${titleOf(page)} (kopya)`, `${titleOf(page)} (copy)`) : "",
  );
  const [wrong, setWrong] = useState<string>();
  if (!page) return null;
  const name = title.trim();
  const { folder, suffix, name: file } = parts(page);
  // A page that is a folder's `index.typ` is copied beside that folder.
  const isIndex = file === "index" && page.collection !== null;
  const place = isIndex ? folder.slice(0, folder.lastIndexOf("/")) : folder;
  const to = freePath(
    { collection: page.collection, lang: page.lang, path: place, suffix },
    slug(name, page.lang),
    seen.pages,
  );
  const save = async (event: Event) => {
    event.preventDefault();
    try {
      const files = await copyPage(page.path, to, name);
      done(t(`Taslak oluşturuldu: ${to}`, `Draft made: ${to}`), () => undoFiles(files));
      close();
    } catch (error) {
      setWrong(explain(error));
    }
  };
  return (
    <Dialog close={close} label={t("Çoğalt", "Duplicate")} kind="ask">
      <form onSubmit={save}>
        <h2 class="h2">{t("Çoğalt", "Duplicate")}</h2>
        <label class="f">
          <span class="l">{t("Kopyanın başlığı", "Title of the copy")}</span>
          <input
            class="input big"
            data-first
            value={title}
            lang={page.lang}
            autocomplete="off"
            onInput={(event) => setTitle(event.currentTarget.value)}
          />
        </label>
        <p class="file-name mono">{name && to}</p>
        <Wrong text={wrong} />
        <End close={close} label={t("Taslağı oluştur", "Make the draft")} off={!name} />
      </form>
    </Dialog>
  );
}

function Terms({ pages, facts: { seen }, close }: Props) {
  // What was changed here: on all the pages, or on none.
  const [set, setSet] = useState<Record<string, boolean>>({});
  const [typed, setTyped] = useState<Record<string, string>>({});
  const id = (taxonomy: string, term: string) => `${taxonomy}\n${term}`;
  const groups = useMemo(
    () =>
      seen.taxonomies.map(({ name, titles }) => ({
        name,
        title: titles[get().lang] ?? titles[seen.lang] ?? name,
        // Those of the pages' own languages.
        terms: [
          ...new Set(
            seen.pages
              .filter((page) => pages.some((it) => it.lang === page.lang))
              .flatMap((page) => page.terms[name] ?? []),
          ),
        ].sort(compare),
      })),
    [],
  );
  const add = (name: string) => {
    const term = typed[name]?.trim();
    if (term) setSet({ ...set, [id(name, term)]: true });
    setTyped({ ...typed, [name]: "" });
  };
  const save = async (event: Event) => {
    event.preventDefault();
    const edits = pages.flatMap((page) =>
      groups.flatMap(({ name }): Edit[] => {
        const has = page.terms[name] ?? [];
        const its = Object.entries({
          ...set,
          // What is typed counts without Enter too.
          ...(typed[name]?.trim() && { [id(name, typed[name].trim())]: true }),
        }).flatMap(([key, on]) => {
          const [taxonomy, term = ""] = key.split("\n");
          return taxonomy === name && has.includes(term) !== on ? [{ term, on }] : [];
        });
        if (!its.length) return [];
        return [
          {
            kind: "terms",
            path: page.path,
            taxonomy: name,
            add: its.filter((it) => it.on).map((it) => it.term),
            remove: its.filter((it) => !it.on).map((it) => it.term),
          },
        ];
      }),
    );
    if (
      !edits.length ||
      (await correct(
        t(`Etiketleri değişti: ${named(pages)}`, `Tags changed: ${named(pages)}`),
        edits,
      ))
    )
      close();
  };
  return (
    <Dialog close={close} label={t("Etiketle", "Tags")} kind="ask">
      <form onSubmit={save}>
        <h2 class="h2">{t(`Etiketler: ${named(pages)}`, `Tags: ${named(pages)}`)}</h2>
        {groups.map(({ name, title, terms }) => {
          const added = Object.keys(set)
            .map((key) => key.split("\n"))
            .flatMap(([taxonomy, term = ""]) =>
              taxonomy === name && !terms.includes(term) ? [term] : [],
            );
          return (
            <fieldset key={name} class="f">
              <legend class="l">{title}</legend>
              <div class="picks scroll">
                {[...terms, ...added].map((term) => {
                  const count = pages.filter((page) => page.terms[name]?.includes(term)).length;
                  const now = set[id(name, term)];
                  const on = now ?? count === pages.length;
                  const some = now === undefined && count > 0 && !on;
                  return (
                    <label key={term} class={some ? "some" : ""}>
                      <input
                        type="checkbox"
                        checked={on}
                        ref={(el) => {
                          if (el) el.indeterminate = some;
                        }}
                        onChange={() => setSet({ ...set, [id(name, term)]: !on })}
                      />
                      {term}
                      {some && <span class="faint"> {`${digits(count)}/${digits(pages.length)}`}</span>}
                    </label>
                  );
                })}
              </div>
              <input
                class="input"
                aria-label={t(`Yeni: ${title}`, `New: ${title}`)}
                placeholder={t("Yenisini yazıp Enter'a basın", "Type a new one and press Enter")}
                value={typed[name] ?? ""}
                autocomplete="off"
                onInput={(event) => setTyped({ ...typed, [name]: event.currentTarget.value })}
                onKeyDown={(event) => {
                  if (event.key !== "Enter" || !typed[name]?.trim()) return;
                  event.preventDefault();
                  add(name);
                }}
              />
            </fieldset>
          );
        })}
        <End close={close} label={t("Kaydet", "Save")} />
      </form>
    </Dialog>
  );
}

function When({ pages: [page], close }: Props) {
  const [date, setDate] = useState(page?.date?.slice(0, 10) ?? "");
  const [time, setTime] = useState(page?.date?.slice(11, 16) ?? "");
  if (!page) return null;
  const save = async (event: Event) => {
    event.preventDefault();
    const value = time ? `${date}T${time}` : date;
    const text = t(`Tarihi değişti: ${named([page])}`, `The date was changed: ${named([page])}`);
    if (await correct(text, [{ kind: "date", path: page.path, value }])) close();
  };
  const isLater = date > today();
  return (
    <Dialog close={close} label={t("Tarihini değiştir", "Change the date")} kind="ask">
      <form onSubmit={save}>
        <h2 class="h2">{t(`Tarih: ${named([page])}`, `Date: ${named([page])}`)}</h2>
        <div class="row">
          <label class="f">
            <span class="l">{t("Gün", "Day")}</span>
            <input
              type="date"
              class="input"
              data-first
              required
              value={date}
              onInput={(event) => setDate(event.currentTarget.value)}
            />
          </label>
          <label class="f">
            <span class="l">{t("Saat (isteğe bağlı)", "Time (optional)")}</span>
            <input
              type="time"
              class="input"
              value={time}
              onInput={(event) => setTime(event.currentTarget.value)}
            />
          </label>
        </div>
        {isLater && (
          <p class="hint">
            {t(
              "Tarihi ileride olan sayfa o güne kadar sitede görünmez. O gün ya da sonra site yeniden derlenince yayına girer.",
              "A page dated ahead does not appear until that day. It is published when the site is built on or after it.",
            )}
          </p>
        )}
        <End close={close} label={t("Kaydet", "Save")} off={!date} />
      </form>
    </Dialog>
  );
}

/** Today as pages write it. */
export function today(): string {
  const now = new Date();
  const two = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

function Delete({ pages, close }: Props) {
  const [links, setLinks] = useState<Links[]>([]);
  const [wrong, setWrong] = useState<string>();
  const [busy, setBusy] = useState(false);
  const paths = pages.map((page) => page.path);
  useEffect(() => {
    linksTo(paths).then(
      (all) => {
        const files = new Map<string, number>();
        for (const { file, count } of all.flat()) {
          // Links among the deleted go with them.
          if (!paths.includes(file)) files.set(file, (files.get(file) ?? 0) + count);
        }
        setLinks([...files].map(([file, count]) => ({ file, count })));
      },
      (error: unknown) => setWrong(explain(error)),
    );
  }, []);
  const save = async (event: Event) => {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    try {
      const deleted = await deletePages(paths);
      done(t(`Silindi: ${named(pages)}`, `Deleted: ${named(pages)}`), () =>
        restorePages(deleted.map((it) => it.id)),
      );
      close();
      if (paths.some((path) => get().at === editing(path))) go("/content");
    } catch (error) {
      setWrong(explain(error));
      setBusy(false);
    }
  };
  const title = t(`Silinsin mi? ${named(pages)}`, `Delete ${named(pages)}?`);
  return (
    <Dialog close={close} label={title} kind="ask">
      <form onSubmit={save}>
        <h2 class="h2">{title}</h2>
        <p>
          {t(
            "Çöp kutusuna gider; oradan geri alınabilir.",
            "It goes to the trash and can be restored from there.",
          )}
        </p>
        {links.length > 0 && (
          <div class="plan">
            <p class="is-red">
              {t(
                `${digits(links.length)} dosyada buraya verilen bağlantı bozulacak:`,
                `Links to it will break in ${many(links.length, "", "file", "files")}:`,
              )}
            </p>
            <Files links={links} />
          </div>
        )}
        <Wrong text={wrong} />
        <div class="row end">
          <button type="button" class="btn quiet" data-first onClick={close}>
            {t("Vazgeç", "Cancel")}
          </button>
          <button class="btn first" disabled={busy}>
            {t("Sil", "Delete")}
          </button>
        </div>
      </form>
    </Dialog>
  );
}
