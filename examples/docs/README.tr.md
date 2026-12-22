[English](README.md) · **Türkçe**

# Bir belge sitesi

Hazır `docs` temasıyla yapılmış, iki dilli küçük bir site. Kendi belgelerini yazmak istersen kopyala.

```sh
typeset dev --open --root examples/docs
```

**Neye bakmalı?**

| İstediğin | Bak |
|---|---|
| senin sıranla bir kenar menüsü | `site.toml`'da `sections`, sayfaların başında `weight` |
| üstte alt menüler | `[menu]` içinde `children` |
| "Bu sayfayı düzenle" bağlantısı | `site.toml`'da `edit_url` |
| `/` adresinde İngilizce, `/tr/` adresinde Türkçe | `content/` ve `content/tr/`; onları `translation_key` bağlar |
| not, ipucu ve uyarı kutuları | sayfalarda `#import "@typeset/theme:0.1.0": note, tip, warning` |
| birkaç sayfanın kullandığı tek liste | `data/commands.toml` |
| her sayfanın üstünde öteki dile bağlantı | temanın iki şablonunu değiştiren `templates/` |
| `typeset theme add docs` ile kurulmuş bir tema | `themes/docs/` ve `typeset.lock` |

`typeset build --root examples/docs` ile derle. Sonuç `examples/docs/dist/` klasöründedir.

Bu site bir örnektir. Typeset'in asıl kılavuzu [`docs/tr/`](../../docs/tr/README.md)'dedir.
