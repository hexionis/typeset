// The pictures of the site as a contact sheet: what each is, where it is used
// and what it says to who cannot see it.

import { useEffect, useRef, useState } from "preact/hooks";

import {
  type Copy,
  copies,
  deletePicture,
  type Edit,
  media,
  type Page,
  type Picture,
  type PictureUse,
  picture,
  restorePages,
  thumbnail,
} from "./_api";
import { canChange } from "./_changes";
import { Dialog, Pop, still } from "./_parts";
import { PagePicker } from "./_pickers";
import { editing, type Facts, titleOf, useFacts } from "./_site";
import { correct, done, explain, go, say, set, t, useStore } from "./_store";
import { compare, digits, low, size } from "./_text";
import { hasFiles, PICTURES, takeIn } from "./_upload";

type Kind = "all" | "missing" | "unused" | "large";

const isMissing = (it: Picture) => it.uses.some((use) => use.alt.is === "missing");
const isUnused = (it: Picture) => !it.uses.length && !it.named_in.length;
const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1);
const folderOf = (path: string) => path.slice(0, path.lastIndexOf("/"));

export function Media() {
  const facts = useFacts();
  const seen = useStore((state) => state.seen);
  const [pictures, setPictures] = useState<Picture[]>();
  const [wrong, setWrong] = useState("");
  const [kind, setKind] = useState<Kind>("all");
  const [text, setText] = useState("");
  const [at, setAt] = useState<string>();
  const [folder, setFolder] = useState<string>();
  const [isOver, setOver] = useState(false);
  const [isBusy, setBusy] = useState(false);
  const [isLarge, setLarge] = useState(false);
  const [fresh, setFresh] = useState<string[]>([]);
  const chooser = useRef<HTMLInputElement>(null);
  const film = useRef<HTMLDivElement>(null);
  const load = () =>
    media().then(
      (all) => {
        setPictures(all);
        setWrong("");
      },
      (error: unknown) => setWrong(explain(error)),
    );
  // A change of a file builds the site anew.
  useEffect(() => void load(), [seen]);

  const large = new Set(seen?.large_files.map((it) => it.path));
  const is: Record<Kind, (it: Picture) => boolean> = {
    all: () => true,
    missing: isMissing,
    unused: isUnused,
    large: (it) => large.has(it.path),
  };
  const all = pictures ?? [];
  const shown = all.filter((it) => is[kind](it) && low(it.path).includes(low(text.trim())));
  const chosen = shown.find((it) => it.path === at) ?? shown[0];
  const folders = [...new Set([...all.map((it) => folderOf(it.path)), "static/img"])].sort(compare);
  // Where most of them are.
  const usual = folders.reduce((best, it) => {
    const count = (folder: string) => all.filter(({ path }) => folderOf(path) === folder).length;
    return count(it) > count(best) ? it : best;
  }, "static/img");
  const target = folder ?? usual;

  const take = async (files?: Iterable<File> | null) => {
    if (!files) return;
    setBusy(true);
    const taken = await takeIn(files, target);
    await load();
    setBusy(false);
    if (!taken.length) return;
    setKind("all");
    setText("");
    setFresh(taken);
    setAt(taken[0]);
    film.current?.scrollTo({ top: 0 });
  };
  const choose = (path: string) => {
    setAt(path);
    // On a phone what it is stands below the pictures.
    if (matchMedia("(max-width: 860px)").matches) {
      requestAnimationFrame(() =>
        document
          .querySelector(".info")
          ?.scrollIntoView({ behavior: still() ? "auto" : "smooth", block: "start" }),
      );
    }
  };
  const keys = (event: KeyboardEvent) => {
    const frames = [...(film.current?.querySelectorAll<HTMLElement>(".frame") ?? [])];
    const from = frames.indexOf(event.target as HTMLElement);
    const box = frames[from]?.getBoundingClientRect();
    if (!box) return;
    let next: HTMLElement | undefined;
    if (event.key === "ArrowRight") next = frames[from + 1];
    else if (event.key === "ArrowLeft") next = frames[from - 1];
    else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      const isDown = event.key === "ArrowDown";
      const far = (it: DOMRect) => Math.abs(it.top - box.top) * 8 + Math.abs(it.left - box.left);
      next = frames
        .map((frame) => ({ frame, it: frame.getBoundingClientRect() }))
        .filter(({ it }) => (isDown ? it.top > box.bottom - 4 : it.bottom < box.top + 4))
        .sort((a, b) => far(a.it) - far(b.it))[0]?.frame;
    } else if (event.key === " ") {
      event.preventDefault();
      setAt(frames[from]?.dataset.key);
      setLarge(true);
      return;
    }
    if (!next) return;
    event.preventDefault();
    next.focus();
    setAt(next.dataset.key);
  };

  const tabs: [Kind, string][] = [
    ["all", t("Hepsi", "All")],
    ["missing", t("Alt metni eksik", "No alternative text")],
    ["unused", t("Kullanılmayan", "Unused")],
    ["large", t("Büyük", "Large")],
  ];
  const none: Record<Kind, string> = {
    all: text ? t("Böyle bir görsel yok.", "There is no such picture.") : t("Henüz görsel yok.", "No pictures yet."),
    missing: t("Hepsinin alt metni var.", "All of them have an alternative text."),
    unused: t("Hepsi kullanılıyor.", "All of them are used."),
    large: t("Büyük görsel yok.", "There are no large pictures."),
  };
  return (
    <div class="media content">
      <header class="head">
        <h1>{t("Medya", "Media")}</h1>
        <div class="order tabs" role="group" aria-label={t("Hangileri", "Which ones")}>
          {tabs.map(([id, name]) => (
            <button
              key={id}
              type="button"
              aria-pressed={kind === id}
              onClick={() => setKind(id)}
            >
              {name} <span class="mono faint">{digits(all.filter(is[id]).length)}</span>
            </button>
          ))}
        </div>
        <input
          class="input"
          type="search"
          value={text}
          placeholder={t("Ara", "Search")}
          aria-label={t("Görsel ara", "Search pictures")}
          onInput={(event) => setText(event.currentTarget.value)}
        />
        <div class="end row">
          <label class="soft">
            {t("Klasör", "Folder")}{" "}
            <select value={target} onChange={(event) => setFolder(event.currentTarget.value)}>
              {folders.map((it) => (
                <option key={it}>{it}</option>
              ))}
            </select>
          </label>
          <button
            type="button"
            class="btn first"
            disabled={isBusy}
            onClick={() => chooser.current?.click()}
          >
            {isBusy ? t("Yükleniyor", "Uploading") : t("Görsel yükle", "Upload pictures")}
          </button>
          <input
            ref={chooser}
            type="file"
            accept={PICTURES}
            multiple
            hidden
            onChange={(event) => {
              void take([...(event.currentTarget.files ?? [])]);
              event.currentTarget.value = "";
            }}
          />
        </div>
      </header>
      <div class="contact">
        <div
          class={`film ${isOver ? "is-over" : ""}`}
          ref={film}
          onDragOver={(event) => {
            if (!hasFiles(event)) return;
            event.preventDefault();
            setOver(true);
          }}
          onDragLeave={(event) => {
            if (!event.currentTarget.contains(event.relatedTarget as Node | null)) setOver(false);
          }}
          onDrop={(event) => {
            if (!hasFiles(event)) return;
            event.preventDefault();
            setOver(false);
            void take([...(event.dataTransfer?.files ?? [])]);
          }}
        >
          {wrong && <p class="none">{wrong}</p>}
          {pictures && !shown.length && (
            <div class="none">
              <p class="h2">{none[kind]}</p>
              <p>{t("Dosyaları buraya sürükleyebilirsiniz.", "You can drag files here.")}</p>
            </div>
          )}
          <div class="frames" onKeyDown={keys}>
            {shown.map((it) => (
              <Frame
                key={it.path}
                it={it}
                isFresh={fresh.includes(it.path)}
                isChosen={it === chosen}
                isLarge={large.has(it.path)}
                choose={() => choose(it.path)}
                enlarge={() => setLarge(true)}
              />
            ))}
          </div>
          {isOver && (
            <p class="drop">{t(`Bırakın: ${target}`, `Drop into ${target}`)}</p>
          )}
        </div>
        {chosen && facts && (
          <Info key={chosen.path} it={chosen} facts={facts} enlarge={() => setLarge(true)} />
        )}
      </div>
      {isLarge && chosen && (
        <Large it={chosen} list={shown} show={setAt} close={() => setLarge(false)} />
      )}
    </div>
  );
}

