[English](../admin-server.md) · **Türkçe**

# Paneli sunucuda kullanmak

*[English →](../admin-server.md)*

[Yönetim paneli](admin.md) normalde yalnızca kendi bilgisayarınızda açılır. Bir sunucuya kurarsanız sitenizi telefondan ya da başka bir bilgisayardan da yönetirsiniz: tarayıcıda adresini açar, parolanızla girersiniz.

Sunucuda sitenin deposunun bir kopyası durur. Panel onu değiştirir; **Yayımla** değişiklikleri depoya gönderir ve siteniz her zamanki yoldan yayına çıkar.

## Ne gerekir?

- Docker çalıştıran bir sunucu (aşağıda Coolify ile anlatılır).
- Sitenin bir git deposu (GitHub gibi).
- Aynı alan adının iki alt adı: biri panel (`panel.ornek.com`), biri önizleme (`onizleme.ornek.com`) için. İkisi de HTTPS ile açılmalı.
- Telefonunuzda tek kullanımlık kod gösteren bir uygulama: Aegis, 2FAS, Google Authenticator ya da parola yöneticiniz.

## Coolify'da kurmak

1. **Yeni kaynak açın:** projede **New Resource → Docker Compose Empty**. İçine [deploy/admin/compose.yaml](../../deploy/admin/compose.yaml) dosyasını yapıştırın.
2. **Değişkenleri doldurun** (**Environment Variables**):

   | Değişken | Örnek |
   |---|---|
   | `SITE_REPOSITORY` | `git@github.com:adiniz/siteniz.git` |
   | `PANEL_ADDRESS` | `https://panel.ornek.com` |
   | `PREVIEW_ADDRESS` | `https://onizleme.ornek.com` |
   | `GIT_NAME`, `GIT_EMAIL` | Panelden yapılan yayımlarda görünecek ad ve e-posta |

   Site deponun bir alt klasöründeyse `SITE_FOLDER` değişkenini compose dosyasına ekleyin.
