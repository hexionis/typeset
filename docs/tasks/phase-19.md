# Faz 19 — Yönetim paneli: `typeset admin`

Ortak kurallar: [README.md](README.md). Önkoşul: Faz 16; şema motoru, tema ayarları ve veri dosyaları paneldeki formların temelidir. 1.0'dan (Faz 17) sonra bir küçük sürüm (1.x) özelliği olarak gelir.

## Karar ve sınır

Sahibin kararı (11.12.2026): gelişmiş, kapsamlı, ayrıntılı ve işlevsel bir web arayüzlü yönetim paneli yapılacak. Bu karar, 06.12.2026'da bırakılan CMS fikrinin yerine geçer.

Panel Typeset'in temel ilkelerini bozmaz:

- **Çıktı yine statik site.** Panel yalnızca sitenin dosyalarını düzenler: `content/`, `data/`, `site.toml`, `static/`, tema ayarları. Yayındaki sitede panel yoktur.
- **Veritabanı yok.** Gerçek kaynak dosyalar ve git'tir. Panelin kendi tercihleri (açık sekmeler, son dosyalar) `.typeset/admin/`'de durur.
- **Ayrı süreç ya da eklenti yok.** Panel `typeset` programının içindedir (yeni crate `typeset-admin`). Arayüzün dosyaları programa gömülür.
- **Varsayılan olarak yerel.** Panel `127.0.0.1`'de açılır, yalnızca o makineden ulaşılır. Sunucuda çalışması (karar 1) ayrı ve bilerek açılan bir kiptir (19.12).
- **Tasarım:** sahibin isteğiyle arayüz `/awwwards-web-designer` skill'iyle tasarlanır ve yapılır (19.2). Görsel kalite yüksek olur; ama bu bir iş aracıdır: hız, okunurluk ve klavyeyle kullanım süsten önce gelir.

## Sahibin kararları (12.12.2026)

1. **Panel nerede çalışır?** Sahibin bilgisayarında **ve sunucuda** (telefondan, başka bilgisayardan). Önce yerel panel biter (19.1–19.11), sunucu kipi üstüne eklenir (19.12): giriş, oturum, HTTPS. Yerel panelin her parçası sunucu kipine uyacak biçimde yazılır; tek kullanıcı vardır, hesap ve rol yoktur.
2. **Düzenleyici:** Typst kaynağı için kod düzenleyici, yanında canlı önizleme. Frontmatter, veri ve ayarlar için şemadan üretilen formlar; görsel, bağlantı, tablo ve şekil eklemek için yardımcılar. Word benzeri (WYSIWYG) düzenleyici yok.
3. **Panelin dili:** Türkçe ve İngilizce. İlk açılışta tarayıcının dili, sonra panelden seçilen.

## Hedef kullanım

```sh
typeset admin            # paneli tarayıcıda açar: http://127.0.0.1:1112/?key=…
                         # site, typeset dev gibi http://127.0.0.1:1111/ adresindedir
typeset admin --port 4000 --site-port 4001 --no-open
```

`typeset admin`, `typeset dev`'in yaptığı her şeyi yapar (canlı yenileme, hata ekranı) ve üstüne paneli açar. Tek süreç, tek izleyici, tek derleme. Taslaklar ve ileri tarihli yazılar önizlemede görünür.

Panelin adresi sitenin adresinden **ayrıdır** (başka kapı numarası). Aynı adreste olsalardı sitenin kendi betikleri ve npm paketleri paneli kullanabilir, `[hooks]` üzerinden bilgisayarda program çalıştırabilirdi.

## Adımlar

### 19.1 Mimari ve temel

