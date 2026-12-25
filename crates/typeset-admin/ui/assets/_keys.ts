// The screens and the letters that go to them, after G.

import { t } from "./_store";

export interface Screen {
  href: string;
  /** Its name and its letter. */
  tr: [string, string];
  en: [string, string];
  /** The screen it is a part of. */
  of?: string;
}

/** Those that are part of none stand at the top. */
export const SCREENS: Screen[] = [
  { href: "/", tr: ["Site", "S"], en: ["Site", "S"] },
  { href: "/content", tr: ["Yazılar", "Y"], en: ["Pages", "P"] },
  { href: "/media", tr: ["Görseller", "G"], en: ["Pictures", "I"] },
  { href: "/theme", tr: ["Görünüm", "N"], en: ["Look", "L"] },
  { href: "/data", tr: ["Veri", "V"], en: ["Data", "D"] },
  { href: "/settings", tr: ["Ayarlar", "A"], en: ["Settings", "E"] },
  { href: "/terms", tr: ["Etiketler", "E"], en: ["Tags", "T"], of: "/content" },
  { href: "/menus", tr: ["Menüler", "M"], en: ["Menus", "M"], of: "/theme" },
  { href: "/publish", tr: ["Yayımla", "P"], en: ["Publish", "U"], of: "/publish" },
];

/** The screen at the top that the address `at` belongs to. */
export const partOf = (at: string) => {
  const is = (href: string) => at === href || at.startsWith(`${href}/`);
  if (is("/edit") || is("/write")) return "/content";
  const it = SCREENS.find(({ href }) => href !== "/" && is(href));
  return it ? (it.of ?? it.href) : at;
};

export const titleOfScreen = ({ tr, en }: Screen) => t(tr[0], en[0]);

/** The screen a key goes to. Turkish keyboards have `ı` where others have `i`. */
export const screenAt = (key: string) =>
  SCREENS.find(({ tr, en }) => t(tr[1], en[1]).toLowerCase() === key.replace("ı", "i"));

/** The parts of the screen of pages. */
export const pageTabs = (): [href: string, name: string][] => [
  ["/content", t("Liste", "List")],
  ["/content/translations", t("Çeviriler", "Translations")],
  ["/content/calendar", t("Takvim", "Calendar")],
  ["/terms", t("Etiketler", "Tags")],
  ["/content/trash", t("Çöp kutusu", "Trash")],
];
/** Those of the look of the site. */
export const lookTabs = (): [href: string, name: string][] => [
  ["/theme", t("Tema", "Theme")],
  ["/menus", t("Menüler", "Menus")],
];
