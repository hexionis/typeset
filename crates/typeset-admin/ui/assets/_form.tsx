// The details of a page as a form. What is written here goes into the
// `#metadata` block of the text, and what is written there shows here.

import type { ComponentChildren } from "preact";
import { useEffect, useId, useRef, useState } from "preact/hooks";

import { type FormField, type Input, type Page, thumbnail } from "./_api";
import type { Remark } from "./_margin";
import { Pop, Said } from "./_parts";
import { PagePicker, PicturePicker, Shown, WordPicker } from "./_pickers";
import { type Facts, pathFrom, resolved, titleOf } from "./_site";
import { get, t } from "./_store";
import { compare, day, daysTo } from "./_text";

export type Values = Record<string, unknown>;
type Set = (name: string, value: unknown) => void;

/** What the fields are called that every page can have, and what they are for. */
const COMMON: Record<string, [tr: string, en: string, trWhy?: string, enWhy?: string]> = {
  title: ["Başlık", "Title"],
  date: ["Tarih", "Date"],
  draft: ["Taslak", "Draft"],
  summary: [
    "Özet",
    "Summary",
    "Aramalarda ve paylaşımlarda görünür",
    "Shown in searches and when it is shared",
  ],
  image: ["Kapak", "Cover"],
  updated: ["Güncellendi", "Updated"],
  author: ["Yazan", "Author"],
  slug: ["Kısa adres", "Short address"],
  aliases: ["Eski adresler", "Old addresses", "Bunları açan buraya gelir", "They lead here"],
  weight: ["Sıra", "Order", "Küçük olan önce gelir", "The smallest comes first"],
  series_order: ["Dizideki yeri", "Place in its series"],
  noindex: ["Aramalarda gizle", "Hide from searches"],
  canonical: ["Asıl adresi", "Original address"],
  template: ["Şablon", "Template"],
  translation_key: ["Çeviri anahtarı", "Translation key"],
  pdf: ["PDF sürümü", "PDF version"],
};

/** Always in the form; the others once they are used or asked for. */
const ALWAYS = ["title", "date", "draft", "summary", "image"];

export const inLanguage = (texts: Record<string, string>) =>
  texts[get().lang] ?? texts[""] ?? Object.values(texts)[0];

/** What the field is called; a taxonomy by its title. */
export function nameOf(field: FormField, facts: Facts): string {
  const { seen } = facts;
  const taxonomy = seen.taxonomies.find((it) => it.name === field.name)?.titles;
  const common = COMMON[field.name];
  return (
    inLanguage(field.label) ??
    taxonomy?.[get().lang] ??
    (common ? t(common[0], common[1]) : (taxonomy?.[seen.lang] ?? field.name))
  );
}

export function Form({
  page,
  facts,
  fields,
  values,
  set,
  remarks,
  children,
}: {
  page: Page;
  facts: Facts;
  fields: FormField[];
  values: Values;
  set: Set;
  remarks: Remark[];
  /** The rows after the fields. */
  children: ComponentChildren;
}) {
  const [asked, setAsked] = useState<string[]>([]);
  const isTaxonomy = (name: string) => facts.seen.taxonomies.some((it) => it.name === name);
  const isShown = ({ name, own }: FormField) =>
    own ||
    ALWAYS.includes(name) ||
    isTaxonomy(name) ||
    name in values ||
    asked.includes(name) ||
    remarks.some((it) => it.field === name);
  const more = fields.filter((field) => !isShown(field));
  return (
    <div class="details">
      {fields
        .filter((field) => isShown(field) && field.name !== "draft")
        .map((field) => (
          <Row key={field.name} {...{ field, page, facts, values, set, remarks }}>
            {field.name === "date" && (
              <DraftSwitch value={values.draft === true} set={set} date={values.date} />
            )}
          </Row>
        ))}
      {children}
      {more.length > 0 && (
        <>
          <span class="l" />
          <div class="v">
            <Pop kind="act" label={t("Başka bilgi ekle", "Add another detail")}>
              {(close) => (
                <div class="choices">
                  {more.map((field) => (
                    <button
                      key={field.name}
                      type="button"
                      onClick={() => {
                        close();
                        setAsked([...asked, field.name]);
                      }}
                    >
                      {nameOf(field, facts)}
                    </button>
                  ))}
                </div>
              )}
            </Pop>
          </div>
        </>
      )}
    </div>
  );
}

