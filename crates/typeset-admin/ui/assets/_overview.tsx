// The first screen: what is waiting, every page of the site, what to correct.

import { useLayoutEffect, useRef, useState } from "preact/hooks";

import type { Overview as Seen, Page } from "./_api";
import { Corrections, inShort } from "./_corrections";
import { Mark, Pop, Said, useSlow } from "./_parts";
import { Shape, useShapes } from "./_shape";
import { Changes, LastBuilds, toNotes } from "./_shell";
import { errorsOf, type Facts, known, linkTo, type Look, newest, titleOf, useFacts } from "./_site";
import { get, inspect, say, set, showIn, t, useStore } from "./_store";
import {
  ago,
  clock,
  day,
  daysTo,
  digits,
  language,
  locative,
  many,
  month,
  upper,
  word,
} from "./_text";

export function Overview() {
  const facts = useFacts();
  const isFirst = useStore((state) => state.seen === null);
  if (!facts) {
    return (
      <div class="pad">
        {isFirst && (
          <>
            <h1 class="state">{t("Site derleniyor.", "The site is being built.")}</h1>
            <p class="lead">
              {t(
                "İlk derleme sürüyor. Bitince sitenin sayfaları burada görünür.",
                "The first build is running. When it ends, the site's pages appear here.",
              )}
            </p>
          </>
        )}
      </div>
    );
  }
  return (
    <div class="pad home">
      <Sentence facts={facts} />
      <Acts facts={facts} />
      <LastBuild />
      <Shelves facts={facts} />
      <div class="two">
        <Corrections facts={facts} />
        <div class="side">
          <Desk facts={facts} />
          <Tally facts={facts} />
          <Releases />
          <Hooks facts={facts} />
        </div>
      </div>
    </div>
  );
}

// ---- The sentence, and what there is to do. ----

function Sentence({ facts: { seen, waiting, badPages, otherErrors } }: { facts: Facts }) {
  const git = useStore((state) => state.git);
  if (seen.unreadable || (otherErrors && !badPages)) {
    const isConfig =
      seen.unreadable &&
      seen.findings.some((finding) => finding.places.some((place) => place.file === "site.toml"));
    return (
      <h1 class="state" key="broken">
        <span class="whole">
          <button class="pencil red" onClick={toNotes}>
            {t("Site derlenmiyor", "The site does not build")}
          </button>
          :
        </span>{" "}
        <Said
          text={
            isConfig
              ? t("`site.toml` okunamadı.", "`site.toml` cannot be read.")
              : t("bir hata var.", "there is an error.")
          }
        />
      </h1>
    );
  }
  const changes = waiting.length;
  if (!changes && !badPages) {
    return (
      <h1 class="state" key="clean">
        {git?.upstream
          ? t("Her şey yayında.", "Everything is published.")
          : git
            ? t("Her şey git'te.", "Everything is in git.")
            : t("Site hazır.", "The site is ready.")}{" "}
        <Mark name="check" />
      </h1>
    );
  }
  const pages = t(
    `${word(badPages)} sayfa`,
    `${word(badPages)} ${badPages === 1 ? "page" : "pages"}`,
  );
  // A count that changed is underlined anew.
  return (
    <h1 class="state" key="open">
      {changes > 0 && (
        <>
          <Pop
            key={changes}
            kind="pencil"
            label={upper(
              t(
                `${word(changes)} değişiklik`,
                `${word(changes)} ${changes === 1 ? "change" : "changes"}`,
              ),
            )}
          >
            {() => <Changes />}
          </Pop>
          {git?.upstream
            ? t(
                " yayımlanmayı bekliyor",
                ` ${changes === 1 ? "is" : "are"} waiting to be published`,
              )
            : t(
                " git'e alınmayı bekliyor",
                ` ${changes === 1 ? "is" : "are"} waiting to be committed`,
              )}
        </>
      )}
      {changes > 0 && badPages > 0 && ", "}
      {badPages > 0 && (
        <>
          <button key={badPages} class="pencil red second" onClick={toNotes}>
            {changes ? pages : upper(pages)}
          </button>
          {t(" düzeltme istiyor", ` ${badPages === 1 ? "needs" : "need"} correcting`)}
        </>
      )}
      .
    </h1>
  );
}

