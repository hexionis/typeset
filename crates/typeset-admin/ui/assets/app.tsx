// The panel's interface: the screen its address says, inside the shell.

import type { ComponentType } from "preact";
import { render } from "preact";
import { useEffect, useState } from "preact/hooks";

import { Overview } from "./_overview";
import { Shell } from "./_shell";
import { explain, follow, followLinks, say, t, useStore } from "./_store";

function App() {
  const title = useStore((state) => state.seen?.title);
  // Every text is drawn again in the other language.
  const lang = useStore((state) => state.lang);
  const at = useStore((state) => state.at);
  const isContent = /^\/content(\/|$)/.test(at);
  const isEditor = at.startsWith("/edit/");
  useEffect(() => {
    const screen =
      at === "/"
        ? t("Pano", "Overview")
        : isContent
          ? t("İçerik", "Content")
          : at === "/media"
            ? t("Medya", "Media")
            : isEditor
              ? t("Yazı", "Page")
              : t("Bulunamadı", "Not found");
    document.title = `${screen} · ${title || "Typeset"}`;
  }, [title, lang, at]);
  return <Shell>
      {at === "/" ? (
        <Overview />
      ) : isContent ? (
        <Content />
      ) : at === "/media" ? (
        <Media />
      ) : isEditor ? (
        <Editor />
      ) : (
        <NoScreen />
      )}
    </Shell>;
}

/** A screen that is loaded when it is opened first. */
function later(load: () => Promise<ComponentType>) {
  let loaded: ComponentType | undefined;
  return function Later() {
    const [Screen, setScreen] = useState(() => loaded);
    useEffect(() => {
      if (Screen) return;
      load().then(
        (it) => {
          loaded = it;
          setScreen(() => it);
        },
        (error: unknown) => say(explain(error)),
      );
    }, []);
    return Screen ? <Screen /> : <div class="pad" />;
  };
}

const Content = later(async () => (await import("./_content")).Content);
const Media = later(async () => (await import("./_media")).Media);
const Editor = later(async () => (await import("./_editor")).Editor);

const NoScreen = () => (
  <div class="pad">
    <h1 class="state">{t("Böyle bir ekran yok.", "There is no such screen.")}</h1>
    <div class="acts">
      <a class="btn first" href="/">
        {t("Panoya dön", "To the overview")}
      </a>
    </div>
  </div>
);

const root = document.getElementById("app");
if (root) {
  follow();
  followLinks();
  render(<App />, root);
}
