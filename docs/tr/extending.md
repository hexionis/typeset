[English](../extending.md) · **Türkçe**

# Typeset'i genişletmek

Typeset'in eklentisi yoktur, bilerek. Yapabildiği her şey içindedir, birlikte denenmiştir ve siteni yıllar sonra da aynı şekilde derler.

Yine de bir gün siten Typeset'in hiç duymadığı bir şey isteyecek. Bunun için **kancalar** var: derlemeden önce ya da sonra çalışan kendi programların.

**Bu sayfada:** [Bana gerekli mi?](#bana-gerekli-mi) · [İlk kanca](#i̇lk-kanca) · [Kanca neyi görür?](#kanca-neyi-görür) · [TypeScript ile](#typescript-ile) · [Fikirler](#fikirler) · [Görgü kuralları](#görgü-kuralları) · [Kesin kurallar](#kesin-kurallar)

## Bana gerekli mi?

Çoğu zaman daha kısa bir yol vardır.

| İstediğin | Kullan |
|---|---|
| sayfaların görünüşünü ya da yapısını değiştirmek | [şablonlar ve CSS](templates.md) |
| temanın bir parçasını değiştirmek | [şablonunun tek bloğu](templates.md#bir-parçasını-değiştirmek) |
| `<head>`'e bir şey eklemek | [sarılmış bir `head.html`](templates.md#bir-parçasını-değiştirmek) |
| veriden çizmek ya da hesaplamak | [`data-file`](data.md) ile Typst'in kendisi |
| okurun tarayıcısında bir şey yapmak | [betikler](scripts.md), [etkileşimli parçalar](islands.md) |
| **derlemeden önce dosya getirmek ya da üretmek** | `pre_build` kancası |
| **biten siteyi denetlemek ya da ondan bir şey üretmek** | `post_build` kancası |

## İlk kanca

Sitenin hangi commit'ten derlendiğini yayımla:

```sh
#!/bin/sh
# hooks/version.sh
set -e
git rev-parse HEAD > "$TYPESET_OUT/version.txt"
```

```sh
chmod +x hooks/version.sh
```

```toml
# site.toml
[hooks]
post_build = ["hooks/version.sh"]
```

Sonraki `typeset build`'den sonra `dist/version.txt` oradadır. Kancanın `TYPESET_OUT`'a yazdığı her şey sitenin parçası olur.

Kanca başarısız olursa hiçbir şey yayımlanmaz; hata mesajı stderr'e yazdığı son 20 satırı gösterir. Yani `set -e` ve anlaşılır bir mesaj işe yarar.

## Kanca neyi görür?

- **`pre_build`** Typeset siteyi okumadan önce çalışır. İçine dosya yazabilir: `content/`'e bir sayfa, `data/`'ya bir tablo.
- **`post_build`** site hatasız bitince, ama `dist/`'e yazılmadan önce çalışır. Siteyi `TYPESET_DIST`'te bulur.

Kanca ayrı bir programdır. Sitenin klasöründe, senin yetkilerinle çalışır ve Typeset'le yalnızca dosyalar ve [`TYPESET_*` değişkenleri](reference/surface.md#kancalar) üzerinden konuşur. O Typeset'in içini göremez, Typeset de onunkini.

**Kanca, bilgisayarında çalışan bir programdır.** Güvenmediğini ekleme.

Arada bir kabuk yoktur; `"a.sh | b.sh"` çalışmaz. Onu bir betiğe yaz.

## TypeScript ile

Kabuğu sevmiyor musun? Typeset `.ts` kancalarını derler, denetler ve Node.js, Bun ya da Deno'dan hangisi varsa onunla çalıştırır. (Docker imajında Node.js var.)

```ts
// hooks/stats.ts
import { distFiles, readDist, write } from "typeset/hooks";

const pages = distFiles().filter((file) => file.endsWith(".html"));
let words = 0;
for (const page of pages) {
  words += readDist(page).replace(/<[^>]*>/g, " ").split(/\s+/).filter(Boolean).length;
}
write("stats.json", { pages: pages.length, words });
```

```toml
[hooks]
post_build = ["hooks/stats.ts"]
```

| `typeset/hooks`'tan | |
|---|---|
| `write(path, data)` | siteye bir dosya ekler. Metin ve baytlar olduğu gibi, gerisi JSON olarak |
| `distFiles()` | biten sitenin bütün dosyaları |
| `readDist(path)` | onlardan biri, metin olarak |
| `changed()` | `typeset dev`'de değişen dosyalar; tam derlemede `null` |
| `root`, `outDir`, `distDir`, `baseUrl`, `env`, `dev` | kullanıma hazır `TYPESET_*` değişkenleri |

`distFiles` ve `readDist` `post_build` içindir.

- Kendi dosyalarını (`./lib.ts`), `typeset add` ile eklediğin paketleri ve çalıştıran programın getirdiklerini (`node:fs`) içe aktarabilirsin.
- `node:fs` ve benzerlerinin türleri için: `typeset add -D @types/node` ya da `@types/bun`.
- Tür hatası derlemeyi durdurur, `dev`'de uyarıdır; [betiklerdeki](configuration.md#scripts) gibi.
- `.js`, `.mjs` ve `.cjs` kancaları olduğu gibi çalışır.

<details>
<summary>Düzenleyicin <code>typeset/hooks</code>'u tanısın diye</summary>

```jsonc
// hooks/tsconfig.json
{
  "compilerOptions": {
    "target": "es2022",
    "lib": ["es2023"],
    "module": "esnext",
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "noEmit": true,
    "strict": true,
    "types": ["node"]
  },
  "include": [".", "../.typeset/cache/hooks/typeset-hooks.d.ts"]
}
```

</details>

Aynı kanca iş başında: [`examples/showcase/hooks/stats.ts`](../../examples/showcase/hooks/stats.ts).

## Fikirler

**Her derlemeden önce veri getir.**

```sh
#!/bin/sh
# hooks/fetch-data.sh, pre_build'de
set -e
mkdir -p data
curl -fsS --max-time 20 https://api.ornek.com/projeler.json > data/projeler.json
```

Bundan sonrası sıradan bir [veri dosyasıdır](data.md). Yanıt bozuksa yarım bir site yayımlanmaz, derleme durur. Dosyayı `.gitignore`'a ekle.

**Örnek metin kalmış sayfayı yayımlama.**

```sh
#!/bin/sh
# hooks/no-lorem.sh, post_build'de
if grep -rl "Lorem ipsum" "$TYPESET_DIST" --include='*.html' >&2; then
  echo "bu sayfalarda örnek metin kalmış" >&2
  exit 1
fi
```

**Yazarken yavaş olanı dışarıda bırak.**

```toml
[hooks]
pre_build = ["hooks/fetch-data.sh"]

[env.development.hooks]
pre_build = []
```

## Görgü kuralları

- **Aynı girdi, aynı çıktı.** Derlemelerin böylece tekrarlanabilir kalır. Saat gerekiyorsa ve tanımlıysa `SOURCE_DATE_EPOCH`'u kullan.
- **`TYPESET_OUT`'a yaz, asla `dist/`'e değil.** Typeset `dist/`'i sonradan yazar.
- **Çabuk ol.** 60 saniye sonra durdurulursun; bunu [`timeout`](configuration.md#hooks) değiştirir.
- **`typeset dev`'i düşün.** Kancalar her değişiklikte çalışır. Seni ilgilendirip ilgilendirmediğini `changed()` söyler.
- **Neyin ters gittiğini söyle,** stderr'e.

## Kesin kurallar

- Kancalar yazdığın sırayla, birer birer çalışır. Başarısız olan ya da çok süren ilki derlemeyi bitirir; ötekiler çalışmaz, hiçbir şey yazılmaz.
- Eklediğin `.html` dosyaları sayfa sayılır: bağlantıları denetlenir. Küçültülmezler.
- Typeset'in ya da önceki bir kancanın yaptığı dosyanın yerine geçemezsin. Bu hatadır.
- Kancanın arkada bıraktığı programlar, o bitince durdurulur.
- Kancanın çalışırken yazdıkları `dev`'de yeni bir derleme başlatmaz.
- `--no-hooks` hepsini dışarıda bırakır. `typeset doctor` ve `typeset vendor` onları hiç çalıştırmaz.

Ayarlar: [`[hooks]`](configuration.md#hooks). Değişkenler: [Açık yüzey](reference/surface.md#kancalar).

---

[← Etkileşimli parçalar](islands.md) · [Kılavuz](README.md) · sonraki: [Yayına almak →](deploy.md)