function LastBuild() {
  const builds = useStore((state) => state.builds);
  const isBuilding = useSlow(builds?.state === "building");
  const last = builds?.builds[0];
  if (!last) return null;
  const { at, pages, rebuilt, succeeded } = last;
  const label = isBuilding
    ? t("Site derleniyor", "The site is being built")
    : succeeded
      ? t(`Son derleme ${clock(at)}`, `Last built at ${clock(at)}`)
      : t(`Son derleme ${clock(at)}, hatayla bitti`, `Last built at ${clock(at)}, with errors`);
  return (
    <p class="lead">
      <Pop kind={`act ${succeeded || isBuilding ? "" : "is-red"}`} label={label}>
        {() => <LastBuilds builds={builds.builds} />}
      </Pop>
      {!isBuilding &&
        (succeeded
          ? rebuilt === pages
            ? t(". Bütün sayfalar derlendi.", ". Every page was built.")
            : `. ${many(rebuilt, "sayfa yenilendi.", "page was built again.", "pages were built again.")}`
          : builds.served
            ? t("; site son sağlam hâliyle duruyor.", "; the site is still as it was before them.")
            : t(". Hatalar düzeltilince site açılır.", ". Once they are corrected, the site opens."))}
    </p>
  );
}

function Acts({ facts }: { facts: Facts }) {
  const checking = useStore((state) => state.checking);
  const site = useStore((state) => state.site);
  const git = useStore((state) => state.git);
  const isWaiting = git && facts.waiting.length > 0;
  return (
    <div class="acts">
      {isWaiting && (
        <a class="btn first" href="/publish">
          {t("Değişikliklere bak", "See the changes")}
        </a>
      )}
      <button
        class={`btn new ${isWaiting ? "" : "first"}`}
        disabled={!facts.seen.folders.length}
        onClick={() => set({ dialog: "new", title: undefined })}
      >
        {t("Yeni yazı", "New page")} <kbd>N</kbd>
      </button>
      <button class="btn" disabled={checking} onClick={() => void checkSite()}>
        {checking ? t("Denetleniyor", "Checking") : t("Siteyi denetle", "Check the site")}
      </button>
      {site && (
        <a class="btn" href={site} target="_blank" rel="noopener">
          {t("Siteyi aç", "Open the site")} <span aria-hidden="true">↗</span>
        </a>
      )}
    </div>
  );
}

async function checkSite() {
  if (!(await inspect())) return;
  const facts = known();
  const pages = facts?.seen.checked?.pages;
  if (!pages) {
    return say(
      t(
        "Site yayımlanacağı gibi derlenemedi; nedeni aşağıda yazıyor.",
        "The site could not be built as it is published; the reason is below.",
      ),
    );
  }
  const errors = facts.notes.filter((note) => note.isError).length;
  const more = facts.notes.length - errors;
  const found = [
    errors
      ? t(`${word(errors)} hata`, `${word(errors)} ${errors === 1 ? "error" : "errors"}`)
      : t("hata yok", "no errors"),
    more && t(`${word(more)} öneri`, `${word(more)} ${more === 1 ? "suggestion" : "suggestions"}`),
  ];
  say(
    t(
      `${digits(pages)} sayfa yayımlanacağı gibi denetlendi: `,
      `${many(pages, "", "page", "pages")} checked as published: `,
    ) + `${found.filter(Boolean).join(", ")}.`,
  );
}

// ---- The pages, hung by where they are. ----

interface Row {
  name: string;
  /** What the list of all pages calls it. */
  place: string;
  lang?: string;
  pages: Page[];
}

/** How many pages hang on a shelf; the list has all of them. */
const MOST = 14;

const arrange = (seen: Seen): Row[] =>
  seen.languages.flatMap((lang) => {
    const collections = seen.collections.filter((it) => it.lang === lang);
    return [...collections, { name: null, title: null }]
      .map(({ name, title }) => ({
        name: title || name || t("Sayfalar", "Pages"),
        place: name ? `:${name}` : "-",
        lang: seen.languages.length > 1 ? lang : undefined,
        pages: seen.pages.filter((page) => page.lang === lang && page.collection === name).sort(newest),
      }))
      .filter((row) => row.pages.length);
  });

export const lookName = (look: Look) =>
  ({
    // Without a remote branch nobody knows what is published.
    live: get().git?.upstream ? t("Yayında", "Published") : t("Hazır", "Ready"),
    changed: t("Değişti", "Changed"),
    draft: t("Taslak", "Draft"),
    later: t("Zamanlandı", "Scheduled"),
    bad: t("Düzeltme istiyor", "Needs correcting"),
  })[look];

