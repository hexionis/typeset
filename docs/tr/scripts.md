[English](../scripts.md) · **Türkçe**

# Betikler

Kopyalama düğmesi, grafik, harita: okurun tarayıcısında kod isteyen şeyler. `assets/` içinde TypeScript yazarsın; Typeset denetler, birleştirir, küçültür. Node.js gerekmez.

**Bu sayfada:** [İlk betik](#i̇lk-betik) · [Yalnızca bir sayfada](#yalnızca-bir-sayfada) · [Veri dosyaları](#veri-dosyaları) · [Dosyalar ve içe aktarma](#dosyalar-ve-içe-aktarma) · [Tür hataları](#tür-hataları) · [`tsconfig.json`](#tsconfigjson) · [`import.meta.env`](#importmetaenv) · [npm paketleri](#npm-paketleri) · [Bilmende yarar var](#bilmende-yarar-var)

> İnsanların *kullandığı* bir parça için, örneğin sınav ya da hesap makinesi, önce [etkileşimli parçalara](islands.md) bak.

## İlk betik

```ts
// assets/js/main.ts
const year = new Date().getFullYear();
document.querySelector("footer")?.append(` · ${year}`);
```

```jinja
{# templates/base.html, <head> içinde #}
{{ script('js/main.ts') }}
```

`typeset dev` sayfayı yeniler, yıl oradadır.

Her zaman `.ts` dosyasının adını yazarsın. Yayımlanan `/assets/js/main.4f1c2a9b7d.js`'dir; kaç kez istersen iste, bir kez yüklenir. Yalnızca adresi mi lazım? `{{ asset('js/main.ts') }}`. Aynı dosya sitede ve temada varsa siteninki kullanılır.

Daha büyük bir örnek: [`examples/showcase/`](../../examples/showcase/)'de her kod kutusunda bir kopyalama düğmesi ve Typst'ten beslenen bir grafik var.

## Yalnızca bir sayfada

Grafik kendi sayfasına aittir, sayıları da öyle. Doğrudan Typst'ten ver:

```typst
#import "@typeset/web:0.1.0": script, data

#data("grafik", (baslik: "Satışlar", degerler: (3, 1, 4)))
#script("js/grafik.ts")

#html.elem("div", attrs: (id: "grafik"))[#table(columns: 2, [Ocak], [3])]
```

```ts
// assets/js/grafik.ts
import { data } from "typeset";

const grafik = data<{ baslik: string; degerler: number[] }>("grafik");
```

Tablo, tarayıcısı betik çalıştırmayan herkes için ve PDF'te kalır.

- **`script`** sayfanın herhangi bir yerinde olabilir. Frontmatter'daki `scripts: "js/grafik.ts"` da aynı işi görür.
- **`data`** metin, sayı, doğru ve yanlış, `none`, liste ve sözlük alır. Biçimli metin düzleşir, tarihler `"2026-12-01"` olur. Bir ad (harf, rakam, `-`, `_`) sayfada bir kez kullanılır.
- Olmayan bir betik ya da iki kez kullanılan bir ad derlemeyi durdurur. Sayfada olmayan bir ad için `data("…")` tarayıcıda hatadır. Worker içinde çalışmaz.
- Beslemelerde betik yoktur.

**Bütün sayfalar, türleriyle.** Betiğe bir koleksiyon ver; TypeScript alanlarını [şemadan](data.md#koleksiyon-şeması) bilir:

```typst
#data("yazilar", collection("yazilar"))
```

```ts
import { data, type CollectionPage } from "typeset";

const yazilar = data<CollectionPage<"yazilar">[]>("yazilar");
console.log(yazilar[0]?.title, yazilar[0]?.frontmatter.duzey);
```

Şema yoksa alanlar `unknown` olur. Koleksiyon dışındaki sayfalar için `PageData` var.

**Temanın ayarları** da orada: `import { theme } from "typeset"`, sonra `theme.options.sidebar`. Tema yoksa `theme` `null`'dur.

## Veri dosyaları

```ts
import ekip from "typeset/data/ekip"; // data/ekip.toml

const adlar = ekip.uyeler.map((uye) => uye.ad);
```

TypeScript dosyada ne olduğunu bilir; `uye.da` daha derlerken yakalanır. Alt klasörler: `typeset/data/org/birimler`. Tarihler metindir, `"2024-03-01"`.

Dosyanın tamamı okura gider. Sayfaya büyük bir dosyanın üç satırı yetiyorsa onları Typst'te seç ve [`data`](#yalnızca-bir-sayfada) ile ver.

## Dosyalar ve içe aktarma

| Yaz | Ne olur |
|---|---|
| `_yardimci.ts` | bir parça; tek başına yayımlanmaz |
| `import { x } from "./_yardimci"` | `.ts` ile ya da onsuz |
| `await import("./_agir.ts")` | yalnızca çalışınca yüklenir |
| `import ayarlar from "./_ayarlar.json"` | içine konur, türleriyle |
| `new Worker(new URL("./_worker.ts", import.meta.url), { type: "module" })` | ayrı derlenen bir worker |
| `new URL("../wasm/_add.wasm", import.meta.url)` | adres; `WebAssembly.instantiateStreaming(fetch(url))` için |
| `app.tsx` | JSX; nasıl olacağını `tsconfig.json`'daki `jsx` ve `jsxImportSource` belirler |

Birkaç betiğin ortak kısmı ayrılır ve bir kez yüklenir. Düz `.js` dosyaları öteki dosyalar gibi kopyalanır; denetlenmez, birleştirilmez.

## Tür hataları

```text
assets/js/main.ts:2:24: Argument of type 'number' is not assignable to parameter of type 'string'. (TS2345)
```

`typeset build` ve `typeset check`'i durdururlar. `typeset dev`'de uyarıdırlar, denemeye devam edebilesin diye. Bunu [`[scripts] typecheck`](configuration.md#scripts) değiştirir. Bozuk sözdizimi ve eksik içe aktarmalar derlemeyi her zaman durdurur.

## `tsconfig.json`

`typeset create` ile kurulan sitelerde vardır; düzenleyicin Typeset'in gördüğünü görür. Sende yoksa:

```jsonc
{
  "compilerOptions": {
    "target": "es2022",
    "lib": ["es2023", "dom", "dom.iterable"],
    "module": "esnext",
    "moduleResolution": "bundler",
    "resolveJsonModule": true,
    "rewriteRelativeImportExtensions": true,
    "noEmit": true,
    "strict": true,
    "skipLibCheck": true,
    "forceConsistentCasingInFileNames": true,
    "types": []
  },
  "include": ["assets", "themes/*/assets", ".typeset/scripts/env.d.ts"]
}
```

- Dosya yoksa Typeset `strict`, `es2022` ve tarayıcı kitaplıklarını kullanır.
- Kısa adlar çalışır: `"paths": { "@/*": ["./assets/js/*"] }`.
- Çıktının yeriyle ilgili ayarlar (`noEmit`, `outDir`, `module` ve benzerleri) düzenleyicin içindir, Typeset onlara bakmaz. `"jsx": "preserve"` olmaz.
- `.typeset/scripts/env.d.ts` her derlemede yazılır. Düzenleyicine veri dosyalarını, tema ayarlarını ve `import.meta.env`'i öğretir.

## `import.meta.env`

```ts
if (import.meta.env.DEV) {
  console.log("typeset dev çalışıyor");
}
const apiUrl = import.meta.env.API_URL;
```

| Ad | |
|---|---|
| `TYPESET_ENV` | [profil](configuration.md#profiller-envad) |
| `DEV` | `development` profilinde `true` |
| `BASE_URL` | `/` ya da sitenin bulunduğu klasör |
| kendininkiler | [`[scripts] env`](configuration.md#scripts)'den |

Değerler derlenirken yerine konur, hiç çalışmayacak kod çıkarılır. Geliştirirken başka bir değer için:

```toml
[env.development.scripts.env]
API_URL = "http://localhost:8080"
```

## npm paketleri

```sh
typeset add canvas-confetti
typeset add -D @types/canvas-confetti
```

```ts
import confetti from "canvas-confetti";
```

Typeset onları kendi indirir, `package.json` ile `package-lock.json`'u düzende tutar. npm, pnpm, yarn ya da bun'ın kurduğu `node_modules/` da çalışır. Yayımladığın her şeyin lisansı `/assets/scripts-licenses.txt`'te toplanır. [Komutlar](commands.md#paketler)

## Bilmende yarar var

- **TypeScript derleyicisi** Microsoft'un kendisininkidir. Bir sitede ilk betik olduğunda bir kez indirilir, yaklaşık 28 MB. `--offline` ile önceden orada olmalıdır; Docker imajında vardır.
- **Hata aramak:** `typeset dev`'de tarayıcının araçları `.ts` satırlarını gösterir. Yayımlanan sitelerde bu haritalar yoktur.
- **Sıkı sunucular:** betiklerin sıkı bir Content-Security-Policy ile çalışır. `raw-html` ya da `html.elem` ile sayfaya kendin yazdığın `<script>`'i [hazır sunucu](deploy.md) engeller. `[scripts] integrity = true` özet ekler.
- **Hız:** betikler yalnızca değişince yeniden derlenir. Aynı girdi her bilgisayarda tıpatıp aynı dosyaları verir.
- **Boyut:** `typeset build --report` [her sayfanın ne yüklediğini](commands.md#betik-raporu) gösterir.

---

[← Tema yazmak](theme-authoring.md) · [Kılavuz](README.md) · sonraki: [Etkileşimli parçalar →](islands.md)
