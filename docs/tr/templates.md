[English](../templates.md) · **Türkçe**

# Şablonlar ve stil

Typst metni verir. **Şablon** onu bir sayfaya yerleştirir: üst kısım, menü, alt kısım. **CSS** güzel gösterir. Başlamak için ikisine de ihtiyacın yok, Typeset sade ve okunaklı olanlarını getirir. Bu sayfa kendininkini istediğin zaman için.

**Bu sayfada:** [Hangi dosya kullanılır?](#hangi-dosya-kullanılır) · [Bir parçasını değiştirmek](#bir-parçasını-değiştirmek) · [Yazmak](#şablon-yazmak) · [Şablon neleri bilir?](#şablon-neleri-bilir) · [Listeler](#sayfa-listeleri) · [Menüler](#menüler) · [Veri](#veri-dosyaları-data) · [Sözcükler](#arayüz-sözcükleri-i18n) · [Arama](#arama) · [Paylaşım görselleri](#paylaşım-görselleri-ogtyp) · [PDF](#pdf-sürümleri-pdftyp) · [CSS ve dosyalar](#css-ve-öteki-dosyalar) · [Kod renkleri](#kod-renkleri) · [Sınıf adları](#sınıf-adları)

## Hangi dosya kullanılır?

Typeset üç yere bakar ve ilk bulduğunu alır:

1. sitendeki `templates/`,
2. [temadaki](themes.md) `templates/`,
3. kendininkiler.

| Şablon | Ne yapar |
|---|---|
| `page.html` | sıradan bir sayfa; sayfa `template`'te başkasını yazmadıysa |
| `collection.html` | koleksiyonun listesi |
| `taxonomy.html` | bütün etiketler (`/tags/`) |
| `term.html` | tek etiket (`/tags/typst/`) |
| `404.html` | "sayfa bulunamadı" |
| `base.html` | hepsinin çevresindeki çerçeve |
| `og.typ`, `pdf.typ` | [paylaşım görselleri](#paylaşım-görselleri-ogtyp) ve [PDF'ler](#pdf-sürümleri-pdftyp), Typst ile |

Yani sitendeki `templates/partials/footer.html` yalnızca temanın alt kısmının yerine geçer.

## Bir parçasını değiştirmek

Bütün bir şablonu kopyalarsan ona sonsuza dek sen bakarsın. Daha iyisi: temanınkini al, tek bloğunu değiştir.

```jinja
{# templates/page.html #}
{% extends "@theme/page.html" %}
{% block main %}
<p class="duyuru">Yeni sürüm çıktı!</p>
{{ super() }}
{% endblock %}
```

`{{ super() }}` orada daha önce ne varsa odur. Tema iyileştikçe sayfan da iyileşir.

| Ad | Kimin dosyası |
|---|---|
| `@theme/page.html` | temanın |
| `@theme:base/page.html` | altındaki belirli bir temanın |
| `@typeset/page.html` | Typeset'in |

Typeset'in `base.html`'i iki blok için söz verir: `<head>`'in sonundaki `head` ve `<main>`'in içindeki `main`. Temalar başkalarını ekleyebilir; `typeset theme eject … --extend` onları sıralar.

Hazır bir parçaya bir şey eklemek için onu sar:

```jinja
{# templates/typeset/head.html #}
{% include "@typeset/typeset/head.html" %}
<meta name="theme-color" content="#1a1a2e">
```

## Şablon yazmak

Şablonlar [Jinja](https://jinja.palletsprojects.com/en/stable/templates/)'dır: boşlukları olan HTML.

```jinja
{% extends "base.html" %}
{% block main %}
<article>
  <h1>{{ page.title }}</h1>
  {% if page.date %}
  <time datetime="{{ page.date }}">{{ page.date | date("[day].[month].[year]") }}</time>
  {% endif %}
  {{ page.content }}
</article>
{% endblock %}
```

- Yerleştirdiğin her şey güvenli hâle gelir: `<`, `&lt;` olur. `page.content` zaten HTML'dir, olduğu gibi kalır.
- Olmayan bir ad derlemeyi durdurur, yazım hataları gizlenmez. Olmayabilecek şeyler için: `{% if page.summary %}`, `x is defined`, `x | default("…")`.
- Yanlışlar dosyası ve satırıyla bildirilir.

**Kendi `base.html`'inin** `<head>`'inde tek bir satır gerekir: `typeset/head.html`. Açıklamayı, adresi, paylaşım kartlarını, beslemeleri, dilleri ve matematik yazı tipini o getirir:

```jinja
<head>
<meta charset="utf-8">
<title>{{ page.title }} · {{ site.title }}</title>
<link rel="stylesheet" href="{{ asset('css/main.css') }}">
{% include "typeset/head.html" %}
</head>
```

**Yeniden kullandığın parçalar** bir makro dosyasına ya da ayrı küçük dosyalara gider; onlar da şablonlar gibi aranır:

```jinja
{# templates/macros.html #}
{% macro card(p) %}<a class="card" href="{{ p.url }}">{{ p.title }}</a>{% endmacro %}
```

```jinja
{% import "macros.html" as m %}
{% for p in collection.pages %}{{ m.card(p) }}{% endfor %}
```

Temada `partials/footer.html` gibi küçük dosyaları yeğle. Site onlardan birini, koca bir makro dosyasını üstlenmeden değiştirebilir.

`__` ile başlayan adlar Typeset'indir ve her an değişebilir; kullanırsan uyarı alırsın. `@` ile başlayan dosya adları ayrılmıştır.

## Şablon neleri bilir?

| Ad | |
|---|---|
| `page` | bu sayfa, [aşağıda](#sayfa) |
| `site` | `title`, `author`, `base_url`, `default_lang`, `languages`, `menus`, `extra`, `taxonomies`, `theme`; başlık ve menüler sayfanın dilinde |
| `theme` | `name`, `version`, `options`, `css`; tema yoksa boş |
| `pages` | bütün sayfalar ve [bazılarını istemenin yolu](#sayfa-listeleri) |
| `collections` | bu dildeki koleksiyonlar, sırasıyla: `collections.yazilar` |
| `sections` | aynısı ağaç olarak, kenar sütunu için: `name`, `title`, `url`, `pages`, `sections` |
| `taxonomies` | `taxonomies.tags.title` ve `.terms`; her birinde `name`, `slug`, `url`, `count` |
| `data` | [veri dosyaların](#veri-dosyaları-data) |
| `feeds` | bu sayfaya uyan beslemeler: `title`, `type`, `format`, `url` |
| `search` | arama dosyalarının yeri; arama kapalıysa boş |
| `lang`, `home` | sayfanın dili ve o dilin ana sayfası |
| `collection` | listede: `name`, `title`, `url`, `pages` |
| `paginator` | bölünmüş listede: `number`, `total`, `pages`, `previous`, `next`, `urls` |
| `taxonomy`, `term` | etiket sayfalarında |

### Sayfa

| `page.…` | |
|---|---|
| `title`, `summary`, `date`, `updated`, `authors`, `lang` | senin yazdığın gibi |
| `content` | metin, HTML olarak |
| `toc` | başlıkları, iç içe: `level`, `id`, `title`, `number`, `children` |
| `url`, `permalink`, `path` | `/yazilar/ilk/`, tam adres ve dosya |
| `terms`, `term_links` | etiketleri; ikincisi `name`, `slug`, `url` ile: `page.term_links.tags` |
| `related`, `series`, `previous`, `next`, `backlinks` | [komşuları](collections.md#sayfalar-birbirini-nasıl-tanır) |
| `reading_time`, `word_count` | okuma süresi ve sözcük sayısı |
| `translations` | `lang`, `url`, `title` |
| `pdf` | varsa PDF'inin adresi |
| `frontmatter` | kendininkiler dahil bütün alanlar |
| `translation_key`, `alternates`, `canonical`, `seo`, `json_ld`, `math` | `typeset/head.html`'in kullandıkları |

Listelerdeki sayfalarda da aynı alanlar vardır; `content`, `word_count` ve komşular yoktur.

### Fonksiyonlar

| Yaz | Al |
|---|---|
| `url("/hakkinda/")` | adres; site bir klasördeyse de doğru: `/blog/hakkinda/` |
| `url("/hakkinda/", absolute=true)` | başında `https://…` ile |
| `asset("css/main.css")` | yayımlanan dosya: `/assets/css/main.d784ff6b8f.css`. Yoksa derleme durur |
| `script("js/main.ts")` | [bir betik](scripts.md) |
| `island("islands/quiz.tsx")` | [etkileşimli bir parça](islands.md) |
| `t("next")` | [sayfanın dilinde bir sözcük](#arayüz-sözcükleri-i18n) |
| `d \| date("[day].[month].[year]")` | `03.12.2026`; kalıp yazmazsan `2026-12-03` |
| `d \| date("[day padding:none] [month repr:long] [year]")` | `3 Aralık 2026`; aylar sayfanın dilinde |

Tarih kalıpları [Typst'inkidir](https://typst.app/docs/reference/foundations/datetime/#format).

## Sayfa listeleri

```jinja
{% for p in pages(collection="yazilar", limit=3) %}
  <a href="{{ p.url }}">{{ p.title }}</a>
{% endfor %}
```

[Typst'teki](web-package.md#sayfaları-istemek) soruların aynısı: `collection`, `taxonomy`, `term`, `named`, `where`, `sort`, `limit`, `offset`, `lang`. Biri farklı: burada `where` bir işlev değil, değerlerin listesidir.

```jinja
{% for p in pages(where={"duzey": "giris", "tags": "typst"}, sort=["-date", "title"]) %}…{% endfor %}
```

Sayfada birkaç değer varsa birinin uyması yeter. `none`, o alanı olmayan sayfaları bulur. Daha incesi için Jinja'nın `selectattr` ve `rejectattr`'ı var.

**Gruplar hâlinde:**

```jinja
{% for yil in pages(collection="yazilar") | group_by("year") %}
<h2>{{ yil.name }}</h2>
<ul>{% for p in yil.pages %}<li><a href="{{ p.url }}">{{ p.title }}</a></li>{% endfor %}</ul>
{% endfor %}
```

Bir grubun `name`, `date`, `url` ve `pages`'i vardır. Ay başlığı: `{{ ay.date | date("[month repr:long] [year]") }}`. Değeri olmayan sayfalar en sonda, `name`'i `none` olan grupta gelir.

## Menüler

`site.menus.main`, [`site.toml`](configuration.md#menu)'daki maddeleri ve [kendiliğinden katılan sayfaları](content.md#sayfayı-menüye-koymak) içerir.

```jinja
{% for item in site.menus.main | default([]) %}
<li><a href="{{ url(item.url) }}"{% if item.current %} aria-current="page"{% elif item.active %} aria-current="true"{% endif %}>{{ item.title }}</a></li>
{% endfor %}
```

| Alan | |
|---|---|
| `title`, `url` | adresi `url(…)`'den geçir |
| `children` | altındaki maddeler ya da boş liste |
| `current` | tam bu sayfa |
| `active` | bu sayfa ya da altındaki biri. Ana sayfa yalnızca kendisinde etkindir |

## Veri dosyaları: `data`

```jinja
{% for uye in data.ekip.uyeler %}
  <li>{{ uye.ad }}, {{ uye.katildi | date("[month repr:long] [year]") }}</li>
{% endfor %}
```

`data/ekip.toml` `data.ekip`, `data/org/birimler.yaml` `data.org.birimler` olur. Adında tire varsa: `data["yan-menu"]`. Bir klasörde dönersen içindeki adları alırsın. Olmayabilecek bir dosya için: `{% if data.duyuru is defined %}`. Tarihler `"2024-03-01"` gibi metinlerdir, `date`'e hazırdır. Dahası [Veri](data.md)'de.

## Arayüz sözcükleri: `i18n/`

"Sonraki", "İçindekiler", "3 yazı": bir sayfaya değil, tasarıma ait sözcükler.

```toml
# i18n/tr.toml
next = "Sonraki"
count = "{n} yazı"
date = "[day padding:none] [month repr:long] [year]"

[nav]
home = "Ana sayfa"
```

```jinja
{{ t("next") }}  {{ t("nav.home") }}  {{ t("count", n=3) }}  {{ page.date | date(t("date")) }}
```

- Önce sitenin dosyasına, sonra temanınkine bakılır. Temanın tek sözcüğünü değiştirmek için yalnızca onu yaz.
- `en-GB` yoksa `en` kullanılır.
- Eksik bir sözcük derlemeyi durdurur ve hangi dosyaya yazılacağını söyler.
- Türkçe ve İngilizce ay adları ve 404 metinleri hazırdır. Başka bir dil için on ikişer adla `months.long` ve `months.short`'u, bir de `not_found.title`, `not_found.text`, `not_found.home`'u ekle.

## Arama

Her derleme, okurun tarayıcısında çalışan bir arama dizini yapar; sunucu da dış servis de gerekmez ([Pagefind](https://pagefind.app)). Kutuyu istediğin yere koy:

```jinja
{% include "typeset/search.html" %}
```

Hazır temalarda zaten var. Her dil kendi sayfalarında arar.

- **Ne bulunur?** Sıradan sayfalar. Listeler, etiketler, 404 sayfası ve `noindex: true` yazanlar bulunmaz.
- **Neresi aranır?** `data-pagefind-body` yazan öğe, yoksa bütün `<body>`. Bir şeyi dışarıda bırakmak için `data-pagefind-ignore`.
- **Görünüşü:** `--pf-` ile başlayan CSS değişkenleri: `--pf-text`, `--pf-background`, `--pf-border`.
- **Hiç olmasın:** `[build] search = false`. Yukarıdaki satır o zaman bir şey üretmez.

## Paylaşım görselleri: `og.typ`

Bir bağlantı paylaşılınca görünen resim, her sayfa için ayrı çizilir.

```toml
[build]
og_images = true
```

Kendi `image`'i olan sayfalar onu kullanır. Listeler, etiketler ve 404 sayfaları [`[seo] image`](configuration.md#seo)'i. Hazır bir tasarım var; kendininki için `templates/og.typ` yaz:

```typst
#import "@typeset/web:0.1.0" as typeset

#set page(fill: rgb("#16181d"))
#set text(fill: white, size: 14pt)

#text(weight: "bold", typeset.site.title)
#v(1fr)
#text(size: 34pt, weight: "bold", typeset.page().title)
```

Kâğıt 600 × 315 pt'dir ve 1200 × 630 piksel olur. Yalnızca ilk sayfası sayılır. `as typeset`, `page` Typst'in de kendi sözcüğü olduğu için var. Görsel de olur: `image("../assets/images/logo.svg")`. Resim ancak içindeki bir şey değişince yeniden çizilir.

## PDF sürümleri: `pdf.typ`

Typst kâğıt için yapıldı, sayfaların bunu hâlâ biliyor.

```toml
[build]
pdf = true
```

Her sayfanın yanında bir PDF'i olur: `/yazilar/ilk/ilk.pdf`. Bir sayfa `pdf: false` ile hayır, ayar kapalıyken `pdf: true` ile evet diyebilir. Kendin yazmadığın listelerin, etiketlerin ve 404 sayfalarının PDF'i yoktur.

Şablonunda sun:

```jinja
{% if page.pdf %}<a href="{{ page.pdf }}" type="application/pdf">{{ t("pdf.link") }}</a>{% endif %}
```

Hazır düzen başlıklı, tarihli, özetli ve sayfa numaralı bir A4'tür. Kendininki için, içinde `template` adlı bir işlev olan `templates/pdf.typ` yaz:

```typst
#import "@typeset/web:0.1.0" as typeset

#let template(body) = {
  set page(paper: "a5", numbering: "1")
  set text(font: "New Computer Modern", size: 10pt)
  text(size: 18pt, weight: "bold", typeset.page().title)
  body
}
```

Hazır düzenin üstüne kurmak istersen o `typeset.pdf-template(body)`'dir.

- PDF sitenin CSS'ine değil, Typst'in ayarlarına uyar: `#set text`, `#set page` ve ötekiler.
- Site içi bağlantılar tam adres olur. Yayımlanmamış bir sayfaya giden bağlantı düz metne döner.
- Başlık, yazarlar, anahtar sözcükler ve tarih doldurulur; PDF ekran okuyucular için etiketlenir.

## CSS ve öteki dosyalar

İşlenmesi gerekenler `assets/` içindedir, sitende ve temada. İkisinde de varsa seninki kullanılır.

- Her dosyanın adına bir parmak izi eklenir, `/assets/css/main.d784ff6b8f.css`; tarayıcı onu hep saklar ama değişikliği yine de fark eder. Adres için `asset(…)` kullan.
- `@import "_layout.css";` aynı dosyanın parçası olur. `_` ile başlayanlar yalnızca parçadır, tek başına yayımlanmaz.
- CSS'teki `url(../images/logo.svg)` doğru dosyayı bulur; yoksa derleme durur.
- Eski tarayıcılar düşünülür, sonuç küçültülür.
- `default` temasında boş bir `_site.css` vardır. Kendi kurallarını `assets/css/_site.css`'e yaz.

TypeScript de burada durur: [Betikler](scripts.md).

`static/`, adı değişmemesi gerekenler içindir: `static/favicon.ico` → `/favicon.ico`.

## Kod renkleri

Kodu CSS renklendirir. Başka bir renk çifti için:

```sh
typeset util highlight-css --list
typeset util highlight-css --light InspiredGitHub --dark OneHalfDark > assets/css/_code.css
```

Koyu olan, okurun cihazı koyu görünümdeyken kullanılır.

## Sınıf adları

CSS'inin güvenebileceği adlar:

| HTML | Nereden gelir |
|---|---|
| `.math` | formüller |
| `.frame` | çizimler ve çizime dönüşenler |
| `.grid[data-columns="2"]` | `grid` |
| `.columns[data-count="2"]` | `columns` |
| `section.footnotes`, `section.bibliography` | dipnotlar, kaynakça |
| `nav.toc` | `outline()` |
| `pre.hl-code`, `.hl-keyword`, … | kod |
| `.smallcaps`, `.underline`, `.overline` | yazı süsleri |
| kendininkiler | [`#class("ad")`](web-package.md#html-işaretleri) |

---

[← Temalar](themes.md) · [Kılavuz](README.md) · sonraki: [Tema yazmak →](theme-authoring.md)
