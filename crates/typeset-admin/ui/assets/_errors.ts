// What Typst says most often, in Turkish: an end for "… derlenmiyor:".

import { get } from "./_store";

// The first that fits counts.
const SAID: [RegExp, string][] = [
  // What a value is to be (`schema.rs`).
  [/^is required$/, "boş kalamaz"],
  [/^must be at least (\d+) characters long$/, "en az $1 harf olmalı"],
  [/^must be at most (\d+) characters long$/, "en çok $1 harf olabilir"],
  [/^must be at least ([-\d.]+)$/, "en az $1 olmalı"],
  [/^must be at most ([-\d.]+)$/, "en çok $1 olabilir"],
  [/^must have at least (\d+) items?$/, "en az $1 tane olmalı"],
  [/^must have at most (\d+) items?$/, "en çok $1 tane olabilir"],
  [/^expected text, found (.+)$/, "bir yazı olmalı, $1 değil"],
  [/^expected a whole number, found (.+)$/, "tam sayı olmalı, $1 değil"],
  [/^expected a number, found (.+)$/, "sayı olmalı, $1 değil"],
  [/^expected `true` or `false`, found (.+)$/, "`true` ya da `false` olmalı, $1 değil"],
  [/^expected a colour like (`.+?`), found (.+)$/, "$1 gibi bir renk olmalı, $2 değil"],
  [/^expected an address like (`.+?`), found (.+)$/, "$1 gibi bir adres olmalı, $2 değil"],
  [/^expected a date like (.+), found (.+)$/, "$1 gibi bir tarih olmalı, $2 değil"],
  [/^expected one of (.+?), found (`.+?`)(?:;.*)?$/, "şunlardan biri olmalı: $1; $2 değil"],
  [/^expected a list, found (.+)$/, "liste olmalı, $1 değil"],
  [/^unclosed delimiter$/, "açılan bir ayraç kapanmamış"],
  [/^unclosed string$/, "açılan bir tırnak kapanmamış"],
  [/^unclosed raw text$/, "açılan bir kod parçası kapanmamış"],
  [/^unclosed label$/, "bir etiketin sonundaki `>` eksik"],
  [/^unexpected closing .*$/, "açılmamış bir ayraç kapanmış"],
  [/^unexpected end of block comment.*$/, "başlamamış bir açıklama bitmiş"],
  [/^expected expression.*$/, "bir değer ya da işlev eksik"],
  [/^expected (.+), found (.+)$/, "`$1` beklenirken `$2` bulundu"],
  [/^expected (.+)$/, "bir şey eksik: `$1`"],
  [/^(?:the character )?`(.+)` is not valid in code$/, "burada `$1` yazılamaz"],
  [/^unexpected argument: (.+)$/, "bir işleve tanımadığı bir değer verilmiş: `$1`"],
  [/^unexpected argument$/, "bir işleve fazladan bir değer verilmiş"],
  [/^missing argument: (.+)$/, "bir işlevin değeri eksik: `$1`"],
  [/^unexpected (.+)$/, "olmaması gereken bir şey var: `$1`"],
  [/^unknown variable: (.+)$/, "tanınmayan bir ad var: `$1`"],
  [/^file not found.*?([^/)]+)\)?$/, "bir dosya yerinde yok: `$1`"],
  [/^label `(.+)` does not exist in the document$/, "olmayan bir yere gönderme var: `$1`"],
  [/^failed to decode image.*$/, "bir görsel açılamadı, dosyası bozuk olabilir"],
  [/^failed to load file.*$/, "bir dosya açılamadı"],
  [/^package not found.*$/, "bir paket bulunamadı"],
  [/^failed to download package.*$/, "bir paket indirilemedi, bağlantı kopuk olabilir"],
  [/^dictionary does not contain key "?(.+?)"?$/, "verilerde olmayan bir ad isteniyor: `$1`"],
];

/** `message` in the panel's language; none if that is not known. */
export function inWords(message: string): string | undefined {
  if (get().lang === "en") return message;
  const known = SAID.find(([said]) => said.test(message));
  return known && message.replace(...known);
}
