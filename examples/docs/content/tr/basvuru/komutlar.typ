#metadata((
  title: "Komutlar",
  summary: "Neler yazabilirsin?",
  weight: 20,
  translation_key: "commands",
))<frontmatter>

#import "@typeset/web:0.1.0": data-file

#table(
  columns: (auto, 1fr),
  table.header([Komut], [Ne yapar]),
  ..data-file("commands").items.map(it => (raw(it.name), it.tr)).flatten(),
)

Bu tablo, sitenin iki dilinin de kullandığı `data/commands.toml` dosyasından gelir. Her biri hakkında dahasını `typeset <komut> --help` söyler.

= İşe yarayan seçenekler

#table(
  columns: (auto, 1fr),
  table.header([Seçenek], [Ne yapar]),
  [`--strict`], [uyarılar da hata sayılır],
  [`--offline`], [hiçbir şey indirilmez],
  [`--env <ad>`], [`[env.<ad>]` profilini kullanır],
  [`--no-hooks`], [kendi programlarını dışarıda bırakır],
  [`--report`], [her sayfanın ne kadar betik yüklediğini gösterir],
  [`--format json`], [sonucu başka programlar için yazar],
)

= Bittiğinde

#table(
  columns: (auto, 1fr),
  table.header([Kod], [Anlamı]),
  [`0`], [her şey yolunda],
  [`1`], [derleme başarısız ya da `--strict` ile uyarı var],
  [`2`], [ayarlarda ya da yazdığın komutta yanlış var],
)

Bütün komutlar ve seçenekler: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/commands.md")[komutlar].
