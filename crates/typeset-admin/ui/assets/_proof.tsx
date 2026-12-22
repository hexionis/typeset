// The page as it will look, beside its text: in the width of a phone or a
// tablet, dark, or as a PDF. It is shown at the site's address, in a frame.

import { useEffect, useImperativeHandle, useRef, useState } from "preact/hooks";
import type { Ref } from "preact";

import type { Page } from "./_api";
import { useDark } from "./_shell";
import { useStore, t } from "./_store";

/** What the text tells the preview. */
export interface Follower {
  /** There is a new version. */
  update(): void;
  /** Shows a line of the text; 0 is the top. */
  line(line: number): void;
}

const [LEAST, MOST] = [300, 1280];
const within = (width: number) => Math.round(Math.max(LEAST, Math.min(MOST, width)));

export function Preview({
  shown,
  pdf,
  wantPdf,
  stale,
  original,
  at,
  go,
  follower,
}: {
  /** Where it is, once there is something to show. */
  shown?: string;
  /** The PDF, once it is wanted and made. */
  pdf?: string;
  /** Without it there is no PDF to ask for. */
  wantPdf?: (want: boolean) => void;
  /** Why it is not the text as it is now. */
  stale?: string;
  /** The page this one is a translation of. */
  original?: Page;
  /** The reader is at this line. */
  at: (line: number) => void;
  /** A block was clicked. */
  go: (line: number) => void;
  follower: Ref<Follower>;
}) {
  const site = useStore((state) => state.site);
  const [width, setWidth] = useState<number>();
  // As the panel is, until somebody chooses.
  const [isDark, setDark] = useState(useDark());
  const [isPrint, setPrint] = useState(false);
  const [isOriginal, setOriginal] = useState(original !== undefined);
  const [room, setRoom] = useState({ width: 620, height: 800 });
  const box = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const now = useRef({ isDark, at, go, line: 0 });
  now.current = { ...now.current, isDark, at, go };

  const tell = (message: object) => {
    if (site) frame.current?.contentWindow?.postMessage(message, new URL(site).origin);
  };
  useImperativeHandle(
    follower,
    () => ({
      update: () => tell({ typeset: "update" }),
      line(line) {
        now.current.line = line;
        tell({ typeset: "line", line });
      },
    }),
    [site],
  );
  useEffect(() => {
    const hear = ({ source, data }: MessageEvent) => {
      if (!data || source !== frame.current?.contentWindow) return;
      if (data.typeset === "ready") {
        tell({ typeset: "theme", dark: now.current.isDark });
        tell({ typeset: "line", line: now.current.line });
      }
      if (typeof data.line !== "number") return;
      if (data.typeset === "at") now.current.at(data.line);
      if (data.typeset === "go") now.current.go(data.line);
    };
    addEventListener("message", hear);
    return () => removeEventListener("message", hear);
  }, [site]);
  useEffect(() => tell({ typeset: "theme", dark: isDark }), [isDark]);
  useEffect(() => {
    const watch = new ResizeObserver(([entry]) => {
      if (entry) setRoom({ width: entry.contentRect.width, height: entry.contentRect.height });
    });
    if (box.current) watch.observe(box.current);
    return () => watch.disconnect();
  }, []);

  const print = (want: boolean) => {
    setPrint(want);
    wantPdf?.(want);
  };
  const scale = width && width > room.width ? room.width / width : 1;
  const sizes = [
    [390, t("Telefon", "Phone")],
    [768, t("Tablet", "Tablet")],
    [undefined, t("Sığdır", "Fit")],
  ] as const;
  const drag = (event: PointerEvent) => {
    const grip = event.currentTarget as HTMLElement;
    const { clientX } = event;
    const from = width ?? room.width;
    grip.setPointerCapture(event.pointerId);
    // It grows to both sides.
    const move = (to: PointerEvent) => setWidth(within(from + ((to.clientX - clientX) * 2) / scale));
    grip.addEventListener("pointermove", move);
    grip.addEventListener("lostpointercapture", () => grip.removeEventListener("pointermove", move), {
      once: true,
    });
  };
  const isOurs = !isOriginal || !original;
  return (
    <section class="proof" aria-label={t("Önizleme", "Preview")}>
      <div class="proof-bar">
        {original && (
          <div class="row" role="group" aria-label={t("Yanında", "Beside the text")}>
            <button type="button" aria-pressed={isOriginal} onClick={() => setOriginal(true)}>
              {t("Aslı", "Original")}
            </button>
            <button type="button" aria-pressed={!isOriginal} onClick={() => setOriginal(false)}>
              {t("Önizleme", "Preview")}
            </button>
          </div>
        )}
        <div class="row" role="group" aria-label={t("Genişlik", "Width")}>
          {sizes.map(([size, name]) => (
            <button
              key={name}
              type="button"
              aria-pressed={!isPrint && width === size}
              onClick={() => {
                print(false);
                setWidth(size);
              }}
            >
              {name}
            </button>
          ))}
        </div>
        <span class="grow" />
        <button type="button" aria-pressed={isDark} onClick={() => setDark(!isDark)}>
          {t("Koyu", "Dark")}
        </button>
        {isOurs && wantPdf && (
          <button type="button" aria-pressed={isPrint} onClick={() => print(!isPrint)}>
            PDF
          </button>
        )}
      </div>
      <div class="ruler" style={{ width: width ? `${width * scale}px` : "100%" }}>
        <div aria-hidden="true">
          {Array.from({ length: MOST / 100 + 1 }, (_, i) => (
            <span key={i} style={{ left: `${i * 100 * scale}px` }}>
              {i * 100}
            </span>
          ))}
        </div>
        {!isPrint && (
          <span
            class="grip"
            role="slider"
            tabIndex={0}
            aria-label={t("Önizleme genişliği", "Width of the preview")}
            aria-valuemin={LEAST}
            aria-valuemax={MOST}
            aria-valuenow={width ?? Math.round(room.width)}
            onPointerDown={drag}
            onDblClick={() => setWidth(undefined)}
            onKeyDown={(event) => {
              const step = { ArrowLeft: -20, ArrowRight: 20 }[event.key];
              if (!step) return;
              event.preventDefault();
              setWidth(within((width ?? room.width) + step));
            }}
          />
        )}
      </div>
      <div class="frames" ref={box}>
        {stale && isOurs && (
          <p class="stale" role="status">
            {stale}
          </p>
        )}
        {isPrint && isOurs ? (
          // A browser shows no PDF in a sandbox.
          pdf && <iframe key={pdf} title="PDF" src={`${new URL(pdf, site).href}#navpanes=0`} />
        ) : (
          <iframe
            key={isOurs ? "draft" : "original"}
            ref={isOurs ? frame : undefined}
            title={isOurs ? t("Önizleme", "Preview") : t("Aslı", "Original")}
            src={
              site && (isOurs ? shown : original?.url)
                ? new URL((isOurs ? shown : original?.url) ?? "", site).href
                : undefined
            }
            sandbox="allow-same-origin allow-scripts"
            style={{
              width: width ? `${width}px` : "100%",
              height: `${room.height / scale}px`,
              scale: String(scale),
              colorScheme: isDark ? "dark" : "light",
            }}
          />
        )}
        {isOurs && !(isPrint ? pdf : shown) && !stale && (
          <p class="wait soft">{t("Hazırlanıyor.", "Being made.")}</p>
        )}
      </div>
    </section>
  );
}
