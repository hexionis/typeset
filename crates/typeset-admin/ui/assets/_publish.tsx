// What is sent to the site and how it went, what was sent before, and the
// site as it is built.

import type { ComponentChildren } from "preact";
import { useEffect, useMemo, useState } from "preact/hooks";

import {
  build,
  type Change,
  type Diagnostic,
  type Difference,
  difference,
  doctor,
  type Git,
  history,
  keepServer,
  preview,
  publication as lastPublication,
  type Publication,
  publish,
  pull,
  releaseFiles,
  type Report,
  report as lastReport,
  type Server,
  server as knownServer,
  toVersion,
  undoFiles,
  type Version,
} from "./_api";
import { Corrections } from "./_corrections";
import { inWords } from "./_errors";
import { Dialog, Said } from "./_parts";
import { editing, type Facts, titleOf, useFacts } from "./_site";
import { done, explain, inspect, onServer, refresh, runsPrograms, say, set, t, useStore } from "./_store";
import { ago, clock, digits, inClock, many, size, upper, word } from "./_text";

const HISTORY = "/publish/history/";

export function Publish() {
  const at = useStore((state) => state.at);
  const facts = useFacts();
  const git = useStore((state) => state.git);
  const gitError = useStore((state) => state.gitError);
  const nav = (
    <nav class="order tabs" aria-label={t("Yayımla", "Publish")}>
      {(
        [
          ["/publish", t("Yayımlama", "Publishing")],
          ["/publish/build", t("Derleme ve denetim", "Build and checks")],
        ] as const
      ).map(([href, name]) => (
        <a key={href} href={href} aria-current={at === href ? "page" : undefined}>
          {name}
        </a>
      ))}
    </nav>
  );
  if (!facts || git === undefined) return <Page nav={nav} title={t("Yayımla", "Publish")} />;
  if (at === "/publish/build") return <Built {...{ facts, nav }} />;
  if (!git) {
    return (
      <Page nav={nav} title={t("Yayımla", "Publish")}>
        <p class="none">
          {gitError ??
            t(
              "Bu site bir git deposunda değil. Panel siteyi git ile yayımlar; depo kurulunca burası açılır.",
              "This site is in no git repository. The panel publishes with git; this opens once there is one.",
            )}
        </p>
      </Page>
    );
  }
  if (at.startsWith(HISTORY)) {
    return <History key={at} path={decodeURI(at.slice(HISTORY.length))} facts={facts} />;
  }
  return <Press {...{ facts, git, nav }} />;
}

const Page = ({
  title,
  nav,
  children,
}: {
  title: string;
  nav?: ComponentChildren;
  children?: ComponentChildren;
}) => (
  <div class="pad content lists">
    <header class="head">
      <h1>{title}</h1>
      {nav}
    </header>
    {children}
  </div>
);

const seconds = (ms: number) =>
  ms < 1000
    ? `${digits(ms)} ms`
    : `${digits(Math.round(ms / 100) / 10)} ${t("sn", "s")}`;

// ---- What waits. ----

/** What was chosen by hand, by path; the rest is as `isUsual` says. Kept while
    other screens are open. */
let picked: Record<string, boolean> = {};

/** After going back, what was published later waits again: not by itself. The
    note tells, so it holds after the panel was opened again. */
const isBackTo = ({ releases }: Git) => /^(Geri dönüş|Back to): /.test(releases[0]?.note ?? "");

interface Waiting {
  change: Change;
  title: string;
  isPage: boolean;
  isDraft: boolean;
  isBad: boolean;
  /** Its name says that it holds secrets. */
  isSecret: boolean;
}

function waitingOf(git: Git, { seen }: Facts): Waiting[] {
  return git.changes.map((change) => {
    const page = seen.pages.find((it) => it.path === change.path);
    return {
      change,
      title: page && titleOf(page) !== page.path ? titleOf(page) : nameOf(change.path),
      isPage: change.path.startsWith("content/") && change.path.endsWith(".typ"),
      isDraft: page?.draft ?? false,
      isBad: page?.failed ?? false,
      isSecret: /(^|\/)\.env|\.(pem|key)$/i.test(change.path),
    };
  });
}

function nameOf(path: string): string {
  if (path === "site.toml") return t("Ayarlar", "Settings");
  return path.split("/").at(-1) ?? path;
}


