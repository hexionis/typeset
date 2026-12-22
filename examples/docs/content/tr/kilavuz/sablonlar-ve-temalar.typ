#metadata((
  title: "Görünüş",
  summary: "Bir tema seç, renklerini ayarla, bir parçasını değiştir.",
  weight: 30,
  translation_key: "templates-and-themes",
))<frontmatter>

#import "@typeset/theme:0.1.0": tip

Bu sayfada yalnızca gerektiği kadar aşağı in. Çoğu site ikinci adımda durur.

= Bir tema seç

İkisi hazır gelir, ağ istemez:

- `default`: blog ya da kişisel site için,
- `docs`: belgeler için, kenarında menüyle. Bu site onu kullanıyor.

```sh
typeset theme add docs
```

Git deposundaki temalar da aynı: ad yerine adresini ver.

= Düğmelerini çevir

Neyin ayarlanabileceğini tema söyler. `typeset theme info docs` listeler, `site.toml`'da ayarlarsın:

```toml
[theme]
name = "docs"

[theme.options]
accent = "#0f6b63"
toc = true
```

= Kendi CSS'ini ekle

`assets/css/_site.css` dosyasına yaz. Hazır temalar onu en son yükler, bu yüzden orada yazdığın geçerli olur.

= Bir parçayı değiştir

Metninin çevresinde ne duracağına şablonlar karar verir. `templates/` klasöründeki bir dosyanın adı temadakiyle aynıysa seninki kullanılır. Hepsini kopyalaman gerekmez, üstüne kur:

```jinja
{% extends "@theme/page.html" %}
{% block main %}
  <p class="banner">Taşındık!</p>
  {{ super() }}
{% endblock %}
```

Bu site de öteki dilin bağlantısını her sayfanın üstüne koymak için bunu yapıyor: `examples/docs/templates/` klasörüne bak.

#tip(title: [`themes/` klasörüne dokunma])[
  Dosyaları onun dışında değiştirirsen temanın yeni sürümü, emeğin kaybolmadan kurulabilir. Ne getireceğini `typeset theme upgrade docs --dry-run` gösterir.
]

Dahası: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/themes.md")[temalar], #link("https://github.com/hexionis/typeset/blob/main/docs/tr/templates.md")[şablonlar ve stil], #link("https://github.com/hexionis/typeset/blob/main/docs/tr/theme-authoring.md")[tema yazmak].
