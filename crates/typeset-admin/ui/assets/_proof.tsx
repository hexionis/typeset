// The site as it will look, beside the settings of its theme: in the width of
// a phone or a tablet, or dark. It is shown at its own address, in a frame.

import type { Ref } from "preact";
import { useEffect, useImperativeHandle, useRef, useState } from "preact/hooks";

import { useDark } from "./_shell";
import { t, useStore } from "./_store";

/** What the settings tell the preview. */
export interface Follower {
  /** There is a new version. */
  update(): void;
}

export function Preview({
  shown,
  stale,
  follower,
}: {
  /** Where it is, once there is something to show. */
  shown?: string;
  /** Why it is not as the settings are now. */
  stale?: string;
  follower: Ref<Follower>;
}) {
  const site = useStore((state) => state.site);
  const [width, setWidth] = useState<number>();
  // As the panel is, until somebody chooses.
  const [isDark, setDark] = useState(useDark());
  const [room, setRoom] = useState({ width: 620, height: 800 });
  const box = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const dark = useRef(isDark);
  dark.current = isDark;

  const tell = (message: object) => {
    if (site) frame.current?.contentWindow?.postMessage(message, new URL(site).origin);
  };
  useImperativeHandle(follower, () => ({ update: () => tell({ typeset: "update" }) }), [site]);
  useEffect(() => {
    const hear = ({ source, data }: MessageEvent) => {
      if (source === frame.current?.contentWindow && data?.typeset === "ready") {
        tell({ typeset: "theme", dark: dark.current });
      }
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

  const scale = width && width > room.width ? room.width / width : 1;
  const sizes = [
    [390, t("Telefon", "Phone")],
    [768, t("Tablet", "Tablet")],
    [undefined, t("Sığdır", "Fit")],
  ] as const;
  return (
    <section class="proof" aria-label={t("Önizleme", "Preview")}>
      <div class="proof-bar">
        <div class="row" role="group" aria-label={t("Genişlik", "Width")}>
          {sizes.map(([size, name]) => (
            <button key={name} type="button" aria-pressed={width === size} onClick={() => setWidth(size)}>
              {name}
            </button>
          ))}
        </div>
        <span class="grow" />
        <button type="button" aria-pressed={isDark} onClick={() => setDark(!isDark)}>
          {t("Koyu", "Dark")}
        </button>
      </div>
      <div class="frames" ref={box}>
        {stale && (
          <p class="stale" role="status">
            {stale}
          </p>
        )}
        <iframe
          ref={frame}
          title={t("Önizleme", "Preview")}
          src={site && shown ? new URL(shown, site).href : undefined}
          sandbox="allow-same-origin allow-scripts"
          style={{
            width: width ? `${width}px` : "100%",
            height: `${room.height / scale}px`,
            scale: String(scale),
            colorScheme: isDark ? "dark" : "light",
          }}
        />
        {!shown && !stale && <p class="wait soft">{t("Hazırlanıyor.", "Being made.")}</p>}
      </div>
    </section>
  );
}