/** A first line for the note, from what is chosen. */
function suggest(chosen: Waiting[]): string {
  const pages = chosen.filter((it) => it.isPage && !it.change.committed);
  const of = (kind: Change["kind"]) => pages.filter((it) => it.change.kind === kind);
  const [added, gone] = [of("added"), of("deleted")];
  const edited = pages.filter((it) => !added.includes(it) && !gone.includes(it));
  const said: string[] = [];
  if (added[0]) {
    said.push(
      added.length === 1
        ? t(`${added[0].title} yazısı`, added[0].title)
        : t(`${word(added.length)} yeni yazı`, `${word(added.length)} new pages`),
    );
  }
  if (edited[0]) {
    said.push(
      edited.length === 1
        ? t(`${edited[0].title} yazısında düzeltme`, `corrections in ${edited[0].title}`)
        : t(`${word(edited.length)} yazıda düzeltme`, `corrections in ${word(edited.length)} pages`),
    );
  }
  if (gone.length) {
    said.push(
      t(
        `${word(gone.length)} yazı kalktı`,
        `${word(gone.length)} ${gone.length === 1 ? "page" : "pages"} removed`,
      ),
    );
  }
  const others = chosen
    .filter((it) => !it.isPage && !it.change.committed)
    .map(({ change: { path } }) =>
      path === "site.toml"
        ? t("ayarlar", "settings")
        : path.startsWith("data/")
          ? t("veriler", "data")
          : /^(static|content)\//.test(path)
            ? t("dosyalar", "files")
            : /^(themes|templates|assets)\//.test(path)
              ? t("görünüm", "appearance")
              : nameOf(path),
    );
  said.push(...new Set(others));
  return upper(said.slice(0, 5).join(", "));
}

function Press({ facts, git, nav }: { facts: Facts; git: Git; nav: ComponentChildren }) {
  const last = useStore((state) => state.publication);
  const [, redraw] = useState(0);
  const [open, setOpen] = useState<string>();
  const [written, setWritten] = useState<string>();
  const [server, setServer] = useState<Server>();
  const [isSetting, setSetting] = useState(false);
  const [isPulling, setPulling] = useState(false);
  useEffect(() => {
    lastPublication().then((publication) => set({ publication }), () => {});
    knownServer().then(setServer, () => {});
  }, []);

  const all = useMemo(() => waitingOf(git, facts), [git, facts]);
  const [free, drafts] = [all.filter((it) => !it.isDraft), all.filter((it) => it.isDraft)];
  const isBack = isBackTo(git);
  const isChosen = (it: Waiting) =>
    it.change.committed || (picked[it.change.path] ?? (!isBack && !it.isDraft && !it.isBad && !it.isSecret));
  const chosen = all.filter(isChosen);
  const isRunning = last?.running ?? false;
  const went = last?.at && !last.running && !last.failed && !chosen.length ? last : undefined;
  const failed = last?.running ? null : last?.failed;
  const suggestion = suggest(chosen);
  const note = written ?? suggestion;
  const needsNote = chosen.some((it) => !it.change.committed);
  // Commits without a change of their own can still wait to be sent.
  const isUntold = last?.failed?.code === "told" && server?.host != null;
  const canSend = isUntold || git.ahead > 0 || (!git.upstream && git.remotes.length > 0);

  const pick = (paths: string[], to: boolean) => {
    picked = { ...picked, ...Object.fromEntries(paths.map((path) => [path, to])) };
    redraw((n) => n + 1);
  };
  const start = async (order: Parameters<typeof publish>[0]) => {
    try {
      set({ publication: await publish(order) });
      return true;
    } catch (error) {
      say(explain(error));
      await refresh();
      return false;
    }
  };
  const send = async () => {
    const files = chosen.map((it) => it.change.path);
    if (await start({ files, note: note.trim() || suggestion })) {
      setWritten(undefined);
    }
  };
  const take = async () => {
    setPulling(true);
    try {
      await pull();
      await refresh();
      set({ publication: undefined });
      say(
        t(
          "Oradaki değişiklikler alındı. Şimdi yayımlayabilirsiniz.",
          "The changes from there are here. You can publish now.",
        ),
      );
    } catch (error) {
      say(explain(error));
    }
    setPulling(false);
  };

  const title = went
    ? went.files
      ? t(
          `${upper(word(went.files))} değişiklik yayında`,
          `${upper(word(went.files))} ${went.files === 1 ? "change is" : "changes are"} published`,
        )
      : t("Yayımlandı", "Published")
    : free.length
      ? t("Yayımlanmayı bekleyenler", "Waiting to be published")
      : t("Bekleyen değişiklik yok", "Nothing is waiting");
  const row = (it: Waiting) => (
    <Row
      key={it.change.path}
      it={it}
      isOn={isChosen(it)}
      isOpen={open === it.change.path}
      isBusy={isRunning}
      pick={(to) => pick([it.change.path], to)}
      toggle={() => setOpen(open === it.change.path ? undefined : it.change.path)}
    />
  );
  const free_ = free.filter((it) => !it.change.committed);
  const isAll = free_.every(isChosen);
  return (
    <div class="press">
      <div class="sheets content lists">
        <header class="head">
          <h1>{title}</h1>
          {nav}
        </header>
        {went ? (
          <div class="row wraps between">
            <p class="soft">
              {t(`${inClock(went.at)} gönderildi.`, `Sent at ${clock(went.at)}.`)}
            </p>
            <div class="stamp" aria-hidden="true">
              {t("YAYIMLANDI", "PUBLISHED")}
              <small>
                {new Date(went.at).toLocaleDateString(t("tr-TR", "en-GB"))} {clock(went.at)}
              </small>
            </div>
          </div>
        ) : (
          <p class="soft">
            {!free.length
              ? canSend && !isUntold
                ? t("Gönderilmeyi bekleyen commit'ler var.", "There are commits that were not sent.")
                : t(
                    "Sitedeki her şey bu bilgisayardakiyle aynı.",
                    "The site is the same as on this computer.",
                  )
              : isBack
                ? t(
                    "Eski yayıma döndünüz. Sonraki değişiklikler bu bilgisayarda duruyor; yayımlamak istediklerinizi seçin.",
                    "You went back to an earlier release. The later changes are still on this computer; choose those to publish.",
                  )
                : t(
                    "Kırmızıyla çizilenler siteden kalkar, mavi olanlar eklenir.",
                    "What is struck in red leaves the site; what is blue is added.",
                  )}
          </p>
        )}
        {free_.length > 1 && (
          <label class="row all">
            <input
              type="checkbox"
              checked={isAll}
              disabled={isRunning}
              ref={(el) => {
                if (el) el.indeterminate = !isAll && free_.some(isChosen);
              }}
              onChange={() => pick(free_.map((it) => it.change.path), !isAll)}
            />
            {isAll
              ? t("Hepsi", "All")
              : t(
                  `${digits(free_.filter(isChosen).length)} / ${digits(free_.length)} seçili`,
                  `${digits(free_.filter(isChosen).length)} of ${digits(free_.length)} chosen`,
                )}
          </label>
        )}
        <div>{free.map(row)}</div>
        {drafts.length > 0 && (
          <section class="of-list">
            <h2>{t("Taslaklar", "Drafts")}</h2>
            <p class="soft">
              {t(
                "Seçseniz de sitede görünmezler; yalnızca yedekleri depoya gider.",
                "Even if you choose them they are not on the site; only a copy goes to the repository.",
              )}
            </p>
            {drafts.map(row)}
          </section>
        )}
        <Past
          git={git}
          isBusy={isRunning}
          back={async (id, note) => {
            if (await start({ back_to: id, note })) picked = {};
          }}
        />
      </div>
      <aside class="route" aria-label={t("Yayımlama", "Publishing")}>
        <Steps {...{ git, server, went, last }} change={() => setSetting(true)}>
          {!went && !isRunning && needsNote && (
            <textarea
              class="input"
              rows={2}
              aria-label={t("Yayım notu", "Release note")}
              value={note}
              onInput={(event) => setWritten(event.currentTarget.value)}
            />
          )}
        </Steps>
        {failed && (
          <Wrong
            failed={failed}
            step={last?.ms.length ?? 0}
            pull={failed.code === "behind" ? () => void take() : undefined}
            isPulling={isPulling}
          />
        )}
        {went ? (
          <p class="soft">
            {t(
              `Toplam ${seconds(went.ms.reduce((a, b) => a + b, 0))}. Geri almak isterseniz önceki bir yayıma dönebilirsiniz.`,
              `${seconds(went.ms.reduce((a, b) => a + b, 0))} in all. If you change your mind, go back to an earlier release.`,
            )}
          </p>
        ) : (
          <button
            type="button"
            class="btn first"
            disabled={isRunning || isPulling || (!chosen.length && !canSend)}
            onClick={() => void send()}
          >
            {isRunning
              ? t("Yayımlanıyor", "Publishing")
              : chosen.length
                ? t(
                    `${upper(word(chosen.length))} değişikliği yayımla`,
                    `Publish ${word(chosen.length)} ${chosen.length === 1 ? "change" : "changes"}`,
                  )
                : isUntold
                  ? t("Sunucuya yeniden haber ver", "Tell the server again")
                  : canSend
                  ? t("Bekleyen commit'leri gönder", "Send the commits that wait")
                  : free.length
                    ? t("Hiçbiri seçili değil", "None is chosen")
                    : t("Yayımlanacak bir şey yok", "Nothing to publish")}
          </button>
        )}
      </aside>
      {isSetting && server && (
        <ServerDialog {...{ server, setServer }} close={() => setSetting(false)} />
      )}
    </div>
  );
}

