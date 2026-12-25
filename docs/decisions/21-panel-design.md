# Faz 21.1: Yeni panelin tasarımı

Tarih: 22.12.2026. Durum: **onaylandı**. Yeni panel yayımlanınca [19-admin-design.md](19-admin-design.md)'nin yerini alır.

Tıklanabilir taslak yalnızca onay içindi, depoya girmez. Taslaktaki Typst taklidi de kullanılmaz: sayfada görünen her şeyi asıl derleyici üretir.

## Fikir

Yazı, sitedeki hâlinin üstünde yazılır. Typst bilmeyen biri işaret görmez; bilen biri aynı metni Typst olarak da açabilir. Metin tek kaynaktır, sayfa onun görüntüsüdür.

Her yazının bir **şekli** vardır: paragrafları, başlıkları, görselleri ve tabloları gösteren küçük bir çizim. Şekil düzenleyicide harita, listelerde ve ana ekranda yazının resmi olur.

## Ekranlar

Sekiz bölüm altıya iner. Bugünkü panelde olan hiçbir iş kaybolmaz.

| Bölüm | İçindekiler |
|---|---|
| Site | Sitenin bugünkü hâli, bekleyenler, düzeltilecekler |
| Yazılar | Liste, etiketler, çeviriler, takvim, çöp kutusu |
| Görseller | Kitaplık, alt metin, kullanım |
| Görünüm | Renkler, yazı tipleri, menüler, temalar |
| Veri | Veri dosyaları |
| Ayarlar | Site ayarları, paketler, kancalar, oturumlar |

Yayımlama her ekranda üstteki düğmededir. Ctrl K her yerde aynı "bul ya da yap" kutusunu açar.

## Düzenleyici

- **Üç görünüm:** sayfa, yan yana, Typst.
- **Sayfa:** Tıklanan parça yerinde yazılır. Enter yeni paragraf, boş satırda `/` ekleme menüsü açar. Düzenleyicinin tanımadığı Typst olduğu gibi kalır, bir parça olarak görünür.
- **Biçim düğmeleri:** Üstte sabit şerit, seçimin üstünde küçük çubuk. Telefonda şerit ekranın altındadır.
- **Harita (solda):** Yazının şekli; hatalar ve bulunulan yer üstünde görünür, bölüm sürüklenerek taşınır.
- **Kenar (sağda):** Hatalar ilgili parçanın yanında, düzeltme düğmesiyle; yazarın yayımlanmayan notları.
- **Zaman şeridi (altta):** Her kayıt bir çubuk; yazının tamamına ya da tek parçasına dönülür.

## Görünüş

- Zemin antrasit ya da krem, kâğıt ondan bir ton açık. Tek vurgu rengi kehribar; yalnızca asıl düğmede, bulunulan yerde ve odakta kullanılır.
- Parçaların türlerinin kendi renkleri vardır (görsel mor, formül mavi, kod yeşil, tablo pembe, alıntı kahverengi). Bu renkler yalnızca şekillerde ve haritada geçer.
- Yazı tipi Recursive. Arayüz düz, Typst ve tuşlar eş aralıklı kesimiyle yazılır.

| Belirteç | Açık | Koyu |
|---|---|---|
| Zemin | `#e4dbc3` | `#232629` |
| Yüzey | `#f1ead8` | `#2c3034` |
| Kâğıt | `#fcf8ed` | `#393e43` |
| Yazı | `#25221b` | `#edeae0` |
| Soluk yazı | `#5e5747` | `#b1aea4` |
| Vurgu | `#ffbf1f` | `#ffbf1f` |
| Vurgulu yazı ve odak | `#855300` | `#ffbf1f` |
| Hata | `#a5290b` | `#ff8767` |

## Sıra

Önce düzenleyici ([phase-21.md](../tasks/phase-21.md) 21.3–21.6), sonra öteki ekranlar (21.7). Yeni düzenleyici 21.8'e kadar kendi adresindeydi; 21.8'de eskisinin yerini aldı ve eskisi silindi.

## Boyut

Panelin bütün betik ve stilleri gzip ile 268 KB'dir; sınır 280 KB'dir. Eski düzenleyici silinince 19'daki 230 KB'ye inileceği sanılıyordu, inilmedi: silinen dosya 8 KB'ydi, işlerinin çoğu (bilgi formu, öneriler, katlama, PDF) yenisine taşındı. En büyük parça düzenleyicidir (154 KB; 125 KB'si CodeMirror) ve yalnız bir yazı açılınca iner. Öteki ekranlar için inen 113 KB'dir.
