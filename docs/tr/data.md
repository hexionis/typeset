[English](../data.md) · **Türkçe**

# Veri

Ekip, fiyat listesi, etkinlik takvimi: bir kez tablo olarak yaz, her yerde kullan. Typeset yanlışlarını denetleyebilir, hatta her satırdan bir sayfa yapabilir.

**Bu sayfada:** [Veri dosyaları](#veri-dosyaları) · [Veriden sayfa](#veriden-sayfa) · [Şemalar](#şemalar) · [Değer türleri](#değer-türleri)

## Veri dosyaları

```toml
# data/ekip.toml
[[uyeler]]
id = "ada"
ad = "Ada Lovelace"
gorev = "Editör"
katildi = 2024-03-01
tanitim = "Yazar ve *editör*."
```

```typst
#import "@typeset/web:0.1.0": data-file

#for uye in data-file("ekip").uyeler [
  - #uye.ad (#uye.gorev), #uye.katildi.year()'ten beri
]
```

Ad, `data/` içindeki yoldur, uzantısı yazılmaz: `data/org/birimler.yaml` → `"org/birimler"`. Aynı dosyayı üç yer okur:

| Nerede | Nasıl |
|---|---|
| sayfada | `data-file("ekip")` |
| şablonda | [`data.ekip`](templates.md#veri-dosyaları-data) |
| betikte | [`import ekip from "typeset/data/ekip"`](scripts.md#veri-dosyaları) |

- **Biçimler:** `.toml`, `.json`, `.yaml` / `.yml`, `.csv`. `data/`'daki başka dosyalar yok sayılır.
- **CSV:** ilk satır sütunların adıdır, her satır bir kayıttır. [Şema](#veri-dosyası-şeması) aksini söylemedikçe bütün değerler metindir (ya da `int(satir.adet)` yazarsın).
- **TOML'daki tarihler** sayfada gerçek tarihtir (`.display()` çalışır), şablonda ve betikte `"2024-03-01"` gibi metindir.
- **Bir ad, bir dosya:** `ekip.toml`'un yanında `ekip.json` ya da `ekip/` klasörü olması hatadır.
- **Temalar** veri getirebilir. Aynı adlı dosyan onunkinin yerine tümüyle geçer.
- Bozuk bir dosya, onu kimse okumasa da derlemeyi durdurur; satırını ve sütununu söyler.
- Bir değişiklik yalnızca o dosyayı okuyan sayfaları yeniden derletir.

Her derlemede bir API'den taze veri mi gerekiyor? Bir [kanca](extending.md) getirebilir.

> `data-file` bir dosya okur. [`data`](web-package.md#betikler-ve-değerleri) başka bir şeydir: sayfadan betiğe değer verir.

## Veriden sayfa

Ekipteki herkese birer sayfa, hiçbirini yazmadan. `content/` içindeki bir klasöre iki dosya koy:

```toml
# content/ekip/_from_data.toml
data = "ekip"        # data/ekip.toml
items = "uyeler"     # içindeki liste
slug = "id"          # adres: /ekip/ada/

[fields]             # sayfanın alanı = kaydın alanı
title = "ad"
date = "katildi"
summary = "{ad}, {gorev}"
```

```typst
// content/ekip/_item.typ
#import "@typeset/web:0.1.0": item

*Görev:* #item().gorev

#eval(item().tanitim, mode: "markup")
```

Ada'nın artık `/ekip/ada/` adresinde bir sayfası var; tabloya eklediğin herkesin de olacak.

| Anahtar | |
|---|---|
| `data` | veri dosyasının adı; zorunlu |
| `items` | içindeki listeye giden yol, örneğin `"org.uyeler"`. Dosyanın *kendisi* listeyse (CSV böyledir) yazma |
| `slug` | adresin geldiği alan; yazmazsan `slug`. `"Ada Lovelace"` → `ada-lovelace` |
| `[fields]` | sayfanın [frontmatter](content.md#sayfa-hakkında-frontmatter)'ına ne gireceği |
| `[filter]` | yalnızca bu kayıtlar: `gorev = "Editör"` ya da birkaçından biri: `sehir = ["İzmir", "Ankara"]` |
| `draft` | evet/hayır alanı: `true` sayfayı taslak yapar |
| `lang` | sayfanın dilini taşıyan alan |
| `template` | sayfanın Typst dosyası; yazmazsan `_item.typ`. `"../_kisi.typ"` bu klasöre, `/…` sitenin klasörüne göredir |

- `slug` ve `[fields]` içeri uzanabilir (`"adres.sehir"`) ve birleştirebilir (`"{yil}-{id}"`).
- Bunlar öteki sayfalar gibidir: etiketler, beslemeler, arama, site haritası, paylaşım görselleri ve PDF çalışır. Klasörde `_collection.toml` varsa [koleksiyon](collections.md) olurlar ve şemasına uyarlar.
- Elle yazdığın sayfalar aynı klasörde durabilir. Üretilenlere, dosyaları varmış gibi bağlantı ver: `#page-link("/content/ekip/ada.typ")`.
- `_item.typ`'nin kendi frontmatter'ı olabilir; `[fields]` baskındır.
- Kayıtlar adlı tablolarsa (`[ada]`, `[grace]`) ad adres olur.
- Bir kaydı değiştirmek bir sayfayı yeniden derletir.
- `slug`'ı eksik bir kayıt, yanlış türde bir değer ya da iki kez kullanılan bir adres derlemeyi durdurur ve veri dosyasındaki yeri gösterir. Boş bir liste ya da hiçbir kayıtta olmayan bir alan uyarıdır.

**Birden çok dilde** ya her dile bir dosya tut (`data = "ekip.{lang}"`, `data/ekip.tr.toml` ile `data/ekip.en.toml`'u okur; aynı adresler çeviridir), ya da her kayda dilini yaz (`_from_data.toml`'da `lang = "lang"`). Adresler farklıysa `[fields]` altındaki `translation_key = "id"` onları eşler. İkisi de yoksa sayfalar klasörün dilini alır.

## Şemalar

Şema, bir kaydın nasıl görünmesi gerektiğini söyler. Yazım hatasını böylece okurun değil, bilgisayarın yakalar:

```text
error: frontmatter field `duzey`: expected one of `giris`, `ileri`, found `"ilri"`; did you mean `ileri`?
 --> content/yazilar/ilk-yazi.typ:4:3
```

Zorunlu değildir. Şema yoksa her şey serbesttir.

### Koleksiyon şeması

```toml
# content/yazilar/_collection.toml
title = "Yazılar"

[schema]
strict = true
title = { type = "string", required = true, max = 70 }
date = { type = "date", required = true }
duzey = { type = "enum", values = ["giris", "ileri"], default = "giris" }
kapak = "image"
editor = { type = "ref", to = "data:ekip.uyeler", key = "id" }
ilgili = { type = "list", items = { type = "ref", to = "collection:yazilar" } }
```

- Her satır bir alandır: yalnızca türü (`kapak = "image"`) ya da kuralları olan bir tablo.
- Koleksiyonun `index.typ` dışındaki her sayfasını kapsar. İç içe koleksiyonlarda içteki geçerlidir. Bir dilin klasöründeyse o dil içindir.
- `strict = true` tanımadığı alanları reddeder. Typeset'in kendi alanlarını ve gruplarını her zaman tanır.
- Typeset'in alanlarını zorunlu yapabilir ya da sınırlayabilirsin; türünü değiştiremezsin, `title` metin kalır.
- Eksik alan `default`'unu, yoksa `none` alır.
- `typeset check` bütün sayfalardaki yanlışları bir kerede gösterir, `typeset new page` zorunlu alanları doldurur.

### Veri dosyası şeması

Dosyanın yanında durur: `data/ekip.toml` için `data/ekip.schema.toml`.

```toml
[uyeler]
type = "list"
required = true

[uyeler.items]
type = "object"

[uyeler.items.fields]
id = { type = "string", required = true }
ad = { type = "string", required = true }
gorev = { type = "string", default = "Yazar" }
katildi = "date"
tanitim = "markup"
```

- Dosya bir listeyse (CSV ya da `[` ile başlayan JSON) şema tek bir kaydı anlatır.
- CSV'de `int`, `float` ve `bool` sütunlar gerçek sayı ve evet/hayır olur: `#satir.fiyat * 2`. Boş hücre eksik değerdir.
- JSON ve YAML'da `date` türündeki metin gerçek tarih olur.
- Varsayılanlar sayfada, şablonda ve betikte aynıdır.
- Temanın şeması senin aynı adlı dosyanı da denetler, kendi şemanı koymadıkça. Dosyası olmayan şema hatadır.

[Yönetim paneli](admin.md) de şemayı kullanır: varsa önüne düzgün bir form gelir.

## Değer türleri

| `type` | Neyi kabul eder |
|---|---|
| `string` | metin. `min` / `max` uzunluğu sınırlar, `pattern` düzenli ifadedir |
| `int`, `float` | tam ve ondalık sayı. `min` / `max` değeri sınırlar |
| `bool` | `true`, `false` |
| `date`, `datetime` | gün; istenirse saatiyle gün. Veride: `2026-12-01`, `2026-12-01T09:30:00` |
| `enum` | `values` içinden biri |
| `color` | `#rgb`, `#rrggbb`, `#rrggbbaa` |
| `url` | `https://…` adresi |
| `image` | var olan bir görsel: `assets/` içinde, sayfanın yanında, sitede `/` ile başlayan bir yol ya da tam adres |
| `page` | var olan bir sayfa: `"/hakkinda/"` ya da `"/content/hakkinda.typ"` |
| `ref` | başka yerdeki bir şey, [aşağıda](#bir-şeyi-göstermek) |
| `markup` | içinde Typst olan metin; site derlenirken denetlenir |
| `list` | her biri `items` gibi olan değerler. `min` / `max` sayıyı sınırlar. Tek değer, tek maddelik liste sayılır |
| `object` | alan içinde alanlar; `fields`'te anlatılır |

Hepsi `required`, `default`, `deprecated` ve `renamed_from` alır; [tema ayarlarındaki](theme-authoring.md#temanın-ayarları) gibi çalışırlar.

### Bir şeyi göstermek

- `to = "collection:yazilar"`: oradaki bir sayfa; yolu (`"2026/ozet"`), slug'ı ya da dosyasıyla.
- `to = "data:ekip.uyeler"`: oradaki bir kayıt; `slug`'ıyla ya da `key = "id"` ile başka bir alanıyla. Liste olan dosya için: `to = "data:fiyatlar"`.

Hedef yoksa derleme durur; taslaksa ya da günü gelmediyse bunu söyler. Alan yazdığın metni korur. Arkasındaki kaydı almak için ara:

```jinja
{% for uye in data.ekip.uyeler if uye.id == page.frontmatter.editor %}
  {{ uye.ad }}
{% endfor %}
```

Bir sayfayı `pages(named=…)` bulur; yolu, slug'ı, adresi ya da dosyası, nasıl yazıldıysa. Panel dosyayı yazar, böylece sayfa taşınınca bağlantı kopmaz.

```jinja
{% for proje in pages(collection="projeler", named=page.frontmatter.proje) %}
  <a href="{{ proje.url }}">{{ proje.title }}</a>
{% endfor %}
```

`author` da `ref` olabilir, ama beslemeler ve paylaşım kartları onu yazıldığı gibi basar. `ada` gibi kısa adlar saklıyorsan `editor` gibi kendi alanını kullan.

### İçinde Typst olan metin

`markup` alanı, sen değerlendirene kadar düz metindir:

```typst
#eval(uye.tanitim, mode: "markup")
```

---

[← Koleksiyonlar](collections.md) · [Kılavuz](README.md) · sonraki: [`@typeset/web` →](web-package.md)
