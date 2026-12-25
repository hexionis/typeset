# Faz 21 — Yeni panel: sayfanın üstünde yazmak

Ortak kurallar: [README.md](README.md). Önkoşul: Faz 19 (panel). Faz 20 ile sırası sahibin kararıdır.

## Karar ve sınır

Sahibin isteği (22.12.2026): panel sıfırdan tasarlanır, ağırlık düzenleyicidedir. **Typst bilmeyen biri de zorlanmadan yazabilmelidir:** fareyle seçip kalın, eğik, altı çizili yapmak; tabloyu, kodu ve ötekileri düğmeyle eklemek.

- **Yazı sitede nasıl duracaksa öyle düzenlenir.** Typst işaretleri görünmez; her parçanın Typst metni bir düğme ötededir.
- **Yalnızca gerçekten çalışan özelliğe düğme konur.** Bir düğmenin yazdığı Typst, derlenen sitede görünmek zorundadır; bunu bir test denetler.
- **Hiçbir şey kaybolmaz.** Düzenleyicinin tanımadığı Typst olduğu gibi korunur ve "Typst komutu" parçası olarak durur. Bugünkü panelin bütün özellikleri yeni tasarımda da bulunur.
- **Dosya tek kaynaktır.** Yazılar yine `.typ` dosyasıdır; panelin ayrı bir biçimi ya da veritabanı olmaz.

Çalışan taslak `target/design/studio/` içindedir (depoya girmez).

## Adımlar

### 21.1 Tasarım onayı

- [x] Sahibi taslağı dener ve onaylar (22.12.2026).
- [x] Onaylanan tasarım [21-panel-design.md](../decisions/21-panel-design.md)'de; 1.2.0 ile [19-admin-design.md](../decisions/19-admin-design.md)'nin yerini aldı.

### 21.2 Typeset'in düşürdüğü biçimler

Denendi (1.1.0, 22.12.2026): aşağıdakiler derlemede uyarı vermeden kayboluyor. Her biri için `insta` testi yazılır. Renkler temanın koyu görünümünde de okunmalıdır.

- [x] Vurgunun rengi: `highlight(fill: …)` ve `set highlight(fill: …)` yalnızca `<mark>` yazıyor, renk düşüyor.
- [x] Tablo ve ızgara hücresinin rengi: `table(fill: …)` (renk ve işlev), `table.cell(fill: …)`, `grid(fill: …)`.
- [x] Tablonun çizgileri: `table(stroke: …)`, `table.cell(stroke: …)`, `table.hline`, `table.vline`. Çizgi yazılmamış tablo temadaki gibi kalır.
- [x] İki yana yaslama: `#set par(justify: true)` çalışıyor, `#par(justify: true)[…]` düşüyor. İkisi aynı sonucu vermeli.

Çizgisi yazılmış tabloda kural: yazarın dediği olur, `stroke: none` temanın çizgilerini de kaldırır. Izgaranın (`grid`) çizgileri bu adımda yok; belgede yazıyor.

### 21.3 Düzenleyicinin temeli

- [x] Typst metni ile sayfadaki parçalar arasında kayıpsız gidiş dönüş. Düzenlenmeyen parçanın baytları değişmez; rastgele girdi testi bunu denetler.
- [x] Sayfadaki sonucu asıl derleyici üretir, taslaktaki taklit kullanılmaz.
- [x] Yazma, seçme, geri alma, yapıştırma (Word ve web sayfası), Türkçe klavye ve telefon klavyesi.

Kararlar (22.12.2026):

