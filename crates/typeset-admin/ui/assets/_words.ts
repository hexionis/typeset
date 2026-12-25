// Between plain words and Typst.

import { writeOn } from "./_api";

/** Words as Typst, with the signs that mean something in it made plain. */
export async function asTypst(text: string) {
  const edit = { do: "insert", after: null, parts: [{ kind: "text", runs: [{ text }] }] };
  return ((await writeOn("", edit)).change?.text ?? "").trim();
}
/** The words of a piece of Typst, if there is nothing else in it. */
export async function asWords(typst: string): Promise<string | undefined> {
  if (!typst.trim()) return "";
  const { blocks } = await writeOn(typst.trim());
  const runs = blocks.length === 1 ? blocks[0]?.fields[0]?.runs : undefined;
  if (blocks[0]?.kind !== "text" || blocks[0].fields.length !== 1) return undefined;
  const isPlain = runs?.every((run) => run.text && !Object.values(run.marks ?? {}).some((it) => it || it === ""));
  return isPlain ? runs?.map((run) => run.text).join("") : undefined;
}
