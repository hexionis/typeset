[English](../theme-authoring.md) · **Türkçe**

# Tema yazmak

Tema, başkasının içini okumadan kullanabileceği bir şablon ve stil klasörüdür. Bu sayfa seni boş klasörden yayımlanmış temaya götürür.

**Bu sayfada:** [Başla](#başla) · [İçinde ne var?](#i̇çinde-ne-var) · [`theme.toml`](#themetoml) · [Ayarlar](#temanın-ayarları) · [Başka temanın üstüne kurmak](#başka-temanın-üstüne-kurmak) · [Sayfalara yardımcılar](#sayfalara-yardımcılar) · [npm paketleri](#npm-paketleri) · [Denetlemek](#yayımlamadan-önce-denetlemek) · [Yayımlamak](#yayımlamak)

## Başla

Bir sitedeyken:

```sh
typeset theme new temam
```

`themes/temam/` artık çalışan küçük bir temadır: iki ayar, Typeset'inkilerin üstüne kurulu iki şablon, biraz CSS, İngilizce ve Türkçe sözcükler, bir README. `theme = "temam"` yaz ve `typeset dev` çalıştır.

İçindeki her şey izlenir. CSS'i değiştirirsen sayfa yalnızca kıyafet değiştirir; şablonu değiştirirsen yenilenir; `theme.toml`'u bozarsan mesaj sayfada çıkar. Bağlanmış klasör de olur (`ln -s ~/temam themes/temam`); böylece tema kendi deposunda yaşarken onu gerçek bir sitede denersin.

## İçinde ne var?

```text
themes/temam/
├── theme.toml      ad, sürüm, ayarlar
├── templates/      HTML, bir de og.typ ve pdf.typ
├── assets/         CSS, TypeScript, yazı tipleri, görseller
├── i18n/           sözcükler: en.toml, tr.toml, …
├── static/         olduğu gibi kopyalanan dosyalar
├── data/           veri dosyaları ve şemaları
└── typst/lib.typ   sayfaların içe aktarabileceği yardımcılar
```

Hiçbiri zorunlu değil. Temada olmayan Typeset'ten gelir. Her dosya için sıra şudur: **site, tema, üstüne kurulduğu tema, Typeset.** Sözcükler tek tek aranır; bir tema yalnızca birini değiştirebilir.

Şablonların nasıl çalıştığı: [Şablonlar ve stil](templates.md).

## `theme.toml`

```toml
schema_version = 1
name = "docs-theme"
version = "1.2.0"
typeset = ">=1.0, <2.0"
description = "Kenar sütunlu bir belge teması"
license = "MIT"
authors = ["Alice Smith"]
homepage = "https://github.com/alice/docs-theme"
languages = ["en", "tr"]
```

| Anahtar | | |
|---|---|---|
| `schema_version` | zorunlu | `1` |
| `name` | zorunlu | harf, rakam, `_` ve `-`; klasörle aynı |
| `version` | zorunlu | `1.2.0` |
| `typeset` | | çalıştığı sürümler. Dışında kalanlar uyarı alır |
| `description`, `license`, `authors`, `homepage` | | tema hakkında |
| `extends` | | [üstüne kurulduğu tema](#başka-temanın-üstüne-kurmak) |
| `languages` | | `i18n/`'in karşıladığı diller |
| `[npm]` | | [betiklerine gereken paketler](#npm-paketleri) |
| `[options]` | | [ayarları](#temanın-ayarları) |

`theme.toml`'u olmayan bir klasör de tema olarak çalışır; paylaşmak istemediğin sürece.

## Temanın ayarları

İnsanların dosyalarına dokunmadan değiştirebilecekleri.

```toml
[options.accent]
type = "color"
default = "#6B3FE7"
label = { en = "Accent colour", tr = "Vurgu rengi" }
css = "--accent"

[options.sidebar]
type = "enum"
values = ["left", "right", "none"]
default = "left"

[options.columns]
type = "int"
min = 1
max = 4
default = 2

[options.socials]
type = "list"
items = "url"
default = []
```

Türü her şeyi anlatıyorsa: doğrudan `[options]` altına `subtitle = "string"`.

Türler [şemalardakilerdir](data.md#değer-türleri): `string`, `int`, `float`, `bool`, `color`, `url`, `date`, `datetime`, `enum`, `image`, `markup`, `list`, `object`. Yalnızca `page` ve `ref` yoktur, çünkü tema sitenin sayfalarını bilmez.

| Anahtar | |
|---|---|
| `default` | site bir şey yazmazsa kullanılır |
| `required` | site bir şey yazmak zorundadır; o zaman `default` olmaz |
| `label`, `description` | insanlar için; tek metin ya da her dile bir tane. Panel bunları gösterir |
| `css` | değeri CSS değişkeni yapar |
| `renamed_from` | eski adı. Eski siteler uyarıyla çalışmaya devam eder, `theme upgrade` onlar için değiştirir |
| `deprecated` | hâlâ kullananlara bir mesaj |

### Okumak

Her ayarın her zaman bir değeri vardır: sitenin yazdığı, varsayılan ya da hiç (`none`, `null`).

| Nerede | Yaz |
|---|---|
| şablonda | `{{ theme.options.accent }}` |
| CSS'te | `css = "--accent"` ile `var(--accent)` |
| sayfada | [`@typeset/web`](web-package.md)'den `site.theme.options.accent` |
| betikte | `import { theme } from "typeset"`, sonra `theme.options.accent`; türüyle birlikte |

CSS değişkenleri kendiliğinden yüklenen küçük bir dosyadadır ve CSS'indeki `:root`'u yener. Yani orada bir yedek tutabilirsin:

```css
:root { --accent: #6B3FE7; }
a { color: var(--accent); }
```

Renkler ve sayılar olduğu gibi, `true` ile `false` `1` ve `0` olarak, metinler tırnak içinde gelir.

## Başka temanın üstüne kurmak

```toml
# themes/docs/theme.toml
schema_version = 1
name = "docs"
version = "0.1.0"
extends = "base"
```

Artık yalnızca farklı olanı yaz. Öteki tema da `themes/` içinde olmalı; en çok üç basamak olabilir.

Bütün ayarlarını devralırsın. Yenilerini ekleyebilir, eskilerin `default`, `label` ve `css`'ini değiştirebilirsin, türünü değiştiremezsin.

Bir şablon, yerine geçtiğinin üstüne kurulabilir:

```jinja
{# themes/docs/templates/page.html #}
{% extends "@theme:base/page.html" %}
{% block main %}<nav class="sidebar">…</nav>{{ super() }}{% endblock %}
```

Temalar adıyla `@theme:base/…` yazar. Siteler, hangi temayı kullanırsa kullansın, `@theme/…` yazar.

Çalışan bir örnek: [`examples/showcase/themes/guide/`](../../examples/showcase/themes/guide/), `default`'un üstüne kurulu.

## Sayfalara yardımcılar

```typst
// themes/docs/typst/lib.typ
#let note(body) = block(fill: luma(240), inset: 8pt, body)
```

```typst
// sitenin herhangi bir sayfası
#import "@typeset/theme:0.1.0": note
#note[Bilmeye değer.]
```

Bu, kullanılan temanın `lib.typ`'sidir; yoksa altındaki, dosyası olan en yakın temanınki. Belirli bir tanesi için: `@typeset/theme-base:0.1.0`.

## npm paketleri

```toml
[npm]
preact = "^10.24"
```

Betiklerinin içe aktardıklarını yaz. Paketler *sitenindir*, onun `package.json`'unda durur; `typeset theme add` eklemeyi önerir.

## Yayımlamadan önce denetlemek

```sh
typeset theme check          # temanın klasöründe
typeset theme check temam    # bir sitede
```

Temanla, her dilinde, zorlu bir örnek site derler: başlıklar, listeler, kod, formüller, tablolar, görseller, dipnotlar, etiketler, arama, PDF, paylaşım görselleri. Sonra şunları arar:

- `theme.toml`'daki yanlışlar ve şablonlarının kullandığı ama orada yazmayan ayarlar,
- bir dilde eksik sözcükler,
- Typeset'in iç değişkenlerini (`__…`) kullanan şablonlar,
- bozuk HTML, kırık bağlantılar ve erişilebilirlik sorunları.

Tek bir uyarı başarısız sayılmasına yeter. Bilerek böyle: temanı kuran kişi onu düzeltemez.

## Yayımlamak

Başvuracağın bir mağaza yok. En üstünde `theme.toml` olan bir git deposu, yayımlanmış bir temadır.

1. `typeset theme check` bir şey bulmuyor.
2. `version`'ı yükselt.
3. `typeset theme info` çıktısını README'ye yapıştır: ayarlarının tablosu.
4. Etiketle:

   ```sh
   git tag v1.2.0
   git push origin main v1.2.0
   ```

İnsanlar `typeset theme add https://github.com/alice/temam.git#v1.2.0` ile kurar. Yayımlanmış bir etiketi asla taşıma; yeni sürüm çıkar.

**Hangi sayı artar?**

| | Ne zaman |
|---|---|
| sondaki, `1.2.1` | bir şey düzeldi |
| ortadaki, `1.3.0` | bir şey eklendi ya da bir ayarın adı `renamed_from` ile değişti |
| baştaki, `2.0.0` | bir ayar kalktı, türü değişti ya da zorunlu oldu; bir şablon ya da blok kalktı |

Bir ayarı kaldırmadan önce en az bir sürüm boyunca `deprecated` diye işaretle.

Arşiv (`.tar.gz`) de olur, yalnızca `--to` kullanılamaz.

---

[← Şablonlar ve stil](templates.md) · [Kılavuz](README.md) · sonraki: [Betikler →](scripts.md)
