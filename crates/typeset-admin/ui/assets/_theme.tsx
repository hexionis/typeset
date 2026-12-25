// How the site looks: the settings of its theme with the site beside them,
// and the themes themselves.

import { useEffect, useRef, useState } from "preact/hooks";

import {
  addTheme,
  changePackages,
  ejectFile,
  type FormField,
  look,
  removeTheme,
  type Theme as Installed,
  type Themes,
  themes,
  type ThemeUpgrade,
  upgradeTheme,
} from "./_api";
import { Field, isObject, plain } from "./_data";
import { lookTabs } from "./_keys";
import { Dialog, Pop, Said, Tabs } from "./_parts";
import { PagePicker } from "./_pickers";
import { type Follower, Preview } from "./_proof";
import { Lines, useSettings, useSite, type Values, withValue } from "./_settings";
import { type Facts, isPublic, newest, titleOf, useFacts } from "./_site";
import { explain, runsPrograms, say, t, useStore } from "./_store";

export function Theme() {
  const facts = useFacts();
  const seen = useStore((state) => state.seen);
  const { opened, wrong, load } = useSettings();
  const [all, setAll] = useState<Themes>();
  const [bad, setBad] = useState("");
  const reload = () =>
    themes().then(
      (it) => {
        setAll(it);
        setBad("");
      },
      (error: unknown) => setBad(explain(error)),
    );
  useEffect(() => void reload(), [seen]);
  if (!facts || !opened?.value || !all) {
    return (
      <div class="pad content lists">
        <header class="head">
          <h1>{t("Görünüm", "Look")}</h1>
          <Tabs tabs={lookTabs()} at="/theme" label={t("Bölüm", "Part")} />
        </header>
        {(wrong || bad) && <p class="none">{wrong || bad}</p>}
        {opened && !opened.value && (
          <p>
            {t("Sitenin ayarları okunamıyor. ", "The site's settings cannot be read. ")}
            <a class="act" href="/settings/file">
              {t("Dosyayı aç", "Open the file")}
            </a>
          </p>
        )}
      </div>
    );
  }
  return <Look {...{ facts, opened, all, load, reload }} />;
}

/** `theme` of `site.toml`: a name, or a table. */
function themeOf(values: Values): { name: string; options: Values } {
  const { theme } = values;
  if (typeof theme === "string") return { name: theme, options: {} };
  const table = isObject(theme) ? theme : {};
  return {
    name: typeof table.name === "string" ? table.name : "",
    options: isObject(table.options) ? table.options : {},
  };
}

