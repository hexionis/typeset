// The shape of a page: what it looks like from far away. The program draws it
// (`typeset_typst::writing::Shape`).

import { useEffect } from "preact/hooks";

import { type Overview, type Shape as Drawing, shapes } from "./_api";
import { set, useStore } from "./_store";

/** The width of every drawing. */
export const WIDE = 64;

export const Paths = ({ of }: { of: Drawing }) => (
  <>
    {of.drawn.map(([kind, path]) => (
      <path key={kind} class={kind} d={path} />
    ))}
  </>
);

/** `lying`: from left to right, as the page goes on. */
export function Shape({ of, width, lying }: { of: Drawing | undefined; width: number; lying?: boolean }) {
  if (!of?.tall) return null;
  const scale = width / WIDE;
  const [w, h] = lying ? [of.tall, WIDE] : [WIDE, of.tall];
  return (
    <svg class="shape" viewBox={`0 0 ${w} ${h}`} width={w * scale} height={h * scale} aria-hidden="true">
      <g transform={lying ? `matrix(0 -1 1 0 0 ${WIDE})` : undefined}>
        <Paths of={of} />
      </g>
    </svg>
  );
}

let drawn: Overview | undefined;

/** The shapes of all pages, by path; they are asked for where they are shown. */
export function useShapes(): Record<string, Drawing> {
  const seen = useStore((state) => state.seen);
  useEffect(() => {
    if (!seen || seen === drawn) return;
    drawn = seen;
    shapes().then(
      (shapes) => set({ shapes }),
      // They come with the next build.
      () => (drawn = undefined),
    );
  }, [seen]);
  return useStore((state) => state.shapes);
}
