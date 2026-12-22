[English](../collections.md) · **Türkçe**

# Koleksiyonlar

Blog, haberler, yemek tarifleri: birbirine ait sayfaların klasörü ve kendi kendini yapan bir liste.

**Bu sayfada:** [Kurmak](#kurmak) · [Etiketler](#etiketler-ve-öteki-gruplar) · [Seriler](#seriler) · [Sayfalar birbirini nasıl tanır?](#sayfalar-birbirini-nasıl-tanır)

## Kurmak

Bir klasöre `_collection.toml` adlı bir dosya koy. Hepsi bu.

```toml
# content/yazilar/_collection.toml
title = "Yazılar"
sort_by = "date"      # ya da "weight", "title"
order = "desc"        # yeni olan önce; weight ve title için varsayılan "asc"
paginate = 10         # bir liste sayfasındaki yazı; yazmazsan tek uzun sayfa
feed = true           # Atom, RSS ve JSON beslemeleri
template = "collection.html"
```

Klasördeki ve alt klasörlerindeki her sayfa artık üyedir.

- **Liste** `/yazilar/` adresinde, sonra `/yazilar/page/2/` diye sürer.
- **Beslemeler** yanındadır: `atom.xml`, `rss.xml`, `feed.json`.
- **Listenin üstüne bir şey yazmak için** `index.typ` ekle. Şablon listeyi metninin altına koyar; istersen [`pages()`](web-package.md#sayfaları-istemek) ile kendin yerleştir.
- **Sıra:** tarihi ya da başlığı olmayanlar sona gider. Başlıklar dilin alfabesine uyar: Türkçede `ç`, `c`'den sonradır.

`typeset new collection notlar` iki dosyayı da yazar, `typeset new page notlar/ilk` içine bir sayfa koyar. Özetsiz yazı kalmasın, bir düzey yanlış yazılmasın istiyorsan koleksiyona [şema](data.md#koleksiyon-şeması) ver.

Bütün ayarlar: [Koleksiyon ayarları](configuration.md#koleksiyon-ayarları-_collectiontoml).

## Etiketler ve öteki gruplar

Bir sayfaya `tags` ya da `categories` yaz, sayfaları kendiliğinden çıkar:

- `/tags/`: bütün etiketler, yazı sayılarıyla.
- `/tags/typst/`: o etiketteki yazılar, yeni olan önce.

`Typst` ile `typst` tek etikettir; ilk sayfa nasıl yazdıysa öyle görünür.

Etiket ve kategori yalnızca başlangıç. Malzemeler, yazarlar, yerler: [`[taxonomies]`](configuration.md#taxonomies)'e yazdığın her grup aynı sayfaları, istersen beslemeleriyle birlikte alır.

## Seriler

Bölüm bölüm anlatılanlar için. Önce grubu aç:

```toml
# site.toml
[taxonomies]
tags = {}
categories = {}
series = {}
```

sonra her bölüme serinin adını yaz:

```typst
#metadata((
  title: "Sahiplik",
  series: "Rust öğrenmek",
  series_order: 2,
)) <frontmatter>
```

Okurların bölümler arasında ilerleyebilir, `/series/rust-ogrenmek/` hepsini sıralar. `series_order` yazılmayan bölümler numaralıların ardından, eskiden yeniye gelir. Birkaç seride olan sayfa ilkini gösterir.

## Sayfalar birbirini nasıl tanır?

Bunları Typeset senin için hesaplar. `default` ve `docs` temaları gösterir; kendi şablonunda `page.related`, Typst'te `page().related` diye okursun.

| Ad | Nedir |
|---|---|
| `related` | aynı dilde en çok ortak etiketi ve grubu olan en çok üç sayfa; eşitlikte yeni olan önce. Sayıyı ve neyin sayılacağını [`[build] related`](configuration.md#build) değiştirir |
| `series` | `name`, `url`, `position` (1'den), `total`, `pages`, `previous`, `next`; seride değilse boş |
| `previous`, `next` | koleksiyon sırasındaki komşular. Yeni olan önceyse `next` *daha eski* yazıdır |
| `backlinks` | buraya bağlantı veren sayfalar, adres sırasıyla |
| `word_count`, `reading_time` | sözcük sayısı ve yukarı yuvarlanmış dakika |

- **Geri bağlantılar** birinin yazdıklarını sayar: `page-link` ve `/…` bağlantıları. Bir sayfanın site verisinden kurduğu listeler sayılmaz.
- **Okuma süresi** metindeki sözcükleri sayar; çizimleri, formülleri ve betikleri saymaz. Çincede ve Japoncada her karakter bir sözcüktür. Hızı `[build] reading_speed` değiştirir. Site verisini okuyan bir sayfa kendi süresini henüz bilmez: orada `page().reading_time` `none`'dır; şablonlar her zaman bilir.

---

[← İçerik yazmak](content.md) · [Kılavuz](README.md) · sonraki: [Veri →](data.md)
