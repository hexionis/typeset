[English](../islands.md) · **Türkçe**

# Etkileşimli parçalar

Dersin ortasında bir sınav. Tarifin altında bir hesap makinesi. Çevresindeki sayfa sade, hızlı HTML olarak kalır; yalnızca o parça canlanır ve kodu ancak gerekince yüklenir.

**Bu sayfada:** [İlk parça](#i̇lk-parça) · [Bana gereken bu mu?](#bana-gereken-bu-mu) · [`island()`](#island) · [Ne zaman yüklenir?](#ne-zaman-yüklenir) · [Değer vermek](#değer-vermek) · [Yazmak](#parça-yazmak) · [Preact, React, Solid, Vue, Svelte](#çatılar) · [Birbirleriyle konuşmak](#birbirleriyle-konuşmak) · [Hoş olsun](#hoş-olsun) · [Çalışmıyorsa](#çalışmıyorsa)

Çalışan örnekler [`examples/showcase/`](../../examples/showcase/)'de, `assets/islands/` içinde.

## İlk parça

```ts
// assets/islands/sayac.ts
import type { Island } from "typeset";

const init: Island<{ start: number }> = (el, props, { signal }) => {
  let count = props.start;
  const button = document.createElement("button");
  button.textContent = String(count);
  button.addEventListener("click", () => (button.textContent = String(++count)), { signal });
  el.replaceChildren(button);
};

export default init;
```

```typst
#import "@typeset/web:0.1.0": island

#island("islands/sayac.ts", props: (start: 3), load: "visible")[
  Sayaç yükleniyor…
]
```

Ona kadar kaydırınca uyanır. O zamana dek köşeli parantezdeki metin görünür. Betiği kapalı olanlar, PDF ve beslemeler de hep onu gösterir; okumaya değer bir şey yaz.

## Bana gereken bu mu?

| İstediğin | Kullan |
|---|---|
| her sayfada küçük bir şey | [şablonda betik](scripts.md#i̇lk-betik) |
| tek sayfa için tek betik | [sayfada betik](scripts.md#yalnızca-bir-sayfada) |
| insanların kullandığı, metnin içinde duran, belki birkaç kez geçen bir parça | `island()` |
| beklemesi gereken ağır bir şey | `load: "visible"` ya da `"interaction"` ile `island()` |

Parçalar yalnızca tarayıcıda çalışır. Site derlenirken hiçbir şeyleri çizilmez; köşeli parantezdeki metin bunun için var.

## `island()`

```typst
#island(
  "islands/quiz.tsx",     // dosya: .ts, .tsx, .vue, .svelte
  props: (level: 2),      // ona verilen değerler
  load: "visible",        // ne zaman uyanacağı
  margin: "200px",        // "visible" ile: görünmesine bu kadar kala
  timeout: 2000,          // "idle" ile: en çok bu kadar milisaniye bekle
  id: "quiz",
  class: "kutu",
  tag: "section",         // öğe; normalde <div>
  inline: false,          // true: satır içinde, <span>
)[O zamana kadar görünen]
```

Şablonda da aynıdır, `inline` yerine `tag="span"` yazılır:

```jinja
{{ island("islands/search.tsx", props={"lang": page.lang}, load="idle") }}

{% set body %}<p>Yükleniyor…</p>{% endset %}
{{ island("islands/haberler.ts", load="visible", body=body) }}
```

İstediğin kadar kullan, bir kez yüklenir. Biri ötekinin içinde olabilir: içteki dıştakini bekler. Parçası olmayan sayfalar fazladan bir şey yüklemez, olanlar 1,5 KB fazla yükler.

## Ne zaman yüklenir?

| `load` | | Neye iyi gelir |
|---|---|---|
| `"load"` | hemen; varsayılan budur | ilk görünenler |
| `"idle"` | tarayıcının boş bir anında | önemli ama acil olmayanlar |
| `"visible"` | görünür olunca | grafikler ve aşağıda kalan her şey |
| `"interaction"` | biri üstüne gelince, sekmeyle ulaşınca ya da tıklayınca. O tıklama kaybolmaz | düğmeler, açılan şeyler |
| `"media((min-width: 800px))"` | ekran uyunca | yalnızca geniş ekranlar |
| `"manual"` | kodun `"typeset"`'ten `hydrate(el)` deyince | geri kalan her şey |

Sayfadaki bütün parçalar için birden: frontmatter'da `islands_load: "visible"`.

## Değer vermek

`props` sayı, metin, doğru ve yanlış, `none` (`null` olur), liste ve sözlük alır. Tarihler `"2026-12-12"` olur, biçimli metin düzleşir. İşlev verilemez.

Typeset bunları parçanın beklediğiyle karşılaştırır ve `.typ` dosyandaki satırı gösterir. Bunun için ne beklediğini yaz:

- `.ts`, `.tsx`: `Island<{ start: number }>` ya da `mount()`'a verdiğin bileşen
- `.vue`: `lang="ts"` ile `defineProps<{ start: number }>()`
- `.svelte`: `lang="ts"` ile `let { start }: { start: number } = $props()`

Uyuşmazlık `typeset dev`'de uyarı, `build` ve `check`'te hatadır.

## Parça yazmak

Dosya tek bir işlev dışa aktarır, `init(el, props, ctx)`:

| | |
|---|---|
| `el` | sayfadaki yerin; bekleme metni hâlâ içinde |
| `props` | değerler; yoksa `{}` |
| `ctx.signal` | parça kaldırılınca biter. `addEventListener`, `fetch` ve `listen`'e ver |
| `ctx.lang`, `ctx.baseUrl`, `ctx.id` | sayfanın dili, sitenin klasörü, `id` |
| `ctx.initialHtml` | bekleme metni, HTML olarak |

`async` olabilir. Durdurulması gereken bir şey başlatıyorsa onu durduran bir işlev döndür:

```ts
const init: Island = (el) => {
  const timer = setInterval(() => (el.textContent = new Date().toLocaleTimeString()), 1000);
  return () => clearInterval(timer);
};
```

Bir parça bozulursa yalnızca o parça bozulur.

## Çatılar

| | Kur | Derlemek için Node.js, Bun ya da Deno ister |
|---|---|---|
| Preact | `typeset add preact` | hayır |
| React | `typeset add react react-dom`<br>`typeset add -D @types/react @types/react-dom` | hayır |
| Web Components | hiçbir şey | hayır |
| Solid 2 | `typeset add solid-js @solidjs/web`<br>`typeset add -D @solidjs/compiler` | evet |
| Solid 1 | `typeset add solid-js@1`<br>`typeset add -D @babel/core@7 babel-preset-solid@1` | evet |
| Vue | `typeset add vue` | evet |
| Svelte | `typeset add svelte` | evet |

Kararsız mısın? En küçük dosyaları düz TypeScript ve Preact verir. Docker imajında Node.js var.

<details>
<summary><b>Preact, React, Solid</b></summary>

```tsx
// assets/islands/sayac.tsx
import { useState } from "preact/hooks";
import { mount } from "typeset/islands/preact";

function Counter({ start }: { start: number }) {
  const [count, setCount] = useState(start);
  return <button onClick={() => setCount(count + 1)}>{count}</button>;
}

export default mount(Counter);
```

React için `"react"` ve `"typeset/islands/react"`, Solid için `"solid-js"` ve `"typeset/islands/solid"`.

Yalnızca biri kuruluysa JSX kendiliğinden anlaşılır. Birkaçı varsa dosyaya `/** @jsxImportSource preact */` ile başla (ya da `react`, `solid-js`, Solid 2 için `@solidjs/web`) ya da `tsconfig.json`'da `jsxImportSource` yaz.

</details>

<details>
<summary><b>Vue ve Svelte</b></summary>

Bileşen parçanın kendisidir, sarılacak bir şey yok.

```vue
<!-- assets/islands/Sayac.vue -->
<script setup lang="ts">
import { ref } from "vue";
const props = defineProps<{ start: number }>();
const count = ref(props.start);
</script>
<template><button @click="count++">{{ count }}</button></template>
<style scoped>button { font-weight: bold; }</style>
```

```svelte
<!-- assets/islands/Sayac.svelte -->
<script lang="ts">
  let { start }: { start: number } = $props();
  let added = $state(0);
</script>
<button onclick={() => added++}>{start + added}</button>
<style>button { font-weight: bold; }</style>
```

- Yalnızca başkalarının kullandığı bileşenler `_` ile başlar: `_Etiket.vue`.
- Stilleri ayrı bir stil dosyasına gider. `lang="scss"` için: `typeset add -D sass`.
- Stildeki `url(…)`, `assets/` içindeki dosyaları bulur.
- Vue dosyalarında `<script src>`, `<template src>` ve `lang="tsx"` çalışmaz.
- `.vue` ve `.svelte` dosyalarının içindeki kodun türleri denetlenmez; verdiğin değerler ve içe aktardıkları `.ts` dosyaları denetlenir. Vue'nun `defineProps({ … })`'ı ve Svelte'in eski `export let`'i de denetlenmez.

</details>

<details>
<summary><b>Web Components</b></summary>

```ts
// assets/islands/sayac.ts
import { mount } from "typeset/islands/element";

class Counter extends HTMLElement {
  start = 0;
  connectedCallback() {
    const button = document.createElement("button");
    button.textContent = String(this.start);
    button.addEventListener("click", () => (button.textContent = String(++this.start)));
    this.append(button);
  }
}
customElements.define("my-counter", Counter);

export default mount<{ start: number }>("my-counter");
```

`mount` öğeyi yapar ve değerleri özellikleri olarak yazar. `define("my-note", init)` tersini yapar: bir `init` işlevini `data-*` özniteliklerini okuyan bir öğeye çevirir.

</details>

Bileşen Typst'in gönderebildiğinden başka bir şey istiyorsa arada çevir:

```tsx
export default mount(Chart, (props: { day: string }, ctx) => ({
  day: new Date(props.day),
  lang: ctx.lang,
}));
```

## Birbirleriyle konuşmak

```ts
// assets/islands/_sepet.ts, ikisi de kullanır
import { channel } from "typeset";
export const sepet = channel<number>("sepet");
```

```ts
// biri söyler
sepet.send((sepet.last ?? 0) + 1);

// öteki duyar
const goster = (sayi: number) => (el.textContent = `${sayi} ürün`);
if (sepet.last !== undefined) goster(sepet.last);
sepet.listen(goster, { signal });
```

`last` son mesajdır, geç uyanan parça için. `listen` onu durduran bir işlev verir ve `{ once: true }` alır. Sayfa kapanınca hepsi unutulur.

## Hoş olsun

- **Beklerken bir şey söyle.** Grafiğin arkasındaki tablo, sınavın soruları. "Yükleniyor…" en azıdır; o zaman onu işaretle:

  ```typst
  #island("islands/grafik.ts", load: "visible")[
    #html.elem("p", attrs: ("aria-busy": "true"))[Grafik yükleniyor…]
  ]
  ```

- **Yerini koru.** CSS'indeki bir `min-height` sayfanın zıplamasını önler.
- **Gerçek düğme ve alan kullan.** `<button>` ve `<input>` klavyeyle kendiliğinden çalışır.
- **Ekran okuyuculara** değişiklikleri `role="status"` ile bildir.

```css
[data-island]:not([data-island-ready], [data-island-error]) { opacity: 0.6; } /* uyuyor */
[data-island-error] { outline: 1px solid red; }                              /* bozuk */
```

`typeset dev`'de kaydettiğin değişiklik yalnızca o parçayı yeniler; sayfanın gerisi yerini ve yazdıklarını korur. Bunun için parçanın ardını toplayabilmesi gerekir: `ctx.signal`, döndürülen bir işlev ya da `mount()` ile. Yoksa sayfa yenilenir.

## Çalışmıyorsa

| Gördüğün | Buraya bak |
|---|---|
| yalnızca bekleme metni | Öğeyi incele. `data-island-ready` yoksa hâlâ uyuyordur: `load`'a bak. `data-island-error` varsa bozulmuştur |
| `data-island-error` | Tarayıcının konsolu dosyayı ve satırı yazar |
| uyumaya devam eden bir `"manual"` parça | Sayfadaki bir şeyin `hydrate(el)` demesi gerekir |
| "needs the npm package" | Mesajdaki komutu çalıştır |
| Node.js, Bun ya da Deno bulunamadı | Vue, Svelte ve Solid birini ister |
| ağırlaşan bir sayfa | `typeset build --report`; [`budget_kb`](configuration.md#scripts) ile sınır koy |

---

[← Betikler](scripts.md) · [Kılavuz](README.md) · sonraki: [Typeset'i genişletmek →](extending.md)
