[English](../commands.md) · **Türkçe**

# Komutlar

Her komutu sitenin klasöründe, yani `site.toml`'un olduğu yerde çalıştır; başka bir yerdeysen `--root yol` ile göster. Bir komutun sonuna `--help` yazınca seçenekleri çıkar.

**Çoğu gün:** yazarken [`dev`](#typeset-dev), bitince [`build`](#typeset-build).

| | |
|---|---|
| **Oluştur** | [`create`](#typeset-create-klasör) · [`new page`](#typeset-new-page-yol) · [`new collection`](#typeset-new-collection-yol) |
| **Çalış** | [`dev`](#typeset-dev) · [`admin`](#typeset-admin) |
| **Bitir** | [`check`](#typeset-check) · [`build`](#typeset-build) · [`preview`](#typeset-preview) |
| **Görünüm** | [`theme add`](#typeset-theme-add-kaynak), [`list`](#typeset-theme-list), [`upgrade`](#typeset-theme-upgrade-ad), [`remove`](#typeset-theme-remove-ad), [`eject`](#typeset-theme-eject-ad-dosya), [`new`](#typeset-theme-new-ad), [`check`](#typeset-theme-check-tema), [`info`](#typeset-theme-info-tema) |
| **Paketler** | [`add`](#typeset-add-paket) · [`remove`](#typeset-remove-paket) · [`install`](#typeset-install) · [`vendor`](#typeset-vendor) |
| **Bakım** | [`doctor`](#typeset-doctor) · [`info`](#typeset-info) · [`clean`](#typeset-clean) |
| **Araçlar** | [`util render`](#typeset-util-render-dosya) · [`util highlight-css`](#typeset-util-highlight-css) |

## Oluştur

### `typeset create <klasör>`

Yeni bir site: ayarlar, ana sayfa, hakkında sayfası ve ilk yazısıyla bir koleksiyon. Klasör yeni ya da boş olmalı.

| Seçenek | Ne yapar |
|---|---|
| `--lang tr` | sitenin dili. Örnekler `tr` için Türkçe, ötekilerde İngilizcedir. Yazılmazsa `en` |
| `--theme <kaynak>` | bir tema kurar ve kullanır: `default`, `docs` ya da [`theme add`](#typeset-theme-add-kaynak)'in aldığı herhangi bir kaynak |

### `typeset new page <yol>`

`content/<yol>.typ` dosyasını yazar: başlık dosya adından gelir, tarih bugündür, `draft: true` vardır. Sayfanın koleksiyonunun [şeması](data.md#koleksiyon-şeması) varsa zorunlu alanlar da dolar: `enum` ve `ref` için ilk seçenek (ötekiler yanındaki yorumda); metinler boş bırakılır. Var olan bir dosyanın üzerine asla yazmaz.

### `typeset new collection <yol>`

`content/<yol>/_collection.toml` ile koleksiyonu listeleyen bir `index.typ` yazar. Var olan bir dosyanın üzerine asla yazmaz.

## Çalış

### `typeset dev`

Siteyi bilgisayarında gösterir ve sana ayak uydurur: her kayıt derlenir, tarayıcı yenilenir, hatalar sayfanın üstünde çıkar. Yalnızca CSS değiştiyse sayfa yerinde durur, sadece kıyafeti değişir. [Temanın](themes.md) dosyaları ve ayarları da izlenir. `dist/`'e hiçbir şey yazmaz.

| Seçenek | Ne yapar |
|---|---|
| `--port 1111` | port; `0` boş bir tane bulur |
| `--host 127.0.0.1` | dinlenen adres. `0.0.0.0` telefonundan bakmanı sağlar; ağdaki herkes de bakabilir |
| `--open` | tarayıcıyı açar |

`development` profilini kullanır. `build`'in seçeneklerinin çoğu burada da çalışır: `--drafts`, `--future`, `--env`, `--offline`, `-j`.

### `typeset admin`

[Yönetim panelini](admin.md) açar: sayfalar, görseller, ayarlar ve yayımlama tarayıcıda, canlı önizlemeyle. `dev` gibi siteyi de sunar. Onu yalnızca bu bilgisayar, terminalde yazan bağlantıyla açabilir.

| Seçenek | Ne yapar |
|---|---|
| `--port 1112` | panelin portu; doluysa boş bir tane |
| `--site-port 1111` | sitenin portu; doluysa boş bir tane |
| `--no-open` | yalnızca bağlantıyı yazar |

`--env`, `--offline`, `--no-hooks` ve `-j` burada da çalışır, `--base-url` çalışmaz. `--env` yazılmazsa önizleme `development`, denetim ve yayımlama `production` profilini kullanır.

[Sunucuda](admin-server.md) paneli bir parola ve tek kullanımlık kod açar:

| Seçenek | Ne yapar |
|---|---|
| `--address https://panel.ornek.com` | panelin tarayıcıdaki adresi; sunucu kipine geçirir |
| `--site-address https://onizleme.ornek.com` | önizlemenin adresi; `--address` ile birlikte verilir |
| `--host 0.0.0.0` | dinlenecek IP: konteynerde `0.0.0.0`, yoksa `127.0.0.1` |
| `--allow-programs` | kancaları çalıştırır; panelden kanca, npm paketi ve tema değiştirmeyi açar |

`typeset admin password` bu parolayı ve kodu belirler. İçeride kim varsa çıkarılır.

## Bitir

### `typeset check`

Her şeyi derler, hiçbir şey yazmaz. Hataları, kırık bağlantıları, erişilebilirlik uyarılarını ve betiklerindeki tür hatalarını görürsün ([`[scripts] typecheck`](configuration.md#scripts)). `--out` dışında `build`'in seçeneklerini alır.

| Seçenek | Ne yapar |
|---|---|
| `--external` | başka sitelere giden bağlantıları da dener. Ağ gerekir; çalışanlar bir gün hatırlanır |

Başka siteye giden kırık bağlantı bir uyarıdır. `--strict` ile denetimi başarısız kılar.

### `typeset build`

Bitmiş siteyi `dist/`'e yazar. Bir hata varsa hiçbir şey yazmaz ve `1` koduyla çıkar.

| Seçenek | Ne yapar |
|---|---|
| `--env <ad>` | profil, `[env.<ad>]`. Yoksa `TYPESET_ENV`, o da yoksa `production` |
| `--drafts`, `--future` | taslakları, ileri tarihli sayfaları da yayımlar |
| `--base-url <adres>` | `site.toml`'dakinden başka bir adres; bir yerde önizlemek için |
| `--out <klasör>` | `dist`'ten başka bir klasör |
| `--strict` | uyarılar da derlemeyi başarısız kılar |
| `--offline` | hiç paket indirmez |
| `--no-hooks` | sitenin [kancalarını](extending.md) çalıştırmaz |
| `--no-cache` | her sayfayı yeniden derler |
| `-j <sayı>` | aynı anda kaç sayfa; yazılmazsa her işlemciye bir tane. Bellek azsa düşür |
| `--timings` | hangi aşama ve sayfa ne kadar sürdü |
| `--report` | her sayfa ne kadar betik yüklüyor: [aşağıda](#betik-raporu) |
| `--format json` | sonucu tek satır JSON yazar, başka programlar için |
| `--system-fonts` | bilgisayarın yazı tiplerini de kullanır. Sonuç o zaman bilgisayara bağlı olur |

#### Betik raporu

`--report` en çok betik yükleyen on sayfayı, sunucunun göndereceği sıkıştırılmış (gzip) boyutla yazar. `--format json` ile bütün sayfalar ve dosyaları `scripts.pages` altındadır.

- **Sayılır:** sayfanın ve şablonun betikleri, ne zaman yüklenirse yüklensin etkileşimli parçaların betikleri ve bunların içe aktardıkları. `later`, sonradan yüklenen parçaların payıdır.
- **Sayılmaz:** bir betiğin sonradan `import()` ile ya da worker olarak istedikleri ve başka sitelerden gelen betikler.

Sınır koymak için: [`[scripts] budget_kb`](configuration.md#scripts).

### `typeset preview`

`dist/`'i internetteki Caddy sunucusunun göstereceği gibi gösterir: yayından önce son bir bakış. Derlemez, izlemez, sayfalara bir şey eklemez.

- Eski adresler (`aliases`) gerçekten yönlendirilir, 301 ile.
- Olmayan bir sayfa kendi dilinin 404 sayfasını (`/en/…` → `en/404.html`), yoksa `404.html`'i gösterir.
- `/yazilar`, `/yazilar/` adresine gider.
- `dist/` yoksa önce derlemeni söyler ve `2` koduyla çıkar.

| Seçenek | Ne yapar |
|---|---|
| `--port 1111`, `--host 127.0.0.1`, `--open` | [`dev`](#typeset-dev)'deki gibi |
| `--out <klasör>` | gösterilecek klasör |

Beslemelerdeki ve paylaşım kartlarındaki tam adresler yine gerçek `base_url`'ini yazar. Sayfalar arası bağlantılar burada çalışır.

## Görünüm

### `typeset theme add <kaynak>`

Bir temayı `themes/<ad>/`'ye kurar ve `typeset.lock`'a yazar. Kaynak `default` ya da `docs` (ikisi de Typeset'le gelir), bir git adresi, bir klasör ya da `.tar.gz` olabilir. [Kurmanın ayrıntısı](themes.md#tema-kurmak)

`--yes` (`-y`) sorulara evet der: site temayı kullanır, npm paketleri eklenir.

### `typeset theme list`

Kurulu temalar: adı, sürümü, nereden geldiği, sitenin hangisini kullandığı ve hangilerinin elle değiştirildiği.

### `typeset theme upgrade <ad>`

Yeni sürümü getirir, neyin değişeceğini gösterir, onaylayınca kurar. [Güncellemenin ayrıntısı](themes.md#temayı-güncellemek)

| Seçenek | Ne yapar |
|---|---|
| `--to <ref>` | git'ten gelen tema için etiket, dal ya da commit: `--to v2.0.0` |
| `--dry-run` | yalnızca neyin değişeceğini gösterir |
| `--yes`, `-y` | sormaz |
| `--force` | temanın dosyalarını değiştirmiş olsan da sürdürür. **O değişiklikler kaybolur** |

### `typeset theme remove <ad>`

Temayı `themes/`'ten ve `typeset.lock`'tan çıkarır. Site ya da başka bir tema onu kullanıyorsa önce sorar; `--yes` sormaz.

### `typeset theme eject <ad> <dosya>`

Temanın bir dosyasını, örneğin `templates/page.html`'i, sitende aynı yere kopyalar. Bundan sonra senin kopyan geçerlidir. Sende olan bir dosyanın üzerine asla yazmaz.

`--extend` bunun yerine temanınkini genişleten, neredeyse boş bir şablon yazar ve doldurabileceğin blokları sıralar.

### `typeset theme new <ad>`

Bir temanın başlangıcı: `theme.toml`, Typeset'inkileri genişleten iki şablon, bir CSS dosyası, İngilizce ve Türkçe sözcükler, bir README. Sitedeyken `themes/<ad>/`'ye, başka yerde `<ad>/`'ye yazar. Yeri `--root <klasör>` ile seçebilirsin. [Tema yazmak](theme-authoring.md)

### `typeset theme check [tema]`

Paylaşmadan önce bir temayı sınar: bir klasör ya da `themes/`'teki bir ad; yazmazsan bulunduğun klasör. Hata ya da uyarı varsa `1` koduyla çıkar. `--offline` ne paket indirir ne TypeScript derleyicisi. [Neyi sınar?](theme-authoring.md#yayımlamadan-önce-denetlemek)

### `typeset theme info [tema]`

Temanın ayarları, README'sine yapıştırabileceğin bir tablo olarak; genişlettiği temalarınkiler de içindedir.

| Seçenek | Ne yapar |
|---|---|
| `--format json` | ayarların bütün bilgisi, JSON olarak |
| `--lang tr` | açıklamaların dili; yazılmazsa temanın ilk dili |

## Paketler

Typeset npm paketlerini kendisi kurar. Node.js gerekmez.

### `typeset add <paket>…`

Paketleri `package.json`'a ekler ve kurar.

```sh
typeset add canvas-confetti
typeset add preact@^11
typeset add -D @types/canvas-confetti
```

Sürüm yazmazsan en yenisi gelir ve `^1.9.4` gibi yazılır. `-D` onu `devDependencies`'e koyar; türler gibi yalnızca geliştirirken gerekenler için.

### `typeset remove <paket>…`

Paketleri `package.json`'dan, kilit dosyasından ve `node_modules/`'dan çıkarır.

### `typeset install`

`package.json`'un istediklerini kurar ve npm'in kendi kilit dosyası olan `package-lock.json`'u yazar; yani npm de onunla çalışabilir. Kilit dosyasındaki sürümler uyduğu sürece değişmez. Her paket özetiyle denetlenir ve `~/.cache/typeset/npm/`'de saklanır. Paketlerin kurulum betikleri (`postinstall` ve benzerleri) hiç çalışmaz. `--offline` yalnızca elde olanları kullanır.

`build` ve `dev` kilit dosyasını hiç değiştirmez. `node_modules/` eksik ya da eskiyse kilit dosyasında ne yazıyorsa onu kurarlar. `package.json` kilit dosyasından yeniyse bu komutu çalıştırmanı isterler.

Sitede `yarn.lock`, `pnpm-lock.yaml` ya da `bun.lock` varsa söz o araçtadır: Typeset `node_modules/`'u bulduğu gibi kullanır.

### `typeset vendor`

Sayfalarının kullandığı Typst paketlerini `vendor/packages/`'a kopyalar; site böylece ağsız derlenir. `--offline` yalnızca bilgisayarda zaten olanları kopyalar. [Ağsız derleme](deploy.md)

## Bakım

### `typeset doctor`

Sayfalar dışında her şeye bakar: `site.toml`, içerik klasörü, şablonlar, çıktının yazılabilirliği, yazı tipleri, paketler, önbellek ve temaların `typeset.lock` ile uyuşup uyuşmadığı. Tuhaf bir şey olduğunda ilk denenecek komut.

### `typeset info`

Typeset, Typst, TypeScript ve rolldown sürümleri, programın hangi tür bilgisayar için derlendiği ve önbellek klasörleri. Sorun bildirirken ekle. `--format json` aynısını JSON verir.

### `typeset clean`

`dist/`'i ve `.typeset/`'i (önbellek) siler. Sitenin klasörü dışında hiçbir şeye dokunmaz.

## Araçlar

### `typeset util render <dosya>`

Bir Typst dosyasının dönüştüğü HTML'i yazar. "Bu neye dönüşüyor?" sorusunun en kısa yanıtı.

### `typeset util highlight-css`

[Kod renklerinin](templates.md#kod-renkleri) CSS'ini yazar.

| Seçenek | Ne yapar |
|---|---|
| `--list` | renk şemalarının adları |
| `--light <şema>`, `--dark <şema>` | kullanılacak şemalar |
| `--light-only` | koyu olanı dışarıda bırakır |

## Çıkış kodları

| Kod | Anlamı |
|---|---|
| `0` | her şey yolunda |
| `1` | derlemede hata var, ya da `--strict` ile uyarı |
| `2` | ayarlarda ya da komutun kendisinde bir yanlışlık var |

## Ortam değişkenleri

| Değişken | Ne yapar |
|---|---|
| `TYPESET_ENV` | `--env` verilmediğinde profil |
| `TYPESET_<AYAR>` | `site.toml`'un bir ayarı: `TYPESET_BASE_URL`, `TYPESET_BUILD__MINIFY=false` ([nasıl](configuration.md#ortam-değişkenleri)) |
| `SOURCE_DATE_EPOCH` | şimdi yerine sabit bir an (Unix saniyesi); birebir yinelenen derlemeler için |
| `NO_COLOR` | renksiz çıktı |

---

[← Sunucuda panel](admin-server.md) · [Kılavuz](README.md) · sonraki: [Açık yüzey →](reference/surface.md)
