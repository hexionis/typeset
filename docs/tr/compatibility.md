[English](../compatibility.md) · **Türkçe**

# Neler bozulmaz?

Siten birkaç yıl sonra da derlenmeli. Bu sayfa, yeni bir Typeset sürümü çıktığında neye güvenebileceğini anlatır.

1.0.0'dan beri sürüm numarası bir sözdür ([SemVer](https://semver.org/lang/tr/)):

| | Örneğin | Senin için anlamı |
|---|---|---|
| **sondaki sayı** | 1.0.0 → 1.0.1 | Bir şey düzeldi. Güncelle gitsin |
| **ortadaki sayı** | 1.0.0 → 1.1.0 | Bir şey eklendi. Siten çalışmaya devam eder |
| **baştaki sayı** | 1.x → 2.0.0 | Kullandığın bir şey değişmiş olabilir. [Değişiklik günlüğü](../../CHANGELOG.tr.md) nasıl geçeceğini adım adım gösterir; eski yol en az bir böyle sürüm boyunca uyarıyla çalışmayı sürdürür |

## Söz neleri kapsar?

[Açık yüzeyde](reference/surface.md) `kararlı` yazan her şeyi: komutlar ve seçenekleri, çıkış kodları, ortam değişkenleri, klasör adları, `site.toml`, `theme.toml`, `_collection.toml`, `_from_data.toml` ve `typeset.lock`'taki bütün ayarlar, frontmatter, `@typeset/web`, şablonların bildikleri, kancalar ve TypeScript modülleri. O listeyi testler bekler.

Kapsamadıkları her an değişebilir: mesajların cümleleri, `.typeset/`'in içi, `/assets/` altındaki adların parmak izleri ve Typeset'in kendi şablonlarının içindeki HTML.

## Yine de neler farklı görünebilir?

- **Yeni Typst** ortadaki sayıyla gelir. Typst'in kendisi bir şeyi farklı dizerse günlük bunu yazar.
- **Yeni TypeScript ve birleştirici sürümleri** de öyle, uyumlu oldukları sürece.
- **Yeni uyarılar** bozulma sayılmaz. `--strict` ile derliyorsan bir güncelleme sana daha önce görmediğin birini gösterebilir.

## Temalar

Tema, çalıştığı sürümleri yazar: `typeset = ">=1.0, <2.0"`. Hiçbir 1.x sürümü böyle bir temayı bozmaz.

## Nerede çalışır?

Linux'ta, `x86_64` ve `ARM64`'te. Programlar ve `ghcr.io/hexionis/typeset` Docker imajı ikisi için de derlenir ve denenir. macOS ve Windows desteklenmez.

## Günlüğü okumak

[CHANGELOG.tr.md](../../CHANGELOG.tr.md)'de her sürümün yalnızca gereken bölümleri vardır: **Eklenen**, **Değişen**, **Kullanımdan kalkan** (hâlâ çalışır, gidecek), **Kaldırılan**, **Düzeltilen** ve **Geçiş** (senin yapman gerekenler).

---

[← Açık yüzey](reference/surface.md) · [Kılavuz](README.md)
