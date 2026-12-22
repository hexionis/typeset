[English](../themes.md) · **Türkçe**

# Temalar

Sitenin nasıl görüneceğine tema karar verir. `themes/<ad>/` klasöründe durur, tek satır onu seçer:

```toml
# site.toml
theme = "default"
```

**Bu sayfada:** [Hazır gelen iki tema](#hazır-gelen-iki-tema) · [Kurmak](#tema-kurmak) · [Ayarlamak](#temayı-ayarlamak) · [Tek dosya değiştirmek](#tek-dosya-değiştirmek) · [Güncellemek](#temayı-güncellemek)

Kendininkini mi yapacaksın? [Tema yazmak](theme-authoring.md).

## Hazır gelen iki tema

```sh
typeset create sitem --lang tr --theme docs    # yeni bir site
typeset theme add default                      # var olan site
```

### `default`: blog ve küçük siteler

Üstte menü ve arama, tek ve rahat bir metin sütunu. Etiketli ve sayfalı listeler, okuma süresi, seriler için kutu, ilgili sayfalar ve sonraki yazıya geçiş.

| Ayar | Varsayılan | |
|---|---|---|
| `accent`, `accent_dark` | `"#0b5cad"`, `"#7cb7ff"` | bağlantı ve düğmelerin rengi, açıkta ve koyuda |
| `font` | `"sans"` | ya da `"serif"`, `"mono"`; okurun kendi yazı tipleri, bir şey indirilmez |
| `toc` | `false` | her sayfada içindekiler |
| `list` | `"list"` | ya da `"cards"`; yazı listeleri için |

### `docs`: belge siteleri

Bütün koleksiyonlarının olduğu bir kenar sütunu, geniş bir arama kutusu, sağda sayfanın içindekileri, altta önceki ve sonraki. Küçük ekranda kenar sütunu katlanır.

| Ayar | Varsayılan | |
|---|---|---|
| `accent`, `accent_dark` | `"#0f6b63"`, `"#5fd6c6"` | bağlantıların ve kenar sütunundaki yerinin rengi |
| `font` | `"sans"` | ya da `"serif"`, `"mono"` |
| `sections` | `[]` | kenar sütununun göstereceği koleksiyonlar, bu sırayla; boşsa hepsi. Birden çok dilde her birininkini yaz |
| `toc` | `true` | sağda sayfanın içindekileri |
| `repository` | | projenin koduna bağlantı |
| `edit_url` | | her sayfaya "Bu sayfayı düzenle" ekler: `https://github.com/kullanici/depo/edit/main` |

Kenar sütunu bölümleri `index.typ`'lerinin `weight`'ine, sonra başlığa göre sıralar. Koleksiyon dışındaki sayfalar orada yoktur; onları [menüye](configuration.md#menu) koy.

Sayfaların için üç kutu da onunla gelir:

```typst
#import "@typeset/theme:0.1.0": note, tip, warning
#warning(title: [Önce yedek al])[Bu komut dosya siler.]
```

İki temada da bir sayfa `toc: true` ya da `toc: false` ile kendi kararını verebilir.

## Tema kurmak

```sh
typeset theme add https://github.com/alice/docs-theme.git#v1.2.0
```

| Kaynak | Örneğin |
|---|---|
| hazır gelen | `default`, `docs` |
| git; `#`'ten sonra etiket, dal ya da commit | `https://…/docs-theme.git#v1.2.0`, `git@github.com:alice/docs-theme.git` |
| klasör | `../docs-theme`; hazır birinin adını taşıyorsa `./docs` |
| arşiv | `docs-theme-1.2.0.tar.gz`, `https://…/docs-theme-1.2.0.tar.gz` |

Typeset temayı ve sürümüne uyup uymadığını denetler, `themes/`'e koyar ve iki şey sorar: site onu kullansın mı, gereken npm paketleri eklensin mi? `--yes` ikisine de evet der. Tema bir başkasının üstüne kuruluysa onu da kurmanı söyler.

**Tema, başkasının yazdığı koddur.** Betikleri okurlarının tarayıcısında çalışır. Güvendiklerini kur. Kendi klasörünün dışına yazmaya çalışan arşivler ve 50 MB'ı ya da 10.000 dosyayı aşanlar reddedilir.

### `typeset.lock`

Ne kurduğunun notu: kaynak, sürüm ve bir özet. `themes/` ile birlikte git'e koy, herkes tıpatıp aynı siteyi derlesin. Elle düzenlemen gerekmez.

Typeset her derlemede karşılaştırır. Elle değiştirilmiş bir tema dosyası uyarı verir; eksik bir tema derlemeyi durdurur ve onu geri getirecek komutu yazar. `themes/`'e kendi koyduğun bir klasör not olmadan da çalışır.

### Görmek ve kaldırmak

```sh
typeset theme list
typeset theme remove docs-theme
```

## Temayı ayarlamak

`typeset theme info docs` ayarları sıralar. `site.toml`'a yaz:

```toml
[theme]
name = "docs"

[theme.options]
accent = "#8a3ffc"
repository = "https://github.com/alice/proje"
```

Yanlış yazılan bir ayar derlemeyi durdurur ve satırı gösterir. [Panelde](admin.md) renkleri ve yazı tiplerini, siten yanındayken deneyebilirsin.

## Tek dosya değiştirmek

`themes/` içinde düzenleme yapma: sonraki güncelleme emeğini siler. Bunun yerine sitene aynı adlı bir dosya koy. **Seninki her zaman kazanır.**

```sh
typeset theme eject docs-theme assets/css/style.css
typeset theme eject docs-theme templates/page.html --extend
```

İlki dosyayı kopyalar; artık bakımı sendedir. Şablonlar için ikincisi daha iyidir: yalnızca değiştirdiğin yeri yazarsın, gerisindeki iyileştirmeler sana gelmeye devam eder. Nasıl yapıldığı [Şablonlar](templates.md#bir-parçasını-değiştirmek)'da.

## Temayı güncellemek

```sh
typeset theme upgrade docs-theme --dry-run      # yalnızca bak
typeset theme upgrade docs-theme                # bak, onayla, kur
typeset theme upgrade docs-theme --to v2.0.0    # git'ten başka bir sürüm
```

Hiçbir şey değişmeden önce şunları görürsün:

- yeni, değişmiş ve silinmiş dosyalar,
- sende kendi kopyası olan dosyalardaki değişiklikler, istersen alabilesin diye,
- adı değişen ayarlar (`site.toml`'un yorumlarıyla birlikte senin için güncellenir), yeni ve zorunlu olanlar, artık olmayanlar. Olmayanlardan birini kullanıyorsan önce onu sil.

Temanın dosyalarını elle mi değiştirdin? Güncelleme durur. Değişikliklerini yukarıdaki gibi sitene taşı, sonra `--force` ile yinele.

Bir dala bağlı tema onunla ilerler; etikete bağlı olan `--to` diyene kadar yerinde kalır. Typeset'in yeni sürümü daha yeni `default` ve `docs` getirebilir: `typeset theme upgrade docs`.

---

[← Yapılandırma](configuration.md) · [Kılavuz](README.md) · sonraki: [Şablonlar ve stil →](templates.md)