function DraftSwitch({ value, set, date }: { value: boolean; set: Set; date: unknown }) {
  const to = typeof date === "string" ? daysTo(date.slice(0, 10)) : 0;
  return (
    <>
      <label class="switch small">
        <input
          type="checkbox"
          role="switch"
          checked={value}
          onChange={(event) => set("draft", event.currentTarget.checked || null)}
        />{" "}
        {t("Taslak", "Draft")}
      </label>
      {to > 0 && (
        <span class="hint">
          {value
            ? t("Taslak kaldıkça yayımlanmaz.", "Not published while it is a draft.")
            : t(
                `${day(String(date).slice(0, 10))} günü yayımlanır.`,
                `Published on ${day(String(date).slice(0, 10))}.`,
              )}
        </span>
      )}
    </>
  );
}

interface Around {
  /** The file it is in. */
  page: Pick<Page, "path">;
  facts: Facts;
}

function Row({
  field,
  values,
  set,
  remarks,
  children,
  ...around
}: Around & {
  field: FormField;
  values: Values;
  set: Set;
  remarks: Remark[];
  children?: ComponentChildren;
}) {
  const id = useId();
  const { name } = field;
  const wrong = remarks.filter((it) => it.field === name);
  const common = COMMON[name];
  const why = inLanguage(field.description);
  const words = around.facts.seen.taxonomies.some((it) => it.name === name)
    ? wordsOf(name, around.facts)
    : undefined;
  return (
    <>
      <label class="l" for={id}>
        {nameOf(field, around.facts)}
        {field.required && <span class="faint"> · {t("gerekli", "required")}</span>}
      </label>
      <div class={`v ${name === "title" ? "big" : ""} ${wrong.length ? "bad" : ""}`}>
        <Control
          id={id}
          input={field}
          value={values[name]}
          set={(value) => set(name, value)}
          hint={
            field.default !== null && field.default !== undefined
              ? String(field.default)
              : name === "title"
                ? t("Başlıksız", "Untitled")
                : common?.[2] && t(common[2], common[3] ?? "")
          }
          words={words}
          long={name === "summary"}
          {...around}
        />
        {children}
        {why && <p class="hint">{why}</p>}
        {field.deprecated && <p class="hint">{field.deprecated}</p>}
        {wrong.map((it) => (
          <p key={it.text} class="hint bad" role="alert">
            <Said text={it.text} />
          </p>
        ))}
      </div>
    </>
  );
}

const wordsOf = (taxonomy: string, { seen }: Facts) =>
  [...new Set(seen.pages.flatMap((page) => page.terms[taxonomy] ?? []))].sort(compare);

const textOf = (value: unknown) =>
  typeof value === "string" || typeof value === "number" ? String(value) : "";

const itemsOf = (value: unknown): unknown[] =>
  Array.isArray(value) ? value : value === undefined || value === null ? [] : [value];

interface ControlProps extends Around {
  id?: string;
  input: Input;
  value: unknown;
  set: (value: unknown) => void;
  hint?: string;
  /** Words to choose from, for a taxonomy. */
  words?: string[];
  /** It may be long: over several lines. */
  long?: boolean;
  label?: string;
}

