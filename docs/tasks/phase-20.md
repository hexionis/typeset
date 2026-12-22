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

- [ ] Sahibiyle kararlaştırılır: sitenin amacı, ilk bölümleri, dilleri, koyu/açık görünüm.
- [ ] Tasarım planı yazılır ve onaylanır; ortak görsel dil (`design-system`) temel alınır.

### 20.2 Depo ve tema

- [ ] `typeset new` ile iskelet, sitenin kendi teması, Dockerfile (`ghcr.io/hexionis/typeset:1`), CI'da `typeset build --strict`.
- [ ] Ana sayfa, liste, yazı ve 404 sayfaları; 390 px'te ve geniş ekranda, koyu ve açık görünümde bakılır.

### 20.3 İlk içerik

- [ ] Menüler, ana sayfa ve her bölümden en az bir gerçek sayfa. Yazılar panelden yazılır: panelin ilk gerçek denemesi budur.

### 20.4 Yayın

- [ ] Coolify uygulaması ve ana adresin DNS kaydı (DNS değişmeden önce sahibine sorulur).
- [ ] Yayındaki sitede ölçülür: Lighthouse ≥ 95, kırık bağlantı yok, besleme ve site haritası doğru adresle.

### 20.5 Panel sunucuda

- [ ] [docs/admin-server.md](../admin-server.md) adım adım izlenerek kurulur; kılavuzun yanlış ya da eksik yeri düzeltilir. 19.12'de denenemeyenler burada denenir: yayımlanan imaj, gerçek Coolify, GitHub anahtarı, HTTPS, gerçek telefon.
- [ ] Panelden yayımlanan değişiklik kendiliğinden yayına çıkar.
- [ ] Panelin kalıcı klasörü silinip kılavuzla yeniden kurulur: sitenin hiçbir şeyi kaybolmamalı.

### 20.6 Kullanım dönemi

- [ ] Sahibi siteyi bir süre bilgisayardan ve telefondan panelle yönetir; takıldığı her yer bu dosyaya yazılır.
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
