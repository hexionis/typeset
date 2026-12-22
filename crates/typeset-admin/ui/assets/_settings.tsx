// `site.toml`: as a form, as the file it is, and what else the site is built
// with: npm packages and the commands of the build.

import type { ComponentChildren } from "preact";
import { useEffect, useState } from "preact/hooks";

import {
  changePackages,
  endSessions,
  type FormField,
  type HookRun,
  latestPackages,
  leave,
  type Package,
  type Packages,
  packages,
  type Rewrite,
  type Sessions,
  sessions,
  type Settings as Opened,
  settings,
  writeSettings,
} from "./_api";
import { Field, isObject, plain, TextOf } from "./_data";
import { useWriting } from "./_draft";
import { dated } from "./_form";
import { type Facts, SECTIONS, useFacts } from "./_site";
import { explain, inspect, onServer, runsPrograms, say, set as arrive, t, useStore } from "./_store";
import { ago, digits } from "./_text";

export type Values = Record<string, unknown>;

/** `site.toml` as it was opened, once it is. */
export function useSettings(): { opened?: Opened; wrong: string; load: () => Promise<void> } {
  const seen = useStore((state) => state.seen);
  const [opened, setOpened] = useState<Opened>();
  const [wrong, setWrong] = useState("");
  const load = () =>
    settings().then(
      (it) => {
        setOpened(it);
        setWrong("");
      },
      (error: unknown) => setWrong(explain(error)),
    );
  useEffect(() => void load(), [seen]);
  return { opened, wrong, load };
}

/** What every screen that changes `site.toml` shares: one draft of it. */
export function useSite(opened: Opened, load: () => Promise<void>) {
  const input = { type: "object", fields: opened.fields } as const;
  const send = (it: Rewrite): Rewrite =>
    "text" in it ? it : { value: dated(input, it.value) };
  const writing = useWriting({
    key: "site.toml",
    hash: opened.hash,
    problems: opened.problems,
    write: (base, to, dry) => writeSettings(base, send(to), dry),
    load,
    saved: t("Ayarlar kaydedildi.", "The settings were saved."),
  });
  const { change, draft } = writing;
  const values = (change && "value" in change ? change.value : plain(opened.value)) as Values;
  return {
    ...writing,
    send,
    values: values ?? {},
    set(next: Values) {
      const isBack = JSON.stringify(next) === JSON.stringify(plain(opened.value));
      if (isBack) draft.drop();
      else draft.set({ value: next });
    },
    isText: change !== undefined && "text" in change,
  };
}

/** `values` with another value for a field; what is the default anyway, and
    was not written, stays unwritten. */
export function withValue(values: Values, field: FormField, to: unknown, before: unknown): Values {
  const { [field.name]: _, ...rest } = values;
  const isDefault = JSON.stringify(to) === JSON.stringify(field.default);
  if (to === null || (isDefault && !(isObject(before) && field.name in before))) return rest;
  return { ...values, [field.name]: to };
}

export function Settings() {
  const facts = useFacts();
  const at = useStore((state) => state.at);
  const { opened, wrong, load } = useSettings();
  const tabs: [string, string][] = [
    ["/settings", t("Form", "Form")],
    ["/settings/file", "site.toml"],
    ["/settings/packages", t("Paketler", "Packages")],
    ["/settings/hooks", t("Kancalar", "Hooks")],
  ];
  if (onServer) tabs.push(["/settings/sessions", t("Oturumlar", "Sessions")]);
  const nav = (
    <nav class="order tabs" aria-label={t("Ayarlar", "Settings")}>
      {tabs.map(([href, name]) => (
        <a key={href} href={href} aria-current={at === href ? "page" : undefined}>
          {name}
        </a>
      ))}
    </nav>
  );
  if (at === "/settings/sessions" && onServer) {
    return (
      <Page nav={nav}>
        <SessionList />
      </Page>
    );
  }
  if (!facts || !opened) {
    return (
      <Page nav={nav}>{wrong && <p class="none">{wrong}</p>}</Page>
    );
  }
  if (at === "/settings/packages") {
    return (
      <Page nav={nav}>
        <PackageList />
      </Page>
    );
  }
  if (at === "/settings/hooks") {
    return (
      <Page nav={nav}>
        <HookList facts={facts} opened={opened} />
      </Page>
    );
  }
  return <Site {...{ facts, opened, load, nav }} asText={at === "/settings/file"} />;
}

