#metadata((
  title: "Typeset",
  summary: "Typst ile yaz, siten olsun.",
  translation_key: "home",
  toc: false,
))<frontmatter>

#import "@typeset/web:0.1.0": page-link
#import "@typeset/theme:0.1.0": tip

Sen metin dosyaları yazarsın. Typeset onları herkesin okuyabildiği hızlı bir siteye çevirir: telefonda, ekran okuyucuyla ya da kâğıtta. Tek bir programdır; yaptığı şey de her sunucunun tutabileceği sade dosyalardır.

```sh
typeset create sitem --lang tr
cd sitem
typeset dev --open
```

Üç satır, ve siten tarayıcıda açık. Bir cümleyi değiştir, kaydet, değiştiğini gör.

= Buradan başla

+ #page-link("kilavuz/baslarken.typ")[Başlarken]: on dakikada sıfırdan siteye.
+ #page-link("kilavuz/icerik.typ")[Yazmak]: sayfalar, bloglar, listeler, formüller.
+ #page-link("kilavuz/sablonlar-ve-temalar.typ")[Görünüş]: bir tema seç, kendine uydur.
+ #page-link("kilavuz/betikler-ve-parcalar.typ")[Betikler]: hareket eden, yanıt veren şeyler.
+ #page-link("kilavuz/yayin.typ")[Yayına almak]: internete aç.

= Bir şeye bak

- #page-link("basvuru/yapilandirma.typ")[Ayarlar]
- #page-link("basvuru/komutlar.typ")[Komutlar]
- #page-link("basvuru/uyumluluk.typ")[Neler bozulmaz?]

#tip(title: [Bir örneğe bakıyorsun])[
  Bu site Typeset ve `docs` temasıyla, belgelerin nasıl görünebileceğini göstermek için yapıldı. En gerekli şeyleri anlatır. Kılavuzun tamamı #link("https://github.com/hexionis/typeset/blob/main/docs/tr/README.md")[GitHub'da].
]