3. **Alan adlarını verin** (**Domains**, `panel` servisi): `https://panel.ornek.com:1112` ve `https://onizleme.ornek.com:1111`. Sondaki sayı konteynerin portudur, adreste görünmez. Cloudflare Tunnel kullanıyorsanız ikisini de `http://` ile yazın ([nedeni](deploy.md#coolify)); 2. adımdaki adresler yine `https://` kalır.
4. **Başlatın ve kayda bakın** (**Logs**). İlk açılışta panel kendine bir anahtar üretir ve `ssh-ed25519 …` diye başlayan satırı yazar. Onu GitHub'da deponun **Settings → Deploy keys → Add deploy key** sayfasına ekleyin; **Allow write access** işaretli olsun. Panel yarım dakikada bir yeniden dener ve siteyi kendisi alır.
5. **Parolanızı belirleyin** (**Terminal**):

   ```sh
   typeset-admin password
   ```

   En az 12 karakterlik bir parola yazın, çıkan kareyi telefonunuzdaki uygulamayla okutun ve gösterdiği 6 rakamı girin.
6. `https://panel.ornek.com` adresini açın ve girin.

Yayımladığınız sitenin kendiliğinden güncellenmesi, sitenin kendi Coolify kaynağındaki webhook'a bağlıdır ([Yayına almak](deploy.md#coolify)).

## Giriş ve oturumlar

- Parola ve kod birlikte sorulur. Bir kod bir kez kullanılır.
- Üç yanlış denemeden sonra bekleme her seferinde iki katına çıkar (en çok 15 dakika). Bekleme bütün yabancı tarayıcılar için ortaktır; daha önce girdiğiniz bir tarayıcı bundan etkilenmez.
- Üç gün kullanılmayan oturum kapanır; her oturum en çok 14 gün sürer.
- **Ayarlar → Oturumlar**'da açık oturumlar, kapatma düğmeleri ve son olanlar vardır: girişler, yanlış denemeler, yazılan ve silinen dosyalar, yayımlar.
- Oturum siz yazarken biterse yazdıklarınız sayfada durur: yukarıda çıkan bağlantıdan yeniden girin ve sekmeye dönün.

**Parolayı ya da telefonu kaybettiyseniz** 5. adımdaki komutu yeniden çalıştırın. Yeni parola eskisinin yerine geçer, açık oturumların hepsi kapanır.

## Sunucuda kapalı olanlar

Çalınan bir oturum sunucuda program çalıştıramasın diye panel orada şunları yapmaz:

- Kancaları (`[hooks]`) çalıştırmaz ve değiştirmez. Siteniz içeriğini bir kancayla üretiyorsa önizlemede eksik görünür.
- npm paketi eklemez, tema kurmaz ve güncellemez.
- `package.json`, `Dockerfile` gibi dosyalara ve betik klasörlerine yazmaz; yalnızca `content/`, `data/`, `assets/`, `static/`, `i18n/`, `templates/`, `themes/` ve `site.toml` değişir.
- Yayımdan sonra haber verilecek adresi değiştirmez; gerekiyorsa `TYPESET_DEPLOY_HOOK` değişkeniyle verin.

Bunları kendi bilgisayarınızda yapıp yayımlayın. Riski kabul ediyorsanız compose dosyasına `command: --allow-programs` ekleyerek hepsini açabilirsiniz.

## Güvenlik

- **Giriş yapmadan hiçbir şey görünmez:** ne site adı ne taslaklar. Önizleme adresi de aynı oturumu ister ve arama motorlarına kapalıdır.
- **Yalnızca HTTPS:** çerezler başka türlü gönderilmez, `http://` ile gelen istek reddedilir.
- **Parola saklanmaz:** yalnızca özeti (argon2id) durur. Kodun anahtarı ve oturumlar `/data/state` içinde, yalnızca panelin okuyabildiği dosyalardadır ve sitenin klasöründe değildir; sayfalar ve betikler onlara ulaşamaz.
- **Sitenin klasörüne gizli bilgi koymayın** (`.env` gibi): panele giren biri klasördeki dosyaları bir sayfada gösterebilir.
- `/data` klasörünü yedekliyorsanız yedeği de gizli tutun: deponuza yazabilen anahtar oradadır.
- Giriş, oturum ve erişim bölümleri OWASP ASVS 5.0'a göre gözden geçirildi. Bilinen eksikler: parola, sızmış parolalar listesinde aranmaz; yanlış denemeler size bildirilmez, yalnızca kayda yazılır; geçiş anahtarı (passkey) yoktur.

## Docker olmadan

```sh
typeset admin password --root /srv/site
typeset admin --root /srv/site --address https://panel.ornek.com --site-address https://onizleme.ornek.com
```

Panel `127.0.0.1:1112`'yi, önizleme `127.0.0.1:1111`'i dinler; önlerine HTTPS'i sağlayan bir vekil sunucu koyun. Caddy için yeterli olan:

```text
panel.ornek.com {
	reverse_proxy 127.0.0.1:1112
}
onizleme.ornek.com {
	reverse_proxy 127.0.0.1:1111
}
```

Parola komutunu paneli çalıştıran kullanıcıyla çalıştırın: giriş bilgileri o kullanıcının `~/.local/state/typeset/admin/` klasöründedir.

## Sorun giderme

| Görünen | Ne yapmalı |
|---|---|
| "Bu panelin parolası henüz yok" | 5. adımdaki komutu çalıştırın. |
| "Bu adres yalnızca HTTPS ile açılır" | `https://` ile açın. Yine çıkıyorsa vekil sunucu isteği `X-Forwarded-Proto: http` ile iletiyordur. |
| `this is not the panel's address` | `PANEL_ADDRESS` tarayıcıdaki adresle aynı değil ya da iki alan adının portları karışmış. |
| Kod hep yanlış | Telefonun ya da sunucunun saati yanlıştır; bir dakikalık fark yeter. |
| Önizleme boş | İki adres aynı alan adının alt adları değilse tarayıcı önizlemenin çerezini engeller. |