function Steps({
  git,
  server,
  went,
  last,
  change,
  children,
}: {
  git: Git;
  server?: Server;
  went?: Publication;
  last?: Publication;
  change: () => void;
  children: ComponentChildren;
}) {
  // What the last one did is told while it runs, and until the next begins.
  const told = last && (last.running || went || last.failed) ? last : undefined;
  const at = told?.running ? told.ms.length : -1;
  const to = git.upstream ?? (git.remotes.length === 1 ? git.remotes[0] : undefined);
  const steps: [name: string, before: ComponentChildren, after: string | undefined][] = [
    [
      t("Denetim", "Check"),
      t(
        "Site yalnızca seçtiklerinizle bir kez derlenir. Hata çıkarsa burada durur, hiçbir şey değişmez.",
        "The site is built once with only what you chose. An error stops it here, and nothing changes.",
      ),
      told && t(`${digits(told.pages)} sayfa, hata yok`, `${many(told.pages, "", "page", "pages")}, no errors`),
    ],
    [
      t("Not", "Note"),
      t("Ne değişti? Geçmişte bu not görünür.", "What changed? The history shows this note."),
      told && (told.note ? `“${told.note}”` : t("yeni bir şey yok", "nothing new")),
    ],
    [
      t("Gönderme", "Sending"),
      to
        ? t(`${to} deposuna.`, `To ${to}.`)
        : t(
            "Bu depo hiçbir yere bağlı değil; değişiklikler yalnızca bu bilgisayara kaydedilir.",
            "This repository is connected to nothing; changes are only recorded on this computer.",
          ),
      told && (told.sent ?? t("bağlı depo yok", "no repository to send to")),
    ],
    [
      t("Sunucu", "Server"),
      <>
        {server?.host
          ? t(`${server.host} yeni sürümü alması için uyarılır.`, `${server.host} is told to take the new version.`)
          : t(
              "Sunucunuz depoyu kendisi izliyorsa bir şey gerekmez.",
              "Nothing is needed if your server follows the repository by itself.",
            )}{" "}
        {server && !server.fixed && runsPrograms && (
          <button type="button" class="act" onClick={change}>
            {server.host ? t("Değiştir", "Change") : t("Sunucuya haber ver", "Tell a server")}
          </button>
        )}
      </>,
      told && (told.told ? t("haber verildi", "it was told") : undefined),
    ],
  ];
  return (
    <ol class="steps">
      {steps.map(([name, before, after], i) => {
        const ended = told !== undefined && i < told.ms.length;
        const isBad = told?.failed && i === told.ms.length;
        return (
          <li key={i} class={ended ? "done" : at === i ? "doing" : isBad ? "bad" : ""}>
            <b>{name}</b>
            <span class="mono faint">
              {ended ? seconds(told.ms[i] ?? 0) : at === i ? t("sürüyor", "running") : ""}
            </span>
            {ended && after ? <p class="mono">{after}</p> : <p>{before}</p>}
            {i === 1 && children}
          </li>
        );
      })}
    </ol>
  );
}

