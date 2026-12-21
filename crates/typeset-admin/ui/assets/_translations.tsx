// Every page in every language: what is there, and what is missing.

import { useMemo, useState } from "preact/hooks";

import type { Page } from "./_api";
import { type Act, canChange, translate } from "./_changes";
import { Rows } from "./_content";
import { lookName } from "./_overview";
import { type Facts, newest, titleOf } from "./_site";
import { t, useStore } from "./_store";
import { digits, language, many } from "./_text";

export function Translations({ facts: { seen, look } }: { facts: Facts; act: Act }) {
  const site = useStore((state) => state.site);
  const [open, setOpen] = useState(false);
  const { languages } = seen;
  const all = useMemo(() => {
    const groups = new Map<string, Map<string, Page>>();
    for (const page of [...seen.pages].sort(newest)) {
      const its = groups.get(page.group) ?? new Map<string, Page>();
      groups.set(page.group, its.set(page.lang, page));
    }
    return [...groups].map(([key, its]) => ({
      key,
      its,
      // It is named, and translated, from the site's own language if it can be.
      main: its.get(seen.lang) ?? [...its.values()][0],
    }));
  }, [seen]);
  if (languages.length < 2) {
    return (
      <div class="nothing">
        <p>
          {t(
            "Sitenin tek dili var. İkinci bir dil eklenince çeviriler burada görünür.",
            "The site has one language. Once it has a second one, the translations appear here.",
          )}
        </p>
      </div>
    );
  }
  const lacking = all.filter(({ its }) => its.size < languages.length);
  const rows = open ? lacking : all;
  return (
    <>
      <div class="over">
        <p class="soft" role="status">
          {many(all.length, "sayfa", "page", "pages")}
          {", "}
          {languages
            .map((lang) => {
              const n = all.filter(({ its }) => !its.has(lang)).length;
              return n
                ? t(
                    `${language(lang)} dilinde ${digits(n)} eksik`,
                    `${digits(n)} missing in ${language(lang)}`,
                  )
                : t(`${language(lang)} tamam`, `${language(lang)} complete`);
            })
            .join(", ")}
        </p>
        <label class="switch">
          <input
            type="checkbox"
            role="switch"
            checked={open}
            onChange={(event) => setOpen(event.currentTarget.checked)}
          />
          {t("Yalnız eksikler", "Only what is missing")}
        </label>
      </div>
      {rows.length ? (
        <div
          class="table matrix"
          role="table"
          aria-rowcount={rows.length + 1}
          style={`--columns:minmax(180px, 2fr) repeat(${languages.length}, minmax(116px, 1fr))`}
        >
          <div role="rowgroup">
            <div class="line titles" role="row" aria-rowindex={1}>
              <span role="columnheader">{t("Sayfa", "Page")}</span>
              {languages.map((lang) => (
                <span key={lang} role="columnheader">
                  {language(lang)}
                </span>
              ))}
            </div>
          </div>
          <Rows count={rows.length} height={[46, 92]}>
            {(index) => {
              const row = rows[index];
              if (!row?.main) return null;
              const { main, its } = row;
              return {
                key: row.key,
                row: (
                  <>
                    <span role="rowheader" class="what">
                      <span class="name" lang={main.lang}>
                        {titleOf(main)}
                      </span>
                      <span class="mono faint">{main.path}</span>
                    </span>
                    {languages.map((lang) => {
                      const page = its.get(lang);
                      return (
                        <span key={lang} role="cell" class="look">
                          {page ? (
                            <a
                              class="there"
                              href={new URL(page.url, site || location.href).href}
                              target="_blank"
                              rel="noopener"
                              title={titleOf(page)}
                            >
                              <i class={`pg ${look(page)}`} aria-hidden="true" />
                              <span class="code mono" aria-hidden="true">
                                {lang}
                              </span>
                              {lookName(look(page))}
                            </a>
                          ) : canChange(main) ? (
                            <button
                              class="act"
                              aria-label={t(
                                `Çevirisini başlat: ${titleOf(main)}, ${language(lang)}`,
                                `Start the translation: ${titleOf(main)}, ${language(lang)}`,
                              )}
                              onClick={() => void translate(main, lang)}
                            >
                              <span class="code mono" aria-hidden="true">
                                {lang}{" "}
                              </span>
                              {t("Başlat", "Start")}
                            </button>
                          ) : (
                            <span class="faint">{t("yok", "none")}</span>
                          )}
                        </span>
                      );
                    })}
                  </>
                ),
              };
            }}
          </Rows>
        </div>
      ) : (
        <div class="nothing">
          <p>{t("Her sayfanın her dilde çevirisi var.", "Every page is there in every language.")}</p>
        </div>
      )}
    </>
  );
}
