[English](SECURITY.md) · **Türkçe**

# Güvenlik

## Bir açık buldun

Lütfen herkese açık bir issue açma. [GitHub'dan özel olarak bildir](https://github.com/hexionis/typeset/security/advisories/new) (**Security → Advisories → Report a vulnerability**).

Şunları bilmek çok işe yarar:

- sürüm: `typeset info` çıktısı,
- bunu gösteren en küçük örnek: bir `.typ` dosyası, bir `site.toml`, bir tema,
- ne olduğu, ne olması gerektiği ve birinin bununla ne yapabileceği.

Düzeltmeler en yeni 1.x sürümüne girer. Eskilere ayrıca yapılmaz.

## Typeset kime güvenir?

Sayfanın geri kalanı neye güvenebileceğini ve neyin sana kaldığını anlatır.

### Sana, tamamen

`site.toml`'un, şablonların, betiklerin ve [kancaların](docs/tr/extending.md) senin programlarındır. Kancalar ayrı süreçler olarak, kabuk olmadan, sitenin klasöründe ve senin yetkilerinle çalışır: senin yapabildiğini yapabilirler. **Güvenmediğin bir siteyi,** önce kancalarına bakmadan **derleme** ya da `--no-hooks` kullan.

### Temalara ve paketlere, senin güvendiğin kadar

Onlar başkalarının programlarıdır. Bir tema, sitene giren şablonlar, CSS ve betikler getirir. Yapamadıkları:

- kanca tanımlamak,
- kendi klasörünün dışına dosya koymak: `typeset theme add`, içinde `../`, mutlak yol ya da sembolik bağlantı olan ve 50 MB'ı ya da 10.000 dosyayı aşan arşivleri reddeder.

npm paketleri özetleriyle (`sha512`, `sha1`) karşılaştırılır. Kurulum betikleri (`postinstall` ve benzerleri) **hiç çalışmaz**.

### Sayfalara, yalnızca sitenin içinde

- Bir sayfa sitenin klasöründeki dosyaları okuyabilir, dışındaki hiçbir şeyi okuyamaz; sembolik bağlantıyla bile. `.typeset/admin/` ve `.git/config` da kapalıdır.
- Betikler sitenin dosyalarını ve npm paketlerini içe aktarabilir. Dışarıya ya da gizli bir dosyaya uzanmak derleme hatasıdır.

### İnternete, hiç

- Bütün metinler ve öznitelikler HTML olmadan önce zararsız hâle getirilir. Ayrıcalıklı olanlar adından bellidir: `raw-html` ve `html.elem` ne verirsen onu yazar.
- Hazır [`Caddyfile`](deploy/Caddyfile) katı bir `Content-Security-Policy` ile gelir: yalnızca sitenin kendi dosyaları, HTML'in içinde betik yok.
- `typeset build`, siteyi içeren bir klasörün ya da diskin kökünün üstüne yazmayı reddeder.

### Panele, anahtar kimdeyse

[Paneldeki](docs/tr/admin.md) kişi, sitenin sahibinin yapabildiği her şeyi yapabilir.

- **Bilgisayarında** yalnızca `127.0.0.1`'i dinler ve her açılışta yenilenen rastgele bir anahtar ister. Her isteğin nereden geldiğine bakılır. [Dahası](docs/tr/admin.md#nasıl-korunur)
- **Sunucuda** parola ve tek kullanımlık kod ister, yalnızca HTTPS ile açılır ve `--allow-programs` ile başlatmadıkça program çalıştıracak değişiklikleri yapmaz. [Dahası ve hâlâ eksik olanlar](docs/tr/admin-server.md#güvenlik)
