// The words pages are filed under: how many pages have each, and other names
// for them.

import { useEffect, useState } from "preact/hooks";

import { changeTerm, type Page, type Term, type TermChange, undoFiles } from "./_api";
import { pageTabs } from "./_keys";
import { Dialog, Pop, Tabs, useFlip } from "./_parts";
import { editing, type Facts, newest, titleOf, useFacts } from "./_site";
import { done, explain, go, say, t, useStore } from "./_store";
import { compare, day, digits, language, low, upper } from "./_text";

interface Counted extends Term {
  pages: Page[];
}

const address = (...parts: string[]) => `/terms/${parts.map(encodeURIComponent).join("/")}`;

export function Terms() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  if (!facts) return <div class="pad" />;
  const { taxonomies, languages, lang: first } = facts.seen;
  const tags = taxonomies.find((it) => it.name === "tags");
  const [, , name = "", lang = "", term = ""] = at.split("/").map(decodeURIComponent);
  const taxonomy = taxonomies.find((it) => it.name === name) ?? tags ?? taxonomies[0];
  if (!taxonomy) {
    return (
      <div class="pad content lists">
        <Head />
        <p class="soft">
          {t(
            "Site ayarlarında etiketler kapatılmış ([taxonomies] boş).",
            "The site's settings have no taxonomies ([taxonomies] is empty).",
          )}
        </p>
      </div>
    );
  }
  const its = languages.includes(lang) ? lang : first;
  return (
    <List
      key={`${taxonomy.name}/${its}`}
      facts={facts}
      taxonomy={taxonomy}
      lang={its}
      term={term}
    />
  );
}

const Head = () => (
  <header class="head">
    <h1>{t("Yazılar", "Pages")}</h1>
    <Tabs tabs={pageTabs()} at="/terms" label={t("Görünüş", "View")} />
  </header>
);

function List({
  facts,
  taxonomy,
  lang,
  term,
}: {
  facts: Facts;
  taxonomy: Facts["seen"]["taxonomies"][number];
  lang: string;
  term: string;
}) {
  const { seen } = facts;
  const [byName, setByName] = useState(false);
  const [text, setText] = useState("");
  const [list, keep] = useFlip<HTMLUListElement>([byName]);
  const pages = seen.pages.filter((page) => page.lang === lang);
  const all: Counted[] = taxonomy.terms
    .filter((it) => it.lang === lang)
    .map((it) => {
      const has = (page: Page) => page.terms[taxonomy.name]?.some((x) => it.spellings.includes(x));
      return { ...it, pages: pages.filter(has) };
    });
  const alphabet = (a: Counted, b: Counted) => compare(a.name, b.name);
  const shown = all
    .filter((it) => low(it.name).includes(low(text.trim())))
    .sort((a, b) => (byName ? 0 : b.pages.length - a.pages.length) || alphabet(a, b));
  const chosen = shown.find((it) => it.spellings.includes(term)) ?? shown[0];
  const most = Math.max(1, ...all.map((it) => it.pages.length));
  const open = (it: Counted) => go(address(taxonomy.name, lang, it.name));
  const keys = (event: KeyboardEvent) => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    const next = by && chosen && shown[shown.indexOf(chosen) + by];
    if (!next) return;
    event.preventDefault();
    open(next);
    requestAnimationFrame(() =>
      list.current?.querySelector<HTMLElement>("[aria-current]")?.focus(),
    );
  };
  return (
    <div class="pad content lists">
      <Head />
      <div class="row kinds">
        {seen.taxonomies.length > 1 && (
          <nav class="seg" aria-label={t("Tür", "Kind")}>
            {seen.taxonomies.map((it) => (
              <a
                key={it.name}
                href={address(it.name, lang)}
                aria-current={it.name === taxonomy.name ? "page" : undefined}
              >
                {it.titles[lang] ?? it.name}{" "}
                <span class="faint">
                  {digits(it.terms.filter((term) => term.lang === lang).length)}
                </span>
              </a>
            ))}
          </nav>
        )}
        {seen.languages.length > 1 && (
          <nav class="seg" aria-label={t("Dil", "Language")}>
            {seen.languages.map((it) => (
              <a
                key={it}
                href={address(taxonomy.name, it)}
                aria-current={it === lang ? "page" : undefined}
              >
                {upper(language(it))}
              </a>
            ))}
          </nav>
        )}
      </div>
      {!all.length ? (
        <div class="none">
          <p class="h2">{t("Burada henüz bir şey yok.", "There is nothing here yet.")}</p>
          <p class="soft">
            {t(
              "Yazının bilgilerinden eklenince burada görünür.",
              "It is shown here once a page has one in its details.",
            )}
          </p>
        </div>
      ) : (
        <div class={`beside ${term ? "chosen" : ""}`}>
          <div>
            <div class="row between wraps">
              <input
                class="input"
                type="search"
                value={text}
                placeholder={t("Ara", "Search")}
                aria-label={t("Etiket ara", "Search terms")}
                onInput={(event) => setText(event.currentTarget.value)}
              />
              <div class="seg" role="group" aria-label={t("Sıralama", "Order")}>
                {[false, true].map((it) => (
                  <button
                    key={String(it)}
                    type="button"
                    aria-pressed={byName === it}
                    onClick={() => {
                      keep();
                      setByName(it);
                    }}
                  >
                    {it ? t("Alfabe", "Alphabet") : t("Çok kullanılan", "Most used")}
                  </button>
                ))}
              </div>
            </div>
            <ul class="term-list" ref={list} onKeyDown={keys}>
              {shown.map((it) => (
                <li key={it.url} data-key={it.url}>
                  <button
                    type="button"
                    aria-current={it === chosen ? "true" : undefined}
                    tabIndex={it === chosen ? 0 : -1}
                    onClick={() => open(it)}
                  >
                    <b>{it.name}</b>
                    <i style={{ "--w": `${(it.pages.length / most) * 100}%` }} />
                    <span class="mono">{digits(it.pages.length)}</span>
                  </button>
                </li>
              ))}
            </ul>
            {!shown.length && <p class="soft">{t("Böyle bir etiket yok.", "There is no such term.")}</p>}
          </div>
          {chosen && (
            <One
              key={chosen.url}
              it={chosen}
              all={all.sort(alphabet)}
              taxonomy={taxonomy.name}
              open={(name) => go(address(taxonomy.name, lang, name))}
            />
          )}
        </div>
      )}
    </div>
  );
}