const channel = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const parts = (hex: string) => [1, 3, 5].map((i) => Number.parseInt(hex.slice(i, i + 2), 16));
const light = (hex: string) => {
  const [r = 0, g = 0, b = 0] = parts(hex).map((it) => channel(it / 255));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

const contrast = (a: string, b: string) => {
  const [x, y] = [light(a), light(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};

/** A colour for words that is hard to read, made easier to read; none if it is
    not one. The one for the dark look is named so. */
function readable(name: string, value: unknown): string | undefined {
  if (!/accent|link|text/.test(name)) return;
  if (typeof value !== "string" || !/^#[\da-f]{6}$/i.test(value)) return;
  const [ground, end] = /dark/.test(name) ? ["#161616", 255] : ["#ffffff", 0];
  if (contrast(value, ground) >= 4.5) return;
  for (let part = 0.04; part < 1; part += 0.04) {
    const mixed = parts(value).map((it) => Math.round(it + (end - it) * part));
    const hex = `#${mixed.map((it) => it.toString(16).padStart(2, "0")).join("")}`;
    if (contrast(hex, ground) >= 4.5) return hex;
  }
  return;
}

function Look({
  facts,
  opened,
  all,
  load,
  reload,
}: {
  facts: Facts;
  opened: NonNullable<ReturnType<typeof useSettings>["opened"]>;
  all: Themes;
  load: () => Promise<void>;
  reload: () => Promise<void>;
}) {
  const { seen } = facts;
  const { values, set, problems, written, change, draft, bar, isText, stale, send } = useSite(
    opened,
    load,
  );
  const [isChoosing, setChoosing] = useState(false);
  const [shown, setShown] = useState<string>();
  const [failed, setFailed] = useState("");
  const follower = useRef<Follower>(null);
  const [name] = useState(() => `look${Math.random().toString(36).slice(2, 12)}`);

  const pages = seen.pages.filter((page) => !page.failed);
  const home = pages.find((page) => page.lang === seen.lang && page.url === "/") ?? pages[0];
  const article = pages.filter((it) => it.date && isPublic(it) && it.lang === seen.lang).sort(newest)[0];
  const [path, setPath] = useState(home?.path ?? "");
  const page = pages.find((it) => it.path === path) ?? home;

  // The site as it is, or as it would be.
  useEffect(() => {
    setFailed("");
    if (!change || !page || page.from || stale || problems.length || written === undefined) {
      if (!change) setShown(undefined);
      return;
    }
    let isLast = true;
    look(page.path, draft.base, send(change), name).then(
      (it) => {
        if (!isLast) return;
        if (it.shown) setShown(it.shown);
        else setFailed(it.errors[0]?.message ?? "");
        follower.current?.update();
      },
      (error: unknown) => isLast && setFailed(explain(error)),
    );
    return () => {
      isLast = false;
    };
  }, [written, path]);

  const now = themeOf(values);
  const theme = all.themes.find((it) => it.name === now.name);
  const before = themeOf((plain(opened.value) ?? {}) as Values);
  const write = (name: string, options: Values) => {
    const { theme: old, ...rest } = values;
    const was = (plain(opened.value) as Values).theme;
    const isPlain = !Object.keys(options).length && !isObject(was);
    if (!name) set(rest);
    else set({ ...values, theme: isPlain ? name : { ...(isObject(old) ? old : {}), name, options } });
  };
  const fields = theme?.options?.fields ?? [];
  const use = (it: Installed | undefined) => {
    const known = it?.options?.fields.map((field) => field.name) ?? [];
    // What the other theme has no setting for is left out.
    const kept = Object.entries(now.options).filter(([name]) => known.includes(name));
    write(it?.name ?? "", Object.fromEntries(kept));
    setChoosing(false);
  };
  const mine = (field: FormField) =>
    problems.filter((it) => it.path[1] === "options" && it.path[2] === field.name);
  const others = problems.filter((it) => !(it.path[0] === "theme" && it.path[1] === "options"));
  return (
    <div class="pad content lists look-screen">
      <header class="head">
        <h1>{t("Görünüm", "Look")}</h1>
        <Tabs tabs={lookTabs()} at="/theme" label={t("Bölüm", "Part")} />
        {bar}
      </header>
      <div class="theme-of">
        <p class="soft">
          {now.name ? (
            <>
              {t("Tema:", "Theme:")} <b>{now.name}</b> {theme?.version}
            </>
          ) : (
            t("Sitenin teması yok, kendi şablonları var", "The site has no theme, only its own templates")
          )}
          </p>
          <button type="button" class="btn small" onClick={() => setChoosing(true)}>
            {t("Temalar", "Themes")}
          </button>
      </div>
      {isText ? (
        <p class="hint">
          {t(
            "Ayar dosyasının kendisinde kaydedilmemiş değişiklikler var. ",
            "The settings file itself has changes that are not saved. ",
          )}
          <a class="act" href="/settings/file">
            {t("Oraya git", "Go there")}
          </a>
        </p>
      ) : (
        <div class="looking">
          <div>
            {others.map((it) => (
              <p key={it.message} class="hint bad" lang="en" role="alert">
                {it.message}
              </p>
            ))}
            {fields.length > 0 ? (
              <div class="details sets">
                {fields.map((field) => {
                  const value = now.options[field.name] ?? field.default ?? undefined;
                  const better = readable(field.name, value);
                  return (
                    <Field
                      key={field.name}
                      field={field}
                      facts={facts}
                      page={{ path: "site.toml" }}
                      value={value}
                      set={(to) =>
                        write(
                          now.name,
                          withValue(
                            now.options,
                            field,
                            to === null ? null : plain(to),
                            before.name === now.name ? before.options : {},
                          ),
                        )
                      }
                      problems={mine(field).map((it) => ({ ...it, path: it.path.slice(3) }))}
                    >
                      {better && (
                        <p class="hint">
                          {t("Bu renkle yazılar zor okunur. ", "Words in this colour are hard to read. ")}
                          <button
                            type="button"
                            class="act"
                            onClick={() => write(now.name, { ...now.options, [field.name]: better })}
                          >
                            {/dark/.test(field.name) ? t("Aç", "Make it lighter") : t("Koyult", "Make it darker")}
                          </button>
                        </p>
                      )}
                    </Field>
                  );
                })}
              </div>
            ) : (
              now.name && (
                <p class="soft">
                  {t("Bu temanın ayarı yok.", "This theme has no settings.")}
                </p>
              )
            )}
            <Lines before={opened.text} after={written} />
            {theme && now.name === all.used && (
              <Files theme={theme.name} files={all.files} reload={reload} />
            )}
          </div>
          <aside>
            <div class="row between wraps">
              <div class="seg" role="group" aria-label={t("Gösterilen sayfa", "Page shown")}>
                {home && (
                  <button
                    type="button"
                    aria-pressed={path === home.path}
                    onClick={() => setPath(home.path)}
                  >
                    {t("Ana sayfa", "Front page")}
                  </button>
                )}
                {article && (
                  <button
                    type="button"
                    aria-pressed={path === article.path}
                    onClick={() => setPath(article.path)}
                  >
                    {t("Son yazı", "Latest page")}
                  </button>
                )}
                <Pop
                  kind=""
                  label={
                    page && path !== home?.path && path !== article?.path
                      ? titleOf(page)
                      : t("Başka sayfa", "Another page")
                  }
                >
                  {(close) => (
                    <PagePicker
                      pages={pages.filter((it) => !it.from)}
                      take={(it) => {
                        close();
                        setPath(it.path);
                      }}
                    />
                  )}
                </Pop>
              </div>
            </div>
            <Preview
              shown={shown ?? page?.url}
              stale={
                failed ||
                (change && problems.length
                  ? t("Hata düzelince yenilenir.", "It follows once the error is corrected.")
                  : undefined)
              }
              at={() => {}}
              go={() => {}}
              follower={follower}
            />
          </aside>
        </div>
      )}
      {isChoosing && (
        <Choose
          {...{ all, reload, use }}
          now={now.name}
          close={() => setChoosing(false)}
        />
      )}
    </div>
  );
}

/** The theme's files, any of which the site can have as its own. */
function Files({
  theme,
  files,
  reload,
}: {
  theme: string;
  files: Themes["files"];
  reload: () => Promise<void>;
}) {
  const [text, setText] = useState("");
  const take = async (file: string, extend: boolean) => {
    try {
      const { path } = await ejectFile(theme, file, extend);
      say(t(`${path} artık sitenin kendi dosyası.`, `${path} is the site's own file now.`));
    } catch (error) {
      say(explain(error));
    }
    await reload();
  };
  const own = files.filter((it) => it.own);
  const wanted = text.trim().toLowerCase();
  const found = files.filter((it) => !it.own && it.path.toLowerCase().includes(wanted));
  if (!files.length) return null;
  return (
    <details class="theme-files">
      <summary>
        {t("Temanın dosyaları", "Files of the theme")}
        {own.length > 0 && (
          <span class="faint">
            {" "}
            {t(`${own.length} tanesi sitenin kendisinde`, `the site has ${own.length} of its own`)}
          </span>
        )}
      </summary>
      <p class="hint">
        {t(
          "Temayı değiştirmeden bir dosyasını siteye kopyalayıp orada düzenleyebilirsiniz; site kendi dosyasını kullanır. \"Üstüne ekle\", şablonun yalnızca istediğiniz bölümünü değiştirir ve temanın yeniliklerini almayı sürdürür.",
          "You can copy a file into the site and edit it there, without changing the theme; the site uses its own. “Add to it” changes only the parts of a template you want, and keeps getting the theme's updates.",
        )}
      </p>
      {own.length > 0 && (
        <ul class="rows-of">
          {own.map(({ path }) => (
            <li key={path}>
              <span class="mono">{path}</span>
              <span class="end soft">{t("sitenin kendisinde", "the site's own")}</span>
            </li>
          ))}
        </ul>
      )}
      <input
        class="input"
        type="search"
        value={text}
        aria-label={t("Dosya ara", "Search files")}
        placeholder={t("Dosya ara", "Search files")}
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <ul class="rows-of scroll">
        {found.map(({ path }) => (
          <li key={path}>
            <span class="mono">{path}</span>
            <span class="end">
              {/^templates\/.+\.html$/.test(path) && (
                <button type="button" class="act" onClick={() => void take(path, true)}>
                  {t("Üstüne ekle", "Add to it")}
                  <span class="sr"> {path}</span>
                </button>
              )}
              <button type="button" class="act" onClick={() => void take(path, false)}>
                {t("Kopyala", "Copy")}
                <span class="sr"> {path}</span>
              </button>
            </span>
          </li>
        ))}
      </ul>
    </details>
  );
}

function Choose({
  all,
  now,
  reload,
  use,
  close,
}: {
  all: Themes;
  now: string;
  reload: () => Promise<void>;
  use: (it: Installed | undefined) => void;
  close: () => void;
}) {
  const [from, setFrom] = useState("");
  const [busy, setBusy] = useState("");
  const [wrong, setWrong] = useState("");
  const [added, setAdded] = useState<Awaited<ReturnType<typeof addTheme>>>();
  const [plan, setPlan] = useState<{ name: string; it: ThemeUpgrade; to: string }>();
  const [sure, setSure] = useState<string>();
  const run = async (what: string, f: () => Promise<void>) => {
    if (busy) return;
    setBusy(what);
    setWrong("");
    try {
      await f();
    } catch (error) {
      setWrong(explain(error));
    }
    setBusy("");
  };
  const upgrade = (name: string, to: string, dry: boolean, force = false) =>
    run(name, async () => {
      const it = await upgradeTheme(name, to, dry, force);
      if (dry) return setPlan({ name, it, to });
      setPlan(undefined);
      await reload();
      say(t(`${name} artık ${it.to} sürümünde.`, `${name} is at ${it.to} now.`));
    });
  return (
    <Dialog kind="ask broad" label={t("Temalar", "Themes")} close={close}>
      <h2>{t("Temalar", "Themes")}</h2>
      {wrong && (
        <p class="hint bad" role="alert">
          {wrong}
        </p>
      )}
      <ul class="rows-of themes">
        {all.themes.map((it) => (
          <li key={it.name}>
            <div>
              <b>{it.name}</b> <span class="mono faint">{it.version}</span>
              {it.name === now && <span class="tag"> {t("kullanılıyor", "in use")}</span>}
              {it.missing && (
                <span class="is-red"> {t("klasörü yok", "its folder is missing")}</span>
              )}
              {it.description && (
                <p class="soft">
                  <Said text={it.description} />
                </p>
              )}
              <p class="hint">
                {it.source ?? t("sitenin kendi teması", "the site's own theme")}
                {it.changed && ` · ${t("dosyaları elle değiştirilmiş", "its files were changed by hand")}`}
              </p>
            </div>
            <span class="end">
              {it.name !== now && !it.missing && (
                <button type="button" class="act" onClick={() => use(it)}>
                  {t("Dene", "Try")}
                  <span class="sr"> {it.name}</span>
                </button>
              )}
              {it.source && !it.missing && runsPrograms && (
                <button
                  type="button"
                  class="act"
                  disabled={busy !== ""}
                  onClick={() => void upgrade(it.name, "", true)}
                >
                  {busy === it.name ? t("Bakılıyor", "Looking") : t("Güncelleme ara", "Look for an update")}
                  <span class="sr"> {it.name}</span>
                </button>
              )}
              {it.name !== all.used && it.name !== now && !it.missing && !it.base_of.length && (
                <button
                  type="button"
                  class="act"
                  disabled={busy !== ""}
                  onClick={() =>
                    sure === it.name
                      ? void run("remove", async () => {
                          setSure(undefined);
                          await removeTheme(it.name);
                          await reload();
                        })
                      : setSure(it.name)
                  }
                >
                  {sure === it.name
                    ? t("Kalıcı olarak silinsin mi? Sil", "Delete for good? Delete")
                    : t("Sil", "Delete")}
                  <span class="sr"> {it.name}</span>
                </button>
              )}
            </span>
          </li>
        ))}
      </ul>
      {plan && <Plan plan={plan.it} name={plan.name} busy={busy !== ""} close={() => setPlan(undefined)} look={(to) => void upgrade(plan.name, to, true)} apply={(force) => void upgrade(plan.name, plan.to, false, force)} />}
      {added && (
        <div class="will-do">
          <p>
            <b>{added.name}</b> {added.version} {t("kuruldu. Site hâlâ eski temasını kullanıyor.", "is installed. The site still uses its old theme.")}
          </p>
          {added.missing_parent && (
            <p class="hint bad">
              {t(
                `Bu tema ${added.missing_parent} temasının üstüne kurulu; onu da kurun.`,
                `This theme is built on the theme ${added.missing_parent}; install that too.`,
              )}
            </p>
          )}
          {added.missing_npm.length > 0 && (
            <p>
              {t("Betikleri şu paketleri istiyor: ", "Its scripts need these packages: ")}
              <span class="mono">{added.missing_npm.join(", ")}</span>{" "}
              <button
                type="button"
                class="act"
                disabled={busy !== ""}
                onClick={() =>
                  void run("npm", async () => {
                    await changePackages({ add: added.missing_npm });
                    setAdded({ ...added, missing_npm: [] });
                  })
                }
              >
                {busy === "npm" ? t("Kuruluyor", "Installing") : t("Paketleri ekle", "Add the packages")}
              </button>
            </p>
          )}
        </div>
      )}
      {!runsPrograms && (
        <p class="hint">
          {t(
            "Tema kurmak ve güncellemek sunucudaki panelde kapalıdır; bilgisayarınızda yapıp yayımlayın.",
            "Installing and updating themes is off in the panel on a server; do it on your computer and publish it.",
          )}
        </p>
      )}
      <form
        hidden={!runsPrograms}
        onSubmit={(event) => {
          event.preventDefault();
          if (!from.trim()) return;
          void run("add", async () => {
            setAdded(await addTheme(from.trim()));
            setFrom("");
            await reload();
          });
        }}
      >
        <label class="f">
          <span class="l">{t("Başka bir tema kur", "Install another theme")}</span>
          <span class="row">
            <input
              class="input mono"
              value={from}
              spellcheck={false}
              autocomplete="off"
              placeholder="https://…"
              onInput={(event) => setFrom(event.currentTarget.value)}
            />
            <button class="btn" disabled={!from.trim() || busy !== ""}>
              {busy === "add" ? t("Kuruluyor", "Installing") : t("Kur", "Install")}
            </button>
          </span>
        </label>
        <p class="hint">
          {t(
            "Git adresi, klasör ya da .tar.gz. Typeset'le gelenler: default, docs. Yalnızca güvendiğiniz temaları kurun: betikleri sitenizde çalışır.",
            "A git address, a folder or a .tar.gz. Typeset comes with: default, docs. Install only themes you trust: their scripts run on your site.",
          )}
        </p>
      </form>
      <div class="row end">
        <button type="button" class="btn quiet" onClick={close}>
          {t("Kapat", "Close")}
        </button>
      </div>
    </Dialog>
  );
}

/** What another version of a theme would change. */
function Plan({
  plan,
  name,
  busy,
  look,
  apply,
  close,
}: {
  plan: ThemeUpgrade;
  name: string;
  busy: boolean;
  look: (to: string) => void;
  apply: (force: boolean) => void;
  close: () => void;
}) {
  const [to, setTo] = useState("");
  const files = [
    [t("Yeni", "New"), plan.added],
    [t("Değişen", "Changed"), plan.changed],
    [t("Kalkan", "Gone"), plan.removed],
  ] as const;
  return (
    <div class="will-do" role="status">
      <h3>
        {name} {plan.from} → {plan.to}
      </h3>
      {plan.same ? (
        <p>{t("Tema güncel.", "The theme is up to date.")}</p>
      ) : (
        <>
          <dl class="plan-files">
            {files.map(
              ([label, all]) =>
                all.length > 0 && (
                  <div key={label}>
                    <dt>
                      {label} ({all.length})
                    </dt>
                    <dd class="mono">{all.join(", ")}</dd>
                  </div>
                ),
            )}
          </dl>
          {plan.renames.map(([old, now]) => (
            <p key={old} class="hint">
              {t(
                `${old} ayarının adı ${now} oldu; site.toml'da da değiştirilir.`,
                `The setting ${old} is ${now} now; it is renamed in site.toml too.`,
              )}
            </p>
          ))}
          {plan.notes.map((note) => (
            <p key={note} class="hint" lang="en">
              {note}
            </p>
          ))}
          {plan.overridden.length > 0 && (
            <>
              <p>
                {t(
                  "Sitenin kendisinde de olan bu dosyalar temada değişmiş. Sizinkiler olduğu gibi kalır; yeniliği isterseniz elle ekleyin:",
                  "The theme changed these files that the site has its own copy of. Yours stay as they are; add what is new by hand if you want it:",
                )}
              </p>
              {plan.overridden.map(({ path, diff }) => (
                <details key={path}>
                  <summary class="mono">{path}</summary>
                  <pre class="diff">
                    {diff.split("\n").map((line, i) => (
                      <span
                        key={i}
                        class={line.startsWith("+") ? "is-new" : line.startsWith("-") ? "is-old" : ""}
                      >
                        {`${line}\n`}
                      </span>
                    ))}
                  </pre>
                </details>
              ))}
            </>
          )}
          {plan.errors.map((error) => (
            <p key={error} class="hint bad" lang="en">
              {error}
            </p>
          ))}
          {plan.changed_by_hand && (
            <p class="hint bad">
              {t(
                "Temanın dosyaları elle değiştirilmiş; güncellerseniz o değişiklikler kaybolur.",
                "The theme's files were changed by hand; updating loses those changes.",
              )}
            </p>
          )}
        </>
      )}
      <div class="row wraps">
        {!plan.same && !plan.errors.length && (
          <button
            type="button"
            class="btn small first"
            disabled={busy}
            onClick={() => apply(plan.changed_by_hand)}
          >
            {plan.changed_by_hand
              ? t("Değişiklikleri at ve güncelle", "Discard the changes and update")
              : t("Güncelle", "Update")}
          </button>
        )}
        <button type="button" class="btn small quiet" onClick={close}>
          {t("Vazgeç", "Cancel")}
        </button>
        <form
          class="row end"
          onSubmit={(event) => {
            event.preventDefault();
            look(to.trim());
          }}
        >
          <input
            class="input mono"
            value={to}
            aria-label={t("Başka sürüm", "Another version")}
            placeholder={t("başka sürüm: v2.0", "another version: v2.0")}
            onInput={(event) => setTo(event.currentTarget.value)}
          />
          <button class="act" disabled={busy || !to.trim()}>
            {t("Bak", "Look")}
          </button>
        </form>
      </div>
    </div>
  );
}
