[English](README.md) · **Türkçe**

# Typeset

**Typst'te yaz, web sitesi olarak yayımla.**

Typst, güzel belgeler yazmak için sade bir dildir. Typeset aynı dosyalardan kâğıt yerine web sitesi çıkarır: başlık başlık kalır, tablo tablo, formül formül. Tek bir programdır; veritabanı ya da kurulacak başka bir şey istemez.

```typst
#metadata((
  title: "Acele etmeden lehim",
  date: datetime(year: 2026, month: 12, day: 22),
)) <frontmatter>

Önce *kartı* ısıt, lehimi sonra ver.

$ P = I^2 R $
```

Bunu `content/blog/lehim.typ` olarak kaydet: artık `/blog/lehim/` adresinde bir sayfan var. Blog listesine, beslemeye, site haritasına ve aramaya da girdi.

## Beş dakikada

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

Yeni bir terminal aç, sonra:

```sh
typeset create sitem --lang tr
cd sitem
typeset dev --open
```

`content/` içindeki bir dosyayı değiştir, tarayıcı peşinden gelir. Beğendiğinde `typeset build` bitmiş siteyi `dist/` klasörüne yazar; her web sunucusunda çalışır.

Hazır programlar Linux içindir (x86_64 ve ARM64). Docker imajı `ghcr.io/hexionis/typeset` adresinde; istersen [kaynaktan da kurabilirsin](docs/tr/getting-started.md#kaynaktan-kurmak).

## Terminal sana göre değilse

```sh
typeset admin
```

![Panelin düzenleyicisi: solda yazı, sağda sayfanın canlı hâli](docs/images/admin-editor.png)

Panel tarayıcında açılır. Sayfanın gerçek hâli yanındayken yaz, görsel ekle, menüleri düzenle, renkleri değiştir, tek düğmeyle yayımla. Sitenin kendi dosyalarıyla çalışır; panelle metin düzenleyicin arasında istediğin zaman geçebilirsin. [Panel turu](docs/tr/admin.md)

## Neler var?

| | |
|---|---|
| **Herkesin okuyabildiği sayfalar** | Gerçek HTML öğeleri, MathML formüller, SVG çizimler. Açıklaması eksik görseller ve atlanan başlık düzeyleri her derlemede bildirilir. |
| **Hızlı açılan sayfalar** | Görsellerin küçük kopyaları, AVIF, küçültülmüş HTML ve CSS, kalıcı önbelleğe uygun dosya adları. |
| **Sayfanın çevresindeki her şey** | Atom, RSS ve JSON beslemeleri, site haritası, paylaşım görselleri, eski adreslerden yönlendirme, sunucu istemeyen arama. |
| **İstediğin sayfanın PDF'i** | Aynı dosyadan, Typst'in kendi dizgisiyle. |
| **Kırık bağlantı yok** | Her derleme site içindeki bağlantıları denetler. |
| **Kendi görünümün** | İki hazır tema; ayarla, genişlet ya da kendininkini yaz. |
| **Büyümeye yer** | TypeScript, Node.js'siz npm paketleri; Preact, React, Solid, Vue ya da Svelte bileşenleri. |

Typeset blog, belge sitesi, proje tanıtımı ve ders notları için uygundur. Üyelik, sepet ya da forum yapmaz: çıkan sonuç düz dosyalardır.

## Yolunu bul

| Ne yapmak istiyorsun? | Oku |
|---|---|
| ilk sitemi kurmak | [Başlarken](docs/tr/getting-started.md) |
| sayfa, blog, etiket, birden çok dil | [İçerik yazmak](docs/tr/content.md), [Koleksiyonlar](docs/tr/collections.md) |
| liste ve tablo tutmak, onlardan sayfa yapmak | [Veri](docs/tr/data.md) |
| bir ayarı değiştirmek | [Yapılandırma](docs/tr/configuration.md) |
| siteyi tarayıcıdan yönetmek | [Yönetim paneli](docs/tr/admin.md), [sunucuda](docs/tr/admin-server.md) |
| görünümü değiştirmek | [Temalar](docs/tr/themes.md), [Şablonlar](docs/tr/templates.md), [tema yazmak](docs/tr/theme-authoring.md) |
| betik ya da etkileşimli parça eklemek | [Betikler](docs/tr/scripts.md), [Etkileşimli parçalar](docs/tr/islands.md) |
| derlemede kendi programımı çalıştırmak | [Typeset'i genişletmek](docs/tr/extending.md) |
| siteyi internete açmak | [Yayına almak](docs/tr/deploy.md) |
| bir komuta bakmak | [Komutlar](docs/tr/commands.md) |
| neyin değişmeyeceğini bilmek | [Açık yüzey](docs/tr/reference/surface.md), [Neler bozulmaz?](docs/tr/compatibility.md) |

İnceleyebileceğin iki site: [`examples/showcase/`](examples/showcase/) her özelliği kullanır, [`examples/docs/`](examples/docs/) iki dilli bir belge sitesidir.

## Proje

[Değişiklikler](CHANGELOG.tr.md) · [Nasıl çalışır?](docs/tr/how-it-works.md) · [Katkı](CONTRIBUTING.tr.md) · [Güvenlik](SECURITY.tr.md) · [Yol haritası](PLAN.md)

Typeset ücretsizdir; [MIT](LICENSE-MIT) ya da [Apache-2.0](LICENSE-APACHE) lisansından dilediğini seç. Onunla yapılan siteler tamamen sahiplerinindir. İçindeki yazılımların lisansları [`licenses/`](licenses/) klasöründedir.
