# Faz 20 — Gerçek site: romlab.dev

Ortak kurallar: [README.md](README.md). Önkoşul: 1.1.0 (panel ve sunucu kipi). Planın açık kalan 10.6 maddesinin yerine geçer.

## Karar ve sınır

Sahibin kararı (22.12.2026): Typeset'in ilk gerçek sitesi romlab.dev'dir.

- **Site kendi deposundadır** (`romlab.dev`). Tasarımı, metinleri ve ayarları bu depoya girmez (KS-9). Buraya yalnızca site yapılırken Typeset'te bulunan eksikler ve hatalar girer.
- **Amaç aracı gerçek kullanımda denemektir.** Yeni özellik ancak site ona gerçekten ihtiyaç duyarsa eklenir; siteye özel bir iş araca konmaz.
- **Site statik kalır.** Üyelik ve forum Typeset'in kapsamı dışındadır; gerekirse ayrı bir programla, ayrı bir alt alan adında olur.

## Başlangıç durumu (22.12.2026)

Depo var ama boş; `romlab.dev` ana adresinin DNS kaydı yok (alt adlar Cloudflare Tunnel'dan çalışıyor); sunucuda siteye ait bir uygulama yok. Taşınacak eski içerik ya da korunacak eski adres yok.

## Adımlar

### 20.1 İçerik ve tasarım kararı

- [x] Sahibiyle kararlaştırılır: sitenin amacı, ilk bölümleri, dilleri, koyu/açık görünüm.
- [x] Tasarım planı yazılır ve onaylanır. Ortak görsel dil (`design-system`) temel alınmadı: sahibi sıfırdan bir tasarım istedi ve onu seçti.

### 20.2 Depo ve tema

- [x] `typeset create` düzeninde iskelet, sitenin kendi teması, Dockerfile (`ghcr.io/hexionis/typeset:1`), CI'da `typeset build --strict`.
- [x] Ana sayfa, liste, yazı ve 404 sayfaları; 390 px'te ve geniş ekranda, koyu ve açık görünümde bakılır.

### 20.3 İlk içerik

- [x] Menüler, ana sayfa ve her bölümden en az bir gerçek sayfa. Yazılar panelden yazılır: panelin ilk gerçek denemesi budur.

### 20.4 Yayın

- [x] Coolify uygulaması ve ana adresin DNS kaydı (DNS değişmeden önce sahibine sorulur).
- [x] Yayındaki sitede ölçülür: Lighthouse ≥ 95, kırık bağlantı yok, besleme ve site haritası doğru adresle.
  - Ölçüldü (22.12.2026): 23 adreste kırık bağlantı yok; Lighthouse (telefon) başarım 97, öteki üç puan 100.

### 20.5 Panel sunucuda

**Durum (22.12.2026):** Panel kuruldu, sahibi parolasını belirledi ve girdi. Depoya gönderilen değişiklik webhook ile kendiliğinden yayına çıkıyor (denendi). Kalan denemeler sahibin kararıyla yeni panel (Faz 21) yayımlanıp sunucuya geçince yapılacak: telefonda kullanım, panelden yayımlama, silip yeniden kurma.

- [x] [docs/admin-server.md](../tr/admin-server.md) adım adım izlenerek kurulur; kılavuzun yanlış ya da eksik yeri düzeltilir. 19.12'de denenemeyenler burada denenir: yayımlanan imaj, gerçek Coolify, GitHub anahtarı, HTTPS, gerçek telefon.
- [x] Panelden yayımlanan değişiklik kendiliğinden yayına çıkar. (25.12.2026, 1.2.0: sahibi panelden yayımladı, bir dakikada sitedeydi.)
- [x] Panelin kalıcı klasörü silinip kılavuzla yeniden kurulur: sitenin hiçbir şeyi kaybolmamalı. (25.12.2026: sahibin kararıyla ayrı bir panelle, bu bilgisayarda; yayımlanan 1.2.0 imajı, `compose.yaml` ve romlab.dev'in kopyasıyla. Yayımlanmış 51 dosya aynen geri geldi, yeniden yayımlandı; yayımlanmamış değişiklik, eski oturum ve parola gitti. Kılavuza bölümü eklendi.)

### 20.6 Kullanım dönemi

- [ ] Sahibi siteyi bir süre bilgisayardan ve telefondan panelle yönetir; takıldığı her yer bu dosyaya yazılır.
  - 20.2'de: şablonda `pages(where={"alan": …})`, o alanı yazan hiçbir sayfa yokken (boş koleksiyon) derlemeyi durduruyor; alan şemada tanımlıysa boş liste dönmeli. → Düzeldi (21.7).
  - 20.2'de: yana kayan kod kutusu klavyeyle kaydırılamıyor (axe: `scrollable-region-focusable`); her temanın kendi betiğiyle çözmesi gerekiyor. → Düzeldi (21.7): kod kutusuna klavyeyle gelinir.
  - 20.3'te: "Taslağı oluştur" panoda bırakıyor; yeni yazı düzenleyicide açılmalı. → Düzeldi (21.7).
  - 20.3'te: şemada gerekli olan özet, yeni yazıya "TODO" olarak yazılıyor. Boş bırakılmalı ya da yayımlamadan önce uyarmalı; yoksa sitede "TODO" görünebilir. → Düzeldi (21.7): boş yazılır.
  - 20.3'te: sayfa başvurusu alanına panel dosya yolunu yazıyor (`/content/projeler/typeset.typ`), elle yazan kısa adı (`typeset`). Tema ikisini de çözmek zorunda; tek biçim olmalı ya da şablona hazır bir yardımcı verilmeli. → Düzeldi (21.7): `pages(named=…)`.
- [ ] Bulunan hatalar düzeltilir. Yeni özellik istekleri burada yapılmaz, sonraki fazlar için sıralanır.

### 20.7 Sürüm

- [ ] Düzeltmelerle yeni bir sürüm (yayımlamadan önce sahibine sorulur).

## Çıkış kriteri

- romlab.dev yayında ve Typeset'in yayımlanmış sürümüyle derleniyor.
- Sahibi telefondan yazı yazıp yayımlayabiliyor.
- Kullanımda çıkan hataların hepsi düzeltilmiş; istekler sonraki fazlar için sıralanmış.

## Kapsam dışı

- Üyelik, forum, e-posta sunucusu.
- Öteki sitelerin Typeset'e taşınması.
