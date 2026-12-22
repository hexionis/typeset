// The screens and the letters that go to them, after G.

import { t } from "./_store";

export interface Screen {
  href: string;
  /** Its name and its letter. */
  tr: [string, string];
  en: [string, string];
}

/** Those of the column on the left; publishing has its own place. */
export const SCREENS: Screen[] = [
  { href: "/", tr: ["Pano", "P"], en: ["Overview", "O"] },
  { href: "/content", tr: ["İçerik", "I"], en: ["Content", "C"] },
  { href: "/media", tr: ["Medya", "M"], en: ["Media", "M"] },
  { href: "/data", tr: ["Veri", "V"], en: ["Data", "D"] },
  { href: "/terms", tr: ["Etiketler", "E"], en: ["Terms", "T"] },
  { href: "/menus", tr: ["Menüler", "N"], en: ["Menus", "N"] },
  { href: "/theme", tr: ["Görünüm", "G"], en: ["Appearance", "A"] },
  { href: "/settings", tr: ["Ayarlar", "A"], en: ["Settings", "S"] },
  { href: "/publish", tr: ["Yayımla", "Y"], en: ["Publish", "P"] },
];

export const titleOfScreen = ({ tr, en }: Screen) => t(tr[0], en[0]);

/** The screen a key goes to. Turkish keyboards have `ı` where others have `i`. */
export const screenAt = (key: string) =>
  SCREENS.find(({ tr, en }) => t(tr[1], en[1]).toLowerCase() === key.replace("ı", "i"));
