// Pictures that somebody brings: dropped, pasted or chosen.

import { upload } from "./_api";
import { explain, say, t } from "./_store";
import { slug } from "./_text";

/** What browsers show; `src/media.rs` takes the same. */
export const PICTURES = ".jpg,.jpeg,.png,.gif,.webp,.avif,.svg";

const KINDS: Record<string, string> = {
  "image/jpeg": "jpg",
  "image/png": "png",
  "image/gif": "gif",
  "image/webp": "webp",
  "image/avif": "avif",
  "image/svg+xml": "svg",
};

/** Whether files are being dragged, not text. */
export const hasFiles = (event: DragEvent) => event.dataTransfer?.types.includes("Files") ?? false;

/** Takes the pictures into `folder` and gives where they are; what went wrong
    with the others is said. */
export async function takeIn(files: Iterable<File>, folder: string): Promise<string[]> {
  const taken: string[] = [];
  const wrong: string[] = [];
  for (const file of files) {
    const dot = file.name.lastIndexOf(".");
    const end = KINDS[file.type] ?? file.name.slice(dot + 1).toLowerCase();
    // What is copied from another program is always called this.
    const stem = file.name === "image.png" ? "" : slug(file.name.slice(0, dot < 0 ? undefined : dot), "tr");
    const name = `${stem || t("gorsel", "picture")}.${end}`;
    try {
      taken.push(await upload(`${folder}/${name}`, file));
    } catch (error) {
      wrong.push(`${file.name}: ${explain(error)}`);
    }
  }
  if (wrong.length) say(wrong.join(" "));
  return taken;
}