const pagesIn = (n: number) => t(`${digits(n)} yazı`, n === 1 ? "1 page" : `${digits(n)} pages`);

function One({
  it,
  all,
  taxonomy,
  open,
}: {
  it: Counted;
  all: Counted[];
  taxonomy: string;
  open: (name: string) => void;
}) {
  const [name, setName] = useState(it.name);
  const [plan, setPlan] = useState<{ to: string; change?: TermChange; wrong?: string }>();
  const [isAsking, setAsking] = useState(false);
  const [isBusy, setBusy] = useState(false);
  const [isAll, setAll] = useState(false);
  const wanted = name.trim();
  const isNew = wanted !== "" && wanted !== it.name;
  const request = (to: string | null, dry: boolean) =>
    changeTerm({ taxonomy, lang: it.lang, term: it.name, to }, dry);

  // What it would do is said before it is done.
  useEffect(() => {
    if (!isNew) return setPlan(undefined);
    let isLast = true;
    const timer = setTimeout(() => {
      request(wanted, true).then(
        ({ change }) => isLast && setPlan({ to: wanted, change }),
        (error: unknown) => isLast && setPlan({ to: wanted, wrong: explain(error) }),
      );
    }, 200);
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [wanted, it]);

  const make = async (to: string | null) => {
    if (isBusy) return;
    setBusy(true);
    try {
      const { change, files } = await request(to, false);
      if (files) {
        const text = !change.to
          ? t(`${it.name} silindi.`, `${it.name} was deleted.`)
          : change.merges
            ? t(`${it.name}, ${change.to} ile birleşti.`, `${it.name} is part of ${change.to} now.`)
            : t(`${it.name} artık ${change.to}.`, `${it.name} is ${change.to} now.`);
        done(text, () => undoFiles(files));
      }
      setAsking(false);
      if (change.to) open(change.to);
    } catch (error) {
      say(explain(error));
    }
    setBusy(false);
  };

  const beside = new Map<Counted, number>();
  for (const other of all) {
    const both = other === it ? 0 : other.pages.filter((page) => it.pages.includes(page)).length;
    if (both) beside.set(other, both);
  }
  const change = plan?.to === wanted ? plan.change : undefined;
  const list = [...it.pages].sort(newest);
  return (
    <aside class="term" aria-label={it.name}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (change?.pages.length) void make(wanted);
        }}
      >
        <label class="f">
          <span class="l">{t("Adı", "Name")}</span>
          <input
            class="input big"
            value={name}
            autocomplete="off"
            onInput={(event) => setName(event.currentTarget.value)}
          />
        </label>
        {isNew ? (
          <div class="will-do">
            {plan?.wrong && <p class="hint bad">{plan.wrong}</p>}
            {change && <Plan change={change} old={it} />}
            <div class="row">
              <button class="btn small first" disabled={!change?.pages.length || isBusy}>
                {change?.merges ? t("Birleştir", "Merge") : t("Adını değiştir", "Rename")}
              </button>
              <button type="button" class="btn small quiet" onClick={() => setName(it.name)}>
                {t("Vazgeç", "Cancel")}
              </button>
            </div>
          </div>
        ) : (
          <p class="hint mono">{it.url}</p>
        )}
      </form>
      <div class="row wraps">
        {all.length > 1 && (
          <Pop kind="btn small" label={t("Başkasıyla birleştir", "Merge with another")}>
            {(close) => (
              <div class="choices scroll">
                {all
                  .filter((other) => other !== it)
                  .map((other) => (
                    <button
                      key={other.url}
                      type="button"
                      onClick={() => {
                        close();
                        // It says first what that does.
                        setName(other.name);
                      }}
                    >
                      {other.name} <span class="mono faint">{digits(other.pages.length)}</span>
                    </button>
                  ))}
              </div>
            )}
          </Pop>
        )}
        <button type="button" class="btn small quiet" onClick={() => setAsking(true)}>
          {t("Sil", "Delete")}
        </button>
      </div>
      {beside.size > 0 && (
        <p class="soft">
          {t("Yanında görülenler:", "Often together with:")}{" "}
          {[...beside]
            .sort((a, b) => b[1] - a[1])
            .slice(0, 4)
            .map(([other], i) => (
              <span key={other.url}>
                {i > 0 && ", "}
                <button type="button" class="act" onClick={() => open(other.name)}>
                  {other.name}
                </button>
              </span>
            ))}
        </p>
      )}
      <h2>{pagesIn(it.pages.length)}</h2>
      <ul class="plain">
        {list.slice(0, isAll ? undefined : 8).map((page) => (
          <li key={page.path}>
            {page.from ? (
              <span>{titleOf(page)}</span>
            ) : (
              <a class={`act ${page.draft ? "is-amber" : ""}`} href={editing(page.path)}>
                {titleOf(page)}
              </a>
            )}{" "}
            <span class="mono faint">
              {page.draft ? t("taslak", "draft") : page.date && day(page.date.slice(0, 10))}
            </span>
          </li>
        ))}
      </ul>
      {!isAll && list.length > 8 && (
        <p>
          <button type="button" class="act" onClick={() => setAll(true)}>
            {t(`Hepsini göster (${digits(list.length)})`, `Show all (${digits(list.length)})`)}
          </button>
        </p>
      )}
      {isAsking && (
        <Dialog
          kind="ask"
          label={t("Etiketi sil", "Delete the term")}
          close={() => setAsking(false)}
        >
          <h2>{t(`${it.name} silinsin mi?`, `Delete ${it.name}?`)}</h2>
          <p>
            {t(
              `${pagesIn(it.pages.length)} bu etiketi kaybeder, yazıların kendisi kalır. ${it.url} sayfası siteden kalkar.`,
              `It is taken off ${pagesIn(it.pages.length)}; the pages stay. ${it.url} leaves the site.`,
            )}
          </p>
          <div class="row end">
            <button type="button" class="btn quiet" data-first onClick={() => setAsking(false)}>
              {t("Vazgeç", "Cancel")}
            </button>
            <button
              type="button"
              class="btn first"
              disabled={isBusy}
              onClick={() => void make(null)}
            >
              {t("Etiketi sil", "Delete the term")}
            </button>
          </div>
        </Dialog>
      )}
    </aside>
  );
}

