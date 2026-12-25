[English](../admin.md) · **Türkçe**

# Yönetim paneli

Dosyaların yerine düğmeler. Panel siteni tarayıcıdan yönetir: sayfanın üstünde yaz, görselleri bırak, menüleri ve ayarları değiştir, yayımla.

Veritabanı yoktur. Orada yaptığın her şey sitenin kendi dosyalarına yazılır; bugün paneli, yarın sevdiğin düzenleyiciyi kullanabilirsin.

![Panelin düzenleyicisi: sayfanın sitedeki hâli, solunda haritası, üstünde düğmeler](../images/admin-editor.png)

**Bu sayfada:** [Aç](#aç) · [Ekranlar](#ekranlar) · [Yazı yaz](#yazı-yaz) · [Yayımla](#yayımla) · [Geri al](#geri-al) · [Kısayollar](#kısayollar) · [Nasıl korunur?](#nasıl-korunur) · [Bir şey ters giderse](#bir-şey-ters-giderse)

## Aç

```sh
cd sitem
typeset admin
```

Tarayıcı açılır. Açılmazsa terminaldeki bağlantıyı kullan; `http://127.0.0.1:1112/?key=…` gibi görünür. Çalışırken terminali açık bırak, bitince `Ctrl+C`'ye bas.

- Bağlantıdaki anahtar her seferinde yenidir. "Panel kilitli" yazıyorsa en yeni bağlantıyı kullan.
- Siten bu sırada <http://127.0.0.1:1111> adresindedir. `typeset dev` gerekmez.
- Taslakları ve ileri tarihli yazıları burada görürsün. Okurların görmez.
- Dil ve açık/koyu görünüm sağ üstteki menüdedir.

Seçenekler: [`typeset admin`](commands.md#typeset-admin). Telefonundan kullanmak için: [sunucuda panel](admin-server.md).

## Ekranlar

| | Orada ne yaparsın? |
|---|---|
| **Site** | Durumu görürsün: yayımlanmayı bekleyenler ve düzeltilmesi gerekenler; çoğunda düzelten bir düğme vardır |
| **Yazılar** | Yazıları görünüşünden tanıyıp bulur, taşır, çevirir, tarih verirsin. Takvim, etiketler ve çöp kutusu üstteki sekmelerdedir |
| **Görseller** | Görsel ekler, anlatır, nerede kullanıldıklarını görürsün |
| **Görünüm** | Tema seçer, siten yanındayken renkleri ve yazı tiplerini denersin. Menüler de burada: sürükleyerek sıralarsın |
| **Veri** | `data/` içindeki tabloları düzenlersin. [Şema](data.md#şemalar) varsa yanlışlar yazarken görünür |
| **Ayarlar** | `site.toml`, form ya da metin olarak; npm paketleri ve kancalar |
| **Yayımla**, sağ üstte | Neyin çıkacağını seçer ve gönderirsin. Derleme raporu ve denetim de burada |

## Yazı yaz

**Yeni yazı**ya ya da `N`'ye bas ve ona bir ad ver. Taslak olarak başlar. Açılan, sayfanın sitendeki hâlidir: yazmak istediğin yere tıkla ve yaz. Bunların hiçbiri için Typst bilmen gerekmez.

- **Birkaç sözcük seç,** küçük bir çubuk çıkar: kalın, eğik, altı çizili, renk, bağlantı, dipnot ve ötekiler. Aynı düğmeler sayfanın üstünde de durur.
- **Ekle** ya da boş satırda `/`, sayfaya bir şey koyar: başlık, liste, renkli kutu, görsel, tablo, kod, formül, kaynak. Bir görseli sayfaya bırakabilir ya da yapıştırabilirsin.
- **Bir tabloya ya da görsele tıkla,** kendi ayarları yanında açılır.
- **Bilgiler**'de başlık, tarih, etiketler, kapak ve adres vardır.
- **Harita** solda, sayfanın tamamını küçük gösterir. Tıklayınca oraya gider, bir bölümü sürükleyince yerini değiştirirsin.
- **Kendine yazdığın notlar** sağda durur. Hiçbir zaman yayımlanmaz.
- **Bir yanlış** sağda, yerinin yanında açıklanır. Typeset çaresini biliyorsa bir düğme çıkar.

Düğmesi olmayan her şey de yerindedir: üstteki **Typst** metnin kendisini, **Yan yana** ikisini birden gösterir. Dokunmadığın yerler harfi harfine aynı kalır.

Sayfa kendiliğinden kaydedilir, yanlış varken bekler. Dosya bu arada başka yerde değiştiyse hangisinin kalacağını sana sorar.

| Üstte ayrıca | |
|---|---|
| Telefon, tablet, geniş | sayfanın o genişlikteki hâli |
| **Aslı** | çeviride: çevirdiğin yazı, seninkinin yanında |
| **⋯** | PDF, taşıma, çoğaltma, çeviri, silme, yayımlanmış hâlleri, kendiliğinden kaydetmeyi açıp kapatma |

### Geçmişe dön

Alttaki şeritte, yazıda çalıştığın her zaman için bir çubuk vardır. Birine tıkla: yazının o günkü hâlini ve nelerin değiştiğini görürsün. İstersen tek paragrafı, istersen tamamını geri al.

Bu hâller bilgisayarında, `.typeset/admin/history/` içindedir. Yayımlanmış olanlar **⋯** altındadır.

Hazır mı? **Bilgiler**'i aç, **Taslak**'ı kapat ve yayımla.

## Yayımla

Panel değişikliklerini sitenin git deposuna gönderir. Sunucun onları oradan alır; nasıl kurulduğu [Yayına almak](deploy.md)'ta.

Gidecekleri seç ve düğmeye bas:

1. **Denetim.** Site yalnızca seçtiklerinle derlenir. Bir yanlış varsa burada durur ve hiçbir şey olmamıştır.
2. **Not.** Geçmiş için, neyin değiştiğini anlatan bir satır. Panel bir tane önerir.
3. **Gönderme.** Depoya gider.
4. **Sunucu,** istersen: ona yeni bir şey olduğu söylenir.

Bilmende yarar var:

- Taslaklar, yanlışı olan yazılar ve gizli görünen dosyalar (`.env`, `*.key`, `*.pem`) senin yerine seçilmez.
- Depoda sende olmayan bir şey varsa önce **Oradakileri al**'a bas. Panel onun üstüne asla yazmaz.
- **Önceki yayımlar**dan birine dönebilirsin. Bu da yeni bir yayımdır; dosyaların olduğu gibi kalır, sonraki değişiklikler bekler.
- Tek bir yazının eski hâlini geri getirmek için onu aç ve **⋯ → Yayımlanmış hâlleri**'ni seç.
- Git burada parola soramaz. Terminalde `git push` çalışıyorsa panelde de çalışır.

### Sunucuya haber vermek

Bazı sunucular depoyu izlemez. **Sunucuya haber ver**'e bas ve bunun için verdiği adresi (deploy webhook) yapıştır. Coolify'da: uygulaman, **Webhooks**, **Deploy Webhook** ve bir API anahtarı.

O adres gizlidir. Yalnızca senin okuyabildiğin `.typeset/admin/secrets.toml`'da kalır, git'e gitmez ve bir daha gösterilmez. `TYPESET_DEPLOY_HOOK` da aynı işi görür.

## Geri al

`Ctrl Z` ya da alttaki bildirimin düğmesi kaydettiklerini geri alır: silme, taşıma, etiketler, ayarlar. Paneli kapatana kadar çalışır. Silinen yazılar ve görseller, sen boşaltana kadar çöp kutusunda bekler.

İki şey geri alınamaz ve önce sana sorulur: çöp kutusunu boşaltmak ve tema silmek.

## Kısayollar

| Tuş | |
|---|---|
| `Ctrl K` | her şeyi bul ya da yap: yazılar, içlerindeki sözcükler, ekranlar, ayarlar, işlemler |
| `N` | yeni yazı |
| `G`, sonra bir harf | ekrana gider: `S` Site, `Y` Yazılar, `G` Görseller, `N` Görünüm, `V` Veri, `A` Ayarlar, `E` Etiketler, `M` Menüler, `P` Yayımla |
| `Ctrl Z` | son işlemi geri alır; yazarken metni |
| `Ctrl S` | kaydet |
| `Ctrl B`, `Ctrl I`, `Ctrl U`, `Ctrl K` | seçtiğin sözcükler için kalın, eğik, altı çizili, bağlantı |
| boş satırda `/` | bir şey ekle |
| `Esc`, sonra `Tab` | yazıdan çık, düğmelere geç |
| `Ctrl .`, `F8` | Typst metninde: bu satırı düzelt, sonraki yanlış |
| `?` | hepsi |

Harfler panelin diline uyar ve sen yazarken çalışmaz. `?` listesinden kapatabilirsin.

## Nasıl korunur?

Paneli kullanan kişi siteni değiştirebilir ve [kancalar](extending.md) yoluyla bilgisayarında program çalıştırabilir. Bu yüzden:

- **Onu yalnızca bu bilgisayar açabilir.** Tünelle ya da vekil sunucuyla internete koyma; başka adla gelen istekleri reddeder. Bunun için [parolalı hâli](admin-server.md) var.
- **Terminaldeki anahtarı ister.** Bağlantıyı kimseye verme.
- **Başka siteler onu kullanamaz,** kendi içlerinde de gösteremez.
- **Sitenin kendi betikleri onu göremez.** Önizleme başka bir adrestedir.
- **Yalnızca sitenin dosyalarını açar.** `.git/`, `.typeset/`, `node_modules/`, gizli dosyalar ve dışarı çıkan bağlantılar kapalıdır.

Temalar ve paketler başkalarının programlarıdır. Güvendiklerini kur. Dahası [güvenlik politikasında](../../SECURITY.tr.md).

Panelin kendi kullandığı adresler (`/api/v1/`) haber verilmeden değişir. Üzerine bir şey kurma.

## Bir şey ters giderse

| Gördüğün | Yap |
|---|---|
| "Panel kilitli" | Terminaldeki en yeni bağlantıyı aç |
| "Program yanıt vermiyor" | Terminal kapanmış. `typeset admin`'i yeniden çalıştır |
| "Bu site bir git deposunda değil" | Sitenin klasöründe `git init` çalıştır ve bir uzak depo ekle |
| "Git adınızı bilmiyor" | Ekrandaki iki komutu bir kez çalıştır |
| "Depoya ulaşılamadı" | Terminalde `git push` dene. Parola isterse bir SSH anahtarı ya da git'in parola yöneticisini kur |

---

[← Yayına almak](deploy.md) · [Kılavuz](README.md) · sonraki: [Sunucuda panel →](admin-server.md)
