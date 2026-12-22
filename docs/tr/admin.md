[English](../admin.md) · **Türkçe**

# Yönetim paneli

*[English →](../admin.md)*

Panel, sitenizi tarayıcıdan yönetmenizi sağlar: yazıları canlı önizlemeyle yazar, görsel ekler, menüleri ve ayarları değiştirir, siteyi yayımlarsınız. Hepsi terminalde yaptığınız işlerin aynısıdır: panel sitenin dosyalarını (`.typ`, `site.toml`, `data/`) değiştirir, kendi veritabanı yoktur. Bir gün panelden, ertesi gün kendi düzenleyicinizden çalışabilirsiniz.

![Panelin düzenleyicisi: solda yazı, sağda canlı önizleme](../images/admin-editor.png)

## Açmak

```sh
cd sitem
typeset admin
```

Panel tarayıcıda açılır. Açılmazsa terminalde yazan bağlantıya (`http://127.0.0.1:1112/?key=…`) tıklayın. Terminal açık kaldıkça panel çalışır; durdurmak için `Ctrl+C`.

- Bağlantıdaki anahtar panelin kilididir ve her açılışta değişir. "Panel kilitli" yazısını görürseniz terminaldeki yeni bağlantıyı açın.
- Site aynı anda <http://127.0.0.1:1111> adresinde çalışır; ayrıca `typeset dev` gerekmez.
- Taslaklar ve ileri tarihli yazılar burada görünür, yayımlanan sitede görünmez.
- Dil (Türkçe, İngilizce) ve açık/koyu görünüm alttaki şeritten değişir.