- Metin tek kaynaktır (CodeMirror belgesi, geri alma da onun geçmişidir). Sayfada yapılan her iş `typeset_typst::writing::change` ile tek bir aralığın değişmesine çevrilir; yazılan geri okunup karşılaştırılmadan verilmez.
- Yazma, önizleme çerçevesindeki gerçek sayfada olur (`crates/typeset-server/src/client/`); parçaların yeri dönüştürücünün kaydedilmemiş sayfaya yazdığı satır işaretinden bulunur, buna bayt yeri eklenir.
- Yeni düzenleyici hazır olana kadar ayrı bir adreste durur, menüde görünmez: `/write/<dosya yolu>`, örneğin `/write/content/blog/yazi.typ`.
- Yazılan alan sayfada kendi yerinde açılır (`client/write.js`); derleyicinin yeni sayfası gelince açık alana dokunulmaz, imleç ve yarım kalmış harf korunur. Metnin her sürümünün bir numarası vardır; sayfa geride kalsa da yerler bu numaralarla bulunur.
- Bu adımda sayfada yazılanlar: başlık, paragraf, liste, terim, alıntı. Formül, dipnot, gönderme gibi satır içi parçalar bir bütün olarak durur. Tablo hücresi, kod bloğu ve resim sonraki adımlarda.
- Telefon klavyesi yalnız taklit edilerek denendi; gerçek telefonda sahibi denedi, çalışıyor (25.12.2026, 1.2.0).

### 21.4 Biçim ve ekleme düğmeleri

