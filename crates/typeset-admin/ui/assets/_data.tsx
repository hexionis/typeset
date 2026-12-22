// The data files: a table for each list of a file, a form for the rest, and
// the file itself.

import type { ComponentChildren } from "preact";
import { useEffect, useState } from "preact/hooks";

import {
  type DataFile,
  type DataProblem,
  dataFiles,
  type FormField,
  type Input,
  type OpenedData,
  openData,
  undoFiles,
  writeData,
} from "./_api";
import { SaveBar, useDraft } from "./_draft";
import { Control, dated, nameOf } from "./_form";
import { Pop, Said, useFlip } from "./_parts";
import { editing, type Facts, titleOf, useFacts } from "./_site";
import { done, explain, say, t, useStore } from "./_store";
import { digits } from "./_text";

type Fields = Record<string, unknown>;
/** What the file is to become: other values, or another text. */
type Change = { value: unknown } | { text: string };

const isObject = (it: unknown): it is Fields =>
  typeof it === "object" && it !== null && !Array.isArray(it);

/** Without the marks of dates: controls show them as texts. */
function plain(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(plain);
  if (!isObject(value)) return value;
  if (typeof value.$date === "string" && Object.keys(value).length === 1) return value.$date;
  return Object.fromEntries(Object.entries(value).map(([name, it]) => [name, plain(it)]));
}

/** Rows remember where they were, for their comments to move with them. */
const numbered = (rows: unknown[]) =>
  rows.map((row, i) => (isObject(row) ? { $from: i, ...row } : row));

const isTable = <T extends Input>(input: T): input is T & Extract<Input, { type: "list" }> =>
  input.type === "list" && input.items.type === "object";

/** Without the names of new rows, which only the screen knows. */
function unnamed(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(unnamed);
  if (!isObject(value)) return value;
  const { $new: _, ...rest } = value;
  return Object.fromEntries(Object.entries(rest).map(([name, it]) => [name, unnamed(it)]));
}

/** The values as the screen holds them. */
function held(value: unknown, input: Input): unknown {
  const all = plain(value);
  if (Array.isArray(all)) return isTable(input) ? numbered(all) : all;
  if (input.type !== "object" || !isObject(all)) return all;
  const tables = input.fields.filter((field) => isTable(field) && Array.isArray(all[field.name]));
  return {
    ...all,
    ...Object.fromEntries(tables.map(({ name }) => [name, numbered(all[name] as unknown[])])),
  };
}

export function Data() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const seen = useStore((state) => state.seen);
  const [files, setFiles] = useState<DataFile[]>();
  const [wrong, setWrong] = useState("");
  // A change of a file builds the site anew.
  useEffect(() => {
    dataFiles().then(
      (all) => {
        setFiles(all);
        setWrong("");
      },
      (error: unknown) => setWrong(explain(error)),
    );
  }, [seen]);
  const name = decodeURIComponent(at.slice("/data/".length));
  const file = files?.find((it) => it.name === name) ?? files?.[0];
  const tabs = files && files.length > 1 && (
    <nav class="order tabs" aria-label={t("Dosyalar", "Files")}>
      {files.map((it) => (
        <a
          key={it.name}
          href={`/data/${encodeURIComponent(it.name)}`}
          aria-current={it === file ? "page" : undefined}
        >
          {it.name} {it.count !== null && <span class="mono faint">{digits(it.count)}</span>}
        </a>
      ))}
    </nav>
  );
  if (file && facts) return <File key={file.path} file={file} facts={facts} tabs={tabs} />;
  return (
    <div class="pad content lists">
      <header class="head">
        <h1>{t("Veri", "Data")}</h1>
      </header>
      {wrong && <p class="none">{wrong}</p>}
      {files && !files.length && (
        <div class="none">
          <p class="h2">{t("Sitede henüz veri dosyası yok.", "The site has no data files yet.")}</p>
          <p class="soft">
            {t(
              "Ekip, etkinlik ya da ürün listesi gibi şeyler data/ klasöründe durur (TOML, JSON, CSV, YAML).",
              "Lists such as a team, events or products live in the folder data/ (TOML, JSON, CSV, YAML).",
            )}
          </p>
        </div>
      )}
    </div>
  );
}

