[English](../README.md) · **Türkçe**

# Typeset kılavuzu

Sayfalarını Typst ile yazarsın, Typeset onlardan bir web sitesi yapar. Bu kılavuz seni ilk sayfadan yayındaki siteye götürür, sonra da ardından gelen soruları yanıtlar.

Typst'i iyi bilmen gerekmez: başlık `= Başlık`, liste maddesi `- madde` diye yazılır, gerisi bekleyebilir.

## Önce bunları oku

1. **[Başlarken](getting-started.md)**: Typeset'i kur, bir site oluştur, yazdıkça değiştiğini gör. On dakika.
2. **[İçerik yazmak](content.md)**: bir sayfaya konabilecek her şey. Blog istiyorsan ardından [Koleksiyonlar](collections.md).
3. **[Yayına almak](deploy.md)**: siteyi internete aç.

Eksiksiz bir site için bunlar yeter. Aşağıdakiler ihtiyacın olduğunda.

## Gerekeni seç

**Dosya yerine düğme istiyorsan**
- [Yönetim paneli](admin.md): tarayıcıdan yaz, görsel ekle, ayarları değiştir, yayımla.
- [Paneli sunucuda kullanmak](admin-server.md): aynısı, telefonundan.

**Başka türlü görünsün istiyorsan**
- [Temalar](themes.md): bir tema kur ve ayarla.
- [Şablonlar ve stil](templates.md): sayfanın çevresindeki HTML, CSS, paylaşım görselleri, PDF.
- [Tema yazmak](theme-authoring.md): başkalarının da kullanabileceği bir tema yap.

**Daha fazlasını yapsın istiyorsan**
- [Veri](data.md): sayfaların okuduğu tablolar ve tablolardan yapılan sayfalar.
- [`@typeset/web`](web-package.md): sitenin geri kalanını bilen sayfalar.
- [Betikler](scripts.md): sayfalarında TypeScript, npm paketleri.
- [Etkileşimli parçalar](islands.md): bir sınav, bir hesap makinesi; sevdiğin kütüphaneyle ya da kütüphanesiz.
- [Typeset'i genişletmek](extending.md): derlemeden önce ve sonra kendi programların.

**Bir şeye bakacaksan**
- [Yapılandırma](configuration.md): `site.toml`'un bütün ayarları.
- [Komutlar](commands.md): bütün komutlar ve seçenekleri.
- [Açık yüzey](reference/surface.md): güvenebileceğin bütün adlar.
- [Neler bozulmaz?](compatibility.md): yeni bir sürüm neyi değiştirebilir, neyi değiştiremez.

## Çalışan sitelerden öğren

- [`examples/showcase/`](../../examples/showcase/) her özelliği bir kez kullanır. Neyin nerede olduğu [kendi README'sinde](../../examples/showcase/README.md) yazılı.
- [`examples/docs/`](../../examples/docs/) `docs` temasıyla yapılmış, iki dilli küçük bir belge sitesidir.

İçinin nasıl çalıştığını merak ediyorsan: [Nasıl çalışır?](how-it-works.md)
