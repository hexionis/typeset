// The pages by their day. One goes to another day by dragging or with Alt and
// the arrow keys.

import { useEffect, useMemo, useRef, useState } from "preact/hooks";

import type { Page } from "./_api";
import { type Act, canChange, giveDay, Menu, today } from "./_changes";
import { lookName } from "./_overview";
import { type Facts, titleOf } from "./_site";
import { t, useStore } from "./_store";
import { compare, day, daysTo, digits, month, upper } from "./_text";

const DAY = 864e5;
const iso = (at: number) => new Date(at).toISOString().slice(0, 10);
/** `days` after `date`. */
const after = (date: string, days: number) => iso(Date.parse(date.slice(0, 10)) + days * DAY);

export function Calendar({ facts, act }: { facts: Facts; act: Act }) {
  const { seen, look } = facts;
  const site = useStore((state) => state.site);
  const now = today();
  const [at, setAt] = useState(now.slice(0, 7));
  const [over, setOver] = useState<string>();
  const dragged = useRef<Page>(undefined);
  /** The page the keyboard stands on once it is on its new day. */
  const moved = useRef<{ path: string; to: string }>(undefined);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!moved.current) return;
    const { path, to } = moved.current;
    // What is seen may still be from before the move.
    if (!seen.pages.some((page) => page.path === path && page.date?.startsWith(to))) return;
    const name = box.current?.querySelector<HTMLElement>(
      `.month [data-page="${CSS.escape(path)}"] .name`,
    );
    // The month it went to may be drawn only next.
    if (!name) return;
    name.focus();
    moved.current = undefined;
  }, [seen, at]);

  const byDay = useMemo(() => {
    const days = new Map<string, Page[]>();
    for (const page of seen.pages) {
      const date = page.date?.slice(0, 10);
      if (date) days.set(date, [...(days.get(date) ?? []), page]);
    }
    for (const pages of days.values()) {
      pages.sort((a, b) => compare(a.date ?? "", b.date ?? "") || compare(titleOf(a), titleOf(b)));
    }
    return days;
  }, [seen]);

  const [year = 0, m = 1] = at.split("-").map(Number);
  // The weeks begin on Monday.
  const first = `${at}-01`;
  const start = after(first, -((new Date(first).getUTCDay() + 6) % 7));
  const weeks = Math.ceil((Date.parse(iso(Date.UTC(year, m, 1))) - Date.parse(start)) / DAY / 7);
  const days = Array.from({ length: weeks * 7 }, (_, n) => after(start, n));
  const turn = (by: number) => setAt(iso(Date.UTC(year, m - 1 + by, 1)).slice(0, 7));

  const put = async (page: Page | undefined, to: string) => {
    if (!page || !canChange(page) || page.date?.slice(0, 10) === to) return;
    moved.current = { path: page.path, to };
    if (!(await giveDay(page, to))) moved.current = undefined;
    else setAt(to.slice(0, 7));
  };
  const key = (event: KeyboardEvent, page: Page) => {
    const by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[event.key];
    if (!event.altKey || !by) return;
    event.preventDefault();
    void put(page, after(page.date ?? now, by));
  };

  const later = seen.pages
    .filter((page) => page.date && page.date.slice(0, 10) > now)
    .sort((a, b) => (a.date ?? "").localeCompare(b.date ?? ""));
  const loose = seen.pages.filter((page) => page.draft && !page.date);
  const entry = (page: Page, when?: string) => (
    <li
      key={page.path}
      data-page={page.path}
      class={`entry ${look(page)}`}
      draggable={canChange(page)}
      onDragStart={(event) => {
        dragged.current = page;
        event.dataTransfer?.setData("text/plain", page.path);
      }}
      onDragEnd={() => {
        dragged.current = undefined;
        setOver(undefined);
      }}
    >
      <a
        class="name"
        href={new URL(page.url, site || location.href).href}
        target="_blank"
        rel="noopener"
        draggable={false}
        lang={page.lang}
        aria-label={`${titleOf(page)}, ${lookName(look(page))}`}
        onKeyDown={(event) => key(event, page)}
      >
        {titleOf(page)}
      </a>
      {when && <span class="soft">{when}</span>}
      <Menu page={page} facts={facts} act={act} />
    </li>
  );
  const inDays = (date: string) =>
    new Intl.RelativeTimeFormat(t("tr", "en"), { numeric: "auto" }).format(daysTo(date), "day");

  return (
    <div class="calendar" ref={box}>
      <section aria-labelledby="month">
        <div class="over">
          <h2 class="h2" id="month" aria-live="polite">
            {upper(month(m - 1, "long"))} {year}
          </h2>
          <div class="row">
            <button class="btn small" onClick={() => turn(-1)}>
              <span aria-hidden="true">←</span> {t("Önceki ay", "Previous")}
            </button>
            <button class="btn small" onClick={() => setAt(now.slice(0, 7))}>
              {t("Bugün", "Today")}
            </button>
            <button class="btn small" onClick={() => turn(1)}>
              {t("Sonraki ay", "Next")} <span aria-hidden="true">→</span>
            </button>
          </div>
        </div>
        <ol class="month">
          {days.map((date, n) => {
            const pages = byDay.get(date) ?? [];
            const isOut = !date.startsWith(at);
            return (
              <li
                key={date}
                class={`day ${isOut ? "out" : ""} ${date === now ? "now" : ""} ${over === date ? "over-it" : ""} ${pages.length ? "" : "empty"}`}
                aria-current={date === now ? "date" : undefined}
                onDragOver={(event) => {
                  if (!dragged.current) return;
                  event.preventDefault();
                  if (over !== date) setOver(date);
                }}
                onDrop={(event) => {
                  event.preventDefault();
                  setOver(undefined);
                  void put(dragged.current, date);
                }}
              >
                <time dateTime={date} aria-label={day(date)}>
                  {n < 7 && <span class="weekday">{weekday(date)} </span>}
                  {digits(Number(date.slice(8)))}
                  <span class="only-small"> {weekday(date)}</span>
                </time>
                {pages.length > 0 && <ul>{pages.map((page) => entry(page))}</ul>}
              </li>
            );
          })}
        </ol>
        {!days.some((date) => date.startsWith(at) && byDay.has(date)) && (
          <p class="soft only-small">
            {t("Bu ayda yazı yok.", "There are no pages in this month.")}
          </p>
        )}
        <p class="hint">
          {t(
            "Bir yazıyı başka güne sürükleyin ya da üstündeyken Alt ve ok tuşlarına basın.",
            "Drag a page to another day, or press Alt and an arrow key on it.",
          )}
        </p>
      </section>
      <div class="next">
        <section aria-labelledby="later">
          <h2 class="h2" id="later">
            {t("Yayımlanacaklar", "To be published")}
          </h2>
          {later.length ? (
            <ul>
              {later.map((page) => entry(page, `${day(page.date ?? "")}, ${inDays(page.date ?? "")}`))}
            </ul>
          ) : (
            <p class="soft">{t("Tarihi ileride olan yazı yok.", "No page is dated ahead.")}</p>
          )}
        </section>
        {loose.length > 0 && (
          <section aria-labelledby="loose">
            <h2 class="h2" id="loose">
              {t("Tarihsiz taslaklar", "Drafts without a date")}
            </h2>
            <ul>{loose.map((page) => entry(page))}</ul>
          </section>
        )}
      </div>
    </div>
  );
}

const weekday = (date: string) =>
  new Date(`${date}T12:00:00`).toLocaleDateString(t("tr-TR", "en-GB"), { weekday: "short" });
