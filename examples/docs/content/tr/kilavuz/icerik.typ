#metadata((
  title: "Yazmak",
  summary: "Sayfalar, bloglar, veri ve formüller.",
  weight: 20,
  translation_key: "content",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": note

= Bir sayfa

Bir dosya bir sayfadır, durduğu yer de adresidir: `content/hakkinda.typ`, `/hakkinda/` olur. Kendisi hakkında birkaç bilgiyle başlar. Gerisi senin metnin.

```typst
#metadata((
  title: "Gece liman",
  date: datetime(year: 2026, month: 12, day: 1),
  summary: "Lambaların suya yaptığı.",
  tags: ("fotoğraf", "deniz"),
))<frontmatter>

= Gün batmadan

*Erken* gittim, _yine de_ geç kalmıştım.
```

`=` başlık, `*` kalın, `_` eğik, `-` liste yapar. Typst'in geri kalanı da çalışır.

= Bir blog

İçinde `_collection.toml` olan klasör bir koleksiyondur. Liste sayfası kendiliğinden olur, istersen beslemeleri de:

```toml
title = "Günlük"
sort_by = "date"
feed = true
```

Her yazıda neyin bulunması gerektiğini de söyleyebilirsin. Unutulan bir tarih o zaman sitede bir sürpriz değil, satır numarası olan bir hatadır:

```toml
[schema]
title = { type = "string", required = true, max = 70 }
date = { type = "date", required = true }
```

= Yazı listesi, nerede istersen

Sayfalar sitenin geri kalanını bilir. Ana sayfanda en yeni üç yazı:

```typst
#import "@typeset/web:0.1.0": pages, page-link

#for yazi in pages(collection: "gunluk", sort: "-date", limit: 3) [
  - #page-link(yazi.path)[#yazi.title]
]
```

= Çok sayfanın kullandığı tablolar

Bilgileri TOML, JSON, YAML ya da CSV olarak `data/` klasörüne koy, gereken her yerde oku. Bu sitedeki #page-link("../basvuru/komutlar.typ")[komut] tablosu böyle yapıldı: iki dil için bir kez. Typeset her kayda bir sayfa bile yapabilir: örneğin ekipteki herkese bir tane.

= Formüller

İki dolar işareti arasında, satırın içinde $E = m c^2$ ya da kendi satırında:

$ integral_0^1 x^2 dif x = 1/3 $

Gerçek metindirler (MathML): sesli okunabilir, her boyda net kalırlar.

#note[
  Hepsi ayrıntısıyla: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/content.md")[yazmak], #link("https://github.com/hexionis/typeset/blob/main/docs/tr/collections.md")[koleksiyonlar], #link("https://github.com/hexionis/typeset/blob/main/docs/tr/data.md")[veri] ve #link("https://github.com/hexionis/typeset/blob/main/docs/tr/web-package.md")[siteyi bilen sayfalar].
]