function Frame({
  it,
  isFresh,
  isChosen,
  isLarge,
  choose,
  enlarge,
}: {
  it: Picture;
  isFresh: boolean;
  isChosen: boolean;
  isLarge: boolean;
  choose: () => void;
  enlarge: () => void;
}) {
  const [shape, setShape] = useState(it.size ? it.size[0] / it.size[1] : 1.5);
  // A panorama or a line would leave no room for the others.
  const a = Math.max(0.5, Math.min(3, shape));
  return (
    <button
      type="button"
      data-key={it.path}
      class={`frame ${isFresh ? "developing" : ""}`}
      style={{ "--a": String(a) }}
      aria-pressed={isChosen}
      tabIndex={isChosen ? 0 : -1}
      title={it.path}
      onClick={choose}
      onDblClick={enlarge}
    >
      <i class="shot">
        <img
          src={thumbnail(it.path)}
          alt=""
          loading="lazy"
          onLoad={({ currentTarget: { naturalWidth: w, naturalHeight: h } }) => {
            if (!it.size && w && h) setShape(w / h);
          }}
        />
      </i>
      <span>
        <b>{nameOf(it.path)}</b>
        {isMissing(it) ? (
          <em>{t("alt metni eksik", "no alternative text")}</em>
        ) : isLarge ? (
          <em>{size(it.bytes)}</em>
        ) : (
          <i>{size(it.bytes)}</i>
        )}
      </span>
    </button>
  );
}

