// The deleted pages: back to their place, or gone for good.

import { useEffect, useState } from "preact/hooks";

import { type Deleted, emptyTrash, restorePages, trash } from "./_api";
import { Dialog } from "./_parts";
import { explain, say, t, useStore } from "./_store";
import { ago, digits } from "./_text";

export function Trash() {
  const seen = useStore((state) => state.seen);
  const [deleted, setDeleted] = useState<Deleted[]>();
  const [sure, setSure] = useState<Deleted[]>();
  const load = () =>
    trash().then(setDeleted, (error: unknown) => {
      say(explain(error));
    });
  // Deleting and restoring build the site anew.
  useEffect(() => void load(), [seen]);
  const run = async (what: Promise<unknown>, text: string) => {
    try {
      await what;
      say(text);
    } catch (error) {
      say(explain(error));
    }
    await load();
  };
  if (!deleted) return null;
  if (!deleted.length) {
    return (
      <div class="nothing">
        <p>{t("Çöp kutusu boş.", "The trash is empty.")}</p>
      </div>
    );
  }
  const name = (it: Deleted) => it.title ?? it.path.slice(it.path.lastIndexOf("/") + 1);
  return (
    <>
      <div class="month-head">
        <p class="soft">
          {t(
            "Silinenler siz boşaltana kadar burada durur.",
            "What you delete stays here until you empty the trash.",
          )}
        </p>
        <button class="btn" onClick={() => setSure(deleted)}>
          {t("Çöp kutusunu boşalt", "Empty the trash")}
        </button>
      </div>
      <ul class="deleted">
        {deleted.map((it) => (
          <li key={it.id}>
            <span class="what">
              <b>{name(it)}</b>
              <span class="faint">{it.path}</span>
            </span>
            <span class="soft">{ago(it.at)}</span>
            <span class="row">
              <button
                class="btn small"
                aria-label={t(`Geri getir: ${name(it)}`, `Restore ${name(it)}`)}
                onClick={() =>
                  void run(
                    restorePages([it.id]),
                    t(`Geri geldi: ${it.path}`, `Restored: ${it.path}`),
                  )
                }
              >
                {t("Geri getir", "Restore")}
              </button>
              <button
                class="act"
                aria-label={t(`Kalıcı olarak sil: ${name(it)}`, `Delete for good: ${name(it)}`)}
                onClick={() => setSure([it])}
              >
                {t("Kalıcı olarak sil", "Delete for good")}
              </button>
            </span>
          </li>
        ))}
      </ul>
      {sure && (
        <Dialog
          close={() => setSure(undefined)}
          label={t("Kalıcı olarak sil", "Delete for good")}
          kind="ask"
        >
          <h2 class="h2">
            {sure.length === 1 && sure[0]
              ? t(`“${name(sure[0])}” kalıcı olarak silinsin mi?`, `Delete “${name(sure[0])}” for good?`)
              : t(
                  `${digits(sure.length)} dosya kalıcı olarak silinsin mi?`,
                  `Delete ${digits(sure.length)} files for good?`,
                )}
          </h2>
          <p>{t("Bu geri alınamaz.", "This cannot be undone.")}</p>
          <div class="row end">
            <button class="btn quiet" data-first onClick={() => setSure(undefined)}>
              {t("Vazgeç", "Cancel")}
            </button>
            <button
              class="btn first"
              onClick={() => {
                setSure(undefined);
                void run(
                  emptyTrash(sure.map((it) => it.id)),
                  t("Kalıcı olarak silindi.", "Deleted for good."),
                );
              }}
            >
              {t("Kalıcı olarak sil", "Delete for good")}
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
