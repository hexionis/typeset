// The map beside the page: its shape, with each part of it to go to and to
// move.

import type { TargetedPointerEvent } from "preact";
import { useLayoutEffect, useRef, useState } from "preact/hooks";

import type { Block } from "./_api";
import { Paths, WIDE } from "./_shape";
import { t } from "./_store";

/** A text and what it is made of. */
export interface Parts {
  text: string;
  blocks: Block[];
}

/** Where a block is on the page, from its top; none if it shows nothing. */
export type Spot = [top: number, bottom: number] | null;

const lettersOf = (field: Block["fields"][number]) => field.runs.map((run) => run.text ?? "··").join("");

/** The words of a block; its Typst if it has none. */
export const wordsOf = (text: string, block: Block) =>
  block.fields.length ? block.fields.map(lettersOf).join("\n") : text.slice(block.start, block.end);

const kindName = ({ kind, name }: Block) =>
  ({
    heading: t("Başlık", "Heading"),
    text: t("Paragraf", "Paragraph"),
    list: t("Liste", "List"),
    terms: t("Terim listesi", "List of terms"),
    quote: t("Alıntı", "Quotation"),
    box: t("Renkli kutu", "Coloured box"),
    table: t("Tablo", "Table"),
    grid: t("Sütunlar", "Columns"),
    code: t("Kod", "Code"),
    math: t("Formül", "Formula"),
    rule: t("Sayfa bilgileri", "Page details"),
    comment: t("Açıklama", "Comment"),
  })[kind] ?? (/image|figure/.test(name ?? "") ? t("Görsel", "Picture") : "Typst");

/** What a part is called: its kind and its first words. */
export function titleOfPart(block: Block): string {
  const words = block.fields[0] ? lettersOf(block.fields[0]).trim() : "";
  const short = words.length > 44 ? `${words.slice(0, 42).trimEnd()}…` : words;
  return block.kind === "heading" && short ? short : short ? `${kindName(block)}: ${short}` : kindName(block);
}

/** The block after the section of the one at `i`: a part that is no heading is
    a section of its own. */
function endOf(blocks: Block[], i: number): number {
  const level = blocks[i]?.level;
  if (!level) return i + 1;
  const next = blocks.findIndex((it, j) => j > i && it.level !== undefined && it.level <= level);
  return next < 0 ? blocks.length : next;
}

/** `[start, before]` of a move, or nothing if it would change nothing. */
type Move = (start: number, before: number | null) => void;