// ---- What it is. ----

function Info({ it, facts, enlarge }: { it: Picture; facts: Facts; enlarge: () => void }) {
  const [isAsking, setAsking] = useState(false);
  const pageAt = (file: string) => facts.seen.pages.find((page) => page.path === file);
  const files = [...new Set([...it.uses.map((use) => use.file), ...it.named_in])];
  // Uses that say the same are described together.
  const texts = new Map<string | null, PictureUse[]>();
  for (const use of it.uses) {
    if (use.alt.is !== "missing" && use.alt.is !== "text") continue;
    const text = use.alt.is === "text" ? use.alt.text : null;
    texts.set(text, [...(texts.get(text) ?? []), use]);
  }
  const isShown = it.uses.some((use) => use.alt.is !== "none");
  const code = `#image("/${it.path}", alt: "${t("görselde ne var", "what is in the picture")}")`;
  return (
    <aside class="info" aria-label={nameOf(it.path)}>
      <button
        type="button"
        class="act back"
        onClick={() =>
          document
            .querySelector(".sheet")
            ?.scrollTo({ top: 0, behavior: still() ? "auto" : "smooth" })
        }
      >
        ↑ {t("Bütün görseller", "All pictures")}
      </button>
      <Loupe it={it} open={enlarge} />
      <h2>{nameOf(it.path)}</h2>
      {[...texts].map(([text, uses]) => (
        <Describe
          key={text ?? "\0"}
          was={text}
          uses={uses}
          where={texts.size > 1 ? uses.map((use) => nameIn(use.file, pageAt(use.file))) : undefined}
        />
      ))}
      {!texts.size && (
        <p class="hint">
          {t(
            "Alt metin yazının içinde durur; görsel bir yazıya eklenince buradan yazılır.",
            "The alternative text is in the page; it is written here once the picture is in one.",
          )}
        </p>
      )}
      <dl class="facts">
        <dt>{t("Boyut", "Size")}</dt>
        <dd>
          {it.size && `${it.size[0]} × ${it.size[1]}, `}
          {size(it.bytes)}
        </dd>
        <dt>{t("Yer", "Place")}</dt>
        <dd class="mono">{it.path}</dd>
        <dt>{t("Kullanan", "Used in")}</dt>
        <dd>
          {files.length ? (
            <ul>
              {files.slice(0, 6).map((file) => {
                const page = pageAt(file);
                const line = it.uses.find((use) => use.file === file)?.line;
                return (
                  <li key={file}>
                    {page ? (
                      <a class="act" href={`${editing(file)}${line ? `#${line}` : ""}`}>
                        {titleOf(page)}
                      </a>
                    ) : (
                      <span class="mono">{file}</span>
                    )}
                  </li>
                );
              })}
              {files.length > 6 && (
                <li class="soft">
                  {t(`ve ${digits(files.length - 6)} dosya daha`, `and ${digits(files.length - 6)} more`)}
                </li>
              )}
            </ul>
          ) : (
            t("Hiçbir dosyada adı geçmiyor", "No file names it")
          )}
        </dd>
      </dl>
      {isShown && <Copies it={it} />}
      <div class="row wraps">
        <Pop kind="btn" label={t("Yazıya ekle", "Put into a page")}>
          {(close) => (
            <PagePicker
              pages={facts.seen.pages.filter(canChange)}
              take={(page) => {
                close();
                set({ putting: it.path });
                go(editing(page.path));
              }}
            />
          )}
        </Pop>
        <button
          type="button"
          class="btn quiet"
          onClick={() =>
            navigator.clipboard.writeText(code).then(
              () => say(t("Typst satırı kopyalandı.", "The Typst line was copied.")),
              () => say(code),
            )
          }
        >
          {t("Satırını kopyala", "Copy its line")}
        </button>
        <button type="button" class="btn quiet" onClick={() => setAsking(true)}>
          {t("Sil", "Delete")}
        </button>
      </div>
      {isAsking && (
        <Delete
          it={it}
          files={files.map((file) => nameIn(file, pageAt(file)))}
          close={() => setAsking(false)}
        />
      )}
    </aside>
  );
}

const nameIn = (file: string, page?: Page) => (page ? titleOf(page) : file);

/** The alternative text of the uses that have the same one, or none. */
function Describe({
  was,
  uses,
  where,
}: {
  was: string | null;
  uses: PictureUse[];
  where?: string[];
}) {
  const [text, setText] = useState(was ?? "");
  const isDirty = text.trim() !== (was ?? "");
  const id = `alt-${uses[0]?.file}-${uses[0]?.line}`;
  const save = (event: Event) => {
    event.preventDefault();
    if (!isDirty) return;
    const edits = uses.map(
      ({ file, line, column, written }): Edit => ({
        kind: "alt",
        path: file,
        image: written,
        line,
        column,
        was,
        value: text.trim(),
      }),
    );
    void correct(t("Alt metin yazıldı.", "The alternative text was written."), edits);
  };
  return (
    <form class="f" onSubmit={save}>
      <label for={id}>
        {t("Alt metin", "Alternative text")}
        {where && <span class="soft"> · {[...new Set(where)].join(", ")}</span>}
      </label>
      <textarea
        id={id}
        class={`input ${was === null ? "is-bad" : ""}`}
        rows={3}
        value={text}
        placeholder={t("Görselde ne var?", "What is in the picture?")}
        onInput={(event) => setText(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && !event.shiftKey) save(event);
        }}
      />
      <div class="row between">
        <p class="hint">
          {isDirty && uses.length > 1
            ? t(
                `${digits(uses.length)} yerdeki alt metin değişir.`,
                `It changes in ${digits(uses.length)} places.`,
              )
            : was === ""
              ? t(
                  "Boş: ekran okuyucular bu görseli atlar.",
                  "Empty: screen readers leave this picture out.",
                )
              : t(
                  "Görmeyen birine anlatır gibi, bir cümleyle.",
                  "One sentence, as you would tell somebody who cannot see it.",
                )}
        </p>
        {isDirty && <button class="btn small first">{t("Kaydet", "Save")}</button>}
      </div>
    </form>
  );
}

