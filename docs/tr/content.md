[English](../content.md) · **Türkçe**

# İçerik yazmak

Bir Typst dosyası, bir sayfadır. Typst'te ne yapabiliyorsan burada da yaparsın; Typeset onu tarayıcıların, arama motorlarının ve ekran okuyucuların anladığı HTML'e çevirir.

**Bu sayfada:** [Bir sayfa](#bir-sayfa) · [Adresler](#dosyalar-adres-olur) · [Sayfa hakkında](#sayfa-hakkında-frontmatter) · [Bağlantılar](#bağlantılar) · [Görseller](#görseller) · [Kod ve matematik](#kod) · [Taslaklar](#taslaklar-ve-tarihler) · [Menüler](#sayfayı-menüye-koymak) · [Diller](#birden-çok-dil) · [Eski adresler](#sayfa-taşınınca) · [Typst neye dönüşür?](#typst-neye-dönüşür)

**Komşuları:** [Koleksiyonlar](collections.md) sayfalardan blog yapar. [Veri](data.md) tablolardan sayfa yapar. [`@typeset/web`](web-package.md) bir sayfanın sitenin geri kalanını sormasını sağlar.

## Bir sayfa

```typst
#metadata((
  title: "Lehim nasıl yapılır?",
  date: datetime(year: 2026, month: 12, day: 1),
  summary: "Önce kartı ısıt. İşin çoğu bu.",
  tags: ("elektronik", "temel"),
)) <frontmatter>

Yazı burada başlar.

= Ne gerekir?

Başlıklar `=` ile başlar. Bu *kalın*, bu _eğik_.

- bir havya
- biraz sabır
```

Üstteki bölüm, yani **frontmatter**, sayfa *hakkında* bilgi verir: başlık, tarih, etiketler. Yazmayabilirsin. Gerisi sayfanın kendisidir.

İki iyi alışkanlık:

- Sayfanın başlığını `title`'a yaz. Şablon onu en üste koyar; metindeki ilk başlığın (`=`) onun altında bir bölümdür.
- Yazı tipini, boyutları ve boşlukları [temaya](themes.md) bırak. Typst'in sayfa ayarları (`#set page(…)`) web'e geçmez, ama sayfanın [PDF'inde](templates.md#pdf-sürümleri-pdftyp) geçerlidir. Senin biçimlediğin şeyler, örneğin kırmızı bir sözcük ya da ortalanmış bir satır, görünür.

## Dosyalar adres olur

| Dosya | Adres |
|---|---|
| `content/index.typ` | `/` |
| `content/hakkinda.typ` | `/hakkinda/` |
| `content/yazilar/index.typ` | `/yazilar/` |
| `content/yazilar/ilk.typ` | `/yazilar/ilk/` |
| `content/Ünlü Yazılar/İlk.typ` | `/unlu-yazilar/ilk/` |

- Türkçe harfler sadeleşir, boşluklar `-` olur.
- `index.typ` bulunduğu klasörün sayfasıdır.
- `_` ile başlayan adlar sayfa değildir. Ortak Typst kodunu orada tut: `#import "_lib.typ": not`.
- Görseller gibi öteki dosyalar, bir sayfa kullanınca yayımlanır.
- Başka bir adres istiyorsan `slug` yaz.
- İki sayfa aynı adrese düşerse derleme durur ve ikisini de söyler.

## Sayfa hakkında: frontmatter

| Alan | Değeri | Ne için |
|---|---|---|
| `title` | metin | tarayıcı sekmesi, listeler, beslemeler, paylaşım kartları |
| `summary` | metin | arama motorları, listeler ve paylaşım kartları için bir cümle |
| `date` | `datetime` | blogu sıralar. İleri bir tarih sayfayı bekletir |
| `updated` | `datetime` | son değişiklik; beslemeler ve site haritası için |
| `author` | metin ya da liste | yazılmazsa `site.toml`'daki `author` |
| `tags`, `categories` | metin ya da liste | [etiket sayfaları](collections.md#etiketler-ve-öteki-gruplar). Kendi grupların da böyle çalışır |
| `image` | metin | paylaşım görseli: sayfanın yanındaki dosya (`kapak.jpg`), sitedeki bir yol (`/images/kart.png`) ya da tam adres |
| `draft` | `true` / `false` | [taslak](#taslaklar-ve-tarihler) |
| `slug` | metin | adresin son parçası: `slug: "merhaba"` → `/yazilar/merhaba/`. `index.typ`'de olmaz |
| `aliases` | metin ya da liste | buraya getiren [eski adresler](#sayfa-taşınınca) |
| `menu` | metin, tablo ya da liste | sayfanın girdiği [menüler](#sayfayı-menüye-koymak) |
| `weight` | tam sayı | `weight` ile sıralanan koleksiyondaki yeri; küçük olan önce |
| `series_order` | tam sayı | [serideki](collections.md#seriler) yeri |
| `template` | metin | `page.html` yerine başka bir şablon, örneğin `"genis.html"` |
| `pdf` | `true` / `false` | sayfanın [PDF'i](templates.md#pdf-sürümleri-pdftyp) olsun mu; yazılmazsa `[build] pdf` belirler |
| `noindex` | `true` / `false` | sayfayı arama motorlarından, site haritasından ve site içi aramadan çıkarır |
| `canonical` | metin | bu sayfa ilk kez başka yerde yayımlandıysa aslının adresi |
| `lang`, `translation_key` | metin | [diller](#birden-çok-dil) |
| `islands_load` | metin | sayfadaki [etkileşimli parçaların](islands.md#ne-zaman-yüklenir) ne zaman yükleneceği |
| `scripts` | metin ya da liste | yalnızca bu sayfanın [betikleri](scripts.md): `"js/grafik.ts"` |

- **Tarihler** Typst'inkidir: `datetime(year: 2026, month: 12, day: 1)`; istersen `hour: 9, minute: 30, second: 0` ekle. Saatler UTC'dir.
- **Bir ya da birkaç değer:** `tags: "typst"` ile `tags: ("typst",)` aynıdır.
- **Kendi alanlarını** ekleyebilirsin: `vurgu: "mavi"`. Şablonlar ve sayfalar okuyabilir. `default` temasında `toc: true` içindekiler kutusunu gösterir. Alanlardaki yazım hatalarını yakalamak için [şema](data.md#şemalar) kullan.
- Yanlış türde bir değer derlemeyi durdurur ve satırı gösterir.

## Bağlantılar

```typst
#link("https://typst.app")[Typst]        // başka bir site
#link("/hakkinda/")[hakkımızda]          // bu site: / ile başlar
#link(<giris>)[başa dön]                 // bu sayfadaki bir etiket
```

Site içindeki her bağlantı her derlemede denetlenir, hedefi olmayan derlemeyi durdurur. Yani kırık bağlantıyı okurun değil sen bulursun. (`typeset check --external` başka sitelere gidenleri de dener.)

En dayanıklı yol adresi değil *dosyayı* yazmaktır; adres değişse de çalışır:

```typst
#import "@typeset/web:0.1.0": page-link

#page-link("ilk-yazi.typ")[İlk yazı]             // aynı klasör
#page-link("/content/hakkinda.typ")[Hakkında]    // sitenin klasöründen
#page-link("ilk-yazi.typ#giris")[Giriş]          // o sayfadaki bir başlık
```

Başlıkların kendi adresi olur: `= Nasıl başlanır` → `#nasil-baslanir`. Adını sen seçmek istersen etiket ver: `= Nasıl başlanır <basla>`.

## Görseller

```typst
#figure(
  image("liman.jpg", alt: "Gün doğarken balıkçı tekneleri"),
  caption: [Sabahın altısı.],
)
```

Görseli sayfanın yanına koy. Sonra:

- **`alt`'ta anlat.** Bazı okurların elinde yalnızca o açıklama var. Eksikse uyarı alırsın; sırf süsse `alt: ""` yaz.
- **Küçültmekle uğraşma.** Typeset JPEG ve PNG'lerin küçük kopyalarını ve AVIF sürümlerini yapar, her tarayıcı kendine uyanı alır. ([`[images]`](configuration.md#images))
- **İçinde ne olduğuna dikkat et.** Kopyalarda makine ve konum bilgisi kalmaz. Özgün dosya da *içindekilerle birlikte* yayımlanır; önemliyse önce temizle.
- `width: 50%` geçmez; görsel sayfaya uyar.
- `image("cizim.pdf")` bir PDF'in sayfasını çizim olarak gösterir (`page: 2` başka sayfayı seçer). Ham pikseller PNG olur.

## Kod

````typst
```rust
fn main() {
    println!("Merhaba");
}
```
````

Kod diline göre, temanın renkleriyle renklenir; açık ve koyu görünümde. Dil yazmazsan düz kalır. Cümle içinde: `` `typeset build` ``.

## Matematik

```typst
Pisagor bilirdi: $a^2 + b^2 = c^2$.

$ integral_0^1 x^2 dif x = 1/3 $ <integral>
```

Formüller gerçek metindir (MathML): sayfayla büyür, kopyalanır, ekran okuyucu okuyabilir. Formül olan sayfalar Typst'in matematik yazı tipini de bir kez yükler, yaklaşık 660 KB; ötekiler yüklemez.

<details>
<summary>İnce ayrıntılar</summary>

- Formülün içindeki biçim kalır: kalın, eğik, renk, altı ve üstü çizili, vurgu, küçük büyük harf, bağlantı, kutu ve küçük çizimler. Yazı tipi ve boyut kalmaz. `frac(1, 2, style: "skewed")` 1⁄2 verir.
- `cancel` geçen formülün MathML'de karşılığı yoktur, çizime (SVG) dönüşür. Sayfadaki ötekiler metin kalır.
- `[build] math = "svg"` hepsini çizim yapar: yazı tipi yüklenmez, ama kimse formülü seçemez.
- Ekran okuyucunun ne diyeceğini `#math.equation(alt: "…")` belirler. Yazmazsan çizimlere düz metin karşılığı eklenir.
- Başka bir yazı tipi için CSS'ine `math { font-family: … }` yaz.

</details>

## Taslaklar ve tarihler

- `draft: true`: sayfa yayımlanmaz.
- İleri bir `date`: o güne kadar yayımlanmaz. **Gün gelince kendiliğinden çıkmaz**; sitenin o gün yeniden derlenmesi gerekir.
- `typeset dev` ikisini de gösterir. `typeset build --drafts --future` da.
- Yayımlanan bir sayfa bir taslağa bağlantı veriyorsa derleme durur. Yoksa okurun karşısına olmayan bir sayfa çıkardı.

## Sayfayı menüye koymak

```typst
menu: "main",
```

Sayfa, kendi dilinin ana menüsüne kendi başlığıyla girer. Daha fazlasını söylemek için:

```typst
menu: (name: "main", weight: 10, title: "Hakkında", parent: "/sirket/"),
```

| Alan | |
|---|---|
| `name` | hangi menü; zorunlu |
| `weight` | yeri; küçük olan önce. Yazmazsan `0`, eksi de olabilir |
| `title` | sayfanın başlığından başka bir ad |
| `parent` | altına gireceği maddenin adresi |

Ağırlıklar eşitse önce [`site.toml`](configuration.md#menu)'daki maddeler, sonra başlığa göre sayfalar gelir. Liste yazarsan sayfa birkaç menüye girer: `menu: ("main", (name: "footer", weight: 5))`. Sayfa `site.toml`'da da yazılıysa oradaki geçerli olur ve uyarı alırsın. Bilinmeyen bir `parent` derlemeyi durdurur. Taslaklar menüye girmez.

## Birden çok dil

```toml
# site.toml
default_lang = "tr"
languages = ["tr", "en"]
```

Varsayılan dil kökte durur, ötekiler klasörlerde: `content/en/about.typ` → `/en/about/`. Dili dosya adına da yazabilirsin: `content/hakkinda.en.typ`.

**Çeviriler birbirini nasıl bulur?**

- Aynı yol, başka dil: `content/kurulum.typ` ile `content/en/kurulum.typ` zaten eştir.
- Adları farklıysa ikisine de aynı `translation_key: "hakkinda"` yaz. Bir dilde bir anahtar bir kez kullanılır.
- Koleksiyonların liste sayfaları, aynı adlı etiketler ve onların dizin sayfaları da eşleşir. Adı farklı bir koleksiyon için `index.typ`'sine `translation_key` yaz.

Arama motorlarına bu eşler bildirilir; `default` teması da sayfanın altında gösterir.

**Her dilin kendine ait olanları:** koleksiyonlar, etiketler ve beslemeler (`/en/posts/atom.xml`), başlık ve menüler ([`[lang.en]`](configuration.md#dillere-özel-ayarlar-langkod)), arayüz sözcükleri ([`i18n/`](templates.md#arayüz-sözcükleri-i18n)). Typst sayfanın dilini bilir; tırnaklar ve heceleme `#set text(lang: …)` yazmadan doğrudur.

## Sayfa taşınınca

Eski adreslerini yaz:

```typst
aliases: ("/eski/yazi/",),
```

Eski adrese gelen yenisine geçer; Docker imajı ve Caddy ile bu gerçek bir 301 yönlendirmesidir.

`content/404.typ`, orada bir şey yokken görünen sayfadır; İngilizcesi `content/en/404.typ`. Yazmazsan her dil için düzgün bir tane yapılır.

## Typst paketleri

```typst
#import "@preview/cetz:0.4.2": canvas, draw
```

Typst Universe paketleri ilk kullanışta indirilir, sonra saklanır. Kendi `@local` paketlerin de çalışır. Ağsız derlemek için yanına al: [`typeset vendor`](deploy.md#ağsız-derleme).

## Typst neye dönüşür?

| Typst'te | Sayfada |
|---|---|
| `= Başlık` | `<h2>` ve altı; sayfanın başlığı `<h1>`'dir |
| `*kalın*`, `_eğik_` | `<strong>`, `<em>` |
| `#text(…)` | kalınlık, eğiklik, renk, boyut, yazı tipi ve dil kalır. Boyut temanınkine göredir. Renk açık ve koyu görünümde aynıdır. Ziyaretçide olmayan yazı tipinin yerine onunki gelir |
| `- `, `+ `, `/ Terim: ` | listeler. Kendi `numbering`'in (`a)`, `I.`) ve `marker`'ın kalır |
| `#table(…)` | tablo. `table.header` başlık satırıdır. `fill`, `stroke`, `table.hline` ve `table.vline` kalır; `stroke` yazmazsan çizgileri tema çizer, `stroke: none` hepsini kaldırır |
| `#highlight[…]` | `<mark>`; temanın renginde ya da senin `fill`'inde |
| `#figure(…)` | şekil ve altyazı; numarası Typst'ten |
| `#footnote[…]` | sayfanın sonunda, geri dönüş bağlantısıyla bir not |
| `#quote(block: true, attribution: […])[…]` | kaynağıyla bir alıntı |
| `#outline()` | içindekiler |
| `#bibliography("kaynaklar.bib")`, `@anahtar` | kaynakça ve atıflar, Typst'in biçemleriyle |
| `#align(…)`, `#set par(justify: true)` | yatay hizalama. Dikey olan geçmez |
| `#grid(…)`, `#columns(…)` | sütunlar; küçük ekranda alt alta. `grid` hücresinin `fill`'i kalır, `stroke`'u kalmaz |
| `#line(length: 100%)` | ayırıcı çizgi, `<hr>` |
| `#block(…)`, `#box(…)`, `#pad(…)` | arka plan, kenarlık, köşe, iç boşluk ve boyut |
| `#stack(…)` | bir satır ya da sütun; metin olarak kalır |
| `rect`, `circle`, `curve`, CeTZ ve öteki çizimler | çizim (SVG) |
| `#pagebreak()` | hiçbir şey: web'de sayfa sonu yok |

Karşılığı olmayan her şey çizime dönüşür ve uyarı alırsın. Tek bir dosyayı merak ediyorsan: `typeset util render content/hakkinda.typ`.

Sayfanın başındaki `#set text(…)` bütün metnini boyar ya da büyütür. Bütün site için temanın CSS'i daha doğru yerdir.

---

[← Başlarken](getting-started.md) · [Kılavuz](README.md) · sonraki: [Koleksiyonlar →](collections.md)
