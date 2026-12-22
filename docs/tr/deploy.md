[English](../deploy.md) · **Türkçe**

# Yayına almak

`typeset build` bütün siteni tek bir klasöre, `dist/`'e yazar. Onu her web sunucusu sunabilir. Bu sayfa en az düşündüren yolu, Caddy ile Docker'ı ve onu [Coolify](https://coolify.io)'a koymayı gösterir.

**Bu sayfada:** [Yayından önce](#yayından-önce) · [`dist/` içinde ne var?](#dist-içinde-ne-var) · [Docker ile](#docker-ile) · [Coolify'da](#coolifyda) · [Başka bir sunucu](#başka-bir-sunucu) · [Hazır sunucu ne yapar?](#hazır-sunucu-ne-yapar) · [Ağsız derleme](#ağsız-derleme) · [Her seferinde aynı site](#her-seferinde-aynı-site)

## Yayından önce

1. **`base_url` doğru mu?** Beslemeler, paylaşım kartları ve site haritası onunla yazılır.
2. **`typeset check --strict`** kırık bağlantıları, açıklaması olmayan görselleri ve benzerlerini bulur.
3. **`typeset build`, sonra `typeset preview`** siteyi bir sunucunun göstereceği gibi gösterir; eski adresler ve 404 sayfaları dahil.

Taslaklar evde kalır. İleri tarihli bir sayfa, gününden sonraki ilk derlemeyle çıkar.

## `dist/` içinde ne var?

| Dosya | |
|---|---|
| `index.html`, `yazilar/ilk/index.html`, … | sayfalar |
| `assets/…` | CSS, betikler, görseller; adlarında parmak iziyle |
| `yazilar/atom.xml`, `rss.xml`, `feed.json` | beslemeler |
| `sitemap.xml`, `robots.txt` | arama motorları için |
| `404.html` | hiçbir yere çıkmayan adresler için |
| `pagefind/…` | arama |
| `_redirects.caddy` | eski adresler, Caddy için. Herkese açık olması gerekmez |

Derleme başka yerde hazırlanır, en sonda yerine konur. Başarısız olan eski `dist/`'i olduğu gibi bırakır.

## Docker ile

Sitenin deposuna iki dosya gerekir: `Dockerfile` ve `.dockerignore`. Typeset'in kendisi `ghcr.io/hexionis/typeset`'ten hazır gelir.

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/hexionis/typeset:1 AS typeset

FROM typeset AS site
# Yalnızca adres site.toml'dakinden farklıysa.
ARG TYPESET_BASE_URL
COPY . /site
RUN typeset build --root /site --out /dist --env production \
    && if [ -f /dist/_redirects.caddy ]; then \
         mv /dist/_redirects.caddy /redirects.caddy; \
       else \
         : > /redirects.caddy; \
       fi

FROM caddy:2.10-alpine
COPY --from=typeset /usr/share/typeset/Caddyfile /etc/caddy/Caddyfile
COPY --from=site /redirects.caddy /etc/caddy/redirects.caddy
COPY --from=site /dist /srv
EXPOSE 80
HEALTHCHECK --interval=30s --timeout=3s \
    CMD wget -q --spider http://127.0.0.1/ || exit 1
```

```text
# .dockerignore
.git
dist
.typeset
node_modules
```

Dene:

```sh
docker build -t sitem .
docker run --rm -p 8080:80 sitem     # http://localhost:8080
```

**Hangi sürüm?** `typeset:1` en yeni 1.x'tir ve [siteni bozmaz](compatibility.md). `typeset:1.0` yalnızca düzeltmeleri alır, `typeset:1.0.0` hiç değişmez, `typeset:latest` en yenisi neyse odur.

**npm paketleri:** `package.json` ve `package-lock.json`'ı git'e koy, `node_modules/`'ı koyma. Derleme onları kurar. Kancalar için Node.js ve TypeScript derleyicisi imajın içindedir.

## Coolify'da

1. Sitenin git deposundan yeni bir kaynak aç. Özel bir depo için GitHub uygulamasını ya da deploy key'i kullan.
2. **Build pack:** Dockerfile. **Port:** 80.
3. Alan adını yaz. HTTPS'i Coolify halleder.

Webhook varsa her gönderim yayımlar. Derleme başarısız olursa eski site ayakta kalır.

İnsanların bir akşamını yiyen üç şey:

- **Cloudflare tüneli arkasında** alan adını Coolify'da `http://` ile yaz. `https://` yazarsan ikisi birbirine yönlendirip durur.
- **Deneme için `site.toml`'dakinden başka bir adres** istiyorsan `TYPESET_BASE_URL` derleme değişkenini ver.
- **SHA-256 ile açılmış bir depo** (`git init --object-format=sha256`) Coolify 4.7'yi şaşırtır: hiçbir şeyin değişmediğini sanır. Sıradan bir depo kullan.

İstersen [yönetim panelini de sunucuda çalıştırıp](admin-server.md) telefonundan yazabilirsin.

## Başka bir sunucu

`dist/`'i yükle. Sonra üç şeye bak:

- Adresler `/` ile biter ve o klasördeki `index.html` demektir.
- Olmayan bir adres 404 koduyla `404.html`'i vermeli; bir dil klasöründeyse o dilinkini: `/en/404.html`.
- Eski adresler (`aliases`) okuru yönlendiren küçük sayfalar olarak da vardır, her yerde çalışırlar. Gerçek yönlendirmeler Caddy için `_redirects.caddy`'dedir.

## Hazır sunucu ne yapar?

[`deploy/Caddyfile`](../../deploy/Caddyfile) imajla gelir.

| | |
|---|---|
| **Port** | 80, düz HTTP. HTTPS öndeki vekil sunucunun işidir, örneğin Coolify'ınkinin |
| **Sıkıştırma** | zstd ya da gzip |
| **Tarayıcı ne kadar saklar?** | parmak izli dosyaları bir yıl, görselleri bir gün. Sayfalar ve beslemeler her seferinde sorulur, yeni yazı hemen görünür |
| **Eski adresler** | gerçek 301 yönlendirmeleri |
| **404** | doğru sayfa, doğru dilde |
| **Güvenlik** | yalnızca kendi dosyaların yüklenir, sayfanın içine yazılmış betik çalışmaz (`Content-Security-Policy`); ayrıca `X-Content-Type-Options`, `Referrer-Policy`, `Permissions-Policy` ve `Strict-Transport-Security`. Tek istisna, alan adında açıksa Cloudflare'in ziyaretçi sayacı |

**Başka siteden video mu gömüyorsun?** Kuralın buna izin vermesi gerekir, yoksa tarayıcı göstermez. Dosyayı sitene kopyala, kurala örneğin `frame-src https://www.youtube-nocookie.com;` ekle ve Dockerfile'ında Caddyfile'ı kopyalayan satırın yerine şunu yaz:

```dockerfile
COPY Caddyfile /etc/caddy/Caddyfile
```

## Ağsız derleme

Typst Universe paketi kullanan sayfalar ilk seferinde ağ ister. Bunun yerine paketleri yanına al:

```sh
typeset vendor
git add vendor/packages
typeset build --offline
```

`vendor` taslaklar dahil her sayfayı derler, kullandıklarını ve onların kullandıklarını toplar. Zaten orada olanlara dokunmaz, kullanılmayanları sıralar. Bir sürümü değiştirince yeniden çalıştır.

## Her seferinde aynı site

Aynı dosyalar her bilgisayarda bayt bayt aynı siteyi verir. Bilmen gereken iki şey:

- Taslaklar, ileri tarihli sayfalar ve beslemeler için tarih önemlidir. Sabitlemek için `SOURCE_DATE_EPOCH` ver (1970'ten beri saniye).
- `--system-fonts` o bilgisayarın yazı tiplerini kullanır. Onları sitenin `fonts/` klasörüne koymak daha iyidir.

<details>
<summary>Typeset'in kendisini kaynağından derlemek</summary>

Bu depodaki `Dockerfile` bunu yapar, sonra örnek siteyi derler. İlk seferi biraz sürer.

```sh
docker build -t typeset-vitrin .
docker build --build-arg SITE=yol/site -t sitem .      # depodaki başka bir site
docker build --build-arg JOBS=2 -t typeset-vitrin .    # bellek azsa
```

</details>

---

[← Typeset'i genişletmek](extending.md) · [Kılavuz](README.md) · sonraki: [Yönetim paneli →](admin.md)
