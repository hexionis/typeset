// What a page was before: a bar for each time it was saved, the page as it was
// then, and what is different since.

import { useEffect, useRef, useState } from "preact/hooks";

import { type Bar, type Block, proof } from "./_api";
import { type Parts, type Spot, titleOfPart, wordsOf } from "./_map";
import { t } from "./_store";
import { clock, digits, many } from "./_text";

// ---- What is different. ----

export interface Difference {
  kind: "changed" | "gone" | "new";
  /** The part then and now. */
  then?: Block;
  now?: Block;
  /** What a part that is gone comes after now; none if it was the first. */
  after: number | null;
  /** The part of the page as it was that it stands beside. */
  beside?: number;
}

/** The pairs of what is the same in `a` and `b`, in their order. */
function pairs(a: string[], b: string[]): [number, number][] {
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start += 1;
  let end = 0;
  while (end < a.length - start && end < b.length - start && a.at(-1 - end) === b.at(-1 - end)) end += 1;
  const [n, m] = [a.length - start - end, b.length - start - end];
  const all: [number, number][] = Array.from({ length: start }, (_, i) => [i, i]);
  // Too much for a table of all pairs: it is all different.
  if (n * m <= 4e6) {
    const wide = m + 1;
    const table = new Uint16Array((n + 1) * wide);
    const at = (i: number, j: number) => table[i * wide + j] ?? 0;
    for (let i = n - 1; i >= 0; i -= 1) {
      for (let j = m - 1; j >= 0; j -= 1) {
        table[i * wide + j] = a[start + i] === b[start + j] ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
      }
    }
    for (let i = 0, j = 0; i < n && j < m; ) {
      if (a[start + i] === b[start + j]) all.push([start + i++, start + j++]);
      else if (at(i + 1, j) >= at(i, j + 1)) i += 1;
      else j += 1;
    }
  }
  for (let i = end; i > 0; i -= 1) all.push([a.length - i, b.length - i]);
  return all;
}

const wordList = (text: string) => text.split(/(\s+)/).filter(Boolean);

/** How much two parts have in common, from 0 to 1. */
function likeness(a: string, b: string): number {
  const [x, y] = [a, b].map((it) => new Set(it.toLowerCase().match(/[\p{L}\p{N}]+/gu)));
  if (!x?.size || !y?.size) return 0;
  return [...x].filter((it) => y.has(it)).length / Math.max(x.size, y.size);
}

export function compare(then: Parts, now: Parts): Difference[] {
  const [a, b] = [then, now].map(({ text, blocks }) => blocks.map((it) => text.slice(it.start, it.end)));
  if (!a || !b) return [];
  const found: Difference[] = [];
  const put = (it: Omit<Difference, "after" | "beside">) =>
    found.push({ ...it, after: now.blocks[j - 1]?.start ?? null, beside: (it.then ?? then.blocks[i - 1] ?? then.blocks[0])?.start });
  let [i, j] = [0, 0];
  for (const [nextI, nextJ] of [...pairs(a, b), [a.length, b.length] as const]) {
    // Between two parts that are the same: what is alike became the other.
    while (i < nextI || j < nextJ) {
      const [old, own] = [then.blocks[i], now.blocks[j]];
      if (i >= nextI) {
        put({ kind: "new", now: own });
        j += 1;
      } else if (j >= nextJ) {
        put({ kind: "gone", then: old });
        i += 1;
      } else {
        const like = (k: number, l: number) =>
          then.blocks[k]?.kind === now.blocks[l]?.kind && likeness(a[k] ?? "", b[l] ?? "") >= 0.3;
        const isAlone = nextI - i === 1 && nextJ - j === 1 && old?.kind === own?.kind;
        const later = Array.from({ length: nextJ - j }, (_, k) => j + k).find((l) => like(i, l));
        if (later === j || isAlone) put({ kind: "changed", then: old, now: own });
        else if (later === undefined) put({ kind: "gone", then: old });
        else put({ kind: "new", now: own });
        const { kind } = found.at(-1) ?? {};
        if (kind !== "new") i += 1;
        if (kind !== "gone") j += 1;
      }
    }
    [i, j] = [nextI + 1, nextJ + 1];
  }
  return found;
}

