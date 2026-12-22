[English](CONTRIBUTING.md) · **Türkçe**

# Katkıda bulunmak

Yardım etmek istediğin için teşekkürler. Bu sayfa seni sıfırdan, birleştirilebilecek bir değişikliğe götürür.

**Büyük bir değişiklikten önce** onu anlat. Bazı şeyler [bilerek dışarıda bırakıldı](docs/tr/how-it-works.md#ne-yapmaz), akşamına yazık olmasın.

**Güvenlik açığı mı buldun?** Lütfen [özel olarak bildir](SECURITY.tr.md).

## Hazırlık

Linux ve [rustup](https://rustup.rs) gerekir. Rust'ın doğru sürümü kendiliğinden gelir.

```sh
git clone https://github.com/hexionis/typeset
cd typeset
cargo build -j 4
```

İlk derleme uzun sürer ve çok bellek ister, çünkü içinde bütün Typst var. Yarıda kesilirse `-j 2` dene. Çıktı `target/`'ta kalsın; `/tmp` çoğu zaman küçük gelir.

Her özelliği bir kez kullanan örnek siteyle bak:

```sh
cargo run -- dev --open --root examples/showcase
```

Bazı testler, yalnızca o parçalara dokunduğunda, daha fazlasını ister:

| Ne için | Gereken |
|---|---|
| TypeScript kancaları; Vue, Svelte, Solid | Node.js, Bun ya da Deno |
| gerçek tarayıcıdaki testler | Chromium ya da Chrome |
| değişen bağımlılıklar | `cargo-deny`, `cargo-about` |

## Yolunu bul

[Nasıl çalışır?](docs/tr/how-it-works.md) parçaları on dakikada anlatır. Onları üç kural bir arada tutar, ilkinin başında bir test bekler:

1. **Typst'e yalnızca `typeset-typst` dokunur,** sabit sürümlerle ve `typst` crate'inin kendisini hiç kullanmadan.
2. **Dışarıdan gelen kod programın içinde çalışmaz.** Eklenti yok. Giriş kapısı [açık yüzey](docs/tr/reference/surface.md) ve [kancalardır](docs/tr/extending.md).
3. **Açık yüzeyde yazanlar** bütün 1.x sürümlerinde olduğu gibi kalır.

## Göndermeden önce

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Dördü de hatasız ve uyarısız. Bir de, ilgiliyse:

- [ ] **Yeni ya da değişen öğenin** bir anlık görüntü testi var: bir `.typ` dosyası ve vermesi gereken HTML.
- [ ] **Değişen ad ya da ayar** [`docs/reference/surface.md`](docs/reference/surface.md)'de ve [Türkçesinde](docs/tr/reference/surface.md); `surface.rs` dosyalarındaki testi de onu biliyor.
- [ ] **Değişen davranış** kılavuzda ve [`CHANGELOG.md`](CHANGELOG.md)'de, İngilizce ve yapabiliyorsan [Türkçe](CHANGELOG.tr.md). Yapamıyorsan söyle, biz yazarız.
- [ ] **Değişen bağımlılıklar:** `cargo deny check` geçiyor ve `licenses/THIRD-PARTY.md`, `licenses/about.toml`'daki komutla yenilendi.

Commit'ler küçük olsun, her biri tek iş yapsın; mesaj ne olduğuyla başlasın: `feat:`, `fix:`, `docs:`, `test:`, `chore:` ya da dokunduğu parça.

Kod, yorumlar, commit mesajları ve dosya adları İngilizcedir. Kılavuzların İngilizcesi `docs/`, Türkçesi `docs/tr/` klasöründedir; dosya adları aynıdır ve her biri ötekine bağlantıyla başlar.

## Lisans

Typeset, kullananın seçimine göre **MIT ya da Apache-2.0** ile lisanslıdır. Katkın da öyle olur. ([MIT](LICENSE-MIT), [Apache](LICENSE-APACHE))
