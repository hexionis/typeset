// What a page cites: the list of sources, the form of a new one, and the panel
// of a citation in the text.

import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";

import { type Source, type SourceFile, saveSource } from "./_api";
import { explain, t } from "./_store";
import { low } from "./_text";
import { asTypst, asWords } from "./_words";

/** What the editor does for citations. */
export interface Citing {
  list: () => Promise<SourceFile[]>;
  /** Puts `@key` in the text; the page reads its sources from `file` then. */
  cite: (key: string, file: string) => void;
}

const KINDS = () =>
  [
    ["book", t("Kitap", "Book")],
    ["article", t("Makale", "Article")],
    ["web", t("Web sayfası", "Web page")],
  ] as const;

const shortOf = ({ authors, date, container, publisher }: Source) =>
  [authors.map((it) => it.split(",")[0]).slice(0, 3).join(", "), date.slice(0, 4), container || publisher]
    .filter(Boolean)
    .join(" · ");

export function useSources(citing: Citing) {
  const [files, setFiles] = useState<SourceFile[]>();
  const [wrong, setWrong] = useState("");
  const isHere = useRef(true);
  const read = () =>
    citing.list().then(
      (files) => isHere.current && setFiles(files),
      (error: unknown) => isHere.current && setWrong(explain(error)),
    );
  useEffect(() => {
    void read();
    return () => {
      isHere.current = false;
    };
  }, []);
  return { files, wrong, read };
}

/** All sources; `take` gets the one that is chosen. */
export function SourcePicker({ citing, take }: { citing: Citing; take?: (key: string, file: string) => void }) {
  const { files, wrong, read } = useSources(citing);
  const [text, setText] = useState("");
  /** The source in the form; one without a key is new. */
  const [form, setForm] = useState<Partial<Source>>();
  if (wrong) return <p class="soft">{wrong}</p>;
  if (!files) return null;
  const taken = files.filter((it) => !it.is_own).flatMap((it) => it.sources.map((source) => source.key));
  const all = files.flatMap((file) => file.sources.map((source) => ({ file, source })));
  const own = files.find((it) => it.is_own);
  if (form) {
    return (
      <SourceForm
        start={form}
        taken={taken}
        back={() => setForm(undefined)}
        done={(key) => {
          if (!form.key && take && own) return take(key, own.path);
          setForm(undefined);
          void read();
        }}
      />
    );
  }
  const found = all.filter(({ source }) =>
    low(`${source.title} ${source.authors.join(" ")} ${source.date} ${source.key}`).includes(low(text.trim())),
  );
  return (
    <div class="picking sources">
      {all.length > 5 && (
        <input
          class="input"
          value={text}
          placeholder={t("Kaynak ara", "Find a source")}
          aria-label={t("Kaynak ara", "Find a source")}
          autocomplete="off"
          onInput={(event) => setText(event.currentTarget.value)}
        />
      )}
      {!all.length && (
        <p class="soft">
          {t("Henüz kaynak yok. Yazdığınız kaynak bütün sayfalarda kullanılabilir.", "There are no sources yet. One that you write can be used in all pages.")}
        </p>
      )}
      <ul>
        {found.map(({ file, source }) => {
          const said = (
            <>
              <b>{source.title || source.key}</b>
              <small>{shortOf(source)}</small>
            </>
          );
          const canChange = file.is_own && source.is_whole;
          return (
            <li key={`${file.path} ${source.key}`}>
              {take ? (
                <button type="button" class="source" data-source={source.key} onClick={() => take(source.key, file.path)}>
                  {said}
                </button>
              ) : (
                <p class="source">{said}</p>
              )}
              {canChange && (
                <button type="button" class="act" data-change={source.key} onClick={() => setForm(source)}>
                  {t("Düzelt", "Edit")}
                </button>
              )}
            </li>
          );
        })}
      </ul>
      {files.map(
        (file) =>
          file.error && (
            <p key={file.path} class="soft">
              {t(`${file.path} okunamadı: `, `${file.path} cannot be read: `)}
              <span lang="en">{file.error}</span>
            </p>
          ),
      )}
      <button type="button" class="btn small" data-do="new-source" onClick={() => setForm({ kind: "book" })}>
        + {t("Yeni kaynak", "New source")}
      </button>
    </div>
  );
}

const today = () => new Date().toLocaleDateString("sv");

