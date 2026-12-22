#metadata((
  title: "Başlarken",
  summary: "Kur, bir site yap, bir şeyi değiştir, derle.",
  weight: 10,
  translation_key: "getting-started",
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": note, tip

= Kur

Typeset Linux'ta, `x86_64` ve `ARM64` üzerinde çalışır:

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

Yeni bir terminal aç ve kim olduğunu sor:

```sh
typeset --version
```

= Bir site yap

```sh
typeset create sitem --lang tr --theme docs
cd sitem
```

`docs` şu an baktığın tema. Sade bir blog için `--theme`'i yazma.

#table(
  columns: (auto, 1fr),
  table.header([Gelen], [Ne için]),
  [`site.toml`], [sitenin adı, dilleri, menüleri ve öteki ayarlar],
  [`content/`], [sayfaların, her biri bir `.typ` dosyası],
  [`themes/`], [tema],
)

= Gör

```sh
typeset dev --open
```

Bunu açık bırak. `content/` içindeki bir dosyayı herhangi bir metin düzenleyicide aç, bir sözcüğü değiştir ve kaydet. Tarayıcı kendiliğinden yenilenir. Yanlış yaparsan sayfa dosyayı, satırı ve neyin yanlış olduğunu söyler.

#tip(title: [Yazarken taslaklar])[
  `draft: true` yazılmış ya da tarihi ileride olan bir sayfa burada görünür, biten sitede görünmez. Rahat rahat yaz.
]

= Derle

```sh
typeset build
```

Biten site `dist/` klasöründedir. Sunucuya gereken yalnızca o klasördür.

#note[
  `--strict` ile uyarılar da hata sayılır: örneğin anlatılmamış bir görsel. Yayımlamadan önce iyi bir alışkanlık.
]

Sırada: #page-link("icerik.typ")[Yazmak].