export function TextMap({
  parts: known,
  marks,
  spots,
  scroll,
  current,
  go,
  move,
}: {
  parts: Parts;
  /** What stands beside the parts: their start, and what kind it is. */
  marks: { at: number; kind: "bad" | "hint" | "own" | "changed" }[];
  spots: Spot[];
  scroll: { y: number; height: number };
  current?: number;
  go: (start: number) => void;
  /** Without it the parts stay where they are. */
  move?: Move;
}) {
  const { blocks } = known;
  let tall = 0;
  const seen = blocks.flatMap((block, i) => {
    if (!block.shape.tall) return [];
    const top = tall;
    // As far apart as the program draws them (`GAP`).
    tall += block.shape.tall + 3;
    return [{ block, i, top, tall: block.shape.tall }];
  });
  const box = useRef<HTMLDivElement>(null);
  const [room, setRoom] = useState(600);
  useLayoutEffect(() => {
    if (!box.current) return;
    const sized = new ResizeObserver(([it]) => it && setRoom(it.contentRect.height));
    sized.observe(box.current);
    return () => sized.disconnect();
  }, []);
  const scale = Math.max(0.55, Math.min(1.6, (room - 12) / Math.max(1, tall)));

  // From a place on the page to one on the map.
  const onMap = (y: number) => {
    let [from, to]: [number, number] = [0, 0];
    for (const { top, tall, i } of seen) {
      const spot = spots.length === blocks.length ? spots[i] : null;
      if (!spot) continue;
      if (y < spot[0]) return to + ((top - to) * Math.max(0, y - from)) / Math.max(1, spot[0] - from);
      if (y <= spot[1]) return top + (tall * (y - spot[0])) / Math.max(1, spot[1] - spot[0]);
      [from, to] = [spot[1], top + tall];
    }
    return to;
  };
  const view = [onMap(scroll.y), onMap(scroll.y + scroll.height)] as const;
  const [top = 0, bottom = 0] = view.map((it) => it * scale);
  // A long map goes along with the page.
  useLayoutEffect(() => {
    const it = box.current;
    if (!it || held || it.matches(":focus-within, :hover")) return;
    if (top < it.scrollTop || bottom > it.scrollTop + it.clientHeight) it.scrollTop = (top + bottom - it.clientHeight) / 2;
  }, [top, bottom]);

  // Dragging takes a part to another place, a heading with its section.
  const [held, setHeld] = useState<{ from: number; to: number }>();
  const grab = (event: TargetedPointerEvent<HTMLDivElement>) => {
    const target = (event.target as Element).closest<HTMLElement>("[data-i]");
    const map = event.currentTarget;
    if (!move || !target || event.button) return;
    const from = Number(target.dataset.i);
    const isTouch = event.pointerType === "touch";
    const { clientY: start } = event;
    let to: number | undefined;
    let isHeld = !isTouch;
    // A finger that moves at once scrolls; one that stays takes hold.
    const timer = isTouch ? setTimeout(() => (isHeld = true), 300) : 0;
    const drag = (event: PointerEvent) => {
      if (!isHeld) return Math.abs(event.clientY - start) > 8 ? stop() : undefined;
      if (to === undefined && Math.abs(event.clientY - start) < 5) return;
      const around = box.current?.getBoundingClientRect();
      if (around && event.clientY > around.bottom - 24) box.current?.scrollBy(0, 12);
      if (around && event.clientY < around.top + 24) box.current?.scrollBy(0, -12);
      const y = (event.clientY - map.getBoundingClientRect().top) / scale;
      to = seen.find((it) => it.top + it.tall / 2 > y)?.i ?? blocks.length;
      setHeld({ from, to });
    };
    const still = (event: TouchEvent) => isHeld && event.preventDefault();
    const drop = () => {
      stop();
      if (to !== undefined) carry(from, to);
    };
    const stop = () => {
      clearTimeout(timer);
      setHeld(undefined);
      removeEventListener("pointermove", drag);
      removeEventListener("pointerup", drop);
      removeEventListener("pointercancel", stop);
      map.removeEventListener("touchmove", still);
      // The click that follows a drag goes nowhere.
      if (to !== undefined) map.addEventListener("click", (event) => event.stopPropagation(), { capture: true, once: true });
    };
    addEventListener("pointermove", drag);
    addEventListener("pointerup", drop);
    addEventListener("pointercancel", stop);
    map.addEventListener("touchmove", still, { passive: false });
  };
  const carry = (from: number, to: number) => {
    const block = blocks[from];
    if (block && (to < from || to > endOf(blocks, from))) move?.(block.start, blocks[to]?.start ?? null);
  };
  const keys = (event: KeyboardEvent) => {
    const i = Number((event.target as HTMLElement).dataset.i);
    const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const at = seen.findIndex((it) => it.i === i);
    if (!event.altKey) {
      const next = seen[at + step];
      box.current?.querySelector<HTMLElement>(`button[data-i="${next?.i}"]`)?.focus();
      return;
    }
    const level = blocks[i]?.level;
    if (step > 0) {
      const next = endOf(blocks, i);
      if (next < blocks.length) carry(i, endOf(blocks, next));
      return;
    }
    const before = seen.slice(0, at).reverse();
    const to = level ? (before.find((it) => it.block.level && it.block.level <= level) ?? before.at(-1)) : before[0];
    if (to) carry(i, to.i);
  };

  let low = 0;
  const now = current === undefined ? -1 : blocks.findIndex((it) => current >= it.start && current <= it.end);
  const focus = seen.some((it) => it.i === now) ? now : seen[0]?.i;
  const last = held && blocks[held.from] ? endOf(blocks, held.from) : 0;
  const line = held && (seen.find((it) => it.i >= held.to)?.top ?? tall);
  return (
    <div class="map" ref={box}>
      <div
        class="map-in"
        role="toolbar"
        aria-orientation="vertical"
        aria-label={t("Yazının haritası", "Map of the text")}
        style={{ height: `${tall * scale}px` }}
        data-held={held !== undefined}
        onPointerDown={grab}
        onKeyDown={keys}
      >
        <svg class="shape" viewBox={`0 0 ${WIDE} ${Math.max(1, tall)}`} width={WIDE * scale} height={tall * scale} aria-hidden="true">
          {seen.map(({ block, i, top }) => (
            <g key={i} transform={`translate(0 ${top})`}>
              <Paths of={block.shape} />
            </g>
          ))}
        </svg>
        {seen.map(({ block, i, top, tall }) => {
          const own = marks.filter((it) => it.at === block.start).map((it) => it.kind);
          const name = titleOfPart(block);
          const y = top * scale;
          const label = block.kind === "heading" ? Math.max(low, y - 4) : undefined;
          if (label !== undefined) low = label + 20;
          return (
            <div key={i}>
              <button
                type="button"
                class={`map-part ${own.join(" ")}`}
                data-i={i}
                data-held={held && i >= held.from && i < last}
                aria-label={own.includes("bad") ? `${name}, ${t("hatalı", "with an error")}` : name}
                aria-current={i === now || undefined}
                aria-keyshortcuts={move && "Alt+ArrowUp Alt+ArrowDown"}
                tabIndex={i === focus ? 0 : -1}
                title={name}
                style={{ top: `${y}px`, height: `${tall * scale}px` }}
                onClick={() => go(block.start)}
              />
              {label !== undefined && (
                <span class="map-name" data-i={i} data-level={block.level} aria-hidden="true" style={{ top: `${label}px` }} onClick={() => go(block.start)}>
                  {name}
                </span>
              )}
            </div>
          );
        })}
        {bottom > top && <div class="map-view" style={{ top: `${top}px`, height: `${bottom - top}px` }} />}
        {line !== undefined && <div class="map-drop" style={{ top: `${(line - 1.5) * scale}px` }} />}
      </div>
    </div>
  );
}