function Wrong({
  failed,
  step,
  pull,
  isPulling,
}: {
  failed: NonNullable<Publication["failed"]>;
  step: number;
  pull?: () => void;
  isPulling: boolean;
}) {
  const isNobody = /tell me who you are|empty ident/i.test(failed.message);
  const [what, more] = {
    behind: [
      t(
        "Depoda bu bilgisayarda olmayan değişiklikler var. Üzerlerine yazılmaz; önce onları alın.",
        "The repository has changes that are not on this computer. They are not written over; take them first.",
      ),
      "",
    ],
    offline: [
      step < 2
        ? t("Depoya ulaşılamadı. Hiçbir şey değişmedi.", "The repository was not reached. Nothing changed.")
        : t(
            "Değişiklikler kaydedildi ama gönderilemedi. Yeniden deneyebilirsiniz.",
            "The changes are recorded but were not sent. You can try again.",
          ),
      failed.message,
    ],
    errors: [
      t("Sitede hata var. Hiçbir şey yayımlanmadı.", "The site has errors. Nothing was published."),
      "",
    ],
    git: [
      isNobody
        ? t(
            "Git adınızı bilmiyor. Terminalde bir kez şunları yazın: git config --global user.name \"Adınız\" ve git config --global user.email \"adresiniz\"",
            'Git does not know your name. Write these once in a terminal: git config --global user.name "Your name" and git config --global user.email "your address"',
          )
        : t("Git yapamadı.", "Git could not do it."),
      isNobody ? "" : failed.message,
    ],
    told: [
      t(
        "Site gönderildi ama sunucuya haber verilemedi.",
        "The site was sent, but the server could not be told.",
      ),
      failed.message,
    ],
  }[failed.code];
  return (
    <div class="went-wrong" role="alert">
      <p>
        <b>{what}</b>
      </p>
      {more && (
        <p class="mono soft" lang="en">
          {more}
        </p>
      )}
      {failed.errors.length > 0 && (
        <ul>
          {failed.errors.slice(0, 8).map((error, i) => (
            <Fault key={i} error={error} />
          ))}
          {failed.errors.length > 8 && (
            <li class="soft">
              {t(
                `ve ${digits(failed.errors.length - 8)} hata daha`,
                `and ${digits(failed.errors.length - 8)} more`,
              )}
            </li>
          )}
        </ul>
      )}
      {pull && (
        <button type="button" class="btn" disabled={isPulling} onClick={pull}>
          {isPulling ? t("Alınıyor", "Taking them") : t("Oradakileri al", "Take what is there")}
        </button>
      )}
    </div>
  );
}