function Shelves({ facts }: { facts: Facts }) {
  const { seen, look } = facts;
  const site = useStore((state) => state.site);
  const checking = useStore((state) => state.checking);
  const shapes = useShapes();
  return (
    <div class={`shelves ${checking ? "scan" : ""}`} onKeyDown={walk}>
      {arrange(seen).map(({ name, place, lang, pages }) => (
        <section key={`${place} ${lang}`} class="shelf" aria-label={lang ? `${name}, ${language(lang)}` : name}>
          <h2 class="h2">
            {name} <span class="faint">{digits(pages.length)}</span>
            {lang && <span class="faint"> {language(lang)}</span>}
          </h2>
          <div class="hang">
            {pages.slice(0, MOST).map((page, i) => {
              const its = look(page);
              return (
                <a
                  key={page.path}
                  class={`piece ${its}`}
                  {...linkTo(page, site)}
                  tabIndex={i ? -1 : 0}
                  lang={page.lang}
                  style={`--d:${(i % 14) * 60}ms`}
                  onClick={(event) => {
                    if (its !== "bad" || event.ctrlKey || event.metaKey || event.shiftKey) return;
                    event.preventDefault();
                    set({ correct: page.url });
                  }}
                >
                  <span class="cut">
                    <Shape of={shapes[page.path]} width={76} />
                  </span>
                  <b>{titleOf(page)}</b>
                  <small lang={get().lang}>{lookName(its)}</small>
                </a>
              );
            })}
          </div>
          {pages.length > MOST && (
            <a class="act" href="/content" onClick={() => showIn(place)}>
              {t(`Hepsini göster (${digits(pages.length)})`, `Show all ${digits(pages.length)}`)}
            </a>
          )}
        </section>
      ))}
    </div>
  );
}

/** The arrow keys go from page to page; each shelf is one stop for Tab. */
function walk(event: KeyboardEvent & { currentTarget: HTMLElement }) {
  const at = event.target as HTMLElement;
  const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
  if (!step || !at.matches(".piece")) return;
  event.preventDefault();
  const all = [...event.currentTarget.querySelectorAll<HTMLElement>(".piece")];
  const next = all[all.indexOf(at) + step];
  if (!next) return;
  for (const it of next.parentElement?.children ?? []) (it as HTMLElement).tabIndex = -1;
  next.tabIndex = 0;
  next.focus();
}

/** A look at the page a sheet stands for. */
export function Peek({
  page,
  box,
  facts,
  site,
}: {
  page: Page;
  box: DOMRect;
  facts: Facts;
  site: string;
}) {
  const isServed = useStore((state) => state.builds?.served);
  const ref = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const { offsetWidth: w, offsetHeight: h } = el;
    const x = Math.max(12, Math.min(innerWidth - w - 12, box.left + box.width / 2 - w / 2));
    const isAbove = box.top - h - 12 > 8;
    el.style.left = `${x}px`;
    el.style.top = `${isAbove ? box.top - h - 12 : box.bottom + 12}px`;
  }, [page, box]);
  const its = [
    lookName(facts.look(page)),
    page.date && day(page.date),
    !page.failed && many(page.words, "sözcük", "word", "words"),
  ];
  return (
    <div ref={ref} class="peek" aria-hidden="true">
      {site && isServed && !page.failed && (
        <div class="frame">
          <iframe
            key={page.url}
            src={new URL(page.url, site).href}
            sandbox="allow-same-origin"
            tabIndex={-1}
            onLoad={(event) => event.currentTarget.classList.add("ready")}
          />
        </div>
      )}
      <div class="about">
        <b>{titleOf(page)}</b>
        <span class="faint">{its.filter(Boolean).join(", ")}</span>
        {errorsOf(page, facts.notes).map((note) => (
          <p key={note.key} class="why">
            <Mark name="cross" />
            <span>{inShort(note)}</span>
          </p>
        ))}
      </div>
    </div>
  );
}

// ---- Beside: what is being written, the year, the past. ----

const DRAFTS = 8;

function Desk({ facts: { seen } }: { facts: Facts }) {
  const site = useStore((state) => state.site);
  const drafts = seen.pages
    .filter((page) => page.draft)
    .sort((a, b) => (b.modified ?? 0) - (a.modified ?? 0));
  const later = seen.pages.filter((page) => page.later && !page.draft).sort((a, b) => newest(b, a));
  const all = [...later, ...drafts];
  return (
    <section>
      <h2 class="h2">{t("Sırada ne var", "What comes next")}</h2>
      {!all.length && (
        <p class="none">
          {t(
            "Taslak yok. Yeni yazılar yayımlanana kadar burada durur.",
            "No drafts. New pages stay here until they are published.",
          )}
        </p>
      )}
      <ul class="notes desk">
        {all.slice(0, DRAFTS).map((page) => (
          <li key={page.path}>
            <a
              class="is-amber"
              {...linkTo(page, site)}
            >
              {titleOf(page)}
            </a>
            <span class="faint">{many(page.words, "sözcük", "word", "words")}</span>
            <span class="soft">{page.draft ? draftLine(page) : laterLine(page.date ?? "")}</span>
          </li>
        ))}
      </ul>
      {all.length > DRAFTS && (
        <p class="soft">
          {t(
            `ve ${digits(all.length - DRAFTS)} yazı daha`,
            `and ${digits(all.length - DRAFTS)} more`,
          )}
        </p>
      )}
      {later.length > 0 && (
        <p class="hint">
          {t(
            "Zamanlanan yazı, site o gün ya da sonra yeniden derlenince yayına girer.",
            "A scheduled page goes out when the site is built on its day or later.",
          )}
        </p>
      )}
    </section>
  );
}

