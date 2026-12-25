// Small sheets to choose something: a word, a picture, a page, the size of a
// table, a formula.

import { useEffect, useRef, useState } from "preact/hooks";

import { type Page, pictures, snippet, thumbnail } from "./_api";
import { Said } from "./_parts";
import { Signs } from "./_signs";
import { titleOf } from "./_site";
import { explain, t } from "./_store";
import { compare, low } from "./_text";
import { PICTURES, takeIn } from "./_upload";

/** Words of a taxonomy: those there are, or a new one. */
export function WordPicker({
  words,
  has,
  toggle,
}: {
  words: string[];
  has: (word: string) => boolean;
  toggle: (word: string) => void;
}) {
  const [text, setText] = useState("");
  const wanted = text.trim();
  const list = words.filter((word) => low(word).includes(low(wanted)));
  const isNew = wanted !== "" && !words.some((word) => low(word) === low(wanted));
  const take = (word: string) => {
    toggle(word);
    setText("");
  };
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (wanted) take(isNew ? wanted : (list[0] ?? wanted));
      }}
    >
      <input
        class="input"
        value={text}
        placeholder={t("Ara ya da yeni yaz", "Find or write a new one")}
        aria-label={t("Etiket", "Tag")}
        autocomplete="off"
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <div class="choices">
        {list.map((word) => (
          <button key={word} type="button" aria-pressed={has(word)} onClick={() => take(word)}>
            {word}
          </button>
        ))}
        {isNew && (
          <button type="button" onClick={() => take(wanted)}>
            {t(`Yeni: ${wanted}`, `New: ${wanted}`)}
          </button>
        )}
      </div>
    </form>
  );
}

export function PicturePicker({
  take,
  at,
  folder,
}: {
  take: (path?: string) => void;
  at?: string;
  /** Where a picture from this computer goes. */
  folder: string;
}) {
  const chooser = useRef<HTMLInputElement>(null);
  const [text, setText] = useState("");
  const [all, setAll] = useState<string[]>();
  const [wrong, setWrong] = useState("");
  useEffect(() => {
    pictures().then(setAll, (error: unknown) => setWrong(explain(error)));
  }, []);
  const list = all?.filter((path) => low(path).includes(low(text.trim())));
  return (
    <div class="picking">
      <input
        class="input"
        value={text}
        placeholder={t("Dosya adı", "File name")}
        aria-label={t("Görsel ara", "Search pictures")}
        autocomplete="off"
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <div class="thumbs">
        {list?.slice(0, 60).map((path) => (
          <button
            key={path}
            type="button"
            aria-pressed={path === at}
            title={path}
            onClick={() => take(path)}
          >
            <img src={thumbnail(path)} alt="" loading="lazy" />
            <span class="mono">{path.slice(path.lastIndexOf("/") + 1)}</span>
          </button>
        ))}
      </div>
      {wrong && <p class="hint bad">{wrong}</p>}
      {list?.length === 0 && (
        <p class="soft">
          {all?.length
            ? t("Böyle bir görsel yok.", "There is no such picture.")
            : t("Sitede henüz görsel yok.", "The site has no pictures yet.")}
        </p>
      )}
      <div class="row between">
        <button type="button" class="btn small" onClick={() => chooser.current?.click()}>
          {t("Bilgisayardan yükle", "Upload from this computer")}
        </button>
        <input
          ref={chooser}
          type="file"
          accept={PICTURES}
          hidden
          onChange={async (event) => {
            const [path] = await takeIn([...(event.currentTarget.files ?? [])], folder);
            if (path) take(path);
          }}
        />
        {at && (
          <button type="button" class="act" onClick={() => take()}>
            {t("Görseli kaldır", "No picture")}
          </button>
        )}
      </div>
    </div>
  );
}

export function PagePicker({
  pages,
  take,
  outside,
}: {
  pages: Page[];
  take: (page: Page) => void;
  /** Takes the address of another site too. */
  outside?: (url: string) => void;
}) {
  const [text, setText] = useState("");
  const wanted = low(text.trim());
  const url = /^(https?:\/\/|mailto:|\/)\S*$/.test(text.trim()) ? text.trim() : undefined;
  const starts = (page: Page) => Number(low(titleOf(page)).startsWith(wanted));
  const list = pages
    .filter((page) => low(`${titleOf(page)} ${page.path}`).includes(wanted))
    .sort((a, b) => starts(b) - starts(a) || compare(titleOf(a), titleOf(b)))
    .slice(0, 30);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (url) outside?.(url);
        else if (list[0]) take(list[0]);
      }}
    >
      <input
        class="input"
        value={text}
        placeholder={
          outside
            ? t("Sayfa adı ya da adresi", "A page, or an address")
            : t("Sayfa adı", "A page")
        }
        aria-label={t("Nereye?", "Where to?")}
        autocomplete="off"
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <div class="choices">
        {url && outside ? (
          <button type="button" onClick={() => outside(url)}>
            {t("Bu adrese bağla", "Link to this address")}
          </button>
        ) : (
          list.map((page) => (
            <button key={page.path} type="button" onClick={() => take(page)}>
              {titleOf(page)}
              <span class="mono faint">{page.path.replace(/^content\//, "")}</span>
            </button>
          ))
        )}
        {!url && !list.length && (
          <p class="soft">{t("Böyle bir sayfa yok.", "There is no such page.")}</p>
        )}
      </div>
    </form>
  );
}