function Fault({ error }: { error: Diagnostic }) {
  const { location, message } = error;
  const words = inWords(message);
  const line = location?.line;
  const isPage = location?.file.startsWith("content/") && location.file.endsWith(".typ");
  const where = location && `${location.file}${line ? `:${line}` : ""}`;
  return (
    <li>
      {isPage ? (
        <a class="act mono" href={`${editing(location?.file ?? "")}${line ? `#${line}` : ""}`}>
          {where}
        </a>
      ) : (
        where && <span class="mono">{where}</span>
      )}{" "}
      <span lang={words ? undefined : "en"}>
        <Said text={words ?? message} />
      </span>
    </li>
  );
}

function Row({
  it: { change, title, isPage, isBad, isSecret },
  isOn,
  isOpen,
  isBusy,
  pick,
  toggle,
}: {
  it: Waiting;
  isOn: boolean;
  isOpen: boolean;
  isBusy: boolean;
  pick: (to: boolean) => void;
  toggle: () => void;
}) {
  const { path, from, kind, committed } = change;
  const what = {
    added: t("yeni", "new"),
    modified: t("değişti", "changed"),
    deleted: t("kalkıyor", "leaves"),
    renamed: t("taşındı", "moved"),
  }[kind];
  const back = async () => {
    try {
      const files = await toVersion(path, null, null);
      done(t(`${title}: yayındaki hâline döndü.`, `${title} is as it is published.`), () =>
        undoFiles(files),
      );
    } catch (error) {
      say(explain(error));
    }
  };
  return (
    <div class={`file ${isOn ? "" : "off"}`}>
      <div class="file-head">
        <input
          type="checkbox"
          checked={isOn}
          disabled={isBusy || committed}
          aria-label={t(`${title} yayımlansın`, `Publish ${title}`)}
          title={
            committed
              ? t("Commit'i atılmış; birlikte gider.", "It is in a commit already and goes along.")
              : undefined
          }
          onChange={(event) => pick(event.currentTarget.checked)}
        />
        <button type="button" class="name" aria-expanded={isOpen} onClick={toggle}>
          <b>{title}</b>
          <span class="mono faint">{path}</span>
        </button>
        <span class={isBad ? "is-red" : "is-blue"}>{isBad ? t("hatalı", "has an error") : what}</span>
      </div>
      {isSecret && (
        <p class="hint inside-file">
          {t(
            "Adına bakılırsa gizli bilgi taşıyor; yayımlanınca depoyu gören herkes okur.",
            "Its name says that it holds secrets; once published, all who see the repository can read it.",
          )}
        </p>
      )}
      {isOpen && (
        <div class="inside-file">
          {from && (
            <p class="mono">
              <span class="del">{from}</span> → <span class="ins">{path}</span>
            </p>
          )}
          <Differences path={path} from={from} of={null} />
          <p class="row wraps">
            {isPage && kind !== "deleted" && (
              <a class="act" href={editing(path)}>
                {t("Yazıyı aç", "Open the page")}
              </a>
            )}
            {kind !== "added" && (
              <a class="act" href={HISTORY + encodeURI(path)}>
                {t("Geçmişi", "Its history")}
              </a>
            )}
            {(kind === "modified" || kind === "deleted") && (
              <button type="button" class="act" disabled={isBusy} onClick={() => void back()}>
                {t("Yayındaki hâline döndür", "Make it as it is published")}
              </button>
            )}
          </p>
        </div>
      )}
    </div>
  );
}

function Differences({
  path,
  from,
  of,
}: {
  path: string;
  from: string | null;
  of: string | null;
}) {
  const seen = useStore((state) => state.seen);
  const [found, setFound] = useState<Difference>();
  const [wrong, setWrong] = useState("");
  useEffect(() => {
    let isLast = true;
    difference(path, from, of).then(
      (it) => isLast && setFound(it),
      (error: unknown) => isLast && setWrong(explain(error)),
    );
    return () => {
      isLast = false;
    };
  }, [path, from, of, seen]);
  if (wrong) return <p class="hint bad">{wrong}</p>;
  if (!found) return null;
  if (found.binary) {
    return (
      <p class="soft">
        {t("Metin dosyası değil; farkı gösterilemez.", "It is no text, so there is no difference to show.")}
      </p>
    );
  }
  if (!found.hunks.length) return <p class="soft">{t("Metni aynı.", "The text is the same.")}</p>;
  return (
    <div class="words">
      {found.hunks.map((hunk, i) => (
        <div key={i} class="hunk">
          {hunk.map(({ line, pieces }, j) => (
            <p key={j}>
              <i>{line}</i>
              <span>
                {pieces.map(([kind, text], k) =>
                  kind === " " || !text.trim() ? (
                    text
                  ) : (
                    <span key={k} class={kind === "-" ? "del" : "ins"}>
                      {text}
                    </span>
                  ),
                )}
              </span>
            </p>
          ))}
        </div>
      ))}
      {found.cut && <p class="soft">{t("Fark burada bitmiyor.", "There is more.")}</p>}
    </div>
  );
}

// ---- What was. ----

function Past({
  git: { releases, upstream },
  isBusy,
  back,
}: {
  git: Git;
  isBusy: boolean;
  back: (id: string, note: string) => Promise<void>;
}) {
  const [open, setOpen] = useState("");
  const [files, setFiles] = useState<string[]>();
  const [asking, setAsking] = useState<Git["releases"][number]>();
  if (!releases.length) return null;
  const toggle = (id: string) => {
    setFiles(undefined);
    setOpen(open === id ? "" : id);
    if (open !== id) releaseFiles(id).then(setFiles, (error: unknown) => say(explain(error)));
  };
  const later = asking ? releases.indexOf(asking) : 0;
  return (
    <section class="past of-list">
      <h2>{upstream ? t("Önceki yayımlar", "Earlier releases") : t("Önceki commit'ler", "Earlier commits")}</h2>
      <ul class="rows-of">
        {releases.map((release, i) => (
          <li key={release.id}>
            <button
              type="button"
              class="name"
              aria-expanded={open === release.id}
              onClick={() => toggle(release.id)}
            >
              <b>{release.note}</b>
              <span class="mono faint">
                {ago(release.at)}, {many(release.files, "dosya", "file", "files")}
              </span>
            </button>
            <span class="end">
              {i ? (
                <button type="button" class="act" disabled={isBusy} onClick={() => setAsking(release)}>
                  {t("Bu yayıma dön", "Go back to this one")}
                  <span class="sr">: {release.note}</span>
                </button>
              ) : (
                <span class="soft">{t("yayındaki", "published now")}</span>
              )}
            </span>
            {open === release.id && files && (
              <ul class="mono files-of">
                {files.map((path) => (
                  <li key={path}>
                    <a class="act" href={HISTORY + encodeURI(path)}>
                      {path}
                    </a>
                  </li>
                ))}
              </ul>
            )}
          </li>
        ))}
      </ul>
      {asking && (
        <Dialog kind="ask" label={t("Bu yayıma dön", "Go back")} close={() => setAsking(undefined)}>
          <h2>{t(`“${asking.note}” yayımına dönülsün mü?`, `Go back to “${asking.note}”?`)}</h2>
          <p>
            {t(
              `Ondan sonraki ${word(later)} yayım siteden kalkar ama kaybolmaz: dönüş de yeni bir yayım olarak yazılır. Bu bilgisayardaki yazılarınıza dokunulmaz.`,
              `The ${word(later)} later ${later === 1 ? "release leaves" : "releases leave"} the site but nothing is lost: going back is a new release too. Your pages on this computer stay as they are.`,
            )}
          </p>
          <div class="row end">
            <button type="button" class="btn quiet" onClick={() => setAsking(undefined)}>
              {t("Vazgeç", "Cancel")}
            </button>
            <button
              type="button"
              class="btn first"
              data-first
              onClick={() => {
                setAsking(undefined);
                void back(asking.id, t(`Geri dönüş: ${asking.note}`, `Back to: ${asking.note}`));
              }}
            >
              {t("Dön ve yayımla", "Go back and publish")}
            </button>
          </div>
        </Dialog>
      )}
    </section>
  );
}

function History({ path, facts }: { path: string; facts: Facts }) {
  const git = useStore((state) => state.git);
  const [versions, setVersions] = useState<Version[]>();
  const [wrong, setWrong] = useState("");
  const [open, setOpen] = useState("");
  const [asking, setAsking] = useState<Version>();
  useEffect(() => {
    history(path).then(setVersions, (error: unknown) => setWrong(explain(error)));
  }, [git]);
  const page = facts.seen.pages.find((it) => it.path === path);
  const title = page && titleOf(page) !== path ? titleOf(page) : nameOf(path);
  const back = async ({ id, path: from }: Version) => {
    setAsking(undefined);
    try {
      const files = await toVersion(path, from, id);
      done(t(`${title} eski hâline döndü.`, `${title} is as it was.`), () => undoFiles(files));
    } catch (error) {
      say(explain(error));
    }
  };
  return (
    <Page title={title}>
      <p class="soft">
        <span class="mono">{path}</span>{" "}
        {page && (
          <a class="act" href={editing(path)}>
            {t("Yazıyı aç", "Open the page")}
          </a>
        )}
      </p>
      {wrong && <p class="hint bad">{wrong}</p>}
      {versions && !versions.length && (
        <p>{t("Bu dosyanın daha geçmişi yok.", "This file has no history yet.")}</p>
      )}
      <ul class="rows-of narrow-list">
        {versions?.map((version) => (
          <li key={version.id}>
            <button
              type="button"
              class="name"
              aria-expanded={open === version.id}
              onClick={() => setOpen(open === version.id ? "" : version.id)}
            >
              <b>{version.note}</b>
              <span class="mono faint">
                {ago(version.at)}
                {version.path !== path && `, ${version.path}`}
              </span>
            </button>
            <span class="end">
              {version.gone ? (
                <span class="soft">{t("silinmişti", "it was deleted")}</span>
              ) : (
                <button type="button" class="act" onClick={() => setAsking(version)}>
                  {t("Bu hâline döndür", "Make it as it was")}
                  <span class="sr">: {version.note}</span>
                </button>
              )}
            </span>
            {open === version.id && !version.gone && (
              <div class="inside-file">
                <p class="hint">{t("O günden bugüne değişenler:", "What changed since then:")}</p>
                <Differences
                  path={path}
                  from={version.path === path ? null : version.path}
                  of={version.id}
                />
              </div>
            )}
          </li>
        ))}
      </ul>
      {asking && (
        <Dialog kind="ask" label={t("Eski hâline döndür", "Make it as it was")} close={() => setAsking(undefined)}>
          <h2>{t("Eski hâline döndürülsün mü?", "Make it as it was?")}</h2>
          <p>
            {t(
              `${title}, “${asking.note}” zamanındaki hâline döner. Siteye çıkması için ayrıca yayımlamanız gerekir; isterseniz geri alırsınız.`,
              `${title} becomes as it was at “${asking.note}”. It is on the site only once you publish it, and you can undo it.`,
            )}
          </p>
          <div class="row end">
            <button type="button" class="btn quiet" onClick={() => setAsking(undefined)}>
              {t("Vazgeç", "Cancel")}
            </button>
            <button type="button" class="btn first" data-first onClick={() => void back(asking)}>
              {t("Döndür", "Do it")}
            </button>
          </div>
        </Dialog>
      )}
    </Page>
  );
}

function ServerDialog({
  server,
  setServer,
  close,
}: {
  server: Server;
  setServer: (to: Server) => void;
  close: () => void;
}) {
  const [url, setUrl] = useState("");
  const [token, setToken] = useState("");
  const [wrong, setWrong] = useState("");
  const keep = async (to: Parameters<typeof keepServer>[0]) => {
    try {
      setServer(await keepServer(to));
      close();
    } catch {
      setWrong(
        t("Bu bir adres değil: https:// ile başlamalı.", "This is no address: it begins with https://."),
      );
    }
  };
  return (
    <Dialog kind="ask" label={t("Sunucuya haber ver", "Tell a server")} close={close}>
      <h2>{t("Sunucuya haber ver", "Tell a server")}</h2>
      <p>
        {t(
          "Her yayımdan sonra bu adrese istek gönderilir. Coolify, Netlify ve benzerlerinde adı “deploy webhook”tur.",
          "A request goes to this address after each release. Coolify, Netlify and others call it a “deploy webhook”.",
        )}
      </p>
      {server.host && (
        <p class="soft">
          {t(
            `Şimdiki: ${server.host}. Adresin tamamı gizli olduğu için gösterilmez.`,
            `Now: ${server.host}. The whole address is a secret, so it is not shown.`,
          )}
        </p>
      )}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void keep({ url, token: token || null });
        }}
      >
        <label class="f">
          <span class="l">{t("Adres", "Address")}</span>
          <input
            class="input mono"
            type="password"
            autocomplete="off"
            data-first
            value={url}
            placeholder="https://…"
            onInput={(event) => setUrl(event.currentTarget.value)}
          />
        </label>
        <label class="f">
          <span class="l">{t("Anahtar (istiyorsa)", "Token (if it asks for one)")}</span>
          <input
            class="input mono"
            type="password"
            autocomplete="off"
            value={token}
            onInput={(event) => setToken(event.currentTarget.value)}
          />
        </label>
        {wrong && <p class="hint bad">{wrong}</p>}
        <p class="hint">
          {t(
            "Yalnızca bu bilgisayarda saklanır, depoya gitmez.",
            "It is kept only on this computer and does not go to the repository.",
          )}
        </p>
        <div class="row end">
          {server.host && (
            <button type="button" class="btn quiet" onClick={() => void keep(null)}>
              {t("Artık haber verme", "Do not tell it anymore")}
            </button>
          )}
          <button type="button" class="btn quiet" onClick={close}>
            {t("Vazgeç", "Cancel")}
          </button>
          <button class="btn first" disabled={!url.trim()}>
            {t("Kaydet", "Save")}
          </button>
        </div>
      </form>
    </Dialog>
  );
}

