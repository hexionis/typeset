[English](../getting-started.md) · **Türkçe**

# Başlarken

On dakika sonra ekranında, sen yazdıkça değişen bir siten olacak.

## 1. Kur

Linux'ta (x86_64 ya da ARM64):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/hexionis/typeset/releases/latest/download/typeset-cli-installer.sh | sh
```

Betik bilgisayarına uygun programı seçer, `~/.typeset/bin` klasörüne koyar ve bu klasörü yola ekler. **Yeni** bir terminal açıp dene:

```sh
typeset --version
```

Sonradan güncellemek için aynı komutu yeniden çalıştır.

<details>
<summary>Elle kurmak</summary>

[Sürümler](https://github.com/hexionis/typeset/releases) sayfasından bir arşiv indir, içindeki `typeset` programını yoldaki bir klasöre koy. Her arşivin yanındaki `.sha256` dosyasıyla indirdiğini doğrulayabilirsin. Arşivdeki `THIRD-PARTY.md`, `FONTS.md` ve `ADMIN.txt`, programın içindekilerin lisanslarıdır.

</details>

<details>
<summary>Kaynaktan kurmak</summary>


Yalnızca henüz yayımlanmamış değişiklikleri denemek istersen gerekir:

1. Rust'ı kur: <https://rustup.rs>. Doğru sürümü depodaki `rust-toolchain.toml` kendisi seçer.
2. Sonra:

   ```sh
   git clone https://github.com/hexionis/typeset
   cd typeset
   cargo install --path crates/typeset-cli --locked
   ```

İlk derleme Typst'i de derler: birkaç dakika sürer ve çok bellek ister. Bellek yetmediği için kesilirse `-j 2` ekle. Güncellemek için `git pull`, sonra aynı `cargo install`.

</details>

## 2. Bir site oluştur

```sh
typeset create sitem --lang tr
cd sitem
```

Hepsi bu kadar:

```text
sitem/
├── site.toml                  ad, adres, dil, menü
├── content/                   sayfaların; klasörler adres olur
│   ├── index.typ              → /
│   ├── hakkinda.typ           → /hakkinda/
│   └── yazilar/               bir koleksiyon: burada blog
│       ├── _collection.toml   ayarları; liste sayfası kendiliğinden çıkar
│       └── ilk-yazi.typ       → /yazilar/ilk-yazi/
├── tsconfig.json              betik yazarsan düzenleyicin için
└── .gitignore                 dist/ ve .typeset/ git'e girmez
```

`--lang tr` örnek metinleri Türkçe yazar. Yazmazsan site İngilizce olur; başka bir dil kodu da verebilirsin, örnekler o zaman İngilizcedir.

## 3. Yaz

```sh
typeset dev --open
```

Siten <http://127.0.0.1:1111> adresinde. `content/index.typ` dosyasını bir metin düzenleyicide aç, bir cümleyi değiştir, kaydet. Başını kaldırdığında tarayıcı çoktan göstermiş olur.

- **Hata mı yaptın?** Mesaj, dosya ve satırıyla birlikte sayfanın üstünde çıkar. Düzeltene kadar altında çalışan son sürüm durur.
- **Taslaklar ve ileri tarihli yazılar** burada görünür, yalnızca burada.
- **Bitti mi?** Terminalde `Ctrl+C`.

Tarayıcıda yazmayı seversen bunun yerine `typeset admin` çalıştır: [Yönetim paneli](admin.md).

## 4. Sayfa ekle

```sh
typeset new page yazilar/ikinci-yazi
```

`content/yazilar/ikinci-yazi.typ` oluşur. Tarihi bugündür, başlığı dosya adından gelir ve içinde şu satır vardır:

```typst
  // Remove this line to publish the page.
  draft: true,
```

Altına yaz, başlığı düzelt, yazı hazır olunca `draft: true` satırını sil. Yepyeni bir bölüm için, örneğin `notlar/`: `typeset new collection notlar`.

## 5. Derle

Önce `site.toml`'a gerçek adresini yaz. Beslemelerdeki, site haritasındaki ve paylaşım kartlarındaki bağlantılar onunla kurulur:

```toml
base_url = "https://www.sitem.com"
```

Sonra:

```sh
typeset build
```

```text
built 4 pages: 0 errors, 0 warnings; left out: 1 drafts (--drafts), 0 future pages (--future); wrote 26 files to dist in 0.0 s
```

`dist/` artık web siten: her sunucunun verebileceği düz dosyalar. Bir hata varsa hiçbir şey yazılmaz, çalışan son `dist/` olduğu gibi kalır. `typeset preview` sonucu sunucudaki gibi gösterir; yönlendirmeler ve 404 sayfası da çalışır.

Sırada: [yayına almak](deploy.md).

## Öteki klasörler

Bunları gerektiğinde kendin oluştur:

| Klasör | Ne için |
|---|---|
| `templates/` | kendi sayfa düzenlerin ([Şablonlar](templates.md)) |
| `themes/<ad>/` | bir tema ([Temalar](themes.md)) |
| `assets/` | CSS, betikler ve tasarım görselleri; işlenir ve önbelleğe uygun adlar alır |
| `data/` | sayfaların okuduğu tablolar ve listeler: TOML, JSON, YAML, CSV ([Veri dosyaları](data.md#veri-dosyaları)) |
| `i18n/` | arayüz sözcükleri, her dil için bir dosya ([Arayüz sözcükleri](templates.md#arayüz-sözcükleri-i18n)) |
| `static/` | olduğu gibi kopyalanan dosyalar: `favicon.ico`, indirilecekler |
| `fonts/` | Typst'in çizimleri ve formülleri için ek yazı tipleri |
| `vendor/packages/` | siteyle birlikte saklanan Typst paketleri ([Yayına almak](deploy.md)) |

## Bir şey ters gidince

| Dene | Ne söyler |
|---|---|
| `typeset check` | hatalar, kırık bağlantılar ve erişilebilirlik sorunları; hiçbir şey yazmaz. `--external` başka sitelere giden bağlantıları da dener |
| `typeset doctor` | ayarlar, klasörler, yazı tipleri, paketler ve önbellek yerinde mi |
| `typeset util render content/hakkinda.typ` | tek bir dosyanın dönüştüğü HTML |
| `typeset clean` | bir şey söylemez: `dist/`'i ve önbelleği siler, temiz bir başlangıç yapar |

Mesajlar İngilizcedir ve yeri gösterir:

```text
error: frontmatter field `date` must be a datetime, like `datetime(year: 2026, month: 12, day: 1)`, not str
 --> content/yazilar/ilk-yazi.typ:1:2
  |
1 | #metadata((
  |  ^^^^^^^^^^
```

---

[Kılavuz](README.md) · sonraki: [İçerik yazmak →](content.md)