Seçenekler: [Komutlar](commands.md#typeset-admin).

## Ekranlar

| Ekran | Ne yapılır |
|---|---|
| **Pano** | Sitenin durumu: bekleyen değişiklikler, bütün sayfalar, düzeltilecekler. Çoğu sorun yanındaki düğmeyle düzelir |
| **İçerik** | Yazıları aramak, süzmek, taşımak, çevirmek, takvimde tarihini değiştirmek; silinenler çöp kutusunda |
| **Medya** | Görsel yüklemek, alt metin yazmak, nerede kullanıldığını görmek |
| **Veri** | `data/` dosyaları tabloda; şeması varsa hatalar yazarken görünür |
| **Etiketler** | Ad değiştirmek, birleştirmek, silmek; yazılar birlikte güncellenir |
| **Menüler** | Her dilin menüsünü sürükleyerek sıralamak |
| **Görünüm** | Tema seçmek, renk ve yazı tipini canlı önizlemeyle değiştirmek |
| **Ayarlar** | `site.toml` form ya da metin olarak; npm paketleri ve kancalar |
| **Yayımla** | Değişiklikleri seçip siteye göndermek; derleme raporu ve denetim |

## Bir yazıyı yazmak

1. **Yeni yazı**ya basın (ya da `N`), adını ve yerini seçin. Yazı taslak olarak açılır.
2. Solda yazın, sağda sayfanın sitedeki hâlini görün. Kaydetmeniz gerekmez, önizleme yazdıkça değişir.
3. Başlık, tarih, etiket ve kapak **Bilgiler** formundadır; metnin geri kalanına dokunmaz.
4. Görsel, bağlantı, tablo, formül, kod ve dipnot düğmelerle eklenir. Görseli yazının içine sürükleyebilir ya da yapıştırabilirsiniz.
5. Hata satırın altında yazar. Çözümü biliniyorsa düzelten bir düğmesi vardır (`Ctrl .`).

Yazı otomatik kaydedilir; hata varken bekler. Dosya bu arada başka yerde değiştiyse üstüne yazılmaz, hangisinin kalacağı sorulur.

Hazır olunca **Taslak** işaretini kaldırın ve yayımlayın.

## Yayımlamak

Panel siteyi `git` ile yayımlar: değişiklikleri sitenin deposuna gönderir, sunucunuz (Coolify, Netlify, GitHub Pages…) oradan alır. Sunucuyu kurmak: [Yayına almak](deploy.md).

**Yayımla** ekranında gidecekleri seçin ve düğmeye basın. Dört adım sırayla çalışır:

1. **Denetim:** site yalnızca seçtiklerinizle derlenir. Hata varsa burada durur ve hiçbir şey değişmez.
2. **Not:** seçilenler bir commit olur; geçmişte bu not görünür. Panel bir not önerir.
3. **Gönderme:** commit depoya gönderilir.
4. **Sunucu** (isteğe bağlı): sunucuya yeni sürümü alması söylenir.

Bilmeniz gerekenler:

- Taslaklar, hatalı yazılar ve adı gizli bilgi taşıdığını gösteren dosyalar (`.env`, `*.key`, `*.pem`) kendiliğinden seçilmez.
- Depoda bu bilgisayarda olmayan değişiklik varsa üstüne yazılmaz; önce **Oradakileri al**. Zorla gönderme hiç yapılmaz.
- **Önceki yayımlar**dan birine dönülebilir. Dönüş de yeni bir yayımdır, bilgisayardaki yazılara dokunmaz. Sonraki değişiklikler yeniden "bekleyen" olur.
- Tek bir yazının eski hâli için düzenleyicinin altındaki **geçmişi** bağlantısını açın.
- Git parola soramaz. Bir kez terminalden `git push` yapabiliyorsanız panel de yapabilir.

### Sunucuya haber vermek

Sunucunuz depoyu kendisi izlemiyorsa **Sunucuya haber ver**e basıp dağıtım adresini (*deploy webhook*) yapıştırın. Coolify'da: uygulama → *Webhooks* → *Deploy Webhook*; anahtar olarak bir API anahtarı. Adrese her yayımdan sonra bir `POST` isteği gider.

Adres gizlidir: `.typeset/admin/secrets.toml` dosyasında (yalnızca siz okuyabilirsiniz) durur, git'e girmez ve panelde bir daha gösterilmez. Dosya yerine `TYPESET_DEPLOY_HOOK` ortam değişkeni de kullanılabilir.

## Geri almak

Kaydedilen her değişiklik (silme, taşıma, toplu etiketleme, ayar) alttaki bildirimden ya da `Ctrl Z` ile geri alınır. Panel kapanınca bu liste silinir. Silinen yazı ve görseller çöp kutusunda (`.typeset/admin/trash/`) siz boşaltana kadar durur; `typeset clean` ona dokunmaz.

Geri alınamayanlar önceden sorulur: çöp kutusunu boşaltmak ve tema silmek.

## Kısayollar

| Tuş | Ne yapar |
|---|---|
| `Ctrl K` | Bul ya da yap: yazılar, yazıların içi, ekranlar, ayarlar, işlemler |
| `N` | Yeni yazı |
| `G` ve bir harf | Ekrana gider: `P` Pano, `I` İçerik, `M` Medya, `V` Veri, `E` Etiketler, `N` Menüler, `G` Görünüm, `A` Ayarlar, `Y` Yayımla |
| `Ctrl Z` | Son işlemi geri alır (yazarken metni) |
| `Ctrl S`, `Ctrl .`, `F8` | Kaydet, satırdaki hatayı düzelt, sonraki hata |
| `?` | Bütün kısayollar |

Harfler panelin diline göre değişir ve yazı alanında çalışmaz; `?` listesinden kapatılabilir.

## Güvenlik

Paneli kullanabilen kişi sitenin dosyalarını değiştirebilir; kancalar yoluyla bilgisayarınızda program da çalıştırabilir. Bu yüzden:

- **Yalnızca bu bilgisayardan açılır** (`127.0.0.1`). Aynı ağdaki başka bir cihaz ulaşamaz. Bu hâliyle bir tünel ya da vekil sunucuyla dışarı açmayın: başka bir adla gelen istekleri reddeder. Telefondan ya da başka yerden kullanmak için paneli parolayla açılan [sunucu kipinde](admin-server.md) çalıştırın.
- **Anahtar ister.** Her açılışta rastgele üretilir, yalnızca terminalde yazar; tarayıcıyı açarken bir kez geçerli ayrı bir anahtar kullanılır. Bağlantıyı kimseyle paylaşmayın.
- **Başka siteler paneli kullanamaz.** Değişiklik yapan her istek panelin kendi sayfasından gelmeli ve oturumun ayrı bir anahtarını taşımalıdır. Panel başka bir sitenin içinde gösterilemez.
- **Sitenizin betikleri paneli göremez.** Önizleme başka bir adreste çalışır ve panelin sayfasına erişemez.
- **Yalnızca sitenin dosyaları açılır.** `.git/`, `.typeset/`, `node_modules/`, gizli dosyalar, klasörün dışı ve dışarı çıkan bağlantılar kapalıdır.
- Temalar ve npm paketleri başkasının kodudur; yalnızca güvendiklerinizi kurun ([Güvenlik politikası](../../SECURITY.md)).

Panelin açtığı bağlantılar (API) iç yapıdır, haber verilmeden değişir; başka programlardan kullanmayın.

## Sorun giderme

| Belirti | Çözüm |
|---|---|
| "Panel kilitli" | Terminaldeki bağlantıyı açın; panel yeniden başlatıldıysa eskisi geçmez |
| "Program yanıt vermiyor" | Terminal kapanmış; `typeset admin`'i yeniden çalıştırın |
| "Bu site bir git deposunda değil" | Yayımlamak için bir depo gerekir: sitenin klasöründe `git init`, sonra bir uzak depo |
| "Git adınızı bilmiyor" | Ekrandaki iki komutu bir kez çalıştırın |
| "Depoya ulaşılamadı" | Terminalde `git push` deneyin; parola istiyorsa SSH anahtarı ya da git'in parola yöneticisi kurun |