const [COLUMNS, ROWS] = [6, 7];
const within = (n: number, low: number, high: number) => Math.max(low, Math.min(high, n));

/** A table by its size; the arrow keys work too. */
export function TablePicker({ take }: { take: (columns: number, rows: number) => void }) {
  const [size, setSize] = useState({ columns: 3, rows: 3 });
  const grid = useRef<HTMLButtonElement>(null);
  const { columns, rows } = size;
  const resize = (columns: number, rows: number) =>
    setSize({ columns: within(columns, 1, COLUMNS), rows: within(rows, 2, ROWS) });
  const over = (event: PointerEvent) => {
    const box = grid.current?.getBoundingClientRect();
    if (!box) return;
    resize(
      Math.ceil(((event.clientX - box.left) / box.width) * COLUMNS),
      Math.ceil(((event.clientY - box.top) / box.height) * ROWS),
    );
  };
  const keys = (event: KeyboardEvent) => {
    const step = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[
      event.key
    ];
    if (!step) return;
    event.preventDefault();
    resize(columns + (step[0] ?? 0), rows + (step[1] ?? 0));
  };
  return (
    <div class="sizing">
      <button
        type="button"
        ref={grid}
        class="grid"
        aria-label={t(
          `${columns} sütun, ${rows} satır. Ok tuşlarıyla değiştirin.`,
          `${columns} columns, ${rows} rows. Change it with the arrow keys.`,
        )}
        onPointerMove={over}
        onPointerDown={over}
        onKeyDown={keys}
        onClick={() => take(columns, rows)}
      >
        {Array.from({ length: COLUMNS * ROWS }, (_, i) => (
          <i
            key={i}
            class={i % COLUMNS < columns && Math.floor(i / COLUMNS) < rows ? "on" : undefined}
          />
        ))}
      </button>
      <p class="mono soft">
        {t(`${columns} sütun, ${rows} satır`, `${columns} columns, ${rows} rows`)}
      </p>
    </div>
  );
}

/** Markup as it will look, a moment after it is written. */
export function Shown({ markup }: { markup: string }) {
  const [{ html, wrong }, setSeen] = useState({ html: "", wrong: "" });
  useEffect(() => {
    let isLast = true;
    const timer = setTimeout(() => {
      if (!markup.trim()) return setSeen({ html: "", wrong: "" });
      snippet(markup).then(
        (html) => isLast && setSeen({ html, wrong: "" }),
        (error: unknown) => isLast && setSeen((seen) => ({ ...seen, wrong: explain(error) })),
      );
    }, 150);
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [markup]);
  return (
    <div class="shown">
      <div dangerouslySetInnerHTML={{ __html: html }} />
      {wrong && (
        <p class="hint bad" lang="en">
          <Said text={wrong} />
        </p>
      )}
    </div>
  );
}

const EXAMPLES = ["E = m c^2", "sqrt(a^2 + b^2)", "sum_(i=1)^n x_i / n", "alpha + beta <= pi"];

export function FormulaPicker({ take }: { take: (formula: string, isBlock: boolean) => void }) {
  const [formula, setFormula] = useState(EXAMPLES[0] ?? "");
  const [isBlock, setBlock] = useState(true);
  const field = useRef<HTMLInputElement>(null);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (formula.trim()) take(formula.trim(), isBlock);
      }}
    >
      <input
        ref={field}
        class="input mono"
        value={formula}
        aria-label={t("Formül", "Formula")}
        spellcheck={false}
        autocomplete="off"
        onInput={(event) => setFormula(event.currentTarget.value)}
      />
      <Shown markup={`$ ${formula} $`} />
      <p class="tries">
        {EXAMPLES.slice(1).map((it) => (
          <button key={it} type="button" class="act mono" onClick={() => setFormula(it)}>
            {it}
          </button>
        ))}
      </p>
      <Signs field={() => field.current} />
      <div class="row end">
        <label class="switch">
          <input
            type="checkbox"
            role="switch"
            checked={isBlock}
            onChange={(event) => setBlock(event.currentTarget.checked)}
          />{" "}
          {t("Kendi satırında", "On its own line")}
        </label>
        <button class="btn small first">{t("Ekle", "Insert")}</button>
      </div>
    </form>
  );
}