- [x] ARCHITECTURE: KR-16 ve §7.8; "Kapsam dışı" ile V-2 güncellendi. CLAUDE.md'deki katman listesine `typeset-admin` eklendi.
- [x] Crate `typeset-admin`:
  - HTTP API (axum, `typeset-server`'ın yanında), JSON, sürümlü (`/api/v1/…`, panelin kendi adresinde).
  - `typeset-site`'ın açık API'sini kullanır; Typst türü dışarı sızmaz (mevcut kural).
  - Panel ilk derlemeyi beklemeden açılır; izleyici de ilk derlemeden önce başlar (derleme sürerken yapılan değişiklik kaçmaz).
- [x] Arayüzün teknik temeli:
  - `ui/`: TypeScript + Preact, Typeset'in kendi rolldown hattıyla derlenir. Derlenmiş dosyalar (`bundle/`) `include_bytes!` ile programa gömülür.
  - Karar: derlenmiş paket **depodadır**, `tests/bundle.rs` güncel olduğunu denetler ve `UPDATE_BUNDLE=1` ile yeniler. `build.rs`'in derlemesi reddedildi: Typeset'i derlemek ağ (TypeScript, npm) isterdi ve rolldown iki kez derlenirdi.
  - Programın boyutuna etkisi (hedef: +2 MB'tan az): temel +0,68 MB (102,87 → 103,56 MB); asıl ölçüm arayüz bitince (19.11).
- [x] Güvenlik:
  - Yalnızca `127.0.0.1`'e bağlanır; sitenin adresinden ayrı bir adrestedir.
  - Her açılışta rastgele bir anahtar üretilir (bağlantıda; sonra oturum çerezinde, `HttpOnly`, `SameSite=Strict`).
  - Her istekte `Host` denetlenir (DNS rebinding). API'de `Sec-Fetch-Site` (sitenin betikleri aynı makinenin başka kapısıdır, çerez gider). Durum değiştiren istekte ayrıca `Origin` ve oturumun belirteci.
  - Bütün dosya yolları site köküne hapsedilir: `..`, sembolik bağ ve mutlak yol reddedilir; kaçışı çekirdek de engeller (`openat2`, `RESOLVE_BENEATH`).
  - `.git/`, `.typeset/`, `node_modules/`, `dist/` ve kökteki gizli dosyalar ne okunur ne yazılır.
  - Panelin kendi CSP'si katıdır (`default-src 'none'`).
- [x] Eşzamanlı değişiklik (sunucu tarafı):
  - Her dosya okunurken içerik özeti alınır. Kaydederken disk değişmişse (dışarıdaki düzenleyici ya da git) yazılmaz; panel diskteki sürümü alır. Çakışma ekranı (fark, birleştir, birini seç) düzenleyiciyle gelir (19.5).
  - Kaydetme tek adımdır (geçici dosya, yeniden adlandırma); derleme yarım dosya görmez, dosyanın izinleri korunur.
  - İzleyici, paneli dışarıdan gelen değişikliklerden anında haberdar eder (SSE).
- [x] Testler: `crates/typeset-admin/tests/api.rs` (her uç nokta, yol hapsi, anahtar/`Origin`/`Host`, çakışma, olaylar); `crates/typeset-cli/tests/admin.rs` gerçek Chromium'da (`tests/common/cdp.rs`: tarayıcıyı süren küçük yardımcı).

### 19.2 Tasarım (`/awwwards-web-designer`)

- [x] Uygulamadan önce skill ile panelin tasarım dili çıkarılır ([plan](../decisions/19-admin-design.md)):
  - Yazı tipleri, renk sistemi (koyu ve açık), boşluk ölçeği, hareket ilkeleri, simgeler.
  - Ana ekranların taslakları: pano, içerik ağacı, düzenleyici + önizleme, medya, ayarlar, yayımlama.
- [x] Tasarım belirteçleri (tokens) tek bir dosyada tutulur (`ui/assets/css/_tokens.css`); bileşen kütüphanesi bunlardan yapılır (`_parts.tsx`, `_shell.tsx`, `_parts.css`).
- [x] Hareket anlam taşır (geçiş, durum değişimi) ve `prefers-reduced-motion`'a uyar.
- [x] Erişilebilirlik: WCAG 2.2 AA, tam klavye kullanımı, odak görünürlüğü, ekran okuyucu etiketleri.
- [x] Sahibe tasarım önizlemesi gösterilir; onay alınmadan 19.3'e geçilmez (onaylandı).

### 19.3 Pano

- [x] Sitenin durumu:
  - Son derleme: süre, sayfa sayısı, hata ve uyarılar (tıklanınca ilgili düzeltme satırı açılır).
  - Taslaklar ve ileri tarihli yazılar.
  - Git durumu: değişen dosyalar, gönderilmemiş commit'ler, son yayımlar.
- [x] Sağlık:
  - Kırık bağlantılar, erişilebilirlik sorunları (`a11y.rs`).
  - Eksik özet ya da paylaşım görseli olan sayfalar (alt metin ve özet yerinde yazılıp geri alınır).
  - Eksik çeviriler, büyük görseller, JS bütçesini aşan sayfalar (15.8).
  - Son kancaların sonucu.
- [x] Hızlı işlemler: yeni yazı, siteyi denetle, siteyi aç (derleme/yayımla ekranı 19.9'da).

### 19.4 İçerik yönetimi

- [x] İçerik ağacı:
  - Koleksiyonlar, klasörler ve diller; arama ve süzgeçler (taslak, etiket, dil, tarih).
  - Geniş ekranda tablo, telefonda kart listesi; sütunlar şemadan. Yalnız görünen satırlar çizilir.
- [x] Sayfa işlemleri:
  - Oluştur (şablon ve koleksiyon şemasından iskeletle), çoğalt, yeniden adlandır, taşı, sil (çöp kutusuna, geri alınabilir).
  - **Taşıma ve yeniden adlandırma eski adresi `aliases`'a kendiliğinden ekler**, siteye içeriden verilen bağlantıları günceller (onayla).
  - Toplu işlem: etiket ekle/kaldır, taslak yap/yayımla, taşı.
- [x] Taslak ve zamanlama: yayın tarihi seçici, sürükle-bırak takvim; "şu tarihte yayımlanacak" listesi.
- [x] Çeviriler:
  - Sayfa × dil matrisi: eksik olanlar görünür.
  - "Çevirisini başlat": `translation_key` ile bağlı yeni dosya.

### 19.5 Düzenleyici

- [x] Kod düzenleyici: CodeMirror 6 (npm, panel paketine girer).
  - Typst sözdizimi renklendirmesi (Typeset'in mevcut renklendirme dilbilgisinden ya da bir Lezer dilbilgisinden).
  - Otomatik girinti, ayraç eşleme, katlama, çoklu imleç, ara/değiştir.
- [x] Tanılar satır içinde: Typst ve Typeset hataları kaydetmeden, yazarken (dev derleyicisiyle, gecikmeli). Hata listesi ve "sonraki hata".
- [x] Canlı önizleme:
  - Yan panelde, kaydetmeden (taslak içerik bellekte derlenir, diske yazılmaz).
  - Kaydırma senkronu (kaynak satırı ↔ HTML öğesi).
  - Cihaz genişliği seçici; koyu/açık; PDF önizlemesi.
- [x] Tamamlama ve yardımcılar:
  - `@typeset/web` işlevleri, `page-link` için sayfa seçici.
  - Görsel ekle (medyadan), tablo oluşturucu, kod bloğu, matematik (canlı formül önizlemesi).
  - Typst etiketleri ve çapraz başvurular için tamamlama.
- [x] Frontmatter formu:
  - Koleksiyon şemasından (Faz 16): tarih seçici, etiket seçici (var olan terimlerden), `enum`, `ref` seçici, görsel seçici.
  - Form ↔ kaynak iki yönlü: form değişince yalnızca `#metadata` bloğu yeniden yazılır, gerisine dokunulmaz.
- [x] Kaydetme:
  - Otomatik kayıt (ayarlanabilir) ve elle kayıt (Ctrl+S).
  - Oturum içi geri alma geçmişi.
  - Kaydedilmemiş değişiklik uyarısı.
- [x] Odak modu, kelime sayısı, okuma süresi.

**Yapılan:** `/edit/<yol>`. Sunucu tarafı `desk.rs` (panel), `preview.rs` ve `form.rs` (`typeset-site`), `drafts.rs` ve `client/draft.js` (`typeset-server`).

- Renklendirme kendi küçük dilbilgimizdir (`_typst.ts`). Typst'inki tarayıcıya inemeyecek kadar büyük, hazır bir Lezer dilbilgisi de yok.
- Hatalar satırının altında yazar, düzeltilebilenlerin düğmesi vardır (Ctrl+.); F8 sonrakine gider. Hata varken otomatik kayıt durur, Ctrl+S yine kaydeder.
- Dosya bu arada başka yerde değişirse üzerine yazılmaz, hangisinin kalacağı sorulur.
- Kaydedilmeyen yazı, panelde başka ekrana geçince bellekte durur; sekme kapanırken tarayıcı uyarır.
- Çeviride önizlemenin yerinde önce yazının aslı durur.
- Otomatik kaydın yalnızca açık/kapalı ayarı var.
- Önizleme, derlemenin sonundaki denetimleri (site içi kırık `link("/…")` gibi) yapmaz; onlar kaydedince Pano'da görünür.

### 19.6 Medya kitaplığı

- [x] Yükleme: sürükle-bırak, çoklu dosya. Hedef: sayfanın klasörü ya da `static/`.
- [x] Hangi sayfaların hangi görseli kullandığı (geriye dönük kullanım).
- [x] Kullanılmayan dosyalar listesi.
- [x] Görsel varyantlarının önizlemesi (`[images]` genişlikleri, AVIF/WebP); boyut uyarıları.
- [x] Alt metin denetimi: alt metni olmayan görseller listelenir ve panelden eklenir.
- [x] Kırpma ve odak noktası yok; özgün dosya değiştirilmez.

**Yapılan:** `/media`. Sunucu tarafı `media.rs` (panel).

- Yükleme klasörü düğmenin yanında seçilir; kendiliğinden en çok görselin durduğu klasördür. Düzenleyicide yazıya bırakılan ya da yapıştırılan görsel yazının klasörüne gider ve satırı eklenir.
- Aynı adda dosya varsa üstüne yazılmaz, yenisi `-2` alır; aynı dosya ikinci kez yüklenmez. En çok 64 MB; adı görsel olup içi olmayan dosya geri çevrilir.
- Kullanım, dosyaların metninden okunur: `.typ` kaynaklarındaki yollar, öteki dosyalarda (şablon, CSS, veri, ayar) dosya adı. Adı program parçalayarak üreten bir yazı bulunamaz; bu yüzden silinen görsel çöp kutusuna gider.
- Alt metin `image("…")` çağrılarına yazılır. Birkaç yerde aynı metin varsa birlikte değişir. Boş alt metin (`alt: ""`) süs sayılır, eksik sayılmaz.
- Varyantlar derlemenin kendi önbelleğinde hazırlanır: sonraki derleme onları yeniden yapmaz.
- Görsellerin adını değiştirmek ya da taşımak yok.

### 19.7 Veri, taksonomi ve menüler

- [x] Veri dosyaları (Faz 16):
  - Şemadan form ya da tablo düzenleyici; CSV için tablo.
  - Doğrulama yazarken yapılır.
  - Biçim korunur: TOML'da yorumlar ve sıra (`toml_edit`).
- [x] Taksonomiler: terimler, sayfa sayıları; terimi yeniden adlandır, birleştir, sil (bütün sayfalarda, önizlemeli).
- [x] Menüler: sürükle-bırak sıralama, alt menüler, dil başına menüler; `site.toml`'a yorumlar korunarak yazılır.

**Yapılan:** `/data`, `/terms`, `/menus`. Sunucu tarafı `data.rs`, `terms.rs`, `menus.rs` (panel) ile `rewrite.rs`, `data_form.rs` (`typeset-site`).

- Dosyanın içindeki her liste bir tablo, öteki alanlar form olur. Alanlar şemadan gelir, şema yoksa dosyadaki değerlerden çıkarılır. Satırlar sürüklenir, Alt ve oklarla taşınır, çoğaltılır, silinir.
- Yalnızca değişen değerler yazılır; TOML yorumları satırıyla birlikte taşınır. Yazılan dosya yeniden okunup istenen değerlerle karşılaştırılır, uymuyorsa kaydedilmez.
- YAML yalnızca metin olarak düzenlenir: tabloyla yazılsa yorumları kaybolurdu.
- Hatalı veri kaydedilemez. Kaydedilmeyen değişiklikler başka ekrana geçince durur.
- Terim değişikliği önce söylenir: kaç yazı değişir, birleşir mi, adresi ne olur. Eski adres `[taxonomies]` altındaki yeni `renamed` ayarıyla yenisine yönlenir. Etiketini veri dosyasından alan yazılar değiştirilemez, listelenir.
- Menüde en çok iki sıra kurulur; dosyada daha derini varsa korunur. Kendi menüsü olmayan dil, panelde kaydedilince kendi menüsünü alır. Kendini menüye koyan yazılar altta listelenir, yerleri yazının bilgilerinden değişir.
- Planda olan "verinin sitede görünüşü" yapılmadı; kullanan yazıların bağlantısı var.

### 19.8 Ayarlar, tema ve paketler

- [x] `site.toml` formu, bölümlere ayrılmış (genel, diller, derleme, görseller, betikler, kancalar, profiller):
  - Yazarken doğrulama; her alan için `docs/configuration.md`'den kısa açıklama.
  - "Ham TOML" sekmesi: aynı dosyayı kod olarak düzenleme.
- [x] Tema (Faz 14):
  - Kurulu tema, sürüm, kaynak.
  - Tema ayarları formu (şemadan) ve canlı önizleme.
  - Tema yükleme ve güncelleme: farkın görsel gösterimi, ezilen dosyaların uyarısı.
  - `eject`.
- [x] npm paketleri: liste, ekle, kaldır, güncellenebilir paketler (`typeset add/remove` ile aynı yol).
- [x] Kancalar: tanımlı kancalar, son çalışma sonuçları ve süreleri; elle "şimdi çalıştır".

**Yapılan:** `/settings` (form, `site.toml`, paketler, kancalar) ve `/theme`. Sunucu tarafı `settings.rs`, `theme.rs`, `packages.rs` (panel) ile `settings.toml`, `settings_form.rs` (`typeset-site`).

- Ayarların adı, açıklaması, varsayılanı ve sınırı `settings.toml` şemasındadır; bir test varsayılanların derlemenin kullandıklarıyla aynı olduğunu denetler. Diller, etiket türleri ve profiller sitenin kendisinden eklenir.
- Form ve dosya aynı taslağı değiştirir. Değişecek satırlar yanda görünür, hatalı değer kendi yerinde söylenir ve kaydedilmez. Varsayılana dönen, dosyada da olmayan ayar yazılmaz.
- Tema ayarları kaydedilmeden sitede görünür (`POST look`): site, bellekteki `site.toml` ile bir kez daha yüklenir. Zor okunan vurgu rengi için "Koyult" ya da "Aç" önerilir.
- Tema kurma siteyi değiştirmez; tema önce denenir, sonra kaydedilir. Güncelleme önce ne değişeceğini ve sitenin kendi kopyası olan dosyaların farkını gösterir. Elle değiştirilmiş temada kaybolacak değişiklikler söylenir.
- Paketleri yarn, pnpm ya da bun yönetiyorsa panel yalnızca listeler.
- "Şimdi çalıştır" kancaları tek başına değil, yayımlanacak sitenin denetimiyle birlikte çalıştırır: kancalar derlenen siteyi okuyabilir.
- Argümanı olan kanca formda değiştirilmez, dosyada değiştirilir.
- 19.12 için: panelden kanca yazabilen ve tema kurabilen biri sunucuda program çalıştırabilir. Sunucu kipinde bu ekranlar ayrıca ele alınmalı.

### 19.9 Derleme, denetim ve yayımlama

- [x] Derleme:
  - "Derle" düğmesi; ilerleme, sonuç raporu (sayfa sayısı, süre, boyutlar, en ağır sayfalar).
  - "Önizle" (`typeset preview` gibi, yeni sekmede).
- [x] Denetim: `typeset check` ve `typeset doctor` sonuçları; her bulgu tıklanınca dosya ve satır açılır.
- [x] Git (sistemdeki `git`):
  - Değişen dosyalar ve satır satır fark.
  - Dosya seçerek commit (iletiyi panel önerir, sahibi düzenler).
  - Gönder, çek; dal adı.
  - Sayfa geçmişi (o dosyanın commit'leri) ve eski sürüme geri dönme.
- [x] Yayımla akışı:
  1. Denetim yapılır; hata varsa durur.
  2. Commit atılır.
  3. Gönderilir.
  4. İsteğe bağlı olarak dağıtım tetiklenir (ör. Coolify'ın dağıtım webhook'u). Adres panelde gizli tutulur, git'e yazılmaz: `.typeset/admin/secrets.toml` ya da `TYPESET_DEPLOY_HOOK`. `site.toml`'a konmaz, çünkü o dosya git'tedir.
- [x] Tehlikeli işlemler (silme, eski sürüme dönme) onay ister ve geri alınabilir olur. Zorla gönderme (force push) hiç yapılmaz.

**Yapılan:** `/publish` (yayımlama), `/publish/build` (derleme ve denetim), `/publish/history/<yol>` (bir dosyanın geçmişi). Sunucu tarafı `publish.rs`, `git.rs`; `typeset doctor`'ın denetimleri `typeset-site`'a taşındı (`doctor.rs`), panel ile komut aynısını kullanır.

- Denetim, çalışma klasörünü değil **seçilenleri** derler: geçici bir git dizini (`GIT_INDEX_FILE`) `.typeset/admin/publish/`'e yazılır ve site orada kurulur. Seçilmeyen bir dosyaya muhtaç yayım böylece durur. Hata commit'ten önce çıkarsa hiçbir şey değişmez.
- Commit yalnızca seçilenleri alır; sahibinin git'te hazırladığı başka dosyalar yerinde kalır. Taslaklar ve hatalı sayfalar kendiliğinden seçilmez.
- Önce depoya bakılır. Orada bu bilgisayarda olmayan commit varsa yayımlanmaz, "Oradakileri al" önerilir. Birleştirme çakışırsa geri alınır, dosyalar olduğu gibi kalır.
- Eski yayıma dönmek yeni bir commit'tir; bilgisayardaki dosyalara dokunmaz. Sonraki değişiklikler yeniden bekleyenlere düşer ama kendiliğinden seçilmez.
- Bir dosyayı eski hâline ya da yayındaki hâline döndürmek öteki düzenlemeler gibi geri alınır.
- Yayım sunucuda çalışır; sekme kapansa da sürer, durumu `published` olayıyla gelir.
- Dağıtım adresi arayüze hiç gönderilmez, yalnızca alan adı görünür. Dosya 0600 izinlidir ve klasörün kendi `.gitignore`'u vardır.
- `ssh` anahtarının parolası ya da depo parolası sorulamaz: bunları `ssh-agent` ya da git'in kendi parola yöneticisi vermelidir. 19.12'de sunucu için ele alınmalı.

### 19.10 Gezinme ve verimlilik

- [x] Komut paleti (Ctrl+K): her sayfaya, ayara ve işleme ulaşma; bulanık arama.
- [x] Klavye kısayolları ve kısayol listesi (`?`).
- [x] Son açılanlar, sekmeler, bölünmüş görünüm.
- [x] Bildirimler: derleme bitti, dışarıdan değişiklik, yayımlama sonucu.
- [x] Panel dili: Türkçe ve İngilizce (karar 3); panelin kendi i18n dosyaları.
- [x] Büyük sitede hız: 5.000 sayfalık sitede panel 1 saniyeden kısa sürede açılır; listeler sanal kaydırmalı; API sayfalı.

**Yapılan:** "Bul ya da yap" (`_find.tsx`, `find.rs`), ekran kısayolları (`_keys.ts`), son açılanlar ve bildirimler (`_store.ts`).

- Ctrl K her yerde, yazarken de açılır: sayfalar, metinlerin içi, ekranlar, `site.toml`'un her ayarı, işlemler ve bulunamayan ad için yeni yazı. Büyük/küçük harf ve aksan ayırmaz; hiçbir şey bulunmazsa bir harfi yanlış yazılmış kelimeyi de arar. Metin araması kelime başlarına bakar ve o satırı açar.
- G ve bir harf ekranlara gider; harfler panelin diline göre değişir (G A Türkçede Ayarlar, İngilizcede Appearance).
- **Sekmeler ve bölünmüş görünüm yapılmadı.** Onaylı tasarımda yoktur: panelin her ekranının kendi adresi vardır, tarayıcının sekmeleri bu işi görür; düzenleyici zaten yazıyı ve önizlemeyi yan yana gösterir. Son açılanlar sol sütunda ve Ctrl K'dedir.
- Bildirimler: panelin dışında değişen dosya, bozulan ve düzelen derleme, başka ekrandayken biten yayım. Başarılı her derleme bildirilmez, alttaki şeritte yazar. "Geri al" taşıyan bildirimin üstüne yazılmaz.
- Paneldeki metinler ayrı i18n dosyalarında değil, kullanıldıkları yerde iki dildedir (`t("…", "…")`): çevirisi unutulan metin derlenmez. 17 ekran İngilizcede tarandı, Türkçe kalan metin yoktu.
- 5.000 sayfada ölçülen (geliştirme derlemesi): panelin verisi 0,12 sn'de gelir (2 MB, sıkıştırılınca 124 KB), listede arama 10–45 ms, Ctrl K'de her tuş 50–200 ms. Listeler 19.4'ten beri sanal kaydırmalıdır. API sayfalanmadı; gerek yok. 19.12'de yanıtlar sıkıştırılmalı.

### 19.11 Belgeler ve yerel panelin kapanışı

- [x] `docs/admin.md` (yeni): açmak, ekranlar, düzenleyici, medya, yayımlama, güvenlik (neden yerel, anahtar), kısayollar.
- [x] `docs/commands.md`: `typeset admin`.
- [x] `docs/reference/surface.md`: `typeset admin` ve `TYPESET_DEPLOY_HOOK`. Panel API'si **iç** kabul edilir; kararlı değildir.
- [x] README'ye kısa tanıtım ve ekran görüntüsü.
- [x] `typeset admin` `--help`'te görünür olur (o zamana kadar gizlidir; `tests/surface.rs` anlık görüntüsü).

**Yapılan:** `docs/admin.md` ve İngilizcesi, komut ve açık yüzey belgeleri, README, CHANGELOG, SECURITY; `typeset admin` artık `--help`'tedir. Kapanış denetiminde bulunan kusurlar düzeltildi:

- **Güvenlik:** `difference`, git'in dışarıda bıraktığı dosyaları da (gizli dağıtım adresi, `.env`, dışarı çıkan bağ) gösterebiliyordu. Artık yalnızca yayımlanabilecek dosyaları gösterir. Tarayıcı bir kez geçen ayrı bir anahtarla açılır: bir programın neyle başlatıldığını bilgisayardaki başkaları da görebilir. Adı gizli bilgi taşıdığını söyleyen dosyalar (`.env`, `*.key`, `*.pem`) yayım için kendiliğinden seçilmez.
- **Düzenleyici:** Saatsiz tarih, şemadaki `datetime` alanında boş görünüyordu. Form isteği bir kez başarısız olursa alanlar kayboluyordu; yeniden istenir.
- **Erişilebilirlik:** axe-core 4.14.1 (WCAG 2.2 AA ve iyi uygulamalar), 13 ekran; açık renkte 1440 px ve koyuda 390 px. Bulunanlar düzeltildi, sonunda bulgu kalmadı. Denetim elle çalıştırıldı, kalıcı test değildir.
- **Hız** (yayın derlemesi, örnek site): LCP masaüstünde en çok 112 ms, 4 kat yavaşlatılmış telefonda 388 ms; kısayolların tepkisi en çok 32 ms. Düzenleyicinin açılışındaki kayma 0,148'den 0,031–0,039'a indi, öteki ekranlar en çok 0,013.
- **Programın boyutu:** 102,87 → 108,10 MB. +5,2 MB, +2 MB'lık hedefin üstündedir; arayüzün kendisi 1,1 MB'tır, kalanı 1.0'dan beri eklenen koddur.
- Panelden gerçek GitHub'a ve Coolify'a yayım denenmedi; ikisi de yerel taklitleriyle denendi.

### 19.12 Sunucu kipi

Aynı panel, sitenin deposunun bir kopyasının durduğu sunucuda; tarayıcıdan her yerden ulaşılır. Ayrıntılar bu adımın başında ARCHITECTURE'a yazılır; taslak:

- [x] Giriş:
  - Tek sahip. Parola yalnızca özet olarak tutulur (argon2id); komutla belirlenir, düz metin hiçbir yere yazılmaz.
  - İkinci adım: tek kullanımlık kod (TOTP) ya da geçiş anahtarı (WebAuthn).
  - Art arda yanlış denemede artan bekleme.
- [x] Oturum: süresi ve boşta kalma sınırı olan, sunucu yeniden başlayınca da süren oturumlar; açık oturumların listesi, uzaktan kapatma, bütün oturumlardan çıkış.
- [x] HTTPS: vekil sunucunun (Traefik, Caddy, Cloudflare Tunnel) arkasında çalışır. Adresi (`https://panel.ornek.com`) açıkça verilir; HTTPS değilse açılmaz. Çerez `Secure` ve `__Host-` önekli.
- [x] Önizlemenin ayrı adresi vardır ve o da oturum ister (taslaklar görünür).
- [x] Sunucuda `[hooks]` ve `package.json` panelden değiştirilemez (sunucuda açıkça izin verilmedikçe): çalınan bir oturum program çalıştıramasın.
- [x] Git: sunucudaki kopya çekilir ve gönderilir (dağıtım anahtarı sunucudaki gizli ayardan); gönderilmemiş değişiklik uyarısı.
- [x] Docker: `ghcr.io/efe-clk/typeset` imajıyla, kalıcı bir klasörle; Coolify'da kurulum adım adım belgelenir.
- [x] Telefon: bütün ana akışlar 390 px genişlikte kullanılabilir.
- [x] Olay kaydı: girişler, yazılan dosyalar, yayımlar.
- [x] Güvenlik gözden geçirmesi (OWASP ASVS; kimlik doğrulama, oturum, erişim bölümleri).

**Yapılan:** Ayrıntılar ARCHITECTURE §7.8'de, kurulum [docs/admin-server.md](../tr/admin-server.md)'de.

- Kod `login.rs` (parola, kod, oturumlar), `gate.rs` (giriş ve önizlemenin kapısı), `limits.rs` (sunucuda yazılabilenler) ve `log.rs`'te. İkinci adım TOTP'dir; geçiş anahtarı yapılmadı.
- Giriş dosyaları sitenin klasöründe değil, kullanıcının durum klasöründedir: sayfalar ve betikler sitenin dosyalarını okuyabilir.
- İmajdaki `typeset-admin` komutu depoyu alır, anahtarı üretir ve paneli açar; compose dosyası `deploy/admin/`'de. Konteynerde yerel bir depoyla baştan sona denendi: parola, giriş, yeni yazı, yayımlama. Yayımlanan imaj, gerçek Coolify, GitHub ve HTTPS vekiliyle denenmedi.
- ASVS 5.0'ın V6 (kimlik doğrulama), V7 (oturum) ve V8 (yetki) bölümleri koda bakılarak gözden geçirildi. Bulunup kapatılanlar: betiklerin site dışındaki dosyaları içe aktarması, sayfaların `.git/config`'i okuması, girişten sonra başka siteye yönlenme (`/<sekme>/site`). Bilinen eksikler: parola sızmış parolalar listesinde aranmaz (6.2.4), şüpheli girişte bildirim gönderilmez, yalnızca kayda yazılır (6.3.5).

## Testler

- [x] API testleri (`crates/typeset-admin/tests/`):
  - Her uç nokta (`find` ve `release` Chromium testlerinde; `packages/latest` ağ istediği için denenmez).
  - Yol hapsi: `../`, sembolik bağ, `.git/`.
  - Anahtar ve `Origin` denetimi.
  - Çakışma algılama.
  - Frontmatter yazımının kaynağın geri kalanını değiştirmemesi (anlık görüntü).
  - TOML yorumlarının korunması.
  - Taşımada `aliases` ve bağlantı güncellemesi.
- [ ] Arayüz birim testleri: bileşenler ve form üretimi (şemadan).
- [ ] Chromium uçtan uca testleri (mevcut Chromium düzeniyle; ilk dördü var, son ikisi kalıcı test değil):
  - Yeni yazı → düzenle → önizleme güncellenir → kaydet → derle.
  - Medya yükle ve sayfaya ekle.
  - Ayarı değiştir → site yenilenir.
  - Commit akışı (yerel geçici git deposunda, ağsız).
  - Panelde erişilebilirlik denetimi (axe-core kuralları ya da mevcut `a11y.rs`).
  - Klavyeyle bütün ana akışlar.
- [x] Hız testi: 5.000 sayfalık sitede açılış ve arama süresi.
- [x] Güvenlik denetimi: OWASP ASVS'nin yerel uygulama için geçerli maddeleri gözden geçirilir; sonuç `docs/admin.md`'nin güvenlik bölümüne yazılır. (19.11'de erişim, oturum, dosya ve git kodu gözden geçirildi; ASVS bölümleri 19.12'de; sonucu `docs/admin-server.md`'de.)

## Çıkış kriteri

- Sahibi hiç terminal açmadan şunları yapabiliyor:
  - Yeni yazı oluşturmak, Typst'i canlı önizlemeyle düzenlemek, görsel eklemek.
  - Frontmatter'ı formla doldurmak, veriyi ve menüleri düzenlemek, tema ayarlarını değiştirmek.
  - Siteyi denetleyip yayımlamak.
- Panel yerelde ve sunucuda güvenli ve hızlı; erişilebilirlik denetiminden temiz geçiyor.
- Sunucu kipinde aynı işler telefondan da yapılabiliyor; giriş yapmadan hiçbir bilgi görünmüyor.
- Paneli hiç açmayan sitenin derlemesi ve çıktısı bayt bayt aynı.

## Kapsam dışı

- Birden çok kullanıcı: hesaplar ve roller.
- Veritabanı.
- Word benzeri WYSIWYG Typst düzenleyici (karar 2).
- Gerçek zamanlı ortak düzenleme.
- Görsel düzenleme (kırpma, filtre).
