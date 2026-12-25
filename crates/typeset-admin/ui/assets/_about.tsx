// The details of the page that is being written: its title, day, tags and what
// else its schema asks for, its address and its translations.

import { useEffect, useRef, useState } from "preact/hooks";

import { type FormField, formOf, type Page, withField } from "./_api";
import { type Act, missing, translate } from "./_changes";
import { Form, type Values } from "./_form";
import type { Remark } from "./_margin";
import { editing, type Facts } from "./_site";
import { explain, say, t } from "./_store";
import { language } from "./_text";

/** A value of the form as it is read again. */
const read = (value: unknown): unknown => {
  if (Array.isArray(value)) return value.map(read);
  if (!value || typeof value !== "object") return value ?? undefined;
  if ("$date" in value) return value.$date;
  return Object.fromEntries(Object.entries(value).map(([name, it]) => [name, read(it)]));
};

export function About({
  page,
  facts,
  values,
  url,
  remarks,
  text,
  change,
  act,
}: {
  page: Page;
  facts: Facts;
  /** The frontmatter as it was read last. */
  values: Values;
  url: string;
  remarks: Remark[];
  /** The text as it is now; none once the editor is gone. */
  text: () => string | undefined;
  /** Puts `after` in the place of the text. */
  change: (after: string) => void;
  act: Act;
}) {
  const [fields, setFields] = useState<FormField[]>();
  /** What was written here and is not in `values` yet. */
  const [mine, setMine] = useState<Values>({});
  useEffect(() => {
    // It can fail for a moment, while the site's files change.
    let timer: number | undefined;
    const ask = (left: number) => {
      formOf(page.path).then(setFields, () => {
        if (left) timer = setTimeout(() => ask(left - 1), 1000);
        else setFields([]);
      });
    };
    ask(3);
    return () => clearTimeout(timer);
  }, []);

  const writing = useRef(new Map<string, unknown>());
  const isWriting = useRef(false);
  useEffect(() => {
    if (!writing.current.size) setMine({});
  }, [values]);
  const write = async () => {
    if (isWriting.current) return;
    isWriting.current = true;
    try {
      for (;;) {
        const now = text();
        const [next] = writing.current;
        if (now === undefined || !next) break;
        const [name, value] = next;
        const after = await withField(now, name, value);
        // The text or the value changed meanwhile: once more.
        if (text() !== now || writing.current.get(name) !== value) continue;
        writing.current.delete(name);
        change(after);
      }
    } catch (error) {
      writing.current.clear();
      setMine({});
      say(explain(error));
    } finally {
      isWriting.current = false;
    }
  };

  if (!fields) return <p class="soft">{t("Bilgiler açılıyor.", "The details are being opened.")}</p>;
  const same = facts.seen.pages.filter((it) => it.group === page.group && it !== page);
  return (
    <Form
      page={page}
      facts={facts}
      fields={fields}
      values={{ ...values, ...mine }}
      set={(name, value) => {
        setMine((mine) => ({ ...mine, [name]: read(value) }));
        writing.current.set(name, value);
        void write();
      }}
      remarks={remarks}
    >
      <span class="l">{t("Adres", "Address")}</span>
      <div class="v">
        <span class="mono">{url}</span>
        <button type="button" class="act" onClick={() => act("move", [page])}>
          {t("Değiştir", "Change")}
        </button>
      </div>
      {facts.seen.languages.length > 1 && (
        <>
          <span class="l">{t("Çeviri", "Translation")}</span>
          <div class="v">
            {same.map((it) => (
              <a key={it.path} class="act" href={editing(it.path)}>
                {language(it.lang)}
              </a>
            ))}
            {missing(page, facts).map((code) => (
              <button key={code} type="button" class="act" onClick={() => void translate(page, code)}>
                {t(`${language(code)}: başlat`, `${language(code)}: start`)}
              </button>
            ))}
          </div>
        </>
      )}
    </Form>
  );
}