/** The words of a part that changed: what is gone since, and what came. */
export function Words({ then, now, of }: { then: Parts; now: Parts; of: Difference }) {
  let [a, b] = [of.then ? wordsOf(then.text, of.then) : "", of.now ? wordsOf(now.text, of.now) : ""];
  // Only its looks changed.
  if (of.then && of.now && a === b) {
    a = then.text.slice(of.then.start, of.then.end);
    b = now.text.slice(of.now.start, of.now.end);
  }
  const [old, own] = [wordList(a), wordList(b)];
  const out: { kind: string; text: string }[] = [];
  const put = (kind: string, list: string[]) => {
    const last = out.at(-1);
    if (!list.length) return;
    if (last?.kind === kind) last.text += list.join("");
    else out.push({ kind, text: list.join("") });
  };
  let [i, j] = [0, 0];
  for (const [x, y] of [...pairs(old, own), [old.length, own.length] as const]) {
    put("del", old.slice(i, x));
    put("ins", own.slice(j, y));
    put("same", old.slice(x, x + 1));
    [i, j] = [x + 1, y + 1];
  }
  const short = (text: string, isFirst: boolean, isLast: boolean) => {
    const words = wordList(text);
    if (words.length < 18) return text;
    const [head, tail] = [words.slice(0, 7).join(""), words.slice(-7).join("")];
    return `${isFirst ? "" : head}…${isLast ? "" : tail}`;
  };
  return (
    <p class="diff-words">
      {out.map(({ kind, text }, i) =>
        kind === "same" ? (
          <span key={i}>{short(text, i === 0, i === out.length - 1)}</span>
        ) : kind === "del" ? (
          <del key={i}>{text}</del>
        ) : (
          <ins key={i}>{text}</ins>
        ),
      )}
    </p>
  );
}

/** What a difference is about, in words. */
export const aboutPart = ({ then, now }: Difference) => {
  const block = then ?? now;
  return block ? titleOfPart(block) : "";
};

// ---- The page as it was. ----

export function PastPage({
  site,
  path,
  then,
  marks,
  isDark,
  target,
  leave,
  hear,
}: {
  site: string;
  path: string;
  then: Parts;
  marks: number[];
  isDark: boolean;
  /** The part to go to. */
  target?: { start: number };
  leave: () => void;
  hear: (places: { spots?: Spot[]; y: number; height: number }) => void;
}) {
  const frame = useRef<HTMLIFrameElement>(null);
  const [name] = useState(() => crypto.randomUUID().replaceAll("-", ""));
  const [src, setSrc] = useState<string>();
  const [isLost, setLost] = useState(false);
  const it = useRef({ then, marks, isDark, isReady: false, shown: "" });
  Object.assign(it.current, { then, marks, isDark });
  const tell = (message: object) => frame.current?.contentWindow?.postMessage(message, new URL(site).origin);
  const read = () => {
    const { then, marks, isDark, shown } = it.current;
    tell({ typeset: "theme", dark: isDark });
    // Not the blocks of one text in the page of another.
    if (shown === then.text) tell({ typeset: "read", blocks: then.blocks, marks });
  };
  useEffect(() => {
    const listen = ({ source, origin, data }: MessageEvent) => {
      if (source !== frame.current?.contentWindow || origin !== new URL(site).origin) return;
      if (data?.typeset === "ready") it.current.isReady = true;
      if (data?.typeset === "ready" || data?.typeset === "updated") read();
      if (data?.typeset === "leave") leave();
      if (data?.typeset === "places" || data?.typeset === "scroll") hear(data);
    };
    addEventListener("message", listen);
    return () => removeEventListener("message", listen);
  }, [site]);
  useEffect(() => {
    let isLast = true;
    const { text } = then;
    proof(path, text, name).then(
      ({ shown }) => {
        if (!isLast) return;
        setLost(!shown);
        if (!shown) return;
        it.current.shown = text;
        if (it.current.isReady) tell({ typeset: "update", version: 0 });
        else setSrc(shown);
      },
      () => isLast && setLost(true),
    );
    return () => {
      isLast = false;
    };
  }, [then.text]);
  useEffect(() => {
    if (it.current.isReady) read();
  }, [marks.join(), isDark]);
  useEffect(() => {
    if (target) tell({ typeset: "show", start: target.start });
  }, [target]);
  return (
    <div class="past-page">
      {src && (
        <iframe
          ref={frame}
          title={t("Yazının eski hâli", "The page as it was")}
          src={new URL(src, site).href}
          sandbox="allow-same-origin allow-scripts"
          style={{ colorScheme: isDark ? "dark" : "light" }}
        />
      )}
      {isLost && (
        <p class="write-note">
          {t(
            "Bu hâlin sayfası şimdi gösterilemiyor. Yine de ona dönebilirsiniz.",
            "The page as it was cannot be shown now. You can still go back to it.",
          )}
        </p>
      )}
    </div>
  );
}