const draftLine = ({ modified }: Page) =>
  modified === null
    ? t("Taslak", "Draft")
    : t(`Taslak, ${ago(modified)} yazıldı`, `Draft, written ${ago(modified)}`);

function laterLine(date: string) {
  const days = daysTo(date);
  const on = `${day(date)}'${locative(Number(date.slice(0, 4)))}`;
  return t(
    `${on} yayımlanacak, ${digits(days)} gün var`,
    `To be published on ${day(date)}, in ${many(days, "", "day", "days")}`,
  );
}

/** The year, a bar for each month. */
function Tally({ facts: { seen } }: { facts: Facts }) {
  const [over, setOver] = useState<number>();
  const [chosen, setChosen] = useState<number>();
  const dated = seen.pages.filter((page) => page.date && !page.draft && !page.later);
  const year = dated.reduce((last, { date }) => Math.max(last, Number(date?.slice(0, 4))), 0);
  if (!year) return null;
  const its = dated.filter((page) => page.date?.startsWith(`${year}-`));
  const months = Array.from({ length: 12 }, (_, m) =>
    its.filter((page) => Number(page.date?.slice(5, 7)) === m + 1),
  );
  const best = months.reduce((best, pages) => (pages.length > best.length ? pages : best));
  const about = (pages: Page[]) => {
    const words = digits(pages.reduce((sum, page) => sum + page.words, 0));
    return t(
      `${digits(pages.length)} yazı, ${words} sözcük`,
      `${many(pages.length, "", "page", "pages")}, ${words} words`,
    );
  };
  const shown = over ?? chosen;
  const now = new Date();
  return (
    <section>
      <h2 class="h2">
        {t(
          `${year}'${locative(year)} ${digits(its.length)} yazı`,
          `${many(its.length, "", "page", "pages")} in ${year}`,
        )}
      </h2>
      <div class="tally" onPointerLeave={() => setOver(undefined)}>
        {months.map((pages, m) => (
          <button
            key={m}
            class={year === now.getFullYear() && m === now.getMonth() ? "now" : ""}
            aria-label={`${month(m, "long")}: ${about(pages)}`}
            aria-pressed={chosen === m}
            onPointerEnter={() => setOver(m)}
            onClick={() => setChosen(chosen === m ? undefined : m)}
          >
            <i aria-hidden="true" style={`--of:${pages.length / best.length}`} />
            <span class="m" aria-hidden="true">
              {month(m, "narrow")}
            </span>
          </button>
        ))}
      </div>
      <p class="tally-line">
        {shown === undefined
          ? t(
              `En çok ${month(months.indexOf(best), "long")} ayında yazıldı: ${about(best)}.`,
              `The busiest month was ${month(months.indexOf(best), "long")}: ${about(best)}.`,
            )
          : `${month(shown, "long")}: ${about(months[shown] ?? [])}`}
      </p>
    </section>
  );
}

function Releases() {
  const git = useStore((state) => state.git);
  const error = useStore((state) => state.gitError);
  if (git === undefined) return null;
  return (
    <section>
      <h2 class="h2">
        {git && !git.upstream
          ? t("Son commit'ler", "Last commits")
          : t("Son yayımlar", "Last releases")}
      </h2>
      {!git?.releases.length && (
        <p class="none">
          {error
            ? t("Git okunamadı. Dediği: ", "Git could not be read. It says: ") + error
            : git
              ? t("Daha bir şey yok.", "Nothing yet.")
              : t(
                  "Bu site bir git deposunda değil; ne zaman yayımlandığı bilinmiyor.",
                  "This site is in no git repository; when it was published is not known.",
                )}
        </p>
      )}
      <ul class="notes desk">
        {git?.releases.slice(0, 3).map((release) => (
          <li key={release.id}>
            <b>{release.note}</b>
            <span class="faint">{ago(release.at)}</span>
            <span class="soft">{many(release.files, "dosya", "file", "files")}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Hooks({ facts: { seen } }: { facts: Facts }) {
  if (!seen.hooks.length) return null;
  return (
    <section>
      <h2 class="h2">{t("Derlemeyle çalışan komutlar", "Commands that run with the build")}</h2>
      <ul class="notes desk">
        {seen.hooks.map((run, i) => (
          <li key={i}>
            <span class="mono">{run.hook}</span>
            <span class="mono faint">{digits(run.ms)} ms</span>
            <span class={run.succeeded ? "soft" : "is-red"}>
              {run.stage === "pre_build"
                ? t("Derlemeden önce", "Before the build")
                : t("Derlemeden sonra", "After the build")}
              {!run.succeeded && t(", hatayla bitti", ", it failed")}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