/** The copies the site has of it, as long as they are heavy. */
function Copies({ it }: { it: Picture }) {
  const [made, setMade] = useState<Copy[]>();
  const [wrong, setWrong] = useState("");
  useEffect(() => {
    let isLast = true;
    copies(it.path).then(
      (all) => isLast && setMade(all),
      (error: unknown) => isLast && setWrong(explain(error)),
    );
    return () => {
      isLast = false;
    };
  }, [it.modified]);
  if (made?.length === 0) return null;
  return (
    <div class="f">
      <b>{t("Yayındaki kopyaları", "Its copies on the site")}</b>
      {wrong ? (
        <p class="hint bad">{wrong}</p>
      ) : !made ? (
        <p class="hint">{t("Hesaplanıyor.", "Being made.")}</p>
      ) : (
        <div class="sizes mono soft">
          {[...made, { format: t("özgün", "original"), width: 0, bytes: it.bytes }].map((copy) => (
            <>
              <span>
                {copy.format} {copy.width || ""}
              </span>
              <i style={{ "--w": `${Math.max(1.5, Math.min(100, (copy.bytes / it.bytes) * 100))}%` }} />
              <span>{size(copy.bytes)}</span>
            </>
          ))}
        </div>
      )}
    </div>
  );
}

function Delete({ it, files, close }: { it: Picture; files: string[]; close: () => void }) {
  const [wrong, setWrong] = useState("");
  const name = nameOf(it.path);
  return (
    <Dialog close={close} label={t("Görseli sil", "Delete the picture")} kind="ask">
      <h2 class="h2">{t(`${name} silinsin mi?`, `Delete ${name}?`)}</h2>
      <p>
        {files.length
          ? t(
              `Şuralarda kullanılıyor, oralarda hata çıkar: ${files.join(", ")}.`,
              `It is used here, where there will be an error: ${files.join(", ")}.`,
            )
          : t("Hiçbir dosyada adı geçmiyor.", "No file names it.")}{" "}
        {t(
          "Çöp kutusunda durur, geri getirebilirsiniz.",
          "It stays in the trash; you can restore it.",
        )}
      </p>
      {wrong && (
        <p class="hint bad" role="alert">
          {wrong}
        </p>
      )}
      <div class="row end">
        <button type="button" class="btn quiet" data-first onClick={close}>
          {t("Vazgeç", "Cancel")}
        </button>
        <button
          type="button"
          class="btn first"
          onClick={async () => {
            try {
              const { id } = await deletePicture(it.path);
              done(t(`Silindi: ${name}`, `Deleted: ${name}`), () => restorePages([id]));
              close();
            } catch (error) {
              setWrong(explain(error));
            }
          }}
        >
          {t("Sil", "Delete")}
        </button>
      </div>
    </Dialog>
  );
}