function Plan({ change, old }: { change: TermChange; old: Counted }) {
  const { pages, skipped, to, to_url, merges, redirects } = change;
  return (
    <>
      <p class="hint">
        {merges
          ? t(
              `${to} zaten var, ikisi birleşir. ${pagesIn(pages.length)} değişir.`,
              `${to} exists already; the two are merged. ${pagesIn(pages.length)} will change.`,
            )
          : t(`${pagesIn(pages.length)} değişir.`, `${pagesIn(pages.length)} will change.`)}{" "}
        {to_url !== old.url &&
          (redirects
            ? t(
                `Adresi ${to_url} olur, eskisini açan da oraya gider.`,
                `Its address becomes ${to_url}; the old one leads there.`,
              )
            : t(`Adresi ${to_url} olur.`, `Its address becomes ${to_url}.`))}
      </p>
      {skipped.length > 0 && (
        <p class="hint bad">
          {t(
            `${pagesIn(skipped.length)} değiştirilemiyor, çünkü etiketi başka bir yerden geliyor: ${skipped.slice(0, 3).join(", ")}`,
            `${pagesIn(skipped.length)} cannot be changed; the term comes from elsewhere: ${skipped.slice(0, 3).join(", ")}`,
          )}
        </p>
      )}
    </>
  );
}
