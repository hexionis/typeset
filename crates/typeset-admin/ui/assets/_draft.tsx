// What was changed on a screen and is not saved yet. It is kept while one
// looks at another screen.

import { useEffect, useReducer, useState } from "preact/hooks";

import { type Rewrite, type DataProblem, undoFiles, type Written } from "./_api";
import { done, explain, say, t } from "./_store";

/** By what it is about; `base` is the version it was made from. */
const drafts = new Map<string, { base: string; value: unknown }>();

addEventListener("beforeunload", (event) => {
  if (drafts.size) event.preventDefault();
});

export interface Draft<T> {
  value: T;
  dirty: boolean;
  /** The version the draft was made from: not the last one if the file
      changed meanwhile. */
  base: string;
  set: (value: T) => void;
  drop: () => void;
}

/** `value`, of the version `base`, or what was made of it. */
export function useDraft<T>(key: string, base: string, value: T): Draft<T> {
  const [, redraw] = useReducer((n: number) => n + 1, 0);
  const draft = drafts.get(key) as { base: string; value: T } | undefined;
  return {
    value: draft ? draft.value : value,
    dirty: draft !== undefined,
    base: draft?.base ?? base,
    set(next) {
      drafts.set(key, { base: draft?.base ?? base, value: next });
      redraw(undefined);
    },
    drop() {
      drafts.delete(key);
      redraw(undefined);
    },
  };
}

/** Saves what was changed, or goes back; Ctrl S too. */
export function SaveBar({
  dirty,
  stale,
  bad,
  busy,
  save,
  back,
}: {
  dirty: boolean;
  /** The file changed meanwhile. */
  stale: boolean;
  /** How many places cannot stay as they are. */
  bad: number;
  busy: boolean;
  save: () => void;
  back: () => void;
}) {
  const can = dirty && !stale && !bad && !busy;
  useEffect(() => {
    const keys = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "s") return;
      event.preventDefault();
      if (can) save();
    };
    addEventListener("keydown", keys);
    return () => removeEventListener("keydown", keys);
  });
  if (!dirty) return null;
  return (
    <div class="end row savebar">
      <span class={stale || bad ? "is-red" : "soft"} role="status">
        {stale
          ? t("Dosya bu arada değişmiş", "The file has changed meanwhile")
          : bad
            ? t(`${bad} yer düzeltilmeli`, bad === 1 ? "1 place to correct" : `${bad} places to correct`)
            : t("Kaydedilmedi", "Not saved")}
      </span>
      <button type="button" class="btn quiet" onClick={back}>
        {stale ? t("Yeni hâlini aç", "Open it as it is now") : t("Vazgeç", "Cancel")}
      </button>
      <button type="button" class="btn first" disabled={!can} onClick={save}>
        {t("Kaydet", "Save")} <kbd>Ctrl S</kbd>
      </button>
    </div>
  );
}

/** A file that is changed as values or as text. The program says what would
    be written, and what is wrong with that, before it is saved. */
export function useWriting({
  key,
  hash,
  problems: found,
  write,
  load,
  saved,
}: {
  key: string;
  /** The version that is open, and what is wrong with it. */
  hash: string;
  problems: DataProblem[];
  write: (base: string, to: Rewrite, dry: boolean) => Promise<Written>;
  load: () => Promise<void>;
  /** What is said once it is saved. */
  saved: string;
}) {
  const draft = useDraft<Rewrite | undefined>(key, hash, undefined);
  const [tried, setTried] = useState<{ of: Rewrite; text: string; problems: DataProblem[] }>();
  const [isBusy, setBusy] = useState(false);
  const change = draft.value;
  const stale = draft.dirty && draft.base !== hash;
  useEffect(() => {
    if (!change || stale) return;
    let isLast = true;
    const timer = setTimeout(() => {
      write(draft.base, change, true).then(
        ({ text, problems }) => isLast && setTried({ of: change, text, problems }),
        (error: unknown) => isLast && say(explain(error)),
      );
    }, 200);
    return () => {
      isLast = false;
      clearTimeout(timer);
    };
  }, [change, stale]);
  const isTried = change !== undefined && tried?.of === change;
  const problems = change ? (tried?.problems ?? []) : found;
  const save = async () => {
    if (!change || isBusy) return;
    setBusy(true);
    try {
      const { files, text, problems } = await write(draft.base, change, false);
      if (files) {
        draft.drop();
        await load();
        done(saved, () => undoFiles(files));
      } else setTried({ of: change, text, problems });
    } catch (error) {
      say(explain(error));
      await load();
    }
    setBusy(false);
  };
  return {
    draft,
    change,
    stale,
    problems,
    /** The text that would be written, once that is known. */
    written: isTried ? tried.text : undefined,
    bar: (
      <SaveBar
        dirty={draft.dirty}
        stale={stale}
        bad={isTried ? problems.length : 0}
        busy={isBusy}
        save={() => void save()}
        back={draft.drop}
      />
    ),
  };
}
