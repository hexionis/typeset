// What was changed on a screen and is not saved yet. It is kept while one
// looks at another screen.

import { useEffect, useReducer } from "preact/hooks";

import { t } from "./_store";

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
