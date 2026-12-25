[English](../../reference/surface.md) · **Türkçe**

# Açık yüzey

Güvenebileceğin bütün adlar, tek yerde. Bu sayfa bakıp bulmak içindir; kılavuzlar anlatır.

**Burada yazan her şey kararlıdır.** Adı ve anlamı, [söz verildiği gibi](../compatibility.md), bütün 1.x sürümlerinde aynı kalır. *Kapsam dışı* olanlar sonda, [Söze dahil değil](#söze-dahil-değil) altında. Testler İngilizce sayfadaki listeleri programla karşılaştırır, bu sayfa da aynı satırları taşır.

**Bu sayfada:** [Komutlar](#komutlar) · [Çıkış kodları](#çıkış-kodları) · [Ortam değişkenleri](#ortam-değişkenleri) · [Klasörler ve dosyalar](#klasörler-ve-dosyalar) · [Kancalar](#kancalar) · [`site.toml`](#sitetoml) · [`theme.toml`](#themetoml) · [`typeset.lock`](#typesetlock) · [`_collection.toml`](#_collectiontoml) · [`_from_data.toml`](#_from_datatoml) · [Şemalar](#şemalar) · [Frontmatter](#frontmatter) · [`@typeset/web`](#typesetweb) · [Şablonlar](#şablonlar) · [Betikler](#betikler) · [Çıktı](#çıktı)

## Komutlar

[Kılavuz](../commands.md)

| Komut | |
|---|---|
| `typeset create <klasör> [--lang] [--theme]` | site yapar |
| `typeset new page <yol>`, `typeset new collection <yol>` | ona ekler |
| `typeset dev` | çalışırken gösterir |
| `typeset admin [--port] [--site-port] [--no-open]` | [paneli](../admin.md) açar |
| `typeset admin [--address] [--site-address] [--host] [--allow-programs]`, `typeset admin password` | [sunucuda](../admin-server.md) panel |
| `typeset check`, `typeset build`, `typeset preview` | denetler, derler ve sonucu gösterir |
| `typeset theme add`, `list`, `remove`, `upgrade`, `eject` | tema kullanmak için |
| `typeset theme new`, `check`, `info [--format md\|json]` | tema yapmak için |
| `typeset add`, `remove`, `install`, `vendor` | npm ve Typst paketleri |
| `typeset info [--format json]`, `typeset doctor`, `typeset clean` | bakım |
| `typeset util render`, `typeset util highlight-css` | araçlar |

`--format json` çıktısının alanları da kararlıdır.

## Çıkış kodları

| Kod | |
|---|---|
| `0` | her şey yolunda |
| `1` | derleme başarısız ya da `--strict` ile uyarı var |
| `2` | ayarlarda ya da komut satırında yanlış |

## Ortam değişkenleri

| Ad | |
|---|---|
| `TYPESET_ENV` | [profil](../configuration.md#profiller-envad) |
| `TYPESET_<AYAR>` | herhangi bir ayar: `TYPESET_BUILD__MINIFY` |
| `TYPESET_DEPLOY_HOOK` | panelin yayımı haber verdiği adres. Ayar değildir |
| `SOURCE_DATE_EPOCH` | derlemenin anı, sabitlenmiş |
| `NO_COLOR` | terminalde renk olmaz |

## Klasörler ve dosyalar

| Yol | |
|---|---|
| `site.toml` | ayarlar |
| `content/` | sayfalar (`.typ`) ve görselleri |
| `content/**/_collection.toml` | bir koleksiyon |
| `content/**/_from_data.toml`, `_item.typ` | veriden sayfalar |
| `data/` | veri dosyaları: `.toml`, `.json`, `.yaml`, `.yml`, `.csv` |
| `data/**/<ad>.schema.toml` | birinin şeması |
| `templates/` | şablonların |
| `assets/` | CSS, TypeScript, görseller, sitenin yazı tipleri |
| `static/` | olduğu gibi kopyalanan dosyalar |
| `i18n/` | arayüz sözcükleri |
| `themes/<ad>/` | temalar: `theme.toml`, `templates/`, `assets/`, `i18n/`, `static/`, `data/`, `typst/lib.typ` |
| `typeset.lock` | hangi temaların kurulduğu |
| `fonts/` | Typst için yazı tipleri |
| `vendor/packages/` | yanına alınan Typst paketleri |
| `package.json`, `package-lock.json`, `node_modules/` | npm paketleri |
| `tsconfig.json` | TypeScript ayarları |
| `dist/` | biten site |

## Kancalar

[Kılavuz](../extending.md)

| Ad | |
|---|---|
| `TYPESET_ROOT` | sitenin klasörü; kanca orada çalışır |
| `TYPESET_OUT` | boş bir klasör; koyduğun siteye katılır |
| `TYPESET_DIST` | biten site, okumak için. Yalnızca `post_build`'de |
| `TYPESET_BASE_URL` | sitenin adresi |
| `TYPESET_ENV` | profil |
| `TYPESET_DEV` | `typeset dev`'de `1`, yoksa `0` |
| `TYPESET_CHANGED` | `typeset dev`'de değişen dosyalar, her satırda biri; tam derlemede boş |
| `--no-hooks` | kancaları dışarıda bırakır |
| `typeset/hooks` modülü | `write`, `distFiles`, `readDist`, `changed`, `root`, `outDir`, `distDir`, `baseUrl`, `env`, `dev` |
| `.typeset/cache/hooks/typeset-hooks.d.ts` | türleri, düzenleyicin için |

## `site.toml`

[Kılavuz](../configuration.md). Her biri bir profilde ya da ortam değişkeniyle de verilebilir.

| Anahtar | Tür | |
|---|---|---|
| `schema_version` | tam sayı | `1` |
| `title` | metin | sitenin adı |
| `author` | metin | alışılmış yazar |
| `base_url` | adres | sitenin yeri |
| `default_lang` | metin | ana dil |
| `languages` | metinler | bütün diller |
| `theme` | metin ya da tablo | tema |
| `theme.name` | metin | adı, tablo biçiminde |
| `theme.options` | tablo | ayarları |
| `menu` | tablo | menüler, adıyla |
| `menu.<ad>[].title` | metin | maddede yazan |
| `menu.<ad>[].url` | metin | gittiği yer |
| `menu.<ad>[].weight` | tam sayı | yeri |
| `menu.<ad>[].children` | liste | altındaki maddeler |
| `lang` | tablo | tek dile özel ayarlar |
| `lang.<dil>.title` | metin | sitenin o dildeki adı |
| `lang.<dil>.menu` | tablo | menüleri |
| `taxonomies` | tablo | gruplar |
| `taxonomies.<ad>.feed` | evet/hayır | her terime besleme |
| `taxonomies.<ad>.paginate` | tam sayı | bir sayfadaki yazı |
| `taxonomies.<ad>.title` | metin ya da her dile bir tane | insanların gördüğü ad |
| `taxonomies.<ad>.renamed` | tablo | eski terim → yeni terim |
| `build` | tablo | neyin derleneceği |
| `build.minify` | evet/hayır | HTML ve CSS'i küçültmek |
| `build.pdf` | evet/hayır | PDF'ler |
| `build.search` | evet/hayır | arama |
| `build.og_images` | evet/hayır | paylaşım görselleri |
| `build.drafts` | evet/hayır | taslakları yayımlamak |
| `build.future` | evet/hayır | ileri tarihlileri yayımlamak |
| `build.sitemap` | evet/hayır | `sitemap.xml` |
| `build.robots` | evet/hayır | `robots.txt` |
| `build.not_found` | evet/hayır | 404 sayfaları |
| `build.math` | `"mathml"`, `"svg"` | formüllerin nasıl yazılacağı |
| `build.related` | tablo | `by`, `limit` |
| `build.reading_speed` | tam sayı ya da her dile bir tane | dakikada sözcük |
| `images` | tablo | görseller |
| `images.widths` | tam sayılar | kopyaların genişliği |
| `images.avif` | evet/hayır | AVIF kopyalar |
| `images.quality` | 1 ile 100 arası | kaliteleri |
| `feeds` | tablo | beslemeler |
| `feeds.formats` | liste | `atom`, `rss`, `json` |
| `feeds.limit` | tam sayı | kaç yazı |
| `seo` | tablo | paylaşım |
| `seo.image` | metin | alışılmış görsel |
| `seo.twitter` | metin | sitenin X adı |
| `scripts` | tablo | betikler |
| `scripts.minify` | evet/hayır | betikleri küçültmek |
| `scripts.env` | tablo | `import.meta.env` değerleri |
| `scripts.typecheck` | `"auto"`, `"always"`, `"off"` | tür hatası derlemeyi ne zaman durdurur |
| `scripts.budget_kb` | tam sayı | bu boyutun üstünde uyarır |
| `scripts.integrity` | evet/hayır | özetler |
| `hooks` | tablo | kancalar |
| `hooks.pre_build` | komutlar | derlemeden önce |
| `hooks.post_build` | komutlar | sonra |
| `hooks.timeout` | saniye | her biri için |
| `hooks.runtime` | `"auto"`, `"node"`, `"bun"`, `"deno"` | `.ts` ve `.js`'yi ne çalıştırır |
| `extra` | tablo | kendi değerlerin |
| `env` | tablo | profiller: `[env.<ad>]` |

## `theme.toml`

[Kılavuz](../theme-authoring.md#themetoml)

| Anahtar | Tür | |
|---|---|---|
| `schema_version` | tam sayı | `1` |
| `name` | metin | klasörle aynı |
| `version` | sürüm | `1.2.0` |
| `typeset` | sürümler | neyle çalıştığı |
| `description`, `license`, `authors`, `homepage` | metin; `authors` liste | hakkında |
| `extends` | metin | üstüne kurulduğu tema |
| `languages` | metinler | `i18n/` dilleri |
| `npm` | tablo | gereken paketler |
| `options` | tablo | ayarları, `[options.<ad>]`; [Şemalar](#şemalar)'a bak |

## `typeset.lock`

[Kılavuz](../themes.md#typesetlock). `typeset theme` yazar; oku, düzenleme.

| Anahtar | |
|---|---|
| `version` | `1` |
| `[[theme]]` | kurulu her tema için bir tane, ad sırasıyla |
| `name`, `version` | hangisi |
| `source` | nereden; hazır gelen için `typeset:<ad>` |
| `ref`, `commit` | istediğin etiket ya da dal, ve commit |
| `hash` | özet, `blake3:…` |

## `_collection.toml`

[Kılavuz](../configuration.md#koleksiyon-ayarları-_collectiontoml)

| Anahtar | Tür | |
|---|---|---|
| `title` | metin | liste sayfasının başlığı |
| `sort_by` | `"date"`, `"weight"`, `"title"` | neye göre sıralı |
| `order` | `"asc"`, `"desc"` | hangi yönde |
| `paginate` | tam sayı | bir sayfadaki yazı |
| `template` | metin | liste sayfasının şablonu |
| `feed` | evet/hayır | beslemeler |
| `schema` | tablo | alanlara kurallar |

## `_from_data.toml`

[Kılavuz](../data.md#veriden-sayfa)

| Anahtar | Tür | |
|---|---|---|
| `data` | metin | veri dosyası; `{lang}` dilin yerini tutar |
| `items` | metin | listenin içindeki yeri |
| `slug` | metin | adresin alanı ya da metin içinde `{alan}` |
| `lang` | metin | dilin yazdığı alan |
| `template` | metin | sayfanın Typst dosyası; normalde `_item.typ` |
| `draft` | metin | taslağı belirten alan |
| `filter` | tablo | yalnızca bu değerleri olan kayıtlar |
| `fields` | tablo | sayfanın alanı = kaydın alanı ya da metin içinde `{alan}` |

## Şemalar

[Kılavuz](../data.md#şemalar). `_collection.toml`'da, `data/<ad>.schema.toml`'da ve temanın `[options]`'ında kullanılır.

| | |
|---|---|
| Türler | `string`, `int`, `float`, `bool`, `date`, `datetime`, `enum`, `color`, `url`, `image`, `markup`, `list`, `object` |
| Türler, tema ayarlarında yok | `page`, `ref` |
| Anahtarlar | `type`, `required`, `default`, `min`, `max`, `pattern`, `values`, `items`, `fields`, `to`, `key`, `label`, `description`, `deprecated`, `renamed_from` |
| Yalnızca sayfalar ve veri için | `strict` |
| Yalnızca tema ayarları için | `css` |

## Frontmatter

[Kılavuz](../content.md#sayfa-hakkında-frontmatter). Kendi alanlarını ekleyebilirsin; `page.frontmatter`'da olurlar.

| Alan | Tür | |
|---|---|---|
| `title` | metin | |
| `summary` | metin | hakkında bir cümle |
| `date` | `datetime` | yayım günü |
| `updated` | `datetime` | son değişiklik |
| `draft` | evet/hayır | yayımlanmaz |
| `noindex` | evet/hayır | aramada bulunmaz |
| `weight` | tam sayı | koleksiyondaki yeri |
| `series_order` | tam sayı | serideki yeri |
| `menu` | metin, tablo ya da liste | katıldığı menüler: `name`, `weight`, `title`, `parent` |
| `tags` | metin ya da liste | |
| `categories` | metin ya da liste | |
| `aliases` | metin ya da liste | eski adresler |
| `author` | metin ya da liste | |
| `template` | metin | başka bir şablon |
| `slug` | metin | adresin son parçası |
| `lang` | metin | dil |
| `translation_key` | metin | çevirileri birbirine bağlar |
| `image` | metin | paylaşım görseli |
| `canonical` | metin | bu bir kopyaysa aslının adresi |
| `pdf` | evet/hayır | PDF'i olsun mu |
| `scripts` | metin ya da liste | bu sayfanın betikleri |
| `islands_load` | metin | [etkileşimli parçalarının](../islands.md#ne-zaman-yüklenir) ne zaman yükleneceği |

`[taxonomies]`'deki her grup da bir alandır: örneğin `series`.

## `@typeset/web`

[Kılavuz](../web-package.md). `#import "@typeset/web:0.1.0": …`

| Ad | |
|---|---|
| `site` | sitenin ayarları ve `site.theme` |
| `page` | `page()`: bu sayfa |
| `pages` | `pages(collection, lang, taxonomy, term, named, where, sort, limit, offset)` |
| `group-by` | gruplar: `name`, `date`, `url`, `pages` |
| `menu` | `menu("main", lang)`: `title`, `url`, `children`, `current`, `active` |
| `collection` | bir koleksiyon, sırasıyla |
| `terms` | bir grubun terimleri |
| `page-link` | dosyayla bağlantı |
| `class` | sınıfı olan bir `<div>` ya da `<span>` |
| `raw-html` | denetlenmeyen HTML |
| `as-svg` | içerik, çizim olarak |
| `script` | betik yükler |
| `data` | ona değer verir |
| `data-file` | veri dosyası okur |
| `item` | kayıt, `_item.typ`'de |
| `island` | etkileşimli bir parça: `props`, `load`, `margin`, `timeout`, `inline`, `id`, `class`, `tag` |
| `pdf-template` | hazır PDF düzeni |

Temanın yardımcıları: kullanılan için `@typeset/theme:0.1.0`, üstüne kurulduklarından biri için `@typeset/theme-<ad>:0.1.0`.

## Şablonlar

[Kılavuz](../templates.md)

**Şablonun bildiği adlar:** `site`, `theme`, `page`, `pages`, `lang`, `home`, `collections`, `sections`, `taxonomies`, `feeds`, `collection`, `paginator`, `taxonomy`, `term`, `data`, `search` (arama kapalıysa boş). [İçlerindekiler](../templates.md#şablon-neleri-bilir) de kararlıdır; `page.related`, `page.series`, `page.previous`, `page.next` ve `page.backlinks` dahil.

| Fonksiyon | |
|---|---|
| `url(path, absolute=false)` | bir adres |
| `asset(path)` | `assets/` içindeki bir dosyanın adresi |
| `script(path)` | bir betik |
| `island(path, props={}, load="load", margin, timeout, id, class, tag, body)` | etkileşimli bir parça |
| `pages(collection, lang, taxonomy, term, named, where, sort, limit, offset)` | bazı sayfalar |
| `t(key)` | bir arayüz sözcüğü |
| `… \| date(format)` | yazıya dökülmüş tarih |
| `… \| group_by(key)` | gruplanmış sayfalar |

minijinja'nın getirdikleri de (`length`, `items`, `default`, …) çalışır.

| Dosya | |
|---|---|
| `base.html`, `page.html`, `collection.html`, `taxonomy.html`, `term.html`, `404.html` | Typeset'in şablonları. `base.html`'de `head` ve `main` blokları var |
| `typeset/head.html` | `<head>`'e girmesi gerekenler |
| `typeset/search.html` | arama kutusu |
| `@theme/<ad>` | temanın dosyası |
| `@theme:<tema>/<ad>` | altındaki bir temanınki |
| `@typeset/<ad>` | Typeset'in dosyası |

`@` ile başlayan adlar ayrılmıştır.

**Hazır sözcükler:** `not_found.title`, `not_found.text`, `not_found.home`, `pdf.link`, `months.long`, `months.short`.

## Betikler

[Betikler](../scripts.md), [etkileşimli parçalar](../islands.md)

| Modül | |
|---|---|
| `"typeset"` | `data`, `theme`, `hydrate`, `channel`; türler `Island`, `IslandContext`, `Channel`, `PageData`, `Collections`, `CollectionPage` |
| `"typeset/data/<ad>"` | bir veri dosyası, türleriyle |
| `"typeset/islands/preact"`, `react`, `solid`, `vue`, `svelte` | `mount(component, mapProps?)` |
| `"typeset/islands/element"` | `mount(tag, mapProps?)`, `define(tag, init)` |

`assets/` içindeki `.vue` ve `.svelte` dosyaları, adları `_` ile başlamıyorsa etkileşimli parçadır. CSS'in için: `data-island`, `data-island-ready`, `data-island-error`.

## Çıktı

- Sayfaların, beslemelerin, site haritasının ve PDF'lerin adresleri.
- [Sınıf adları](../templates.md#sınıf-adları): `math`, `frame`, `footnotes`, `hl-*`, …
- `_redirects.caddy`'nin biçimi.

## Söze dahil değil

Bunlar her an değişebilir. Üzerlerine bir şey kurma.

| | |
|---|---|
| Mesajların cümleleri | onun yerine çıkış kodunu ya da `--format json`'ı oku |
| `.typeset/` | [Kancalar](#kancalar) altında adı geçen tek dosya dışında |
| `/assets/` altındaki dosya adları | `asset()` kullan |
| `/assets/typeset/`, `data-typeset-script`, `typeset-data-<ad>` | |
| `data-island`'ın değeri; `data-load`, `data-margin`, `data-timeout`, `data-props`, `typeset-props-…` | |
| Typeset'in kendi şablonlarındaki HTML | bloklarının üstüne kur ya da onları sar |
| `__` ile başlayan şablon değişkenleri, `@typeset/web`'de `_` ile başlayan adlar | |
| Panelin ekranları ve `/api/v1/`'i | |

---

[← Komutlar](../commands.md) · [Kılavuz](../README.md) · sonraki: [Neler bozulmaz? →](../compatibility.md)