function File({ file, facts, tabs }: { file: DataFile; facts: Facts; tabs: ComponentChildren }) {
  const seen = useStore((state) => state.seen);
  const [opened, setOpened] = useState<OpenedData>();
  const [wrong, setWrong] = useState("");
  const [isText, setText] = useState(false);
  const load = () =>
    openData(file.path).then(
      (it) => {
        setOpened(it);
        setWrong("");
      },
      (error: unknown) => setWrong(explain(error)),
    );
  useEffect(() => void load(), [seen]);
  if (!opened) {
    return (
      <div class="pad content lists">
        <header class="head">
          <h1>{t("Veri", "Data")}</h1>
          {tabs}
        </header>
        {wrong && <p class="none">{wrong}</p>}
      </div>
    );
  }
  return <Sheet {...{ file, facts, tabs, opened, load, isText, setText }} />;
}

function Sheet({
  file,
  facts,
  tabs,
  opened,
  load,
  isText,
  setText,
}: {
  file: DataFile;
  facts: Facts;
  tabs: ComponentChildren;
  opened: OpenedData;
  load: () => Promise<void>;
  isText: boolean;
  setText: (is: boolean) => void;
}) {
  const { input } = opened;
  const draft = useDraft<Change | undefined>(opened.path, opened.hash, undefined);
  const [tried, setTried] = useState<{ of?: Change; text: string; problems: DataProblem[] }>();
  const [isBusy, setBusy] = useState(false);
  const change = draft.value;
  const stale = draft.dirty && draft.base !== opened.hash;
  const canTable = opened.writable && input !== null && opened.value !== null;
  const showsText = isText || !canTable || (change !== undefined && "text" in change);
  const toSend = (it: Change) =>
    "text" in it ? it : { value: unnamed(input ? dated(input, it.value) : it.value) };

  // The program says what would be written, and what is wrong with that.
  useEffect(() => {
    if (!change || stale) return;
    let isLast = true;
    const timer = setTimeout(() => {
      writeData(opened.path, draft.base, toSend(change), true).then(
        ({ text, problems }) => isLast && setTried({ of: change, text, problems }),
        (error: unknown) => isLast && say(explain(error)),
      );
    }, 200);
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [change, stale]);
  const problems = change ? (tried?.problems ?? []) : opened.problems;

  const save = async () => {
    if (!change || isBusy) return;
    setBusy(true);
    try {
      const { files, text, problems } = await writeData(
        opened.path,
        draft.base,
        toSend(change),
        false,
      );
      if (files) {
        draft.drop();
        await load();
        done(t(`${file.name} kaydedildi.`, `${file.name} was saved.`), () => undoFiles(files));
      } else setTried({ of: change, text, problems });
    } catch (error) {
      say(explain(error));
      await load();
    }
    setBusy(false);
  };

  const value = change && "value" in change ? change.value : input && held(opened.value, input);
  const set = (value: unknown) => draft.set({ value });
  const users = file.used_in.map((path) => ({
    path,
    page: facts.seen.pages.find((page) => page.path === path),
  }));
  return (
    <div class="pad content lists">
      <header class="head">
        <h1>{t("Veri", "Data")}</h1>
        {tabs}
        <SaveBar
          dirty={draft.dirty}
          stale={stale}
          bad={change && tried?.of === change ? problems.length : 0}
          busy={isBusy}
          save={() => void save()}
          back={draft.drop}
        />
      </header>
      <div class="row between wraps about">
        <p class="soft">
          <span class="mono">{file.path}</span>
          {users.length > 0 && (
            <>
              {" · "}
              {t("Kullanan:", "Used in:")}{" "}
              {users.slice(0, 4).map(({ path, page }, i) => (
                <span key={path}>
                  {i > 0 && ", "}
                  {page ? (
                    <a class="act" href={editing(path)}>
                      {titleOf(page)}
                    </a>
                  ) : (
                    <span class="mono">{path}</span>
                  )}
                </span>
              ))}
              {users.length > 4 && t(` ve ${users.length - 4} dosya`, ` and ${users.length - 4} more`)}
            </>
          )}
        </p>
        {canTable && (
          <div class="order" role="group" aria-label={t("Görünüm", "View")}>
            <button
              type="button"
              aria-pressed={!showsText}
              disabled={change !== undefined && "text" in change}
              onClick={() => setText(false)}
            >
              {t("Tablo", "Table")}
            </button>
            <button type="button" aria-pressed={showsText} onClick={() => setText(true)}>
              {t("Dosyanın kendisi", "The file itself")}
            </button>
          </div>
        )}
      </div>
      {showsText ? (
        <TextOf
          opened={opened}
          change={change}
          written={tried?.of === change ? tried?.text : undefined}
          canTable={canTable}
          problems={problems}
          set={(text) => (text === opened.text ? draft.drop() : draft.set({ text }))}
        />
      ) : (
        input && (
          <Values
            {...{ input, value, set, facts, problems }}
            page={{ path: opened.path }}
          />
        )
      )}
    </div>
  );
}

/** The file as text. While its table has changes, it only shows them. */
function TextOf({
  opened,
  change,
  written,
  canTable,
  problems,
  set,
}: {
  opened: OpenedData;
  change?: Change;
  written?: string;
  canTable: boolean;
  problems: DataProblem[];
  set: (text: string) => void;
}) {
  const isShown = change !== undefined && "value" in change;
  const text = change && "text" in change ? change.text : ((isShown && written) || opened.text);
  return (
    <>
      {isShown && (
        <p class="hint">
          {t(
            "Tablodaki değişiklikler böyle yazılacak. Burada düzenlemek için önce onları kaydedin.",
            "The changes in the table will be written like this. Save them first to edit here.",
          )}
        </p>
      )}
      {!canTable && opened.value !== null && !opened.writable && (
        <p class="hint">
          {t(
            "YAML dosyaları yazı olarak düzenlenir: tabloyla yazılsa içindeki açıklamalar kaybolurdu.",
            "YAML files are edited as text: written from a table, they would lose their comments.",
          )}
        </p>
      )}
      <textarea
        class="input mono source"
        value={text}
        readOnly={isShown}
        spellcheck={false}
        aria-label={t("Dosyanın kendisi", "The file itself")}
        onInput={(event) => set(event.currentTarget.value)}
      />
      <ul class="problems" role="status">
        {problems.map((it) => (
          <li key={it.path.join(".") + it.message}>
            {it.line !== null && <b>{t(`${it.line}. satır`, `Line ${it.line}`)} </b>}
            <span lang="en">
              <Said text={it.message} />
            </span>
          </li>
        ))}
      </ul>
    </>
  );
}

interface Around {
  facts: Facts;
  page: { path: string };
}

/** The values of a file: its lists as tables, the rest as a form. */
function Values({
  input,
  value,
  set,
  problems,
  ...around
}: Around & {
  input: Input;
  value: unknown;
  set: (value: unknown) => void;
  problems: DataProblem[];
}) {
  if (isTable(input)) {
    return (
      <Table
        {...around}
        list={input}
        rows={(value as Fields[] | null) ?? []}
        set={set}
        problems={problems}
      />
    );
  }
  if (input.type !== "object") {
    return (
      <div class="details">
        <span class="l">{t("Değerler", "Values")}</span>
        <div class="v">
          <Control {...around} input={input} value={value} set={(to) => set(plain(to) ?? [])} />
        </div>
      </div>
    );
  }
  const all = isObject(value) ? value : {};
  const write = (name: string, to: unknown) => {
    const { [name]: _, ...rest } = all;
    if (to === null) set(rest);
    else set({ ...all, [name]: plain(to) });
  };
  const below = (name: string) =>
    problems
      .filter((it) => it.path[0] === name)
      .map((it) => ({ ...it, path: it.path.slice(1) }));
  const tables = input.fields.filter(isTable);
  const others = input.fields.filter((field) => !isTable(field));
  return (
    <>
      {others.length > 0 && (
        <div class="details">
          {others.map((field) => (
            <Field
              key={field.name}
              {...around}
              field={field}
              value={all[field.name]}
              set={(to) => write(field.name, to)}
              problems={below(field.name)}
            />
          ))}
        </div>
      )}
      {tables.map((field) => (
        <section key={field.name} class="of-list">
          {input.fields.length > 1 && <h2>{nameOf(field, around.facts)}</h2>}
          <Table
            {...around}
            list={field}
            rows={(all[field.name] as Fields[] | undefined) ?? []}
            // Without items the list stays.
            set={(rows) => write(field.name, rows)}
            problems={below(field.name)}
          />
        </section>
      ))}
    </>
  );
}

const isEmpty = (value: unknown) => value === undefined || value === null || value === "";

/** What is wrong with a value, in the panel's words where it has some. */
const Wrong = ({ it, field, value }: { it: DataProblem; field?: FormField; value: unknown }) =>
  field?.required && isEmpty(value) ? (
    <>{t("Boş kalamaz.", "It cannot be empty.")}</>
  ) : (
    <span lang="en">
      <Said text={it.message} />
    </span>
  );

function Field({
  field,
  value,
  set,
  problems,
  ...around
}: Around & {
  field: FormField;
  value: unknown;
  set: (value: unknown) => void;
  problems: DataProblem[];
}) {
  const name = nameOf(field, around.facts);
  return (
    <>
      <span class="l">
        {name}
        {field.required && <span class="faint"> · {t("gerekli", "required")}</span>}
      </span>
      <div class={`v ${problems.length ? "bad" : ""}`}>
        <Control {...around} input={field} value={value} set={set} label={name} />
        {problems.map((it) => (
          <p key={it.path.join(".") + it.message} class="hint bad" role="alert">
            <Wrong it={it} field={field} value={value} />
          </p>
        ))}
      </div>
    </>
  );
}

const SIMPLE = ["string", "url", "color", "int", "float", "bool", "date", "datetime", "enum", "item"];
const isSimple = (field: FormField) => SIMPLE.includes(field.type);

let fresh = 0;

function Table({
  list,
  rows,
  set,
  problems,
  ...around
}: Around & {
  list: Extract<Input, { type: "list" }>;
  rows: Fields[];
  set: (rows: Fields[]) => void;
  problems: DataProblem[];
}) {
  // In the order the file has them; a schema's own is by name.
  const order = Object.keys(rows[0] ?? {});
  const place = ({ name }: FormField) => order.includes(name) ? order.indexOf(name) : order.length;
  const fields =
    list.items.type === "object" ? list.items.fields.toSorted((a, b) => place(a) - place(b)) : [];
  const [open, setOpen] = useState<unknown>();
  const [drag, setDrag] = useState<number>();
  const [over, setOver] = useState<number>();
  const [body, keep] = useFlip<HTMLTableElement>([rows]);
  const hasMore = fields.some((field) => !isSimple(field));
  // Where it was, or a number of its own for a new row.
  const keyOf = (row: Fields, i: number) => String(row.$from ?? row.$new ?? `at${i}`);
  const change = (i: number, name: string, to: unknown) =>
    set(
      rows.map((row, at) => {
        if (at !== i) return row;
        const { [name]: _, ...rest } = row;
        // In its place, not at the end.
        return to === null ? rest : { ...row, [name]: plain(to) };
      }),
    );
  const cell = (i: number, name: string) =>
    body.current?.querySelector<HTMLElement>(`[data-cell="${i}/${CSS.escape(name)}"]`);
  const focus = (i: number, name = fields[0]?.name ?? "") =>
    requestAnimationFrame(() => cell(i, name)?.focus());
  const move = (from: number, to: number) => {
    const row = rows[from];
    if (!row || to < 0 || to >= rows.length || from === to) return;
    keep();
    set(rows.filter((it) => it !== row).toSpliced(to, 0, row));
  };
  const add = (at = rows.length, like: Fields = {}) => {
    keep();
    const { $from: _, ...values } = like;
    set(rows.toSpliced(at, 0, { ...values, $from: null, $new: `new${++fresh}` }));
    focus(at);
  };
  const keys = (event: KeyboardEvent, i: number, name: string) => {
    const by = { ArrowUp: -1, ArrowDown: 1 }[event.key];
    const isNumber = (event.target as HTMLInputElement).type === "number";
    if (event.altKey && by) {
      event.preventDefault();
      move(i, i + by);
      focus(Math.max(0, Math.min(rows.length - 1, i + by)), name);
    } else if (event.key === "Enter" && !(event.target as Element).matches("button")) {
      event.preventDefault();
      if (i + 1 < rows.length) focus(i + 1, name);
      else add();
    } else if (by && !isNumber && (event.target as Element).matches("input[type='text']")) {
      event.preventDefault();
      focus(i + by, name);
    }
  };
  return (
    <>
      <div class="cells-around">
        <table class="cells" ref={body}>
          <thead>
            <tr>
              <th>
                <span class="sr">{t("Sıra", "Order")}</span>
              </th>
              {fields.map((field) => (
                <th key={field.name} scope="col">
                  {nameOf(field, around.facts)}
                  {field.required && (
                    <span class="faint" title={t("Boş kalamaz", "Cannot be empty")}>
                      {" "}
                      *
                    </span>
                  )}
                </th>
              ))}
              <th>
                <span class="sr">{t("İşlemler", "Actions")}</span>
              </th>
            </tr>
          </thead>
          {rows.map((row, i) => {
            const key = keyOf(row, i);
            const wrong = problems.filter((it) => it.path[0] === String(i));
            const isOpen = open === key;
            const badMore = wrong.some((it) => !fields.some((f) => f.name === it.path[1] && isSimple(f)));
            return (
              <tbody
                key={key}
                data-key={key}
                class={`${drag === i ? "held" : ""} ${over === i ? ((drag ?? 0) < i ? "after" : "before") : ""}`}
                onDragOver={(event) => {
                  if (drag === undefined) return;
                  event.preventDefault();
                  setOver(i);
                }}
                onDrop={(event) => {
                  event.preventDefault();
                  if (drag !== undefined) move(drag, i);
                  setDrag(undefined);
                  setOver(undefined);
                }}
              >
                <tr>
                  <td>
                    <span
                      class="grab"
                      draggable
                      aria-hidden="true"
                      title={t(
                        "Sürükleyin ya da Alt ve ok tuşlarını kullanın",
                        "Drag, or use Alt and the arrow keys",
                      )}
                      onDragStart={(event) => {
                        setDrag(i);
                        event.dataTransfer?.setData("text/plain", String(i));
                      }}
                      onDragEnd={() => {
                        setDrag(undefined);
                        setOver(undefined);
                      }}
                    />
                  </td>
                  {fields.map((field) => {
                    const name = nameOf(field, around.facts);
                    const label = `${name}, ${t(`${i + 1}. satır`, `row ${i + 1}`)}`;
                    const isBad = wrong.some((it) => it.path[1] === field.name);
                    return (
                      <td key={field.name} data-kind={field.type} data-label={name}>
                        {isSimple(field) ? (
                          <Cell
                            id={`${i}/${field.name}`}
                            field={field}
                            label={label}
                            isBad={isBad}
                            value={row[field.name]}
                            set={(to) => change(i, field.name, to)}
                            onKeyDown={(event) => keys(event, i, field.name)}
                          />
                        ) : (
                          <button
                            type="button"
                            class={`cell-in more ${isBad ? "bad" : ""}`}
                            data-cell={`${i}/${field.name}`}
                            aria-label={label}
                            aria-expanded={isOpen}
                            onClick={() => setOpen(isOpen ? undefined : key)}
                          >
                            {summary(row[field.name]) || (
                              <span class="faint">{t("boş", "empty")}</span>
                            )}
                          </button>
                        )}
                      </td>
                    );
                  })}
                  <td>
                    <Pop
                      kind="dots"
                      end
                      label={
                        <>
                          ⋯<span class="sr">{t(`${i + 1}. satır: işlemler`, `Row ${i + 1}: actions`)}</span>
                        </>
                      }
                    >
                      {(close) => {
                        const act = (f: () => void) => () => {
                          close();
                          f();
                        };
                        return (
                          <>
                            {hasMore && (
                              <button
                                type="button"
                                class="item"
                                onClick={act(() => setOpen(isOpen ? undefined : key))}
                              >
                                {isOpen ? t("Ayrıntıları kapat", "Close the details") : t("Ayrıntıları aç", "Open the details")}
                              </button>
                            )}
                            <button type="button" class="item" onClick={act(() => add(i + 1, row))}>
                              {t("Çoğalt", "Duplicate")}
                            </button>
                            <button type="button" class="item" onClick={act(() => move(i, i - 1))}>
                              {t("Yukarı taşı", "Move up")} <kbd>Alt ↑</kbd>
                            </button>
                            <button type="button" class="item" onClick={act(() => move(i, i + 1))}>
                              {t("Aşağı taşı", "Move down")} <kbd>Alt ↓</kbd>
                            </button>
                            <button
                              type="button"
                              class="item is-red"
                              onClick={act(() => {
                                keep();
                                set(rows.filter((_, at) => at !== i));
                              })}
                            >
                              {t("Satırı sil", "Delete the row")}
                            </button>
                          </>
                        );
                      }}
                    </Pop>
                  </td>
                </tr>
                {(isOpen || badMore) && (
                  <tr class="inside-row">
                    <td />
                    <td colSpan={fields.length + 1}>
                      <div class="details">
                        {fields
                          .filter((field) => !isSimple(field))
                          .map((field) => (
                            <Field
                              key={field.name}
                              {...around}
                              field={field}
                              value={row[field.name]}
                              set={(to) => change(i, field.name, to)}
                              problems={wrong.filter((it) => it.path[1] === field.name)}
                            />
                          ))}
                      </div>
                    </td>
                  </tr>
                )}
              </tbody>
            );
          })}
        </table>
      </div>
      <ul class="problems" role="status">
        {problems.map((it) => {
          const i = Number(it.path[0]);
          const field = fields.find((field) => field.name === it.path[1]);
          return (
            <li key={it.path.join(".") + it.message}>
              {it.path.length > 0 && (
                <button type="button" class="act" onClick={() => focus(i, field?.name)}>
                  {t(`${i + 1}. satır`, `Row ${i + 1}`)}
                  {field && `, ${nameOf(field, around.facts)}`}
                </button>
              )}{" "}
              <Wrong it={it} field={field} value={rows[i]?.[field?.name ?? ""]} />
            </li>
          );
        })}
      </ul>
      {(list.max === null || rows.length < list.max) && fields.length > 0 && (
        <p>
          <button type="button" class="btn" onClick={() => add()}>
            {t("Satır ekle", "Add a row")}
          </button>
        </p>
      )}
      {!fields.length && (
        <p class="soft">
          {t(
            "Sütunları belli değil: ilk satırı dosyanın kendisinde yazın.",
            "Its columns are not known: write the first row in the file itself.",
          )}
        </p>
      )}
    </>
  );
}

/** A value of several parts in a few words. */
function summary(value: unknown): string {
  if (isEmpty(value)) return "";
  if (Array.isArray(value)) {
    const words = value.filter((it) => typeof it === "string" || typeof it === "number");
    if (words.length === value.length) return words.join(", ");
    return t(`${value.length} öğe`, value.length === 1 ? "1 item" : `${value.length} items`);
  }
  return isObject(value) ? Object.values(value).map(summary).filter(Boolean).join(" · ") : String(value);
}

function Cell({
  id,
  field,
  value,
  set,
  label,
  isBad,
  onKeyDown,
}: {
  id: string;
  field: FormField;
  value: unknown;
  set: (value: unknown) => void;
  label: string;
  isBad: boolean;
  onKeyDown: (event: KeyboardEvent) => void;
}) {
  const same = {
    "data-cell": id,
    "aria-label": label,
    "aria-invalid": isBad,
    class: `cell-in ${isBad ? "bad" : ""}`,
    onKeyDown,
  };
  const text = isEmpty(value) ? "" : String(value);
  switch (field.type) {
    case "bool":
      return (
        <span class="switch">
          <input
            {...same}
            class=""
            type="checkbox"
            role="switch"
            checked={value === true}
            onChange={(event) => set(event.currentTarget.checked)}
          />
        </span>
      );
    case "enum":
    case "item":
      return (
        <select
          {...same}
          value={text}
          onChange={(event) => set(event.currentTarget.value || null)}
        >
          {(!field.required || !text) && <option value="" />}
          {!field.options.includes(text) && text && <option>{text}</option>}
          {field.options.map((it) => (
            <option key={it}>{it}</option>
          ))}
        </select>
      );
    case "int":
    case "float":
      return (
        <input
          {...same}
          type="number"
          step={field.type === "int" ? 1 : "any"}
          value={text}
          onInput={({ currentTarget: { valueAsNumber: n } }) => set(Number.isNaN(n) ? null : n)}
        />
      );
    case "date":
    case "datetime": {
      const hasTime = field.type === "datetime" || text.includes("T");
      return (
        <input
          {...same}
          type={hasTime ? "datetime-local" : "date"}
          value={hasTime ? text.slice(0, 16) : text}
          onInput={(event) => set(event.currentTarget.value || null)}
        />
      );
    }
    default:
      return (
        <input
          {...same}
          type="text"
          autocomplete="off"
          value={text}
          onInput={(event) => set(event.currentTarget.value || null)}
        />
      );
  }
}
