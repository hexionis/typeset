#metadata((
  title: "Betikler",
  summary: "Gerektiğinde hareket eden ve yanıt veren sayfalar.",
  weight: 40,
  translation_key: "scripts-and-islands",
))<frontmatter>

#import "@typeset/theme:0.1.0": note

En hızlı sayfa betiği olmayan sayfadır; Typeset de metnine kendiliğinden betik eklemez. Bir tane istediğinde TypeScript yaz. Bunun için Node.js gerekmez.

= Tek sayfa için betik

Dosyayı `assets/js/` klasörüne koy, sayfada adını ver. Yanında değer de gönderebilirsin:

```typst
#import "@typeset/web:0.1.0": data, script

#data("grafik", (gunler: ("Pzt", "Sal", "Çar"), degerler: (12, 19, 27)))
#script("js/grafik.ts")
```

```ts
import { data } from "typeset";

const { gunler, degerler } = data("grafik");
```

npm paketleri: `typeset add chart.js`. Betiğindeki bir yazım hatası, kimse görmeden önce satırıyla gösterilir.

= Etkileşimli bir parça

Bir sınav, bir hesap makinesi, bir harita: metnin ortasında, insanların kullanabildiği bir şey.

```typst
#import "@typeset/web:0.1.0": island

#island("islands/sinav.tsx", props: (duzey: 2), load: "visible")[
  Burada bir soru çıkacak.
]
```

Köşeli parantezdeki baştan beri oradadır. Betik yüklenince yerini alır; ne zaman yükleneceğine sen karar verirsin:

#table(
  columns: (auto, 1fr),
  table.header([`load`], [Ne zaman yüklenir]),
  [`"load"`], [sayfayla birlikte],
  [`"idle"`], [tarayıcının başka işi kalmayınca],
  [`"visible"`], [ekrana girince],
  [`"interaction"`], [ilk dokunuşta, tıklamada ya da tuşta],
  [`"media(…)"`], [bir CSS koşulu tutunca, örneğin geniş ekranda],
  [`"manual"`], [kendi betiğin söyleyince],
)

Düz TypeScript olabilir ya da Preact, React, Solid, Vue, Svelte veya Web Components kullanabilir.

#note[
  Vue, Svelte ve Solid derlenirken Node.js, Bun ya da Deno ister, çünkü derleyicileri JavaScript ile yazılmıştır. Ötekiler istemez.
]

Dahası: #link("https://github.com/hexionis/typeset/blob/main/docs/tr/scripts.md")[betikler], #link("https://github.com/hexionis/typeset/blob/main/docs/tr/islands.md")[etkileşimli parçalar].
