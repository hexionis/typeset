[English](README.md) · **Türkçe**

# Örnek site

Typeset'in her özelliğini en az bir kez kullanan bir site. Kılavuzda okuduğun bir şeyin gerçekte nasıl göründüğünü merak edersen burada bul ve kopyala.

```sh
typeset dev --open --root examples/showcase
```

Böyle açınca taslaklar ve ileri tarihli yazılar da görünür. `typeset build --root examples/showcase` biten siteyi `dist/` klasörüne yapar.

## Örneğini bul

### Yazmak

| Ne | Nerede |
|---|---|
| her türlü metin, renk ve boyut, liste biçimleri, dipnot, içindekiler, iki yazar, eski bir adres | `content/rehber/yazmak.typ` |
| formüller: MathML, numaralı, anlatılmış ve çizilmesi gereken biri | `content/rehber/matematik.typ` |
| renkli kod | `content/rehber/kod.typ` |
| tablolar, şekiller, farklı boylarda görseller, ızgara, sütunlar | `content/rehber/tablolar-ve-gorseller.typ` |
| çizimler, `class`, `raw-html`, `as-svg`, sitenin kendi Typst paketi | `content/rehber/cizimler.typ`, `vendor/packages/local/guide-kit/` |
| kaynakça | `content/rehber/kaynakca.typ` |
| sayfa olmayan, ortak bir Typst dosyası | `content/_ortak.typ` |

### Sayfalar ve koleksiyonlar

| Ne | Nerede |
|---|---|
| belli bir sırası olan koleksiyon (`weight`) | `content/rehber/` |
| tarihe göre, sayfada üç yazı, beslemeli koleksiyon | `content/haberler/` |
| kendi metni olan liste sayfaları | `content/rehber/index.typ`, `content/haberler/index.typ` |
| sayfaya, klasöre, başlığa bağlantı | `content/rehber/ilk-site.typ` |
| seri, ilgili sayfalar, önceki ve sonraki | `content/rehber/kurulum.typ`, `content/haberler/` |
| dosya adından farklı bir adres (`slug`) | `content/haberler/ilk-surum.typ` |
| ilk kez başka yerde yayımlanmış sayfa, aramadan gizli sayfa | `content/haberler/baska-yerde.typ`, `content/arsiv.typ` |
| taslak ve ileri tarihli yazı | `content/haberler/taslak.typ`, `content/haberler/yol-haritasi.typ` |
| menüye katılan sayfa ve altındaki | `content/ekip/index.typ`, `content/haber-arsivi.typ` |
| etiketler, kategoriler ve kendi grubu (`series`) | `[taxonomies]` · `site.toml` |
| 404 sayfası | `content/404.typ` |
| PDF'i olmayan sayfa | `content/iletisim.typ` |

### Veri

| Ne | Nerede |
|---|---|
| şeması olan veri dosyası | `data/team.toml`, `data/team.schema.toml` |
| her kayda bir sayfa, iki dilde | `content/ekip/`, `content/en/team/` |
| veriye başvuran, şemalı yazılar | `content/haberler/_collection.toml` |
| sorgular ve yıllara göre arşiv | `content/haber-arsivi.typ`, `content/rehber/veri.typ` |
| siteyi bilen sayfalar | `content/rehber/site-verisi.typ`, `content/index.typ` |

### Diller

| Ne | Nerede |
|---|---|
| klasörle ya da dosya adıyla ikinci dil | `content/en/`, `content/iletisim.en.typ` |
| dile özel ad ve menüler | `[lang.en]` · `site.toml` |
| arayüze başka sözcükler | `i18n/tr.toml`, `i18n/en.toml` |

### Görünüş

| Ne | Nerede |
|---|---|
| kendi şablonu olan sayfa | `templates/home.html` |
| temanın değiştirilen bir parçası, ikinci menü, `[extra]` | `templates/partials/footer.html` |
| sitenin CSS'i | `assets/css/_site.css` |
| paylaşım görseli ve PDF şablonları | `themes/default/templates/og.typ`, `themes/default/templates/pdf.typ` |

### Betikler

| Ne | Nerede |
|---|---|
| temanın betiği, ortak bir dosyayla | `themes/default/assets/js/`, `tsconfig.json` |
| tek sayfanın betiği, Typst'ten gelen değerlerle | `content/rehber/betikler.typ`, `assets/js/grafik.ts` |
| etkileşimli parçalar, birbiriyle konuşan ikisi, Preact ile biri | `content/rehber/etkilesimli-parcalar.typ`, `assets/islands/` |
| sayfa ve sözcükleri sayıp `/stats.json`'a yazan kanca | `hooks/`, `[hooks]` · `site.toml` |

## Üç görünüş

Aynı sayfalar, üç temayla:

| | Denemek için |
|---|---|
| `themes/default/`: blog ve kılavuzlar için | `typeset dev --open --root examples/showcase` |
| `themes/docs/`: kenar menülü, belgeler için | aynısı, sonuna `--env docs` |
| `themes/guide/`: `default`'un üstüne kurulan küçük bir tema | aynısı, sonuna `--env guide` |

`default` ve `docs` Typeset'in içinde de vardır: `typeset theme add docs` birini sitene koyar. Geliştirildikleri yer bu klasördür. Tema yazmak istersen `themes/guide/` yanında açıkken [kılavuzu oku](../../docs/tr/theme-authoring.md).

## Burada bir şeyi değiştirirsen

Testler bu siteyi `--strict` ile derler; tek bir uyarı onları başarısız yapar.