/** Under the pointer the picture grows, and what is pointed at stays. */
function Loupe({ it, open }: { it: Picture; open: () => void }) {
  const follow = (event: PointerEvent) => {
    const box = event.currentTarget as HTMLElement;
    const img = box.querySelector("img");
    if (!img) return;
    const at = (n: number, all: number, size: number) =>
      `${Math.max(0, Math.min(100, ((n - (all - size) / 2) / size) * 100))}%`;
    const { offsetX: x, offsetY: y } = event;
    img.style.transformOrigin = `${at(x, box.clientWidth, img.offsetWidth)} ${at(y, box.clientHeight, img.offsetHeight)}`;
  };
  return (
    <button
      type="button"
      class="loupe"
      onPointerMove={follow}
      onClick={open}
      aria-label={t(`Büyüt: ${nameOf(it.path)}`, `Enlarge ${nameOf(it.path)}`)}
    >
      <img src={picture(it.path)} alt="" />
    </button>
  );
}

function Large({
  it,
  list,
  show,
  close,
}: {
  it: Picture;
  list: Picture[];
  show: (path: string) => void;
  close: () => void;
}) {
  const step = (by: number) => {
    const next = list[(list.indexOf(it) + by + list.length) % list.length];
    if (next) show(next.path);
  };
  const said = it.uses.flatMap(({ alt }) => (alt.is === "text" && alt.text ? [alt.text] : []))[0];
  return (
    <Dialog close={close} label={nameOf(it.path)} kind="large">
      <div
        class="view"
        onKeyDown={(event) => {
          if (event.key === "ArrowRight") step(1);
          if (event.key === "ArrowLeft") step(-1);
        }}
      >
        <img src={picture(it.path)} alt={said ?? ""} />
        <div class="row between">
          <p>
            <b class="mono">{nameOf(it.path)}</b>
            <br />
            {said ?? t("Alt metni yok", "No alternative text")}
          </p>
          <div class="row">
            <button
              type="button"
              class="btn small"
              aria-label={t("Önceki", "Previous")}
              onClick={() => step(-1)}
            >
              ←
            </button>
            <button
              type="button"
              class="btn small"
              aria-label={t("Sonraki", "Next")}
              onClick={() => step(1)}
            >
              →
            </button>
            <button type="button" class="btn small" data-first onClick={close}>
              {t("Kapat", "Close")}
            </button>
          </div>
        </div>
      </div>
    </Dialog>
  );
}
