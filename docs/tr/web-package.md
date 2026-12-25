[English](../web-package.md) · **Türkçe**

# `@typeset/web`

Bir sayfa sitenin geri kalanını sorabilir: *en yeni yazılarım hangileri? menüde ne var?* Yanıtlar bu pakettedir. Typeset'in içindedir, kurman gerekmez.

```typst
#import "@typeset/web:0.1.0": pages, page-link

#for yazi in pages(collection: "yazilar", limit: 3) [
  - #page-link(yazi.path)[#yazi.title]
]
```

Bu, en yeni üç yazının listesidir ve hep günceldir.

**Bu sayfada:** [Neler sunar?](#neler-sunar) · [Bir sayfanın kaydı](#bir-sayfanın-kaydı) · [Sayfaları istemek](#sayfaları-istemek) · [Gruplamak](#gruplamak) · [Menüler](#menüler) · [HTML işaretleri](#html-işaretleri) · [Betikler](#betikler-ve-değerleri) · [Typst'in `html`'i](#typstin-kendi-htmli)

## Neler sunar?

| Ad | Ne verir |
|---|---|
| `site` | `site.toml`'dan: `title`, `author`, `base_url`, `default_lang`, `languages`, `menus`, `extra`, `taxonomies`, `theme` (`name`, `version`, `options`; tema yoksa `none`) |
| `page()` | bu sayfa ve [ilişkileri](collections.md#sayfalar-birbirini-nasıl-tanır) |
| `pages()` | bütün sayfalar ya da [istediklerin](#sayfaları-istemek) |
| `collection("yazilar")` | bu sayfanın dilindeki koleksiyon, sırasıyla |
| `terms("tags")` | etiketler: `name`, `slug`, `url`, `pages` |
| `group-by(…)` | [gruplanmış sayfalar](#gruplamak) |
| `menu("main")` | [bir menü](#menüler) |
| `data-file("ekip")` | [bir veri dosyası](data.md#veri-dosyaları) |
| `item()` | [veriden sayfalarda](data.md#veriden-sayfa) kayıt |
| `page-link(…)` | [dosyayla bağlantı](content.md#bağlantılar) |
| `class`, `raw-html`, `as-svg` | [HTML işaretleri](#html-işaretleri) |
| `script`, `data`, `island` | [betikler](#betikler-ve-değerleri) |

Frontmatter, site bilinmeden önce okunur; bunların hiçbirini kullanamaz: `title: site.title` çalışmaz.

## Bir sayfanın kaydı

`path` (dosyası), `url`, `lang`, `title`, `date`, `updated`, `summary`, `draft`, `noindex`, `weight`, `reading_time`, `translation_key`, `translations` (`lang`, `url`, `title`), `authors`, `terms` (örneğin `terms.tags`), `term_links` (`name`, `slug`, `url`) ve kendi alanlarının durduğu `frontmatter`.

## Sayfaları istemek

```typst
#pages(collection: "yazilar", limit: 5)
#pages(taxonomy: "tags", term: "typst", sort: "title")
#pages(where: p => "typst" in p.terms.tags and p.date != none, sort: "-date")
```

| Yaz | Al |
|---|---|
| `collection` | bir koleksiyonun sayfaları, kendi sırasıyla |
| `taxonomy`, `term` | bir etiketin sayfaları, adıyla ya da slug'ıyla, yeni olan önce. `term` yoksa o türden herhangi bir etiketi olanlar |
| `named` | bir frontmatter alanının [gösterdiği](data.md#bir-şeyi-göstermek) sayfa ya da bir listenin gösterdiği sayfalar, o sırayla |
| `where` | işlevinin `true` dediği sayfalar |
| `sort` | bir sıra: `"title"`, `"-date"` (tersten), `("weight", "title")`. Kendi alanların da olur. Değeri olmayan sona gider |
| `limit`, `offset` | en çok bu kadar; önce şu kadarını atlayarak |
| `lang` | `"tr"` ya da her dil için `none`. Yazmazsan `collection` ve `taxonomy` ile bu sayfanın dili, onlarsız her dil |

Metinler dilin alfabesine göre sıralanır. Olmayan bir koleksiyon, grup ya da sıralama alanı boş liste değil, hatadır. Bir koleksiyonun şemasında yazan alan, henüz hiçbir sayfa kullanmasa da vardır.

## Gruplamak

Yıllara göre arşiv:

```typst
#import "@typeset/web:0.1.0": pages, group-by, page-link

#for yil in group-by(pages(collection: "yazilar", sort: "-date"), "year") [
  == #yil.name
  #for yazi in yil.pages [
    - #page-link(yazi.path)[#yazi.title]
  ]
]
```

Neye göre: `"year"`, `"month"`, bir grup (`"tags"`), herhangi bir alan (`"duzey"`) ya da bir işlev (`p => p.title.first()`).

Her grubun `name`'i (`2026`, `"2026-12"` ya da değer), `pages`'i, yıl ve ay için `date`'i (ilk gün) ve etiketler için `url`'si vardır. Gruplar ilk sayfalarının sırasıyla, etiketler adla gelir. Değeri olmayan sayfalar `name`'i `none` olan son grubu oluşturur. İki etiketli sayfa iki grupta da bulunur.

## Menüler

```typst
#import "@typeset/web:0.1.0": menu

#for oge in menu("main") [
  - #link(oge.url)[#oge.title] #if oge.active [(buradasın)]
]
```

`site.toml`'daki maddeler ve [kendini ekleyen sayfalar](content.md#sayfayı-menüye-koymak), birlikte ve sırasıyla. Her birinde `title`, `url`, `children`, `current` (tam bu sayfa) ve `active` (bu sayfa ya da altındaki biri) vardır. Başka dil: `menu("main", lang: "en")`. `site.menus` yalnızca `site.toml`'dakileri içerir.

## HTML işaretleri

```typst
#class("uyari")[Önce bunu oku.]                  // <div class="uyari">
#class("rozet", inline: true)[yeni]              // <span class="rozet">
#as-svg(alt: "Akış şeması")[#diyagram]           // çizim olarak, tam Typst'in dizdiği gibi
#raw-html("<iframe src=\"https://…\"></iframe>") // olduğu gibi
```

`raw-html` **hiçbir biçimde denetlenmez**. Ona yalnızca güvendiğin HTML'i ver. Sayfanın PDF'inde bu işaretlerin yalnızca içeriği görünür, `raw-html` hiç görünmez.

## Betikler ve değerleri

```typst
#import "@typeset/web:0.1.0": script, data, island

#data("grafik", (baslik: "Satışlar", degerler: (3, 1, 4)))
#script("js/grafik.ts")

#island("islands/quiz.tsx", props: (level: 2), load: "visible")[Sınav yükleniyor…]
```

- `script` bir betiği yalnızca bu sayfada yükler, `data` ona değer verir. [Betikler](scripts.md)
- `island` sayfaya etkileşimli bir parça koyar. Köşeli parantezdeki, parça hazır olana kadar görünür; PDF'te ve beslemelerde hep o görünür. [Etkileşimli parçalar](islands.md)

## Typst'in kendi `html`'i

Typeset'in ad vermediği bir öğe için:

```typst
#html.details[#html.summary[Dahası] Hikâyenin gerisi.]
#html.elem("kbd")[Ctrl] + #html.elem("kbd")[C] tuşlarına bas.
#html.elem("article", attrs: (class: "kart"))[Bir *kart*.]
#html.frame[#diyagram]                           // as-svg gibi
```

- İçindekiler sıradan Typst'tir.
- Hiçbir şey temizlenmez, ama kurallı olmalıdır: `<br>`'nin içeriği olmaz, `<script>` ve `<style>` yalnızca düz metin alır.
- `<html>`, `<head>` ve `<body>` [şablonlarındır](templates.md).
- Satır içi `<script>` ve `<style>`'ı [hazır sunucunun](deploy.md) güvenlik başlıkları engeller. `script()` ve temanın CSS'ini kullan.
- PDF'te ve formülde yalnızca içerik kalır; `<details>` açık görünür.

---

[← Veri](data.md) · [Kılavuz](README.md) · sonraki: [Yapılandırma →](configuration.md)
