#metadata((
  title: "Ayarlar",
  summary: "site.toml'a neler yazılır?",
  weight: 10,
  translation_key: "configuration",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

Tek dosya, sitenin en üstünde: `site.toml`. Olmayan bir ad, satır numarası olan bir hatadır; yazım yanlışı saklanamaz.

```toml
schema_version = 1
title = "Sitem"
base_url = "https://ornek.com"
default_lang = "tr"
languages = ["tr", "en"]
```

= Bölümler

#table(
  columns: (auto, 1fr),
  table.header([Bölüm], [Neyi ayarlar]),
  [`[theme]`], [temayı ve ayarlarını],
  [`[menu]`], [menüleri, alt maddeleriyle],
  [`[lang.<kod>]`], [tek dilin site adını ve menülerini],
  [`[taxonomies]`], [etiketleri, kategorileri ya da kendi gruplarını],
  [`[build]`], [neyin yapılacağını: arama, PDF'ler, site haritası, paylaşım görselleri],
  [`[images]`], [görsellerin boylarını ve kalitesini],
  [`[feeds]`], [Atom, RSS, JSON],
  [`[seo]`], [alışılmış paylaşım görselini],
  [`[scripts]`], [betiklerin nasıl denetlenip derleneceğini],
  [`[hooks]`], [derlemeden önce ve sonra kendi programlarını],
  [`[extra]`], [şablonlarının bilmek istediği her şeyi],
)

= Farklı yerlere farklı ayar

Bir profil bazı ayarları değiştirir, gerisine dokunmaz. `typeset dev` `development`'ı, `typeset build` `production`'ı, `--env staging` şunu kullanır:

```toml
[env.staging]
base_url = "https://deneme.ornek.com"
build = { drafts = true }
```

Ortam değişkeni de olur. İki alt çizgi bir düzey aşağı iner:

```sh
TYPESET_BUILD__MINIFY=false typeset build
```

Birkaçı birden bir şey söylüyorsa önce komut satırı, sonra ortam, sonra profil, sonra `site.toml` geçerlidir.

= Kendi adımların

```toml
[hooks]
pre_build = ["scripts/veri-al.sh"]
post_build = ["hooks/sayilar.ts"]
```

#note[
  Kancalar programdır ve senin yapabildiğini yapabilir. Başkasından aldığın bir siteyi derlemeden önce onlara bak ya da `--no-hooks` kullan.
]

Bütün ayarlar: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/configuration.md")[yapılandırma].
