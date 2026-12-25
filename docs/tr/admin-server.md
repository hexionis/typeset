[English](../admin-server.md) · **Türkçe**

# Sunucuda panel

Trende telefonundan yaz. Sunucudaki [yönetim panelinin](admin.md) kendi adresi olur ve parolanı sorar.

Sitenin deposunun bir kopyasını tutar. Sen o kopyayı değiştirirsin; **Yayımla** değişiklikleri depoya gönderir, siten her zamanki yolla yayına girer.

**Bu sayfada:** [Gerekenler](#gerekenler) · [Coolify'da kur](#coolifyda-kur) · [Giriş](#giriş) · [Neler kapalı?](#neler-kapalı) · [Güvenlik](#güvenlik) · [Docker olmadan](#docker-olmadan) · [Bir şey ters giderse](#bir-şey-ters-giderse)

## Gerekenler

- Docker'ı olan bir sunucu; aşağıdaki adımlar Coolify için,
- bir git deposunda siten, örneğin GitHub'da,
- tek alan adı altında, ikisi de HTTPS'li iki adres: panel için `panel.ornek.com`, önizleme için `onizleme.ornek.com`,
- telefonunda tek kullanımlık kod gösteren bir uygulama: Aegis, 2FAS, Google Authenticator ya da parola yöneticin.

## Coolify'da kur

**1. Ekle.** Projende: **New Resource → Docker Compose Empty**. [`deploy/admin/compose.yaml`](../../deploy/admin/compose.yaml)'ı yapıştır.

**2. Doldur:** **Environment Variables**

| | Örneğin |
|---|---|
| `SITE_REPOSITORY` | `git@github.com:sen/siten.git` |
| `PANEL_ADDRESS` | `https://panel.ornek.com` |
| `PREVIEW_ADDRESS` | `https://onizleme.ornek.com` |
| `GIT_NAME`, `GIT_EMAIL` | değişikliklerin kimden geldiği. Herkese açık bir depoda bunu herkes okuyabilir |

Site deponun bir klasöründeyse compose dosyasına `SITE_FOLDER` ekle.

**3. Alan adlarını ver:** `panel` hizmetinin **Domains** alanına `https://panel.ornek.com:1112` ve `https://onizleme.ornek.com:1111`. Sayılar konteynerdeki hangi kapı olduğunu söyler, kimse onları yazmaz. Cloudflare tüneli arkasında burada ikisini de `http://` ile yaz ([neden](deploy.md#coolifyda)), 2. adımdakiler `https://` kalsın.

**4. Başlat ve depoya girmesine izin ver.** Günlükte (**Logs**) `ssh-ed25519 …` ile başlayan bir satır çıkar. GitHub'da, sitenin deposunda: **Settings → Deploy keys → Add deploy key**. Satırı yapıştır ve **Allow write access**'i işaretle. Panel yarım dakika içinde siteyi alır.

**5. Parolanı belirle,** **Terminal**'de:

```sh
typeset-admin password
```

En az 12 karakter. Çıkan kareyi telefonundaki uygulamayla okut, gösterdiği altı rakamı yaz.

**6.** `https://panel.ornek.com` adresini **aç** ve gir.

Yayındaki sitenin kendiliğinden güncellenmesi, sitenin kendi Coolify kaynağının ve webhook'unun işidir: [Yayına almak](deploy.md#coolifyda).

## Giriş

- Parola ve kod birlikte sorulur. Her kod bir kez geçer.
- Üç yanlış denemeden sonra beklersin; her seferinde iki katı, en çok 15 dakika. Daha önce girdiğin bir tarayıcı, yabancıların yanlışları yüzünden beklemez.
- Kullanmadan üç gün, en fazla 14 gün oturumun açık kalır.
- **Ayarlar → Oturumlar** nerelerde açık olduğunu gösterir, kapatmanı sağlar ve olanları sıralar: girişler, yanlış denemeler, dosyalar, yayımlar.
- Sen yazarken biterse metnin sayfada kalır. Üstteki bağlantıdan gir ve sekmeye dön.

**Parolayı ya da telefonu mu kaybettin?** 5. adımı yinele. Eski parola ve bütün oturumlar o zaman gider.

## Yeni sürüm ya da baştan kurmak

**Yeni sürüm,** kaynağı yeniden başlatınca (**Restart**) gelir.

**`/data` mı kayboldu, başka bir sunucuya mı geçiyorsun?** 4. ve 5. adımı yinele. Panel siteyi deposundan alır ve yeni bir anahtar üretir; eskisini deponun Deploy keys listesinden sil.

- Yayımlanmış her şey yerindedir.
- Yayımlamadığın değişiklikler, sayfaların eski hâlleri, kenar notları, parola ve oturumlar gider. Sık yayımla ya da `/data`'yı yedekle.

## Neler kapalı?

Oturumunu çalan biri sunucunda program çalıştıramamalı. Bu yüzden panel burada

- kancaları çalıştırmaz ve değiştirmez. İçeriğin bir kancadan geliyorsa önizleme eksik görünür,
- npm paketi eklemez, tema kurmaz ve güncellemez,
- `content/`, `data/`, `assets/`, `static/`, `i18n/`, `templates/`, `themes/` ve `site.toml` dışında bir şeye, bir de betik klasörlerine dokunmaz,
- yayımların haber verildiği adresi değiştirmez. Onun yerine `TYPESET_DEPLOY_HOOK` ver.

Bunları bilgisayarında yap ve yayımla. Riski kabul ediyorsan compose dosyasındaki `command: --allow-programs` hepsini açar.

## Güvenlik

- **Giriş yapmadan hiçbir şey görünmez,** sitenin adı bile. Önizleme de sorar, arama motorları içeri alınmaz.
- **Yalnızca HTTPS.** Gerisi reddedilir.
- **Parolan saklanmaz,** yalnızca geri çevrilemeyen bir değer saklanır (argon2id). O, kodların anahtarı ve oturumlar `/data/state`'tedir; sayfaların ve betiklerin oraya ulaşamaz.
- **Gizli şeyleri sitenin klasörüne koyma.** Paneldeki biri oradaki her dosyayı bir sayfada gösterebilir.
- **`/data` yedekleri de gizlidir.** İçinde deponun anahtarı var.
- Giriş, OWASP ASVS 5.0'a göre gözden geçirildi. Hâlâ eksik olanlar: parolan çalınmış parola listeleriyle karşılaştırılmaz, yanlış denemeler yazılır ama sana haber verilmez, passkey yoktur.

## Docker olmadan

```sh
typeset admin password --root /srv/site
typeset admin --root /srv/site --address https://panel.ornek.com --site-address https://onizleme.ornek.com
```

Önüne HTTPS'li bir vekil sunucu koy. Caddy için:

```text
panel.ornek.com {
	reverse_proxy 127.0.0.1:1112
}
onizleme.ornek.com {
	reverse_proxy 127.0.0.1:1111
}
```

İki komutu da aynı kullanıcıyla çalıştır. Giriş bilgileri o kullanıcının `~/.local/state/typeset/admin/` klasöründedir.

## Bir şey ters giderse

| Gördüğün | Yap |
|---|---|
| "Bu panelin parolası henüz yok" | 5. adım |
| "Bu adres yalnızca HTTPS ile açılır" | `https://` kullan. Zaten öyleyse vekil sunucu `X-Forwarded-Proto: http` iletiyordur |
| `this is not the panel's address` | `PANEL_ADDRESS` tarayıcının gösterdiği değil ya da 3. adımdaki portlar karışmış |
| kod hep yanlış | Telefonun ya da sunucunun saati şaşmış. Bir dakika yeter |
| önizleme boş | İki adres de tek alan adının altında olmalı, yoksa tarayıcı girişi önizlemeye vermez |

---

[← Yönetim paneli](admin.md) · [Kılavuz](README.md) · sonraki: [Komutlar →](commands.md)
