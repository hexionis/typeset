#metadata((
  title: "Yayına almak",
  summary: "Bir klasör dosya ve konacağı yer.",
  weight: 50,
  translation_key: "deployment",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": warning

= Önce adres

Sitenin nerede olacağını `site.toml`'a yaz. Beslemeler, site haritası ve paylaşım görselleri bunu ister:

```toml
base_url = "https://ornek.com"
```

Bir yolun altındaki site de olur: `https://ornek.com/belgeler/`.

= Herhangi bir yerde

```sh
typeset check
typeset build --strict
```

`dist/` klasörünü yükle. Netlify, Cloudflare Pages, GitHub Pages, kendi sunucun: hepsi hepsi dosya.

= Docker ile

`ghcr.io/hexionis/typeset:1` imajında derlemeye gereken her şey ve Caddy sunucusunun ayarları vardır: sıkıştırma, önbellek, eski adreslerden yönlendirme ve sıkı güvenlik. Bu site onunla, deponun klasöründe şöyle derlenir:

```sh
docker build --build-arg SITE=examples/docs -t typeset-docs .
docker run -p 8080:80 typeset-docs
```

Sonra `http://localhost:8080` adresini aç. Kendi deponun `Dockerfile`'ı ve Coolify adımları #link("https://github.com/hexionis/typeset/blob/main/docs/tr/deploy.md")[kılavuzun tamamında].

= Ağ olmadan

Kullandığın Typst paketlerini bir kez yanına al. Ondan sonra derleme dışarıdan hiçbir şey istemez:

```sh
typeset vendor
typeset build --offline
```

#warning(title: [HTML'in içindeki betikler çalışmaz])[
  Hazır Caddy ayarları güvenlik için onları engeller. #page-link("betikler-ve-parcalar.typ")[Betikler] sayfasındaki gibi `assets/` içindeki dosyaları kullanırsan sorun olmaz.
]
