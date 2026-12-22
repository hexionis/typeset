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
  const screen = screens().find(([href]) =>
    href === "/" ? at === href : at === href || at.startsWith(`${href}/`),
  );
  const name = screen?.[1] ?? t("Bulunamadı", "Not found");
  useEffect(() => {
    document.title = `${name} · ${title || "Typeset"}`;
  }, [title, lang, name]);
  const Screen = screen?.[2] ?? NoScreen;
  return (
    <Shell>
      <Screen />
    </Shell>
  );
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

const Data = later(async () => (await import("./_data")).Data);
const Terms = later(async () => (await import("./_terms")).Terms);
const Menus = later(async () => (await import("./_menus")).Menus);
const Theme = later(async () => (await import("./_theme")).Theme);
const Settings = later(async () => (await import("./_settings")).Settings);
const Publish = later(async () => (await import("./_publish")).Publish);

const screens = (): [href: string, name: string, screen: ComponentType][] => [
  ["/", t("Pano", "Overview"), Overview],
  ["/content", t("İçerik", "Content"), Content],
  ["/media", t("Medya", "Media"), Media],
  ["/data", t("Veri", "Data"), Data],
  ["/terms", t("Etiketler", "Terms"), Terms],
  ["/menus", t("Menüler", "Menus"), Menus],
  ["/theme", t("Görünüm", "Appearance"), Theme],
  ["/settings", t("Ayarlar", "Settings"), Settings],
  ["/publish", t("Yayımla", "Publish"), Publish],
  ["/edit", t("Yazı", "Page"), Editor],
];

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