// ---- The site as it is built. ----

function Built({ facts, nav }: { facts: Facts; nav: ComponentChildren }) {
  const [report, setReport] = useState<Report | null>();
  const [busy, setBusy] = useState("");
  const isChecking = useStore((state) => state.checking);
  useEffect(() => {
    lastReport().then(setReport, () => {});
  }, []);
  const run = async (what: string, f: () => Promise<void>) => {
    setBusy(what);
    try {
      await f();
    } catch (error) {
      say(explain(error));
    }
    setBusy("");
  };
  const isBusy = busy !== "" || isChecking;
  const make = () =>
    run("build", async () => {
      const made = await build();
      await refresh();
      if (made) setReport(made);
      else {
        say(
          t(
            "Sitede hata var; klasör eskisi gibi kaldı.",
            "The site has errors; the folder is as it was.",
          ),
        );
      }
    });
  const look = () => {
    // Opened at once: a window that comes later is blocked.
    const tab = window.open("", "_blank");
    if (tab) tab.opener = null;
    void run("preview", async () => {
      try {
        const url = await preview();
        if (tab) tab.location.href = url;
      } catch (error) {
        tab?.close();
        throw error;
      }
    });
  };
  const checked = facts.seen.checked;
  return (
    <Page nav={nav} title={t("Derleme ve denetim", "Build and checks")}>
      <p class="soft">
        {t(
          "Site yayımlanacağı gibi derlenir ve dist klasörüne yazılır. Panelden yayımlamak için gerekmez; siteyi kendiniz bir yere koyacaksanız işe yarar.",
          "The site is built as it is published and written to the folder dist. Publishing from the panel does not need it; it is for putting the site somewhere yourself.",
        )}
      </p>
      <div class="row wraps">
        <button type="button" class="btn first" disabled={isBusy} onClick={() => void make()}>
          {busy === "build" ? t("Derleniyor", "Building") : t("Derle", "Build")}
        </button>
        <button type="button" class="btn" disabled={isBusy} onClick={() => void inspect()}>
          {isChecking ? t("Denetleniyor", "Checking") : t("Yalnızca denetle", "Only check")}
        </button>
        <button type="button" class="btn" hidden={onServer} disabled={isBusy || !report} onClick={look}>
          {t("Derlenen siteyi aç", "Open the built site")} <span aria-hidden="true">↗</span>
        </button>
      </div>
      {report && (
        <section class="of-list">
          <h2>{t("Son derleme", "The last build")}</h2>
          <p>
            {t(
              `${digits(report.pages)} sayfa, ${digits(report.files)} dosya, ${size(report.bytes)}; ${seconds(report.ms)} sürdü.`,
              `${many(report.pages, "", "page", "pages")}, ${many(report.files, "", "file", "files")}, ${size(report.bytes)}; it took ${seconds(report.ms)}.`,
            )}{" "}
            <span class="soft">{ago(report.at)}</span>
          </p>
          <div class="two">
            <div>
              <h3>{t("En ağır sayfalar", "Heaviest pages")}</h3>
              <ul class="rows-of">
                {report.pages_by_size.map((page) => (
                  <li key={page.url}>
                    <span class="mono">{page.url}</span>
                    <span class="end mono faint">
                      {size(page.html)}
                      {page.scripts > 0 && ` + ${size(page.scripts)} JS`}
                    </span>
                  </li>
                ))}
              </ul>
            </div>
            <div>
              <h3>{t("En büyük dosyalar", "Largest files")}</h3>
              <ul class="rows-of">
                {report.largest.map(([path, bytes]) => (
                  <li key={path}>
                    <span class="mono">{path}</span>
                    <span class="end mono faint">{size(bytes)}</span>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </section>
      )}
      <section class="of-list">
        {facts.notes.length ? (
          <Corrections facts={facts} />
        ) : (
          <>
            <h2>{t("Denetim", "Check")}</h2>
            <p>
              {checked
                ? t("Sitede düzeltilecek bir şey yok.", "There is nothing to correct on the site.")
                : t(
                    "Bilinen bir sorun yok. Yayımlanacak hâlini görmek için denetleyin.",
                    "No problem is known. Check it to see it as it is published.",
                  )}
            </p>
          </>
        )}
      </section>
      <Doctor />
    </Page>
  );
}

/** What `typeset doctor` says, in Turkish. */
const DOCTOR: [RegExp, string][] = [
  [/^"(.+)" at (\S+) \(profile `(.+)`\)$/, "“$1”, $2 (profil: $3)"],
  [/^`base_url` uses http.*$/, "Sitenin adresi https değil; tarayıcılar ziyaretçiyi uyarır"],
  [/^no pages in `content\/`.*$/, "Hiç sayfa yok"],
  [/^(\d+) pages in (\d+) languages? \((.+)\), (\d+) collections$/, "$1 sayfa, $2 dil ($3), $4 koleksiyon"],
  [/^the language `(.+)` is configured.*$/, "Ayarlarda `$1` dili var ama o dilde sayfa yok"],
  [/^all templates compile$/, "Bütün şablonlar çalışıyor"],
  [/^(\d+) themes? match(?:es)? .+$/, "$1 tema kurulduğu gibi"],
  [/^the site can be written to `(.+)`$/, "Site `$1` klasörüne yazılabiliyor"],
  [/^`fonts\/` has no font files.*$|^no `fonts\/` folder.*$/, "Sitenin kendi yazı tipi yok; Typeset'le gelenler kullanılıyor"],
  [/^from `fonts\/`: (.+)$/, "Sitenin yazı tipleri: $1"],
  [/^looked up in: (.+)$/s, "Typst paketleri burada aranıyor: $1"],
  [/^downloads are kept in (.+)$/, "İndirilen Typst paketleri burada duruyor: $1"],
  [/^empty; the next build fills it$/, "Önbellek boş; ilk derlemede dolar"],
  [/^(\d+) pages? in `(.+)`, ([\d.]+) MB.*$/, "Önbellekte $1 sayfa var, $3 MB (`$2`)"],
];

function Doctor() {
  const lang = useStore((state) => state.lang);
  const [found, setFound] = useState<Awaited<ReturnType<typeof doctor>>>();
  useEffect(() => {
    doctor().then(setFound, (error: unknown) => say(explain(error)));
  }, []);
  if (!found) return null;
  return (
    <section class="of-list">
      <h2>{t("Kurulum", "Installation")}</h2>
      <ul class="rows-of">
        {found.map(({ level, message }, i) => {
          const known = lang === "tr" ? DOCTOR.find(([said]) => said.test(message)) : undefined;
          return (
            <li key={i} lang={lang === "tr" && !known ? "en" : undefined}>
              <span class={level === "error" ? "is-red" : level === "warning" ? "is-blue" : "soft"}>
                {level === "error"
                  ? t("Hata", "Error")
                  : level === "warning"
                    ? t("Uyarı", "Warning")
                    : t("Tamam", "Fine")}
              </span>
              <span>
                <Said
                  text={
                    known
                      ? message
                          .replace(...known)
                          .replace(/\((\d+) packages?\)/g, "($1 paket)")
                          .replace(/\(missing\)/g, "(yok)")
                      : message
                  }
                />
              </span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
