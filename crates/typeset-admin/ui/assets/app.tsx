// The panel's interface: the screen its address says, inside the shell.

import { render } from "preact";
import { useEffect } from "preact/hooks";

import { Overview } from "./_overview";
import { later } from "./_parts";
import { Shell } from "./_shell";
import { follow, followLinks, t, useStore } from "./_store";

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
  // The new editor (21.3) has the window for itself; no menu leads there yet.
  if (Screen === Write) return <Write />;
  return (
    <Shell>
      <Screen />
    </Shell>
  );
}

const Content = later(async () => (await import("./_content")).Content, <div class="pad" />);
const Media = later(async () => (await import("./_media")).Media, <div class="pad" />);
const Editor = later(async () => (await import("./_editor")).Editor, <div class="pad" />);

const Write = later(async () => (await import("./_write")).Write, <div class="write" />);
const Data = later(async () => (await import("./_data")).Data, <div class="pad" />);
const Terms = later(async () => (await import("./_terms")).Terms, <div class="pad" />);
const Menus = later(async () => (await import("./_menus")).Menus, <div class="pad" />);
const Theme = later(async () => (await import("./_theme")).Theme, <div class="pad" />);
const Settings = later(async () => (await import("./_settings")).Settings, <div class="pad" />);
const Publish = later(async () => (await import("./_publish")).Publish, <div class="pad" />);

type ComponentType = typeof NoScreen;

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
  ["/write", t("Yazı", "Page"), Write],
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