// ---- The strip of time. ----

const locale = () => t("tr-TR", "en-GB");
const midnight = (at: number) => new Date(at).setHours(0, 0, 0, 0);

/** Bugün, Dün, Pazartesi, 3 Ara. */
function dayName(at: number): string {
  const days = Math.round((midnight(Date.now()) - midnight(at)) / 864e5);
  if (days < 2) return days < 1 ? t("Bugün", "Today") : t("Dün", "Yesterday");
  const date = new Date(at);
  if (days < 7) return date.toLocaleDateString(locale(), { weekday: "long" });
  const year = date.getFullYear() === new Date().getFullYear() ? undefined : "numeric";
  return date.toLocaleDateString(locale(), { day: "numeric", month: "short", year });
}
export const whenIn = (at: number) => `${dayName(at)} ${clock(at)}`;

/** So many bars are shown at once. */
const MOST = 80;

/** `at` is the bar that is looked at, none for now. */
export function TimeStrip({ bars, at, go }: { bars: Bar[]; at?: number; go: (at?: number) => void }) {
  const [older, setOlder] = useState(0);
  const end = bars.length - Math.min(older, Math.max(0, bars.length - MOST));
  const seen = bars.slice(Math.max(0, end - MOST), end);
  const isToNow = end === bars.length;
  if (!seen.length) return null;
  const found = seen.findIndex((it) => it.at === at);
  const now = found < 0 ? seen.length - 1 : found;
  // The first save is the whole text: beside it the others would be nothing.
  const most = Math.max(20, ...seen.map((it) => (it === bars[0] && bars.length > 1 ? 0 : Math.max(it.added, it.removed))));
  const tall = (n: number) => (n ? Math.max(3, 26 * Math.min(1, Math.sqrt(n / most))) : 0);
  const days: { at: number; count: number }[] = [];
  for (const { at } of seen) {
    const last = days.at(-1);
    if (last && midnight(last.at) === midnight(at)) last.count += 1;
    else days.push({ at, count: 1 });
  }
  const say = (bar?: Bar) => (bar && !(isToNow && bar === seen.at(-1)) ? whenIn(bar.at) : t("Şimdi", "Now"));
  return (
    <div class="time">
      {end > MOST && (
        <button type="button" onClick={() => setOlder(older + MOST)}>
          {t("Daha eski", "Older")}
        </button>
      )}
      <div class="time-bars" style={{ "--n": seen.length }}>
        {seen.map((it, i) => (
          <i key={it.at} data-on={at === undefined ? isToNow && i === seen.length - 1 : i === found} data-later={found >= 0 && i > found}>
            <b style={{ height: `${tall(it.added) || (it.removed ? 0 : 3)}px` }} />
            <s style={{ height: `${tall(it.removed) / 2}px` }} />
          </i>
        ))}
        <input
          type="range"
          min={0}
          max={Math.max(1, seen.length - 1)}
          value={now}
          disabled={bars.length < 2}
          aria-label={t("Yazının geçmişi", "History of the text")}
          aria-valuetext={say(seen[now])}
          onInput={(event) => {
            const i = Number(event.currentTarget.value);
            go(isToNow && i === seen.length - 1 ? undefined : seen[i]?.at);
          }}
        />
        <p class="time-days" aria-hidden="true">
          {days.map((it) => (
            <span key={it.at} style={{ flex: it.count }}>
              {dayName(it.at)}
            </span>
          ))}
        </p>
      </div>
      {!isToNow && (
        <button type="button" onClick={() => setOlder(Math.max(0, older - MOST))}>
          {t("Daha yeni", "Newer")}
        </button>
      )}
    </div>
  );
}

/** "252 sözcük, bu kayıtta 12 eklendi, 3 çıktı". */
export function barInWords({ words, added, removed }: Bar): string {
  const parts = [
    added ? t(`${digits(added)} eklendi`, `${digits(added)} added`) : "",
    removed ? t(`${digits(removed)} çıktı`, `${digits(removed)} taken out`) : "",
  ].filter(Boolean);
  return [many(words, "sözcük", "word", "words"), ...(parts.length ? [t("bu kayıtta ", "with this save ") + parts.join(", ")] : [])].join("; ");
}