- [x] Seçim çubuğu ve sabit şerit: kalın, eğik, altı ve üstü çizili, üst çizgi, vurgu, kod, renk, boy, üst ve alt simge, küçük büyük harf, bağlantı, dipnot, satır içi formül, hizalama, listeler, biçimi temizle.
- [x] "Ekle" menüsü: başlıklar, alıntı, renkli kutu, ayırıcı çizgi, listeler, terim listesi, görsel, tablo, yan yana sütunlar, kod, formül, içindekiler, sayfa bağlantısı, Typst komutu.
- [x] İki yana yaslama düğmesi ve vurgu renkleri (21.2'den sonra).
- [x] Seçilen parçanın kendi düğmeleri: yukarı, aşağı, kopyala, sil, Typst olarak düzenle; görsel, kod ve formül için küçük panel; tabloda satır ve sütun ekleme, silme.

Yapılırken kararlaşanlar:

- "Kendine not" kenar gelmeden görünmeyeceği için 21.6'ya taşındı.
- Birden çok paragraf seçiliyken basılan düğme her paragrafı ayrı değiştirir; geri almak da paragraf paragraftır.
- Birleştirilmiş ya da yeri elle verilmiş hücresi olan tabloda satır ve sütun düğmeleri çalışmıyordu (21.5'te düzeldi).
- Bağlantı düğmesi site içi sayfaya `page-link` yazar, gereken `#import` satırını kendisi ekler.
- Site kendi kısayollarını dinlese de (Ctrl K ile arama gibi) düzenleyicinin tuşları siteye ulaşmaz.

### 21.5 Taslakta düğmesi olmayanlar

- [x] **Kaynakça:** kaynağı formla ekleme (kitap, makale, web sayfası), metinde atıf düğmesi, kaynakça listesi.
- [x] **Basit şekiller:** daire, dikdörtgen, çizgi, ok; rengi, boyu ve döndürmesi.
- [x] **Tablo:** hücreleri aşağı doğru birleştirme (`rowspan`), hücre rengi ve çizgiler (21.2'den sonra).
- [x] **Numaralı liste:** numara biçimi ("1.", "a)", "i.") ve başlangıç sayısı.
- [x] **Formül:** az kullanılan işaretler, üstünü çizme dahil (çizim olarak çıkar).

Yapılırken kararlaşanlar:

- Panelde yazılan kaynaklar bütün site için tek dosyadadır: `data/sources.yml` (Typst'in okuduğu Hayagriva biçimi). İlk atıfta sayfanın sonuna `#bibliography("/data/sources.yml")` eklenir; sayfanın kendi kaynak dosyası varsa ikisi birlikte okunur. Elle yazılmış dosyalardaki kaynaklar da listede çıkar ama panelden değiştirilmez.
- Kaynak panelden silinemez: başka bir sayfa onu gösteriyor olabilir, o sayfa derlenmez olurdu.
- Yeni bir kaynağın adını (`@sagan1980`) program verir. Atıfa kaynaktaki yeri (`s. 25`) yazılabilir; kaynakça biçimi numaralı, APA, MLA ya da Chicago olabilir.
- Bir hücreyi birleştirmek yazıları da birleştirir; ayırmak yazıyı ilk hücrede bırakır. Birleştirilmiş hücresi olan tabloda satır ve sütun düğmeleri artık çalışır.
- Numara biçimi yalnız o listeye uygulanır: liste `#[ #set enum(numbering: "a)") … ]` içine alınır. "1." seçilince bu kalkar.
- Şekillerin paneli yalnız kendi yazdığı biçimi okur; başka türlü yazılmış bir çizim Typst olarak düzenlenir.
- Formül işaretlerinin düğmeleri imlecin olduğu yere yazar, seçili bir şey varsa onu içine alır.
- Hizalanan çizimler (`#align(center)[…]`) sitede hizalanmıyordu, düzeldi.
- Bulunan hata: sayfanın betikleri değişince sayfa kendini yeniliyor, bu tam bir parça eklenirken olursa parçanın paneli açılmıyordu. Yenileme artık yapılan iş bitene kadar bekler.

Düğmesiz kalacaklar: bütün yazıya kural koymak (`set`, `show`), değişken, döngü, dosyadan veri okumak ve hazır paketler. Bunlar "Typst komutu" parçasıyla ya da Typst görünümünde yazılır, sonucu sayfada görünür.

### 21.6 Yazının haritası, zaman şeridi, kenar

- [x] Yazının haritası ve bölüm taşıma.
- [x] Her kaydı saklayan geçmiş; tamamına ya da tek paragrafa dönme.
- [x] Hatalar ve kendine notlar kenarda; "Ekle" menüsüne "Kendine not" (21.4'ten). Notlar yayına ve git'e çıkmaz.

Yapılırken kararlaşanlar:

- Bir başlık bölümüyle birlikte taşınır: kendisinden sonra aynı düzeyde ya da daha üstte bir başlık gelene kadar her şey. Klavyede Alt + yukarı/aşağı aynı işi yapar.
- `#set` gibi altındakileri etkileyen bir kuralın üstünden parça taşınmaz; panel nedenini söyler.
- Geçmiş ve notlar `.typeset/admin/` içindedir: git'e, yayına çıkmaz ve `typeset clean` ile silinmez. Bu yüzden bilgisayar değişince de taşınmazlar; sunucuda bu klasörün kalıcı bir yerde durması gerekir.
- Her kayıt saklanır. Şeritte birbirine yakın kayıtlar tek çubuktur: son bir saatte bir dakika, daha eskisinde beş dakika. Çok yazı silinen kayıt hep yeni çubuk açar, silinmeden önceki hâl böylece bulunur.
- Bir sayfanın geçmişi 4 MB'yi geçerse önce çubuğu olmayan kayıtlar, yetmezse en eski yarısı silinir.
- Başka programla yapılan değişiklik de geçmişe girer (panel açıkken ya da sayfa sonra açılınca).
- Sayfa taşınınca geçmişi ve notları onunla gider; çöpten kalıcı silinince onlar da silinir.
- Eski bir hâle dönmek şimdiki hâli silmez, o da geçmişte kalır; "Geri al" ile hemen dönülür.
- Not, yanında durduğu parçayı ilk 80 harfinden tanır. Parça silinirse not eski yerinde kalır, parça geri gelince yanına döner.
- Dar pencerede harita (1000 pikselin altında) ve notlar (1240'ın altında) düğmeyle açılır; telefonda geçmiş de öyledir.

### 21.7 Öteki ekranlar

- [x] Site, Yazılar, Görseller, Görünüm, Veri, Ayarlar ve Yayımla.
- [x] Taslakta çizilmeyenler aynı tasarımla: çeviriler, çöp kutusu, tema kurma, paketler, kancalar, giriş ve oturumlar, İngilizce arayüz.
- [x] Faz 20'de panelde bulunan pürüzler ([phase-20.md](phase-20.md), 20.6) burada da düzelmiş olmalı.

Kararlar:

- Ekranlar yerinde yenilendi, adresleri değişmedi. Menü altı başlık: Site, Yazılar, Görseller, Görünüm, Veri, Ayarlar. Çeviriler, takvim, etiketler ve çöp kutusu Yazılar'ın; tema ve menüler Görünüm'ün sekmesidir.
- Site ekranında ve listelerde her yazının yanında kendi biçimi durur: başlıkları, paragrafları, tabloları ve görselleri küçük bir çizim olarak (`GET /api/v1/shapes`).
- Panelin dili ve görünüşü üst çubuktaki ayar düğmesindedir.
- Yazının dosya yolu listede yazmaz; adının üstüne gelince görünür.
- Yeni yazı doğrudan düzenleyicide açılır. Şemada gerekli olan metinler boş yazılır.
- Sayfa gösteren alana panel yine dosya yolunu yazar, çünkü yazı taşınınca yalnız böyle bir bağlantı kendiliğinden düzelir. Elle yazılan kısa adı da tanır. Şablonda ve Typst'te `pages(named: …)` ikisini de bulur.
- Eski tasarımın yazı tipleri (Literata, Typeset Mono) ve çizim işaretleri kaldırıldı.

### 21.8 Geçiş

- [x] Yeni panel hazır olana kadar bugünkü çalışmaya devam eder; sonra eski arayüz kaldırılır.
- [x] Erişilebilirlik ve klavye testleri kalıcı olur (Faz 19'dan kalan).
- [x] Kılavuzlar ve ekran görüntüleri yenilenir. Yeni sürüm yayımlanmadan önce sahibine sorulur.

Kararlar:

- Tek düzenleyici var, adresi `/edit`. Eskisinin yapıp yenisinin yapmadığı işler önce taşındı: bilgi formu ("Bilgiler"), "⋯" menüsü (PDF, taşıma, çeviri, silme, kendiliğinden kaydetme), sayfanın genişliği, çevirinin yanında aslı, adresteki satıra gitme, görsel bırakma ve yapıştırma, Typst metninde öneri ve katlama.
- Bütün ekranlar axe-core ile denetlenir (WCAG 2.2 AA ve iyi uygulamalar; 1440 px açık, 390 px koyu). Bir test her ekranda Tab ile her şeye ulaşıldığını ve odağın göründüğünü, bir başkası yeni bir yazının faresiz yazıldığını denetler.
- Bu testlerin bulduğu: yazıya yalnız fareyle girilebiliyordu. Tab artık yazıya götürür, Esc ve Tab dışarı çıkarır.
- Boyut 230 KB'ye inmedi, sınır 280 KB kaldı ([21-panel-design.md](../decisions/21-panel-design.md)).
- Telefon klavyesi yalnızca taklit edilerek denendi; gerçek telefonda sahibi denedi, çalışıyor (25.12.2026, 1.2.0).

## Çıkış kriteri

- Typst bilmeyen biri, hiç işaret yazmadan görseli, tablosu, kodu ve dipnotu olan bir yazı hazırlayıp yayımlayabiliyor.
- Her düğmenin yazdığı Typst gerçek derleyiciden hatasız geçiyor ve sitede görünüyor.
- Var olan bir yazıyı açıp kaydetmek, dokunulmayan yerlerde tek bayt değiştirmiyor.
- Bugünkü panelin testlerinin kapsadığı her iş yeni panelde de yapılabiliyor.

## Kapsam dışı

- Sayfa sonu ve satır numarası gibi yalnızca kâğıtta anlamı olan özellikler.
- Aynı yazıda birden çok kişinin aynı anda çalışması.
