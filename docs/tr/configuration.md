[English](../configuration.md) · **Türkçe**

# Yapılandırma

Siten hakkındaki her şey tek bir dosyada, sitenin klasöründeki `site.toml`'dadır. [TOML](https://toml.io) ile yazılır: ad, eşittir, değer. Bir şeyi yanlış yazarsan Typeset tahmin etmez, söyler.

Çalışan bir site için üç satır yeter:

```toml
schema_version = 1
title = "Sitem"
base_url = "https://ornek.com"
```

Öteki ayarların hepsinin makul bir varsayılanı var. Başka türlüsünü isteyince ekle.

**Bu sayfada:** [Site](#site) · [`[theme]`](#theme) · [`[menu]`](#menu) · [`[lang]`](#dillere-özel-ayarlar-langkod) · [`[taxonomies]`](#taxonomies) · [`[build]`](#build) · [`[images]`](#images) · [`[feeds]`](#feeds) · [`[seo]`](#seo) · [`[scripts]`](#scripts) · [`[hooks]`](#hooks) · [`[extra]`](#extra) · [Profiller](#profiller-envad) · [Ortam değişkenleri](#ortam-değişkenleri) · [`_collection.toml`](#koleksiyon-ayarları-_collectiontoml)

<details>
<summary>Kopyalayabileceğin tam bir örnek</summary>

```toml
schema_version = 1
title = "Sitem"
author = "Ayşe Yılmaz"
base_url = "https://ornek.com"
default_lang = "tr"
languages = ["tr", "en"]
theme = "default"

[menu]
main = [
  { title = "Yazılar", url = "/yazilar/" },
  { title = "Hakkında", url = "/hakkinda/" },
]

[taxonomies]
tags = { feed = true, paginate = 20 }
categories = {}
series = {}

[build]
pdf = true
og_images = true

[images]
widths = [480, 800, 1200, 1600, 2000]
quality = 70

[feeds]
formats = ["atom", "rss"]
limit = 20

[seo]
image = "/images/kart.png"
twitter = "@kullanici"

[scripts]
env = { API_URL = "https://api.ornek.com" }

[extra]
github = "https://github.com/kullanici"

[env.development]
build = { drafts = true, future = true }
```

</details>

## Site

| Ayar | | |
|---|---|---|
| `schema_version` | zorunlu | `1`. Bu dosyanın biçiminin hangi sürümünü kullandığını söyler |
| `title` | zorunlu | sitenin adı |
| `base_url` | zorunlu | sitenin internetteki yeri: `https://ornek.com` ya da bir klasörde, `https://ornek.com/blog/` |
| `author` | | kimseyi yazmayan sayfalar için. Yazar gerekip de yoksa `title` kullanılır |
| `default_lang` | `"en"` | ana dil: `tr`, `en`, `en-US` |
| `languages` | | ana dil dahil bütün diller. [Birden çok dil](content.md#birden-çok-dil) |
| `theme` | | `themes/` içindeki bir klasörün adı ya da aşağıdaki gibi bir tablo |

## `[theme]`

Temanın kendi ayarlarını yazmak için onu tablo yap:

```toml
[theme]
name = "default"

[theme.options]
accent = "#0F766E"
list = "cards"
```

Yazmadıkların temadaki gibi kalır. Bir temanın neler sunduğunu `typeset theme info` sıralar. Yalnızca bir [profilde](#profiller-envad) geçerli olacak değer için `[env.development.theme.options]` kullan.

## `[menu]`

```toml
[menu]
main = [
  { title = "Yazılar", url = "/yazilar/" },
  { title = "Kılavuz", url = "/kilavuz/", children = [
    { title = "Kurulum", url = "/kilavuz/kurulum/" },
  ] },
  { title = "Kaynak", url = "https://ornek.org/kod", weight = 100 },
]
```

| Ayar | |
|---|---|
| `title` | ne yazdığı |
| `url` | nereye gittiği: sitede `/` ile başlayan bir yol ya da tam adres |
| `weight` | yeri, küçük olan önce; yazmazsan `0`. Eşitler yazdığın sırada kalır |
| `children` | altındaki maddeler, aynı biçimde |

Hazır temaların ikisi de `main` adlı menüyü gösterir. Ötekilere `footer` gibi istediğin adı ver ve şablonlarında göster. Bir sayfa [kendini menüye de koyabilir](content.md#sayfayı-menüye-koymak).

## Dillere özel ayarlar: `[lang.<kod>]`

```toml
[lang.en]
title = "My site"
menu.main = [{ title = "Posts", url = "/en/posts/" }]
```

Buradaki bir menü, o dil için `[menu]`'deki aynı adlı menünün yerine geçer; ötekiler ortaktır. Dilin `languages`'ta olması gerekir.

## `[taxonomies]`

Grupların. Bu bölüm yoksa `tags` ve `categories` vardır. **Varsa yalnızca yazdıkların vardır;** o ikisi kalsın istiyorsan onları da yaz.

```toml
[taxonomies]
tags = { feed = true, paginate = 20, title = "Etiketler" }
series = { title = { tr = "Seriler", en = "Series" } }
```

Ad, sayfaların kullandığı alanın da adıdır: `series: "Rust öğrenmek"`. Hepsini sıralayan `/series/` ve her biri için `/series/rust-ogrenmek/` çıkar.

| Ayar | |
|---|---|
| `feed` | `true` her terime besleme verir: `/tags/typst/atom.xml` |
| `paginate` | bir sayfadaki yazı sayısı |
| `title` | insanların gördüğü ad; bütün diller için bir tane ya da her dile bir tane |
| `renamed` | `{ eski = "yeni" }`: `/tags/eski/`, `/tags/yeni/` adresine götürür. [Panel](admin.md) bir etiketin adını değiştirince bunu yazar. Eski terimin hâlâ sayfası varsa ya da yeninin yoksa bir şey yapmaz |

## `[build]`

| Ayar | Varsayılan | |
|---|---|---|
| `pdf` | `false` | her sayfanın [PDF'i](templates.md#pdf-sürümleri-pdftyp). Bir sayfa `pdf: true` ya da `false` ile kendi kararını verebilir |
| `og_images` | `false` | `image`'i olmayan sayfalara [paylaşım görseli](templates.md#paylaşım-görselleri-ogtyp) çizer |
| `search` | `true` | sitenin kendi [araması](templates.md#arama) |
| `math` | `"mathml"` | formüller metin olarak; `"svg"` ile çizim olarak. [Matematik](content.md#matematik) |
| `drafts` | `false` | taslakları yayımla |
| `future` | `false` | ileri tarihli sayfaları yayımla |
| `related` | `{ limit = 3 }` | kaç [ilgili sayfa](collections.md#sayfalar-birbirini-nasıl-tanır), hiç istemezsen `0`; `by` sayılacak grupları yazar (`series` dışında hepsi) |
| `reading_speed` | `200` | dakikada sözcük; her dile ayrı da olur: `{ tr = 180, en = 230 }` |
| `minify` | `true` | HTML ve CSS'i küçültür |
| `sitemap` | `true` | `sitemap.xml` yazar |
| `robots` | `true` | `robots.txt` yazar; `static/` içinde seninki varsa ya da site bir klasördeyse yazmaz |
| `not_found` | `true` | kendi 404 sayfası olmayan dillere bir tane yapar |

## `[images]`

| Ayar | Varsayılan | |
|---|---|---|
| `widths` | `[480, 800, 1200, 1600, 2000]` | kopyaların piksel genişliği, 16 ile 8192 arası. Görsel asla büyütülmez |
| `avif` | `true` | çok daha küçük olan AVIF'ini de yapar |
| `quality` | `70` | AVIF'in kalitesi, 1 ile 100 arası |

Kopyalar `.typeset/cache/images/` içinde saklanır; yalnızca yeni görseller zaman alır.

## `[feeds]`

`feed = true` yazan [koleksiyonlar](collections.md) ve gruplar için.

| Ayar | Varsayılan | |
|---|---|---|
| `formats` | `["atom", "rss", "json"]` | `atom.xml`, `rss.xml`, `feed.json` çıkar |
| `limit` | `20` | en yeni kaç tane |

## `[seo]`

Siteye verilen bir bağlantının sohbette ya da sosyal medyada nasıl göründüğü.

| Ayar | |
|---|---|
| `image` | görseli olmayan sayfalar için; en iyisi 1200×630 piksel. `/` ile başlayan bir yol (`static/images/kart.png` → `/images/kart.png`) ya da tam adres. `og_images` açıksa yalnızca listeler, etiketler ve 404 sayfaları kullanır |
| `twitter` | sitenin X adı, `@kullanici` |

Başlıklar, özetler, yazarlar, tarihler ve etiketler kendiliğinden eklenir.

## `[scripts]`

`assets/` içindeki [betikler](scripts.md) için.

| Ayar | Varsayılan | |
|---|---|---|
| `minify` | `[build]`'deki gibi | betikleri küçültür |
| `typecheck` | `"auto"` | tür hatası seni ne zaman durdurur: `"auto"` `build` ve `check`'te durdurur, `dev`'de durdurmaz; `"always"` her yerde, `"off"` hiçbir zaman |
| `env` | `{}` | betiklerin `import.meta.env.AD` diye okuduğu değerler: metin, sayı, doğru ya da yanlış |
| `budget_kb` | yok | bir sayfa sıkıştırılmış olarak bundan fazla betik yüklerse uyarır. `--strict` ile derlemeyi durdurur. [Betik raporu](commands.md#betik-raporu) |
| `integrity` | `false` | tarayıcının denetlediği bir özet ekler (`integrity="sha384-…"`) |

`TYPESET_ENV`, `DEV` ve `BASE_URL` her zaman vardır, bu adları kullanamazsın. `env`'deki her şey yayımlanan betiklere girer: **buraya gizli bir şey yazma.** Derleyici ayarlarının yeri `tsconfig.json`'dur; düzenleyicin de onları orada bulur.

## `[hooks]`

Derlemeden önce ve sonra çalışan kendi programların. Neler yapabilecekleri [Typeset'i genişletmek](extending.md)'te.

```toml
[hooks]
pre_build = ["hooks/fetch-data.sh"]
post_build = ["hooks/stats.ts"]
```

| Ayar | Varsayılan | |
|---|---|---|
| `pre_build` | `[]` | hiçbir sayfa okunmadan, bu sırayla çalışır |
| `post_build` | `[]` | hatasız bir derlemeden sonra, `dist/` yazılmadan çalışır |
| `timeout` | `60` | birinin en çok kaç saniye sürebileceği; aşarsa durdurulur ve derleme başarısız olur |
| `runtime` | `"auto"` | `.ts` ve `.js`'yi ne çalıştırır: Node.js, Bun ve Deno'dan ilk bulunan, ya da `"node"`, `"bun"`, `"deno"` |

Bir satır ya bir programdır (`"hooks/build.sh"`) ya da değişkenleriyle bir program (`["node", "hooks/stats.mjs"]`). İçinde `/` varsa sitede, yoksa yolda aranır. Betik çalıştırılabilir olmalı: `chmod +x`.

## `[extra]`

Sana ait ne varsa. Şablonlar `{{ site.extra.github }}`, sayfalar `site.extra.github` diye okur.

## Profiller: `[env.<ad>]`

Aynı site, başka koşullarda. Profil yalnızca yazdığını değiştirir:

```toml
[env.development]
build = { drafts = true, future = true }

[env.deneme]
base_url = "https://deneme.ornek.com"
```

`typeset dev` `development`, `typeset build` `production` kullanır; ikisini de yazman gerekmez. Başkası için `typeset build --env deneme` ya da `TYPESET_ENV=deneme`. Olmayan bir profil hatadır; kullanılmayan bir profildeki yanlışlar da bulunur. `dev`'de `base_url` hep yerel adrestir.

## Ortam değişkenleri

Herhangi bir ayar; başına `TYPESET_`, düzeylerin arasına `__` gelir:

```sh
TYPESET_BASE_URL=https://deneme.ornek.com typeset build
TYPESET_BUILD__MINIFY=false typeset build
```

Değerler TOML gibi okunur (`true`, `3`, `["a", "b"]`), olmazsa metindir.

**Hangisi kazanır?** Önce komut satırındaki seçenek, sonra ortam değişkeni, sonra profil, sonra `site.toml`, en son varsayılan. Hata mesajı hangisinden geldiğini söyler.

## Koleksiyon ayarları: `_collection.toml`

Bir sayfa klasöründe durur. [Koleksiyonlar](collections.md) anlatır.

| Ayar | Varsayılan | |
|---|---|---|
| `title` | klasörün adı | liste sayfasının başlığı |
| `sort_by` | `"date"` | ya da `"weight"`, `"title"` |
| `order` | tarihte yeni olan önce, ötekilerde `"asc"` | ya da `"desc"` |
| `paginate` | tek uzun sayfa | bir liste sayfasındaki yazı |
| `feed` | `false` | koleksiyonun beslemeleri |
| `template` | `collection.html` | liste sayfasının şablonu |
| `[schema]` | | [sayfaların alanlarına kurallar](data.md#koleksiyon-şeması) |

Kardeşi `_from_data.toml` [veriden sayfa yapar](data.md#veriden-sayfa).

---

[← `@typeset/web`](web-package.md) · [Kılavuz](README.md) · sonraki: [Temalar →](themes.md)
