// The margin of the page: what is wrong, beside the part it is about and with
// its correction, and what the author tells themselves. In the past it says
// what is different since.

import type { ComponentChildren } from "preact";
import { useLayoutEffect, useRef, useState } from "preact/hooks";

import type { Block, Note } from "./_api";
import type { Parts, Spot } from "./_map";
import type { Remark } from "./_margin";
import { Mark, Said } from "./_parts";
import { t } from "./_store";

export interface Card {
  id: string;
  /** The start of the block it stands beside; at the top without one. */
  at?: number;
  kind: "bad" | "hint" | "own" | "changed" | "add";
  body: ComponentChildren;
}

/** The cards at their parts, without covering each other; or one below the
    other where the page has no margin. */
export function Side({ cards, blocks, spots, scroll }: { cards: Card[]; blocks: Block[]; spots?: Spot[]; scroll: number }) {
  const box = useRef<HTMLDivElement>(null);
  const placeOf = ({ at }: Card): number => {
    const i = blocks.findIndex((it) => it.start === at);
    const spot = spots?.length === blocks.length ? spots[i] : undefined;
    if (!spot) return at === undefined ? -1e6 : -1e5;
    // It stays while its part is in sight.
    return spot[1] - scroll > 60 ? Math.max(spot[0] - scroll, 0) : spot[0] - scroll;
  };
  const placed = cards.map((card) => ({ ...card, y: placeOf(card) })).sort((a, b) => a.y - b.y);
  useLayoutEffect(() => {
    if (!spots) return;
    const place = () => {
      let low = -1e7;
      for (const it of box.current?.children ?? []) {
        const el = it as HTMLElement;
        const y = Number(el.dataset.y);
        const top = Math.max(y < -9e4 ? 0 : y, low);
        el.style.top = `${top}px`;
        low = top + el.offsetHeight + 8;
      }
    };
    place();
    const sized = new ResizeObserver(place);
    for (const it of box.current?.children ?? []) sized.observe(it);
    return () => sized.disconnect();
  });
  return (
    <div class={spots ? "side" : "side listed"} ref={box}>
      {placed.map(({ id, kind, body, y }) => (
        <div key={id} class={`side-card ${kind}`} data-card={kind} data-y={y}>
          {body}
        </div>
      ))}
    </div>
  );
}

/** Something that is wrong or could be better. */
export function RemarkCard({
  remark: { text, hints, fix, isError },
  show,
  solve,
}: {
  remark: Remark;
  show: () => void;
  /** Corrects it, with what the picture shows if that is what is missing. */
  solve: (alt?: string) => void;
}) {
  return (
    <>
      <button type="button" class="side-say" onClick={show}>
        <span class="side-sign" aria-hidden="true" />
        <span>
          <span class="sr">{isError ? t("Hata: ", "Error: ") : t("Öneri: ", "Suggestion: ")}</span>
          <Said text={text} />
        </span>
      </button>
      {fix && "at" in fix ? (
        <form
          onSubmit={(event) => {
            event.preventDefault();
            const field = event.currentTarget.querySelector("input");
            if (field?.value.trim()) solve(field.value.trim());
            else field?.focus();
          }}
        >
          <input placeholder={t("Görselde ne var?", "What is in the picture?")} aria-label={t("Alt metin", "Alternative text")} />
          <button type="submit" class="side-do">
            {t("Yaz", "Write")}
          </button>
        </form>
      ) : fix ? (
        <button type="button" class="side-do" onClick={() => solve()}>
          <Said text={fix.name} />
        </button>
      ) : (
        hints[0] && (
          <p class="side-more" lang="en">
            <Said text={hints[0]} />
          </p>
        )
      )}
    </>
  );
}

/** A note to oneself. It is written like on paper: at once. */
export function NoteCard({ note, isNew, change, remove }: { note: Note; isNew: boolean; change: (text: string) => void; remove: () => void }) {
  const field = useRef<HTMLTextAreaElement>(null);
  const [text, setText] = useState(note.text);
  useLayoutEffect(() => {
    if (isNew) field.current?.focus();
  }, []);
  // For browsers whose fields do not grow with their text.
  useLayoutEffect(() => {
    const it = field.current;
    if (!it || CSS.supports("field-sizing", "content")) return;
    it.style.height = "auto";
    it.style.height = `${it.scrollHeight}px`;
  }, [text]);
  return (
    <>
      <textarea
        ref={field}
        rows={1}
        value={text}
        data-first={isNew || undefined}
        aria-label={t("Kendine not", "Note to yourself")}
        placeholder={t("Yalnız siz görürsünüz", "Only you see it")}
        onInput={(event) => {
          setText(event.currentTarget.value);
          change(event.currentTarget.value);
        }}
        onBlur={() => !text.trim() && remove()}
      />
      <button type="button" class="side-cross" aria-label={t("Notu sil", "Delete the note")} onClick={remove}>
        <Mark name="cross" />
      </button>
    </>
  );
}

// ---- Where the notes are. ----

/** The letters by which a note finds its part again. */
const beginning = (text: string, { start, end }: Block) => text.slice(start, Math.min(end, start + 80));

/** Whether one is still the other, a little changed. */
function isAlike(a: string, b: string): boolean {
  const most = Math.min(a.length, b.length);
  let same = 0;
  while (same < most && a[same] === b[same]) same += 1;
  let end = 0;
  while (end < most - same && a.at(-1 - end) === b.at(-1 - end)) end += 1;
  return same + end >= Math.max(a.length, b.length) / 2;
}

/** The notes beside their parts after the text changed. One whose part is
    gone stays where that was, and goes back to it when it comes back. */
export function settled(notes: Note[], { text, blocks }: Parts): Note[] {
  const shown = blocks.filter((it) => it.kind !== "rule");
  return notes.map((note) => {
    const here = shown.find((it) => it.start === note.start);
    const same = shown.filter((it) => beginning(text, it) === note.near);
    if (here && same.includes(here)) return note;
    const far = (it: Block) => Math.abs(it.start - note.start);
    const [found] = same.sort((a, b) => far(a) - far(b));
    if (found) return { ...note, start: found.start };
    const near = here ?? shown.filter((it) => it.start <= note.start).at(-1) ?? shown[0];
    if (!near) return note;
    const now = beginning(text, near);
    return { ...note, start: near.start, near: here && isAlike(note.near, now) ? now : note.near };
  });
}

export const newNote = ({ text, blocks }: Parts, start?: number): Note => {
  const block = blocks.find((it) => it.start === start) ?? blocks.find((it) => it.kind !== "rule");
  const place = block ? { start: block.start, near: beginning(text, block) } : { start: 0, near: "" };
  return { id: crypto.randomUUID(), text: "", at: Date.now(), ...place };
};