const Page = ({
  nav,
  bar,
  children,
}: {
  nav: ComponentChildren;
  bar?: ComponentChildren;
  children: ComponentChildren;
}) => (
  <div class="pad content lists">
    <header class="head">
      <h1>{t("Ayarlar", "Settings")}</h1>
      {nav}
      {bar}
    </header>
    {children}
  </div>
);

function Site({
  facts,
  opened,
  load,
  nav,
  asText,
}: {
  facts: Facts;
  opened: Opened;
  load: () => Promise<void>;
  nav: ComponentChildren;
  asText: boolean;
}) {
  const { values, set, problems, written, change, draft, bar, isText } = useSite(opened, load);
  const spot = useStore((state) => state.spot);
  useEffect(() => {
    // `#s-images/quality`: a setting that was asked for.
    const [section = "", name] = spot.slice(1).split("/");
    const part = document.getElementById(section);
    if (!section || !part) return;
    const label = name ? part.querySelector(`[data-field="${CSS.escape(name)}"]`) : undefined;
    (label ?? part).scrollIntoView({ block: label ? "center" : "start" });
    const control = "input, select, textarea, button";
    label?.nextElementSibling?.querySelector<HTMLElement>(control)?.focus({ preventScroll: true });
    arrive({ spot: "" });
  }, [spot]);
  if (asText || isText || !opened.value) {
    return (
      <Page nav={nav} bar={bar}>
        {!opened.value && (
          <p class="hint bad">
            {t(
              "Dosya okunamadığı için form gösterilemiyor; önce hatayı burada düzeltin.",
              "The file cannot be read, so there is no form; correct the error here first.",
            )}
          </p>
        )}
        {isText && !asText && (
          <p class="hint">
            {t(
              "Dosyanın kendisinde kaydedilmemiş değişiklikler var; formu açmak için kaydedin ya da vazgeçin.",
              "The file itself has changes that are not saved; save or cancel them to open the form.",
            )}
          </p>
        )}
        <TextOf
          opened={{ ...opened, writable: true }}
          change={change}
          written={written}
          canTable
          problems={problems}
          set={(text) => (text === opened.text ? draft.drop() : draft.set({ text }))}
        />
      </Page>
    );
  }
  const sections: { name: string; title: string; fields: FormField[] }[] = [];
  const top = opened.fields.filter(({ name, type }) => type !== "object" && type !== "map" && name);
  sections.push({ name: "", title: t(...(SECTIONS[""] as [string, string])), fields: top });
  for (const field of opened.fields) {
    if (field.name === "hooks" && !runsPrograms) continue;
    if (field.type === "object" && SECTIONS[field.name]) {
      const title = t(...(SECTIONS[field.name] as [string, string]));
      sections.push({ name: field.name, title, fields: field.fields });
    }
  }
  const others = opened.fields.filter(
    ({ name, type }) => (type === "object" && !SECTIONS[name]) || type === "map",
  );
  sections.push({ name: "more", title: t("Öteki ayarlar", "Other settings"), fields: others });
  const before = (plain(opened.value) ?? {}) as Values;
  const known = new Set<unknown>();
  const shown = sections.map(({ name, title, fields }) => {
    const isTop = name === "" || name === "more";
    const inside = isTop ? values : isObject(values[name]) ? values[name] : {};
    const was = isTop ? before : before[name];
    return (
      <section key={name} id={`s-${name || "site"}`} class="of-list">
        <h2>{title}</h2>
        <div class="details">
          {fields.map((field) => {
            const path = isTop ? [field.name] : [name, field.name];
            const mine = problems.filter((it) => path.every((part, i) => it.path[i] === part));
            for (const it of mine) known.add(it);
            return (
              <Field
                key={field.name}
                field={field}
                facts={facts}
                page={{ path: "site.toml" }}
                value={inside[field.name] ?? field.default ?? undefined}
                set={(to) => {
                  const next = withValue(inside, field, to === null ? null : plain(to), was);
                  if (isTop) return set(next);
                  const { [name]: _, ...rest } = values;
                  const isGone = !Object.keys(next).length && !(name in before);
                  set(isGone ? rest : { ...values, [name]: next });
                }}
                problems={mine.map((it) => ({ ...it, path: it.path.slice(path.length) }))}
              />
            );
          })}
        </div>
      </section>
    );
  });
  const rest = problems.filter((it) => !known.has(it));
  return (
    <Page nav={nav} bar={bar}>
      {rest.length > 0 && (
        <div role="alert">
          <ul class="problems">
            {rest.map((it) => (
              <li key={it.message}>
                {it.line !== null && <b>{t(`${it.line}. satır`, `Line ${it.line}`)} </b>}
                <span lang="en">{it.message}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <div class="beside of-form">
        <div>{shown}</div>
        <aside>
          <nav class="sections" aria-label={t("Bölümler", "Sections")}>
            {sections.map(({ name, title }) => (
              <button
                key={name}
                type="button"
                class="act"
                onClick={() => {
                  const it = document.getElementById(`s-${name || "site"}`);
                  it?.scrollIntoView({ block: "start" });
                  it?.querySelector<HTMLElement>("input, select, button")?.focus({
                    preventScroll: true,
                  });
                }}
              >
                {title}
              </button>
            ))}
          </nav>
          <Lines before={opened.text} after={written} />
          <p class="soft">
            {t("Menüler ve tema kendi ekranlarında: ", "Menus and the theme have screens of their own: ")}
            <a class="act" href="/menus">
              {t("Menüler", "Menus")}
            </a>
            {", "}
            <a class="act" href="/theme">
              {t("Görünüm", "Appearance")}
            </a>
          </p>
        </aside>
      </div>
    </Page>
  );
}

/** The lines of a text that will be others. */
export function Lines({ before, after }: { before: string; after?: string }) {
  if (after === undefined || before === after) return null;
  const [old, now] = [before.split("\n"), after.split("\n")];
  // What both begin and end with is the same; between, line by line.
  const length: number[][] = Array.from({ length: old.length + 1 }, () =>
    new Array<number>(now.length + 1).fill(0),
  );
  const at = (i: number, j: number) => length[i]?.[j] ?? 0;
  for (let i = old.length - 1; i >= 0; i--) {
    for (let j = now.length - 1; j >= 0; j--) {
      const row = length[i] as number[];
      row[j] = old[i] === now[j] ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
    }
  }
  const lines: [sign: "−" | "+", text: string, key: string][] = [];
  let [i, j] = [0, 0];
  while (i < old.length || j < now.length) {
    if (i < old.length && j < now.length && old[i] === now[j]) {
      i++;
      j++;
    } else if (j >= now.length || (i < old.length && at(i + 1, j) >= at(i, j + 1))) {
      lines.push(["−", old[i] ?? "", `-${i++}`]);
    } else {
      lines.push(["+", now[j] ?? "", `+${j++}`]);
    }
  }
  return (
    <section class="changed-lines">
      <h2>{t("site.toml'da değişecekler", "Changes in site.toml")}</h2>
      <ul class="mono">
        {lines
          .filter(([, text]) => text.trim())
          .map(([sign, text, key]) => (
            <li key={key} class={sign === "+" ? "is-new" : "is-old"}>
              <span>{sign}</span> {text}
            </li>
          ))}
      </ul>
    </section>
  );
}

function PackageList() {
  const [found, setFound] = useState<Packages>();
  const [latest, setLatest] = useState<Record<string, string>>();
  const [busy, setBusy] = useState("");
  const [wrong, setWrong] = useState("");
  const [name, setName] = useState("");
  const [isDev, setDev] = useState(false);
  useEffect(() => {
    packages().then(setFound, (error: unknown) => setWrong(explain(error)));
  }, []);
  /** Runs one after another: each may take a while. */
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
  const newer = (it: Package) =>
    latest?.[it.name] && latest[it.name] !== it.version ? latest[it.name] : undefined;
  const list = found?.packages ?? [];
  const old = list.filter(newer);
  const canChange = found?.manager === null && runsPrograms;
  const update = (all: Package[]) =>
    run("update", async () => {
      for (const dev of [false, true]) {
        const add = all.filter((it) => it.dev === dev).map((it) => `${it.name}@^${newer(it)}`);
        if (add.length) setFound(await changePackages({ add, dev }));
      }
      say(t("Paketler güncellendi.", "The packages were updated."));
    });
  return (
    <div class="narrow">
      <p class="soft">
        {t(
          "Sitenin betiklerinin kullandığı npm paketleri. Node.js kurulu olmasa da çalışır.",
          "The npm packages the site's scripts use. It works without Node.js.",
        )}
      </p>
      {!runsPrograms && <NotHere />}
      {found?.manager && runsPrograms && (
        <p class="hint">
          {t(
            `Paketleri ${found.manager} yönetiyor; eklemek ve kaldırmak için onu kullanın.`,
            `The packages are managed by ${found.manager}; add and remove them with it.`,
          )}
        </p>
      )}
      {wrong && (
        <p class="hint bad" role="alert">
          {wrong}
        </p>
      )}
      {list.length > 0 && (
        <ul class="rows-of">
          {list.map((it) => {
            const to = newer(it);
            return (
              <li key={it.name}>
                <b class="mono">{it.name}</b>
                <span class="mono faint">
                  {it.version ?? t("kurulu değil", "not installed")}
                  {it.dev && ` · ${t("geliştirme", "development")}`}
                </span>
                <span class="end">
                  {to && canChange && (
                    <button
                      type="button"
                      class="act"
                      disabled={busy !== ""}
                      onClick={() => void update([it])}
                    >
                      {t(`${to} sürümüne geç`, `Update to ${to}`)}
                    </button>
                  )}
                  {latest && !to && <span class="soft">{t("güncel", "up to date")}</span>}
                  {canChange && (
                    <button
                      type="button"
                      class="act"
                      disabled={busy !== ""}
                      onClick={() =>
                        void run("remove", async () => {
                          setFound(await changePackages({ remove: [it.name] }));
                          say(t(`${it.name} kaldırıldı.`, `${it.name} was removed.`));
                        })
                      }
                    >
                      {t("Kaldır", "Remove")}
                      <span class="sr"> {it.name}</span>
                    </button>
                  )}
                </span>
              </li>
            );
          })}
        </ul>
      )}
      {found && !list.length && (
        <p>{t("Sitenin npm paketi yok.", "The site has no npm packages.")}</p>
      )}
      <div class="row wraps">
        {list.length > 0 && (
          <button
            type="button"
            class="btn"
            disabled={busy !== ""}
            onClick={() => void run("look", async () => setLatest(await latestPackages()))}
          >
            {busy === "look" ? t("Bakılıyor", "Looking") : t("Güncelleme ara", "Look for updates")}
          </button>
        )}
        {old.length > 1 && canChange && (
          <button type="button" class="btn" disabled={busy !== ""} onClick={() => void update(old)}>
            {t("Hepsini güncelle", "Update all")}
          </button>
        )}
      </div>
      {canChange && (
        <form
          class="row wraps"
          onSubmit={(event) => {
            event.preventDefault();
            const wanted = name.trim();
            if (!wanted) return;
            void run("add", async () => {
              setFound(await changePackages({ add: wanted.split(/\s+/), dev: isDev }));
              setName("");
              say(t(`${wanted} eklendi.`, `${wanted} was added.`));
            });
          }}
        >
          <input
            class="input mono"
            value={name}
            autocomplete="off"
            spellcheck={false}
            aria-label={t("Eklenecek paket", "Package to add")}
            placeholder={t("paket adı", "package name")}
            onInput={(event) => setName(event.currentTarget.value)}
          />
          <label class="row">
            <input
              type="checkbox"
              checked={isDev}
              onChange={(event) => setDev(event.currentTarget.checked)}
            />
            {t("yalnızca geliştirme için", "only for development")}
          </label>
          <button class="btn first" disabled={!name.trim() || busy !== ""}>
            {busy === "add" ? t("Kuruluyor", "Installing") : t("Ekle", "Add")}
          </button>
        </form>
      )}
    </div>
  );
}

/** Said where a panel on a server only shows. */
const NotHere = () => (
  <p class="hint">
    {t(
      "Sunucudaki panel bunları gösterir ama değiştirmez ve çalıştırmaz: oturumunuzu ele geçiren biri sunucuda program çalıştıramasın diye. Bilgisayarınızda değiştirip yayımlayın.",
      "The panel on a server shows these, but does not change or run them, so that nobody who gets into your session can run a program there. Change them on your computer and publish that.",
    )}
  </p>
);

/** What the log says of a line, and whether that is a warning. */
function said(what: string): [text: string, isBad?: boolean] {
  switch (what) {
    case "entered":
      return [t("Giriş yapıldı", "Came in")];
    case "refused":
      return [t("Yanlış parola ya da kod", "Wrong password or code"), true];
    case "left":
      return [t("Çıkış yapıldı", "Left")];
    case "ended":
      return [t("Oturum kapatıldı", "Session ended")];
    case "wrote":
      return [t("Yazıldı", "Written")];
    case "deleted":
      return [t("Silindi", "Deleted")];
    case "published":
      return [t("Yayımlandı", "Published")];
    case "pulled":
      return [t("Depodan alındı", "Taken from the repository")];
    default:
      return [what];
  }
}

function SessionList() {
  const [found, setFound] = useState<Sessions>();
  const [wrong, setWrong] = useState("");
  const load = () =>
    sessions().then(setFound, (error: unknown) => setWrong(explain(error)));
  useEffect(() => void load(), []);
  /** Ends a session; without the one that asks, there is only the login. */
  const end = async (f: () => Promise<unknown>, isHere: boolean) => {
    try {
      await f();
      if (isHere) return location.assign("/login");
      say(t("Oturum kapatıldı.", "The session was ended."));
      await load();
    } catch (error) {
      setWrong(explain(error));
    }
  };
  const unknown = t("bilinmeyen tarayıcı", "unknown browser");
  return (
    <div class="narrow">
      <p class="soft">
        {t(
          "Panele girilmiş tarayıcılar. Üç gün kullanılmayan oturum kapanır; her oturum en çok 14 gün sürer.",
          "The browsers that are in the panel. A session ends after three days without use, and after 14 days at the latest.",
        )}
      </p>
      {wrong && (
        <p class="hint bad" role="alert">
          {wrong}
        </p>
      )}
      <ul class="rows-of">
        {found?.sessions.map((it) => (
          <li key={it.id}>
            <b>{it.browser || unknown}</b>
            <span class="soft">
              {it.here
                ? t("bu tarayıcı", "this browser")
                : t(`son kullanım ${ago(it.used * 1000)}`, `last used ${ago(it.used * 1000)}`)}
            </span>
            <span class="end">
              <button
                type="button"
                class="act"
                onClick={() => void end(it.here ? leave : () => endSessions(it.id), it.here)}
              >
                {it.here ? t("Çık", "Leave") : t("Kapat", "End")}
                {!it.here && <span class="sr"> {it.browser || unknown}</span>}
              </button>
            </span>
          </li>
        ))}
      </ul>
      <p class="row wraps">
        <button type="button" class="btn" onClick={() => void end(() => endSessions(), true)}>
          {t("Her yerden çık", "Leave everywhere")}
        </button>
      </p>
      <section class="of-list">
        <h2>{t("Son olanlar", "What happened")}</h2>
        <p class="hint">
          {t(
            "Tanımadığınız bir giriş görürseniz her yerden çıkın ve sunucuda `typeset admin password` ile parolayı değiştirin.",
            "If you see somebody come in who was not you, leave everywhere and change the password with `typeset admin password` on the server.",
          ).replaceAll("`", "")}
        </p>
        <ul class="rows-of">
          {found?.log.map((line, i) => {
            const [text, isBad] = said(line.what);
            return (
              <li key={i}>
                <span class={isBad ? "is-red" : undefined}>{text}</span>
                <span class="mono faint">{line.about}</span>
                <span class="end soft">{ago(line.at * 1000)}</span>
              </li>
            );
          })}
        </ul>
      </section>
    </div>
  );
}

function HookList({ facts: { seen }, opened }: { facts: Facts; opened: Opened }) {
  const [isBusy, setBusy] = useState(false);
  const written = isObject(opened.value?.hooks) ? opened.value.hooks : {};
  const wordsOf = (it: unknown) => (Array.isArray(it) ? it.join(" ") : String(it));
  const stages = (["pre_build", "post_build"] as const).map((stage) => {
    const all = Array.isArray(written[stage]) ? written[stage] : [];
    return [stage, all.map(wordsOf)] as const;
  });
  const isNone = stages.every(([, all]) => !all.length);
  const last = (runs: HookRun[] | undefined, stage: string, hook: string) =>
    runs?.find((run) => run.stage === stage && run.hook === hook);
  return (
    <div class="narrow">
      <p class="soft">
        {t(
          "Kanca, site derlenirken çalışan kendi programınızdır: veri çeken ya da derlenen siteyi denetleyen bir betik gibi. ",
          "A hook is a program of your own that runs with the build, such as a script that fetches data or checks the built site. ",
        )}
        {runsPrograms && (
          <a class="act" href="/settings">
            {t("Formdan ekleyin", "Add them in the form")}
          </a>
        )}
      </p>
      {!runsPrograms && <NotHere />}
      {isNone && <p>{t("Sitenin kancası yok.", "The site has no hooks.")}</p>}
      {stages.map(
        ([stage, all]) =>
          all.length > 0 && (
            <section key={stage} class="of-list">
              <h2>
                {stage === "pre_build"
                  ? t("Derlemeden önce", "Before the build")
                  : t("Derlemeden sonra", "After the build")}
              </h2>
              <ul class="rows-of">
                {all.map((hook) => {
                  const run =
                    last(seen.checked?.hooks, stage, hook) ?? last(seen.hooks, stage, hook);
                  return (
                    <li key={hook}>
                      <b class="mono">{hook}</b>
                      <span class={run && !run.succeeded ? "is-red" : "soft"}>
                        {!run
                          ? t("henüz çalışmadı", "has not run yet")
                          : run.succeeded
                            ? t(`çalıştı, ${digits(run.ms)} ms`, `ran, ${digits(run.ms)} ms`)
                            : t("hatayla bitti", "failed")}
                      </span>
                    </li>
                  );
                })}
              </ul>
            </section>
          ),
      )}
      {!isNone && runsPrograms && (
        <>
          <p class="row wraps">
            <button
              type="button"
              class="btn first"
              disabled={isBusy}
              onClick={async () => {
                setBusy(true);
                if (await inspect()) say(t("Kancalar çalıştı.", "The hooks have run."));
                setBusy(false);
              }}
            >
              {isBusy ? t("Çalışıyor", "Running") : t("Şimdi çalıştır", "Run them now")}
            </button>
            {seen.checked && <span class="soft">{ago(seen.checked.at)}</span>}
          </p>
          <p class="hint">
            {t(
              "Site yayımlanacağı gibi derlenir ama hiçbir yere yüklenmez. Hatalar Panoda görünür.",
              "The site is built as it is published, but not put anywhere. Errors are on the overview.",
            )}
          </p>
        </>
      )}
    </div>
  );
}
