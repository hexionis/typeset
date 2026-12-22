#metadata((
  title: "Neler bozulmaz?",
  summary: "Yeni bir sürüm neyi değiştirebilir, neyi değiştiremez?",
  weight: 30,
  translation_key: "compatibility",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

Bir araç yenilendi diye site onarım istememeli. Bu yüzden sürüm numaralarının bir anlamı var:

#table(
  columns: (auto, auto, 1fr),
  table.header([1.1.0'dan], [Adı], [Ne beklemeli]),
  [`1.1.1`], [yama], [hatalar düzeltildi. Hiç düşünmeden yükselt],
  [`1.2.0`], [küçük], [yeni şeyler var. Kullandıkların olduğu gibi kalır],
  [`2.0.0`], [büyük], [kullandığın bir şey değişmiş olabilir. Nasıl geçileceğini değişiklik listesi anlatır],
)

= 1.x'te aynı kalanlar

- komutlar, seçenekleri ve bitiş kodları,
- `site.toml`, `theme.toml`, `_collection.toml` ve `_from_data.toml` ayarları,
- sayfanın başındaki adlar: `title`, `date`, `tags` ve ötekiler,
- `@typeset/web`'in sundukları,
- şablonların bildikleri ve HTML'deki sınıf adları,
- kancaların nasıl çağrıldığı ve betiklerin neleri içe aktarabildiği.

Bütün bu adların listesini testler tutar. Biri kaybolursa testler başarısız olur.

= Değişebilenler

- mesajların cümleleri,
- `.typeset/` içindeki ve biten sitenin `assets/` klasöründeki dosya adları,
- Typst'in kendisi iyileşince HTML'deki küçük şeyler. Değişiklik listesi bunları yazar.

#note[
  Bir şey 2.0'da kalkacaksa önce bir 1.x sürümü seni uyarır.
]

Tamamı: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/compatibility.md")[neler bozulmaz?] ve #link("https://github.com/hexionis/typeset/blob/main/docs/tr/reference/surface.md")[adların listesi].