/** The control for one kind of value. */
export function Control(props: ControlProps) {
  const { id, input, value, set, hint, page, facts, label } = props;
  const named = { id, "aria-label": label, placeholder: hint };
  switch (input.type) {
    case "string":
    case "url":
    case "color": {
      const text = textOf(value);
      const write = (event: { currentTarget: { value: string } }) =>
        set(event.currentTarget.value || null);
      const max = input.type === "string" ? input.max : null;
      const limit = max ?? (props.long ? 160 : null);
      return (
        <>
          {props.long ? (
            <textarea {...named} rows={1} value={text} onInput={write} />
          ) : (
            <input {...named} type="text" value={text} autocomplete="off" onInput={write} />
          )}
          {limit !== null && (
            <span class={`mono count ${text.length > limit ? "is-red" : "faint"}`}>
              {text.length}/{limit}
            </span>
          )}
          {input.type === "color" && (
            <input
              type="color"
              aria-label={t("Renk seç", "Choose a colour")}
              value={/^#[\da-f]{6}/i.exec(text)?.[0] ?? "#000000"}
              onInput={write}
            />
          )}
          {input.type === "url" && /^https?:\/\/./.test(text) && (
            <a class="act" href={text} target="_blank" rel="noopener noreferrer">
              {t("Aç", "Open")} ↗
            </a>
          )}
        </>
      );
    }
    case "markup":
      return (
        <>
          <input
            {...named}
            class="mono"
            type="text"
            value={textOf(value)}
            autocomplete="off"
            onInput={(event) => set(event.currentTarget.value || null)}
          />
          {textOf(value) && <Shown markup={textOf(value)} />}
        </>
      );
    case "int":
    case "float":
      return (
        <input
          {...named}
          type="number"
          step={input.type === "int" ? 1 : "any"}
          min={input.min ?? undefined}
          max={input.max ?? undefined}
          value={textOf(value)}
          onInput={({ currentTarget: { valueAsNumber: n } }) => {
            if (Number.isNaN(n)) set(null);
            else if (input.type === "float" || Number.isInteger(n)) set(n);
          }}
        />
      );
    case "bool":
      return (
        <span class="switch">
          <input
            id={id}
            aria-label={label}
            type="checkbox"
            role="switch"
            checked={value === true}
            onChange={(event) => set(event.currentTarget.checked)}
          />
        </span>
      );
    case "date":
    case "datetime":
      return (
        <DateInput
          id={id}
          aria-label={label}
          wantsTime={input.type === "datetime"}
          text={textOf(value)}
          set={(date) => set(date ? { $date: date } : null)}
        />
      );
    case "enum":
    case "item":
      return input.options.length <= 4 ? (
        <div class="seg small" role="group" aria-label={label} id={id}>
          {input.options.map((it) => (
            <button
              key={it}
              type="button"
              aria-pressed={value === it}
              onClick={() => set(value === it ? null : it)}
            >
              {it}
            </button>
          ))}
        </div>
      ) : (
        <select
          id={id}
          aria-label={label}
          value={textOf(value)}
          onChange={(event) => set(event.currentTarget.value || null)}
        >
          <option value="">{t("seçilmedi", "none")}</option>
          {input.options.map((it) => (
            <option key={it}>{it}</option>
          ))}
        </select>
      );
    case "image": {
      const written = textOf(value);
      const isOurs = written && !/^(https?:)?\/\//.test(written);
      // A data file names it by its address.
      const isData = page.path === "site.toml" || page.path.startsWith("data/");
      const path = !isOurs
        ? undefined
        : isData && !/^\/(static|content)\//.test(written)
          ? resolved("static/", written.replace(/^\//, ""))
          : resolved(page.path, written);
      return (
        <>
          {path && <img src={thumbnail(path)} alt="" />}
          <span class="mono">{written || t("yok", "none")}</span>
          <Pop kind="act" label={written ? t("Değiştir", "Change") : t("Seç", "Choose")}>
            {(close) => (
              <PicturePicker
                at={path}
                folder={isData ? "static/img" : page.path.slice(0, page.path.lastIndexOf("/"))}
                take={(to) => {
                  close();
                  if (!to) set(null);
                  else set(isData ? `/${to.replace(/^static\//, "")}` : pathFrom(page.path, to, ""));
                }}
              />
            )}
          </Pop>
        </>
      );
    }
    case "page":
    case "collected": {
      const written = textOf(value);
      const pages = facts.seen.pages.filter(
        (it) => !("collection" in input) || it.collection === input.collection,
      );
      // By hand it may also be the end of the address: `typeset` for `/projects/typeset/`.
      const at =
        pages.find(({ path, url }) => `/${path}` === written || url === written || path === written) ??
        pages.find(({ url }) => written && !written.startsWith("/") && url.endsWith(`/${written}/`));
      return (
        <>
          <span>{at ? titleOf(at) : written || t("seçilmedi", "none")}</span>
          <Pop kind="act" label={written ? t("Değiştir", "Change") : t("Seç", "Choose")}>
            {(close) => (
              <PagePicker
                pages={pages}
                take={(to) => {
                  close();
                  set(`/${to.path}`);
                }}
              />
            )}
          </Pop>
          {written && (
            <button type="button" class="act" onClick={() => set(null)}>
              {t("Kaldır", "Remove")}
            </button>
          )}
        </>
      );
    }
    case "other":
      return (
        <span class="soft">
          {value === undefined || value === null ? t("yok", "none") : JSON.stringify(value)}
        </span>
      );
    case "map":
      return <Named {...props} input={input} />;
    case "list":
      if (input.items.type === "enum") {
        const { options } = input.items;
        const chosen = itemsOf(value);
        return (
          <div class="seg small" role="group" aria-label={label}>
            {options.map((it) => (
              <button
                key={it}
                type="button"
                aria-pressed={chosen.includes(it)}
                onClick={() => set(options.filter((x) => (x === it) !== chosen.includes(x)))}
              >
                {it}
              </button>
            ))}
          </div>
        );
      }
      if (input.items.type === "int") return <Numbers {...props} />;
      return props.words ? <Words {...props} words={props.words} /> : <Items {...props} input={input} />;
    case "object": {
      const inside = (value && typeof value === "object" ? value : {}) as Values;
      return (
        <div class="inside">
          {input.fields.map((field) => (
            <label key={field.name}>
              <span class="faint">{nameOf(field, facts)}</span>
              <Control
                {...{ page, facts }}
                input={field}
                value={inside[field.name] ?? field.default ?? undefined}
                label={nameOf(field, facts)}
                set={(to) => {
                  const { [field.name]: _, ...rest } = dated(input, inside) as Values;
                  const next = to === null ? rest : { ...rest, [field.name]: to };
                  set(Object.keys(next).length ? next : null);
                }}
              />
            </label>
          ))}
        </div>
      );
    }
  }
}

/**
 * A date, with a time if it has one; an empty one gets a time if it
 * `wantsTime`. (An input for both would show a date without a time as empty.)
 */
export function DateInput({
  wantsTime,
  text,
  set,
  ...rest
}: {
  wantsTime: boolean;
  text: string;
  set: (date: string) => void;
  id?: string;
  "aria-label"?: string;
}) {
  // Kept while the date is half written, which reads as empty.
  const hasTime = useRef(wantsTime);
  if (text) hasTime.current = text.includes("T");
  return (
    <input
      {...rest}
      type={hasTime.current ? "datetime-local" : "date"}
      value={text.slice(0, 16)}
      onInput={(event) => set(event.currentTarget.value)}
    />
  );
}

/** A value as it was read, to be written again: its dates as dates. */
export function dated(input: Input, value: unknown): unknown {
  if (value === null || value === undefined) return value;
  if ((input.type === "date" || input.type === "datetime") && typeof value === "string" && value) {
    return { $date: value.slice(0, 16) };
  }
  if (input.type === "list" && Array.isArray(value)) {
    return value.map((it) => dated(input.items, it));
  }
  if (input.type === "object" && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([name, it]) => {
        const field = input.fields.find((field) => field.name === name);
        return [name, field ? dated(field, it) : it];
      }),
    );
  }
  return value;
}

function Words({ value, set, words }: ControlProps & { words: string[] }) {
  const has = itemsOf(value).map(String);
  const toggle = (word: string) => {
    const next = has.includes(word) ? has.filter((it) => it !== word) : [...has, word];
    set(next.length ? next : null);
  };
  return (
    <>
      {has.map((word) => (
        <span key={word} class="tag">
          {word}
          <button
            type="button"
            aria-label={t(`${word}: kaldır`, `Remove ${word}`)}
            onClick={() => toggle(word)}
          >
            ×
          </button>
        </span>
      ))}
      <Pop kind="act" label={t("Ekle", "Add")}>
        {() => <WordPicker words={words} has={(word) => has.includes(word)} toggle={toggle} />}
      </Pop>
    </>
  );
}

const EMPTY: Partial<Record<Input["type"], unknown>> = { bool: false, int: 0, float: 0, object: {} };

/** A list; its items move with Alt and the arrow keys. */
function Items({
  input,
  value,
  set,
  page,
  facts,
}: ControlProps & { input: Extract<Input, { type: "list" }> }) {
  const items = itemsOf(value);
  const write = (next: unknown[]) => set(next.length ? next.map((it) => dated(input.items, it)) : null);
  const move = (i: number, by: number) => {
    const to = i + by;
    if (to < 0 || to >= items.length) return;
    const next = [...items];
    [next[i], next[to]] = [next[to], next[i]];
    write(next);
  };
  return (
    <div class="items">
      {items.map((it, i) => (
        <div
          key={i}
          class="item"
          onKeyDown={(event) => {
            const by = { ArrowUp: -1, ArrowDown: 1 }[event.key];
            if (!event.altKey || !by) return;
            event.preventDefault();
            move(i, by);
            const rows = event.currentTarget.parentElement?.querySelectorAll(":scope > .item");
            rows?.[i + by]?.querySelector<HTMLElement>("input, select, textarea")?.focus();
          }}
        >
          <Control
            {...{ page, facts }}
            input={input.items}
            value={it}
            label={t(`${i + 1}. sıra`, `Item ${i + 1}`)}
            // Emptied while it is written, not taken out.
            set={(to) => write(items.map((old, at) => (at === i ? (to ?? "") : old)))}
          />
          <button
            type="button"
            class="act"
            aria-label={t(`${i + 1}. sırayı kaldır`, `Remove item ${i + 1}`)}
            onClick={() => write(items.filter((_, at) => at !== i))}
          >
            ×
          </button>
        </div>
      ))}
      {(input.max === null || items.length < input.max) && (
        <button
          type="button"
          class="act"
          onClick={() => write([...items, EMPTY[input.items.type] ?? ""])}
        >
          {t("Ekle", "Add")}
        </button>
      )}
    </div>
  );
}

/** Whole numbers with commas between them. */
function Numbers({ value, set, label }: ControlProps) {
  const written = itemsOf(value).join(", ");
  const [text, setText] = useState(written);
  const read = (text: string) => text.split(/[\s,;]+/).filter(Boolean).map(Number);
  useEffect(() => {
    if (read(text).join(", ") !== written) setText(written);
  }, [written]);
  return (
    <input
      type="text"
      class="mono"
      inputMode="numeric"
      aria-label={label}
      value={text}
      autocomplete="off"
      onInput={(event) => {
        setText(event.currentTarget.value);
        const all = read(event.currentTarget.value);
        if (all.every(Number.isInteger)) set(all.length ? all : null);
      }}
    />
  );
}

/** Values under names of their own. */
function Named({
  input,
  value,
  set,
  page,
  facts,
  label,
}: ControlProps & { input: Extract<Input, { type: "map" }> }) {
  const [name, setName] = useState("");
  const all = (value && typeof value === "object" ? value : {}) as Values;
  const wanted = name.trim();
  const can = /^[\p{L}\p{N}_-]+$/u.test(wanted) && !(wanted in all);
  const add = () => {
    if (!can) return;
    set({ ...all, [wanted]: input.items.type === "object" ? {} : "" });
    setName("");
  };
  return (
    <div class="named" role="group" aria-label={label}>
      {Object.entries(all).map(([key, it]) => (
        <div key={key}>
          <span class="row between">
            <b class="mono">{key}</b>
            <button
              type="button"
              class="act"
              onClick={() => {
                const { [key]: _, ...rest } = all;
                set(rest);
              }}
            >
              {t("Kaldır", "Remove")}
              <span class="sr"> {key}</span>
            </button>
          </span>
          {it !== null && typeof it === "object" && input.items.type !== "object" ? (
            <span class="soft mono">{JSON.stringify(it)}</span>
          ) : (
            <Control
              {...{ page, facts }}
              input={
                typeof it === "boolean" ? { type: "bool" } : typeof it === "number" ? { type: "float", min: null, max: null } : input.items
              }
              value={it}
              label={key}
              set={(to) => set({ ...all, [key]: to ?? (input.items.type === "object" ? {} : "") })}
            />
          )}
        </div>
      ))}
      <span class="row">
        <input
          type="text"
          class="mono"
          value={name}
          autocomplete="off"
          aria-label={t(`${label ?? ""}: yeni ad`, `${label ?? ""}: new name`)}
          placeholder={t("yeni ad", "new name")}
          onInput={(event) => setName(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key !== "Enter") return;
            event.preventDefault();
            add();
          }}
        />
        <button type="button" class="act" disabled={!can} onClick={add}>
          {t("Ekle", "Add")}
        </button>
      </span>
    </div>
  );
}
