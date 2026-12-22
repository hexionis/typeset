[English](../how-it-works.md) · **Türkçe**

# Nasıl çalışır?

Bir cümle yazarsın, kaydedersin ve bir sayfa değişir. Arada olanlar ve neden böyle yapıldığı burada. Typeset'i kullanmak için hiçbirini bilmen gerekmez.

**Bu sayfada:** [Kısaca](#kısaca) · [Parçalar](#parçalar) · [Adım adım bir derleme](#adım-adım-bir-derleme) · [Neden böyle?](#neden-böyle) · [Ne yapmaz?](#ne-yapmaz) · [Kodda nereye bakılır?](#kodda-nereye-bakılır)

## Kısaca

Typst kâğıt için yapıldı. Metni, boyu belli sayfalara çevirir. Bir site tersini ister: başlık, liste ya da alıntı olduğunu bilen, görünüşü tarayıcıya bırakan bir metin.

Bu yüzden Typeset, Typst'e iyi bildiği işi yaptırır, yani dosyanı anlamasını sağlar ve tam sayfa düzeninden önce araya girer. O noktada her şey hâlâ anlamıyla durur: bu bir başlık, bu bir tablo. Typeset bunu HTML olarak yazar. HTML'de anlamı olmayan bir şey, örneğin bir çizim, yine de Typst'in sayfa düzenine gider ve resim (SVG) olarak döner.

```mermaid
flowchart LR
    src[".typ dosyaları"] --> typst["Typst<br/>onları anlar"]
    typst --> conv["Typeset<br/>HTML yazar"]
    typst -. "çizimler" .-> svg["Typst'in düzeni<br/>SVG"]
    svg -.-> conv
    conv --> tpl["Şablonlar<br/>üst kısım, menü, alt kısım"]
    tpl --> dist["dist/<br/>siten"]
    assets["CSS, betikler,<br/>görseller"] --> dist
```

## Parçalar

Yedi parçadan oluşan tek program. Her biri yalnızca bilmesi gerekeni bilir.

| Parça | İşi |
|---|---|
| `typeset-html` | Sayfayı öğelerden bir ağaç olarak tutar, güvenli HTML olarak yazar. Typst'i bilmez |
| `typeset-typst` | Typst'le konuşur: okur, çevirir, çizer, kodu renklendirir. Bunu yapan tek parça |
| `typeset-assets` | CSS, betikler, görseller, npm paketleri |
| `typeset-site` | Bütün siteyi bilir: adresler, koleksiyonlar, diller, şablonlar, beslemeler, arama. Derlemeyi yönetir |
| `typeset-server` | `typeset dev`: dosyaları izler, tarayıcıyı yeniler |
| `typeset-admin` | `typeset admin`: panel |
| `typeset-cli` | Yazdığın komutlar |

## Adım adım bir derleme

1. **Etrafa bak.** `site.toml`'u oku, `content/` içindeki her dosyayı bul, her birine bir adres ver.
2. **İlk geçiş.** Bütün sayfaları aynı anda, işlemcinin bütün çekirdeklerinde derle. Sayfalar henüz birbirini bilmez. Typeset hangilerinin ötekileri sorduğunu not eder.
3. **Dizini çıkar.** Frontmatter'dan: koleksiyonlar, etiketler, çeviriler, seriler.
4. **İkinci geçiş.** Yalnızca soran sayfalar, bu kez yanıtlarla yeniden derlenir. Ana sayfa yazıları böyle listeleyebilir.
5. **Sayfaları bitir.** Başlıklara adres, dipnotlar sona, dosyalar arası bağlantılar sayfalar arası bağlantıya.
6. **Giydir.** Her sayfa şablonuna girer. Liste sayfaları, etiket sayfaları ve beslemeler yapılır.
7. **Çevresindekiler.** CSS ve betikler, görsellerin küçük kopyaları, site haritası, arama, paylaşım görselleri, PDF'ler.
8. **Denetle.** Site içindeki her bağlantı bir yere varmalıdır. Anlatılmamış görseller ve atlanan başlık düzeyleri söylenir.
9. **Değiştir.** Site eskisinin yanına yazılır ve onun yerini en sonda alır. Başarısız bir derleme eski siteye dokunmaz.

Değişmeyen şeyler `.typeset/cache/`'ten alınır. İkinci derleme bu yüzden ilkinden çok daha hızlıdır ve `typeset dev`'de kaydettiğin şey neredeyse anında tarayıcıda görünür.

Aynı dosyalar her bilgisayarda, baytı baytına aynı siteyi verir.

## Neden böyle?

<details>
<summary><b>Neden Typst'in kendi HTML çıktısı kullanılmıyor?</b></summary>

O bir deneme; her sürümde değişebilir ve bu araç siteleri yıllarca taşımak zorunda. Typeset, Typst'in oturmuş çekirdeğini kullanır ve son adımı kendi atar. HTML bölümünden yalnızca sözcükleri ödünç alır, dosyalarında `html.elem` çalışsın diye.
</details>

<details>
<summary><b>Typst'in sürümü neden sabit?</b></summary>

Typeset'in üstüne kurulduğu Typst parçaları açıktır, ama aynı kalacaklarına kimse söz vermez. Bu yüzden tek bir sürüm, programın tek bir parçasında kullanılır; her öğenin HTML'ini karşılaştıran testler başında bekler. Yeni Typst, biri farklara baktıktan sonra ayrı bir değişiklik olarak gelir.
</details>

<details>
<summary><b>Görünüş neden CSS'ten geliyor?</b></summary>

Yeni bir tema, yeni metinler demek olmamalı. Typst'in sayfa düzeni (kenar boşlukları, kâğıdın sütunları, sayfa numaraları) geride kalır. Senin yazdıkların gelir: kalın yazı, bir renk, bir sözcüğün boyu, tablonun çizgileri.
</details>

<details>
<summary><b>Neden MathML?</b></summary>

Tarayıcılar onu okuyabilir; ekran okuyucular ve arama da. MathML'in anlatamadığı formül çizilir.
</details>

<details>
<summary><b>TypeScript neden Node.js'siz?</b></summary>

Siteni derlemek için tek bir program yetmeli. Typeset türler için Microsoft'un kendi TypeScript derleyicisini indirir, dosyaları içindeki rolldown ile birleştirir. Node.js, Bun ya da Deno yalnızca TypeScript'le yazılmış kancalar ve derleyicileri JavaScript olan Vue, Svelte ve Solid için gerekir.
</details>

<details>
<summary><b>Neden eklenti yok?</b></summary>

Eklenti programın içinde çalışır, her sürümde bozulabilir ve "benim bilgisayarımda çalışıyor"a yol açar. Typeset'te her şey hazırdır ve `site.toml`'dan açılır. Kendi adımların için [kancalar](extending.md) var: dosyaları gören, Typeset'in içini hiç görmeyen ayrı programlar. Typst'in kendi `plugin()`'i çalışır, çünkü dilin parçasıdır.
</details>

<details>
<summary><b>Panelin neden veritabanı yok?</b></summary>

Siten panelden uzun yaşamalı. Panel senin düzenleyeceğin dosyaların aynısını düzenler, geçmişlerini git tutar.
</details>

## Ne yapmaz?

- **Kâğıdı taklit etmez.** Sayfa sonu ve sayfa numarası tarayıcıda bir şey ifade etmez. PDF'lerde vardırlar.
- **Sunucunda çalışmaz.** Sonuç dosyalardır. Üyelik, mağaza ya da forum başka bir program ister; ona bağlantı verebilir ya da onu şablona koyabilirsin.
- **Çok yazarı yönetmez.** Panelin tek bir girişi vardır, tek sahip için.
- **Windows'ta ya da macOS'ta çalışmaz.** Typeset Linux için yapılır.

## Kodda nereye bakılır?

| Merak ettiğin | Bak |
|---|---|
| bir öğe nasıl HTML olur | `crates/typeset-typst/src/convert/`; beklenen sonuç `crates/typeset-typst/tests/elements/` |
| derlemede ne olur | `crates/typeset-site/src/build.rs` |
| `@typeset/web` | `crates/typeset-typst/`; paket bir Typst dosyasıdır |
| panelin ekranları | `crates/typeset-admin/ui/` |

Bütün kararların ve neyle tartıldıklarının yazıldığı tasarım kaydı [ARCHITECTURE.md](../ARCHITECTURE.md)'dir. Bir şeyi değiştirmek için: [Katkıda bulunmak](../../CONTRIBUTING.tr.md).

---

[Kılavuz](README.md)