function SourceForm({
  start,
  taken,
  back,
  done,
}: {
  start: Partial<Source>;
  taken: string[];
  back: () => void;
  done: (key: string) => void;
}) {
  const [source, setSource] = useState(start);
  const [wrong, setWrong] = useState("");
  const [isBusy, setBusy] = useState(false);
  const { kind } = source;
  const line = (
    id: "title" | "date" | "publisher" | "container" | "volume" | "issue" | "pages" | "url",
    name: string,
    hint = "",
    more: object = {},
  ) => (
    <label class={`for-${id}`}>
      {name}
      <input
        class="input"
        name={id}
        value={source[id] ?? ""}
        placeholder={hint}
        autocomplete="off"
        onInput={(event) => setSource({ ...source, [id]: event.currentTarget.value })}
        {...more}
      />
    </label>
  );
  const save = async () => {
    const text = (it?: string) => it?.trim() ?? "";
    // Only what this kind of source has.
    const names = {
      book: ["publisher"],
      article: ["container", "volume", "issue", "pages"],
      web: ["container", "url"],
    }[kind as "book" | "article" | "web"] as (keyof Source)[];
    const own = Object.fromEntries(names.map((name) => [name, text(source[name] as string)]));
    const { url = text(source.url) } = own;
    setBusy(true);
    try {
      const key = await saveSource(
        {
          key: source.key ?? "",
          kind,
          title: text(source.title),
          authors: (source.authors ?? []).map(text).filter(Boolean),
          date: text(source.date),
          ...own,
          url,
          visited: kind === "web" && url ? source.visited || today() : "",
        },
        taken,
      );
      done(key);
    } catch (error) {
      setWrong(explain(error));
      setBusy(false);
    }
  };
  return (
    <form
      class="picking source-form"
      onSubmit={(event) => {
        event.preventDefault();
        if (!isBusy) void save();
      }}
    >
      <button type="button" class="act" onClick={back}>
        ← {t("Kaynaklar", "Sources")}
      </button>
      <div class="pair" role="group" aria-label={t("Kaynağın türü", "Kind of source")}>
        {KINDS().map(([id, name]) => (
          <button key={id} type="button" data-kind={id} aria-pressed={kind === id} onClick={() => setSource({ ...source, kind: id })}>
            {name}
          </button>
        ))}
      </div>
      {line("title", t("Adı", "Title"), "", { required: true })}
      <label>
        {t("Yazarlar: her satıra bir kişi", "Authors: one on each line")}
        <textarea
          class="input"
          name="authors"
          rows={2}
          value={(source.authors ?? []).join("\n")}
          placeholder={t("Soyadı, Adı", "Surname, Name")}
          onInput={(event) => setSource({ ...source, authors: event.currentTarget.value.split("\n") })}
        />
      </label>
      {kind === "article" && line("container", t("Dergi", "Journal"))}
      {kind === "web" && line("container", t("Sitenin adı", "Name of the site"))}
      {kind === "web" && line("url", t("Adresi", "Address"), "https://", { type: "url", required: true })}
      <div class="fields">
        {line("date", t("Yıl ya da tarih", "Year or date"), "2024", { pattern: "\\d{4}(-\\d{2}(-\\d{2})?)?", title: "2024, 2024-05, 2024-05-31" })}
        {kind === "book" && line("publisher", t("Yayınevi", "Publisher"))}
        {kind === "article" && line("volume", t("Cilt", "Volume"))}
        {kind === "article" && line("issue", t("Sayı", "Issue"))}
        {kind === "article" && line("pages", t("Sayfalar", "Pages"), "12-34")}
      </div>
      {wrong && <p class="soft">{wrong}</p>}
      <button class="btn small first" disabled={isBusy}>
        {source.key ? t("Kaydet", "Save") : t("Kaynağı ekle", "Add the source")}
      </button>
    </form>
  );
}

/** `@key` or `@key[p. 5]`. */
export const CITE = /^@([\p{L}\p{N}_](?:[\p{L}\p{N}_:.-]*[\p{L}\p{N}_-])?)(?:\[([\s\S]*)\])?$/u;

/** The panel of `atom`, a citation; `other` if it names no source. */
export function CitePanel({
  atom,
  citing,
  take,
  other,
}: {
  atom: string;
  citing: Citing;
  take: (atom: string) => void;
  other: ComponentChildren;
}) {
  const [, key = "", place] = CITE.exec(atom) ?? [];
  const { files } = useSources(citing);
  const [words, setWords] = useState<string | null>();
  useEffect(() => {
    asWords(place ?? "").then(
      (words) => setWords(words ?? null),
      () => setWords(null),
    );
  }, []);
  if (!files || words === undefined) return null;
  const source = files.flatMap((file) => file.sources).find((it) => it.key === key);
  if (!source || words === null) return <>{other}</>;
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        const place = (event.currentTarget.elements.namedItem("place") as HTMLInputElement).value.trim();
        void (place ? asTypst(place).then((it) => take(`@${key}[${it}]`)) : take(`@${key}`));
      }}
    >
      <p class="source">
        <b>{source.title}</b>
        <small>{shortOf(source)}</small>
      </p>
      <label>
        {t("Kaynaktaki yeri (isteğe bağlı)", "Where in the source (optional)")}
        <input class="input" name="place" defaultValue={words} placeholder={t("s. 25", "p. 25")} autocomplete="off" />
      </label>
      <button class="btn small first">{t("Değiştir", "Change")}</button>
    </form>
  );
}

const STYLES = () => [
  ["", t("Numaralı: [1]", "Numbers: [1]")],
  ["apa", t("APA: (Sagan, 1980)", "APA: (Sagan, 1980)")],
  ["mla", t("MLA: (Sagan)", "MLA: (Sagan)")],
  ["chicago-author-date", t("Chicago: (Sagan 1980)", "Chicago: (Sagan 1980)")],
];
const STYLE = /,?\s*style:\s*"([^"]*)"/;

/** The panel of `#bibliography(…)`. */
export function ListPanel({ source, citing, write }: { source: string; citing: Citing; write: (typst: string, wait?: number) => void }) {
  const now = STYLE.exec(source)?.[1] ?? "";
  return (
    <>
      <p class="soft">
        {t("Yazıda gösterilen kaynaklardan kendisi oluşur.", "It is made of the sources that the text cites.")}
      </p>
      <label>
        {t("Biçimi", "Style")}
        <select
          class="input"
          name="style"
          onChange={(event) => {
            const style = event.currentTarget.value;
            const plain = source.replace(STYLE, "");
            write(style ? plain.replace(/,?\s*\)$/, `, style: "${style}")`) : plain, 0);
          }}
        >
          {!STYLES().some(([id]) => id === now) && <option selected>{now}</option>}
          {STYLES().map(([id, name]) => (
            <option key={id} value={id} selected={id === now}>
              {name}
            </option>
          ))}
        </select>
      </label>
      <SourcePicker citing={citing} />
    </>
  );
}
