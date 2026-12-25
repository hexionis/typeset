// The buttons of the new editor: the strip above the page, the few that stand
// over a selection, the menu that puts something in, and the panel of a part
// without a text of its own. What they do happens on the page itself
// (`act` in `typeset-server/src/client/write.js`).

import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";

import type { Page } from "./_api";
import { Pop } from "./_parts";
import { FormulaPicker, PagePicker, PicturePicker, Shown, TablePicker } from "./_pickers";
import { newShape, SHAPES, ShapeForm, shapeAs, shapeIn } from "./_shapes";
import { Signs } from "./_signs";
import { pathFrom, titleOf } from "./_site";
import { CITE, CitePanel, type Citing, ListPanel, SourcePicker } from "./_sources";
import { t } from "./_store";
import { low } from "./_text";
import { asTypst, asWords } from "./_words";

interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}
/** What is selected on the page. */
export interface Looks {
  kind: string;
  name?: string;
  start?: number;
  end?: number;
  level?: number;
  align?: string;
  item?: { depth: number; ordered: boolean; first?: number };
  /** How a list with numbers counts, if not `1.`. */
  numbering?: string;
  /** The number of the cell, in a table or grid. */
  cell?: number;
  /** What that cell covers, and whether it can take in others. */
  span?: { columns: number; rows: number; fill?: string; right: boolean; down: boolean };
  /** Which lines the table has. */
  lines?: string;
  marks: Record<string, unknown>;
  isRange?: boolean;
  /** The mouse is still selecting. */
  isHeld?: boolean;
  /** A part without a text of its own. */
  isPicked?: boolean;
  /** The Typst of a formula or command among the words, if it is selected. */
  atom?: string;
  box?: Box;
  part?: Box;
}
export type Run = (name: string, value?: unknown) => void;
interface Props {
  looks: Looks | null;
  run: Run;
}

// ---- Signs. ----

const Sign = ({ d }: { d: string }) => (
  <svg viewBox="0 0 16 16" width="17" height="17" aria-hidden="true">
    <path d={d} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
  </svg>
);
const SIGNS = {
  left: "M2 3.5h12M2 8h7M2 12.5h10",
  center: "M2 3.5h12M4.5 8h7M3 12.5h10",
  right: "M2 3.5h12M7 8h7M4 12.5h10",
  justify: "M2 3.5h12M2 8h12M2 12.5h12",
  list: "M6 4h8M6 8h8M6 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01",
  numbers: "M7 4h7M7 8h7M7 12h7M2 3l1.2-.6V6M2 10.2c.3-.8 2-.8 2 .2 0 .9-2 1.7-2 2.6h2.1",
  outdent: "M2 3h12M7 8h7M2 13h12M4.5 6l-2 2 2 2",
  indent: "M2 3h12M8 8h6M2 13h12M2.5 6l2 2-2 2",
  foot: "M3 4h7M3 8h5M3 12h7M12.5 3.2l1-.6V7",
  clear: "M4 3h8M8 3L6.5 13M10 9.5l4 4M14 9.5l-4 4",
  link: "M6.5 9.5l3-3M7 4.5l1.3-1.3a3 3 0 0 1 4.3 4.3L11.200 8.800M9 11.500l-1.300 1.300a3 3 0 0 1-4.300-4.300L4.800 7.200",
  up: "M8 13V3M4 7l4-4 4 4",
  down: "M8 3v10M4 9l4 4 4-4",
  copy: "M5.500 5.500h8v8h-8zM10.500 5.500v-3h-8v8h3",
  remove: "M3 4.500h10M6.500 4.500V3h3v1.500M4.500 4.500l.6 9h5.800l.6-9",
  cite: "M3 2.500h7.500a2 2 0 0 1 2 2v9H5a2 2 0 0 1-2-2zM3 11.500a2 2 0 0 1 2-2h7.500M6 5.500h3.500",
  table: "M2 3h12v10H2zM2 6.500h12M2 9.800h12M8 3v10",
};

/** A button that leaves the cursor on the page. */
function Do({
  id,
  name,
  children,
  isOn,
  ...rest
}: {
  id: string;
  name: string;
  children: ComponentChildren;
  isOn?: boolean;
  disabled?: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      data-do={id}
      title={name}
      aria-label={name}
      aria-pressed={isOn}
      onPointerDown={(event) => event.preventDefault()}
      {...rest}
    >
      {children}
    </button>
  );
}

// ---- What there is to choose from. ----

const COLOURS = () => [
  ["#df2d20", t("Kırmızı", "Red")],
  ["#bd550f", t("Turuncu", "Orange")],
  ["#916e10", t("Hardal", "Mustard")],
  ["#268455", t("Yeşil", "Green")],
  ["#1f74d6", t("Mavi", "Blue")],
  ["#9059cf", t("Mor", "Purple")],
  ["#d32f81", t("Pembe", "Pink")],
  ["#697770", t("Gri", "Grey")],
];
const MARKERS = () => [
  ["#ffe58a", t("Sarı", "Yellow")],
  ["#b9efc6", t("Yeşil", "Green")],
  ["#b8dcff", t("Mavi", "Blue")],
  ["#ffc2dc", t("Pembe", "Pink")],
  ["#ffd0a1", t("Turuncu", "Orange")],
];
const BOXES = () => [
  ["#ffbf1f", t("Sarı", "Yellow")],
  ["#2e9e6b", t("Yeşil", "Green")],
  ["#3b82d6", t("Mavi", "Blue")],
  ["#d9482b", t("Kırmızı", "Red")],
  ["#8a5fd0", t("Mor", "Purple")],
  ["#808080", t("Gri", "Grey")],
];
const SIZES = () =>
  [
    [0.85, t("Küçük", "Small")],
    [null, "Normal"],
    [1.25, t("Büyük", "Large")],
    [1.6, t("Çok büyük", "Very large")],
  ] as const;
/** The kinds a text can be, as the page is told. */
const KINDS = () =>
  [
    ["text", t("Metin", "Text"), "text"],
    ["heading1", t("Bölüm başlığı", "Section heading"), { heading: 1 }],
    ["heading2", t("Alt başlık", "Subheading"), { heading: 2 }],
    ["heading3", t("Küçük başlık", "Small heading"), { heading: 3 }],
    ["list", t("Liste", "List"), { item: { depth: 0, ordered: false } }],
    ["numbers", t("Numaralı liste", "Numbered list"), { item: { depth: 0, ordered: true } }],
    ["quote", t("Alıntı", "Quotation"), "quote"],
    ["box", t("Renkli kutu", "Coloured box"), { box: "#ffbf1f" }],
  ] as const;
const kindOf = (looks: Looks) => {
  if (looks.kind === "heading") return `heading${Math.min(3, looks.level ?? 1)}`;
  return looks.kind === "list" && looks.item?.ordered ? "numbers" : looks.kind;
};
const nameOf = (looks: Looks | null) => {
  if (!looks) return t("Parça seçin", "Choose a part");
  const others: Record<string, string> = {
    table: t("Tablo", "Table"),
    grid: t("Yan yana sütunlar", "Columns"),
    terms: t("Terim listesi", "List of terms"),
    code: t("Kod", "Code"),
    math: t("Formül", "Formula"),
  };
  const kind = kindOf(looks);
  const names: Record<string, string> = {
    image: t("Görsel", "Picture"),
    figure: t("Görsel", "Picture"),
    outline: t("İçindekiler", "Table of contents"),
    divider: t("Ayırıcı çizgi", "Dividing line"),
    bibliography: t("Kaynakça", "List of sources"),
  };
  if (/^(circle|rect|line|polygon|rotate)$/.test(looks.name ?? "")) return t("Şekil", "Shape");
  const known = KINDS().find(([id]) => id === kind)?.[1] ?? others[kind];
  return known ?? names[looks.name ?? ""] ?? t("Typst komutu", "Typst command");
};

const Swatches = ({
  id,
  list,
  now,
  take,
}: {
  id: string;
  list: string[][];
  now?: unknown;
  take: (colour: string) => void;
}) => (
  <div class="swatches">
    {list.map(([colour = "", name]) => (
      <button
        key={colour}
        type="button"
        data-do={id}
        data-value={colour}
        style={{ "--it": colour }}
        title={name}
        aria-label={name}
        aria-pressed={now === colour}
        onClick={() => take(colour)}
      />
    ))}
  </div>
);

function ColourPop({ looks, run, isShort }: Props & { isShort?: boolean }) {
  const { color, highlight } = looks?.marks ?? {};
  return (
    <Pop
      kind="opens"
      label={
        <span class="ink" style={typeof color === "string" ? { "--it": color } : undefined}>
          A<span class="sr"> {t("Renkler", "Colours")}</span>
        </span>
      }
    >
      {(close) => {
        const take = (name: string, value: string | null) => {
          close();
          run(name, value);
        };
        return (
          <div class="colours">
            <h2>{t("Yazının rengi", "Colour of the text")}</h2>
            <Swatches id="color" list={COLOURS()} now={color} take={(it) => take("color", it)} />
            <div class="pair">
              <label>
                {t("Başka renk", "Another colour")}
                <input
                  type="color"
                  value={typeof color === "string" ? color : "#268455"}
                  onChange={(event) => take("color", event.currentTarget.value)}
                />
              </label>
              <button type="button" data-do="no-color" disabled={!color} onClick={() => take("color", null)}>
                {t("Rengi kaldır", "No colour")}
              </button>
            </div>
            {!isShort && (
              <>
                <h2>{t("Vurgunun rengi", "Colour of the highlight")}</h2>
                <Swatches id="marker" list={MARKERS()} now={highlight} take={(it) => take("highlight", it)} />
                <div class="pair">
                  <button type="button" data-do="own-marker" onClick={() => take("highlight", "")}>
                    {t("Sitenin rengi", "The site's colour")}
                  </button>
                  <button
                    type="button"
                    data-do="no-marker"
                    disabled={highlight === undefined}
                    onClick={() => take("highlight", null)}
                  >
                    {t("Vurguyu kaldır", "No highlight")}
                  </button>
                </div>
              </>
            )}
          </div>
        );
      }}
    </Pop>
  );
}

function MarkButtons({ looks, run }: Props) {
  const { marks = {} } = looks ?? {};
  const isOff = !looks || looks.isPicked;
  const list: [string, string, ComponentChildren][] = [
    ["strong", t("Kalın (Ctrl B)", "Bold (Ctrl B)"), <b>{t("K", "B")}</b>],
    ["emph", t("Eğik (Ctrl I)", "Italic (Ctrl I)"), <em>{t("E", "I")}</em>],
    ["underline", t("Altı çizili (Ctrl U)", "Underlined (Ctrl U)"), <u>{t("A", "U")}</u>],
    ["strike", t("Üstü çizili", "Struck through"), <s>S</s>],
    ["highlight", t("Vurgulu", "Highlighted"), <mark>{t("V", "H")}</mark>],
    ["code", t("Kod yazısı", "Code"), <code>{"{}"}</code>],
  ];
  return (
    <>
      {list.map(([id, name, sign]) => (
        <Do
          key={id}
          id={id}
          name={name}
          isOn={marks[id] !== undefined}
          disabled={isOff}
          onClick={() => run(id)}
        >
          {sign}
        </Do>
      ))}
    </>
  );
}

function LinkPop({ looks, run, pages, path }: Props & { pages: Page[]; path: string }) {
  const link = looks?.marks.link;
  return (
    <Pop
      kind="opens link"
      label={
        <>
          <Sign d={SIGNS.link} />
          <span class="sr">{t("Bağlantı (Ctrl K)", "Link (Ctrl K)")}</span>
        </>
      }
    >
      {(close) => {
        const take = (value: object | null) => {
          close();
          run("link", value);
        };
        return (
          <>
            {typeof link === "string" && (
              <p class="pair">
                <span class="now">{link.replace(/^typeset-page:/, "")}</span>
                <button type="button" data-do="no-link" onClick={() => take(null)}>
                  {t("Bağlantıyı kaldır", "Remove the link")}
                </button>
              </p>
            )}
            <PagePicker
              pages={pages}
              take={(page) => take({ to: `typeset-page:${pathFrom(path, page.path, "")}`, text: titleOf(page) })}
              outside={(to) => take({ to })}
            />
          </>
        );
      }}
    </Pop>
  );
}

// ---- The strip. ----

export function Strip(
  props: Props & { pages: Page[]; path: string; folder: string; citing: Citing; note: () => void; isSmall: boolean },
) {
  const { looks, run, isSmall } = props;
  const { marks = {}, align } = looks ?? {};
  const isText = looks !== null && !looks.isPicked;
  const isInTable = looks?.cell !== undefined;
  const canTurn = isText && !isInTable && looks.kind !== "terms";
  const canAlign = looks !== null && !isInTable && !["list", "terms", "quote", "box", "code"].includes(looks.kind);
  const kind = looks && kindOf(looks);
  const turn = (to: unknown) => run("turn", to);
  const isListed = kind === "list" || kind === "numbers";
  return (
    <div class="strip" role="toolbar" aria-label={t("Biçim ve ekleme", "Format and insert")}>
      <div class="g">
        <Pop kind="opens kinds" label={nameOf(looks)}>
          {(close) => (
            <div class="kinds">
              {!canTurn && (
                <p class="soft">
                  {t("Türü değişen yalnızca yazılardır. Önce bir yazıya tıklayın.", "Only texts change their kind. Click one first.")}
                </p>
              )}
              {KINDS().map(([id, name, to]) => (
                <button
                  key={id}
                  type="button"
                  data-do="turn"
                  data-value={id}
                  class={`as-${id}`}
                  aria-pressed={kind === id}
                  disabled={!canTurn}
                  onClick={() => {
                    close();
                    turn(to);
                  }}
                >
                  {name}
                </button>
              ))}
              {canTurn && kind === "box" && (
                <Swatches
                  id="box"
                  list={BOXES()}
                  take={(box) => {
                    close();
                    turn({ box });
                  }}
                />
              )}
            </div>
          )}
        </Pop>
      </div>
      <div class="g">
        <MarkButtons {...props} />
        <ColourPop {...props} />
        <LinkPop {...props} />
        <Pop
          kind="opens more"
          label={
            <>
              <span aria-hidden="true">
                x<sup>2</sup>
              </span>
              <span class="sr">{t("Öteki biçimler", "Other looks")}</span>
            </>
          }
        >
          {(close) => {
            const take = (name: string, value?: unknown) => {
              close();
              run(name, value);
            };
            const others: [string, string, ComponentChildren][] = [
              ["super", t("Üst simge", "Superscript"), <>x<sup>2</sup></>],
              ["sub", t("Alt simge", "Subscript"), <>x<sub>2</sub></>],
              ["overline", t("Üst çizgi", "Line above"), <span class="over">A</span>],
              ["smallcaps", t("Küçük boy büyük harf", "Small capitals"), <span class="caps">Kk</span>],
              ["upper", t("HEPSİ BÜYÜK HARF", "ALL CAPITALS"), "AA"],
              ["lower", t("hepsi küçük harf", "all small letters"), "aa"],
            ];
            return (
              <div class="kinds">
                {others.map(([id, name, sign]) => (
                  <button
                    key={id}
                    type="button"
                    data-do={id}
                    aria-pressed={marks[id] !== undefined}
                    disabled={!isText}
                    onClick={() => take(id)}
                  >
                    <span class="eg">{sign}</span>
                    {name}
                  </button>
                ))}
                <h2>{t("Yazının boyu", "Size of the text")}</h2>
                <div class="pair">
                  {SIZES().map(([size, name]) => (
                    <button
                      key={name}
                      type="button"
                      data-do="size"
                      data-value={size ?? ""}
                      aria-pressed={(marks.size ?? null) === size}
                      disabled={!isText}
                      onClick={() => take("size", size)}
                    >
                      {name}
                    </button>
                  ))}
                </div>
              </div>
            );
          }}
        </Pop>
        <Do id="clear" name={t("Biçimi temizle", "Clear the looks")} disabled={!isText} onClick={() => run("clear")}>
          <Sign d={SIGNS.clear} />
        </Do>
      </div>
      <div class="g">
        {(
          [
            ["left", t("Sola yasla", "Align left")],
            ["center", t("Ortala", "Centre")],
            ["right", t("Sağa yasla", "Align right")],
            ["justify", t("İki yana yasla", "Justify")],
          ] as const
        ).map(([id, name]) => (
          <Do
            key={id}
            id={id}
            name={name}
            isOn={canAlign && (align ?? "left") === id}
            disabled={!canAlign || (id === "justify" && looks?.kind !== "text")}
            onClick={() => run("align", id === "left" ? null : id)}
          >
            <Sign d={SIGNS[id]} />
          </Do>
        ))}
      </div>
      <div class="g">
        {(
          [
            ["list", t("Liste", "List"), false],
            ["numbers", t("Numaralı liste", "Numbered list"), true],
          ] as const
        ).map(([id, name, ordered]) => (
          <Do
            key={id}
            id={id}
            name={name}
            isOn={kind === id}
            disabled={!canTurn}
            onClick={() => turn(kind === id ? "text" : { item: { depth: 0, ordered } })}
          >
            <Sign d={SIGNS[id]} />
          </Do>
        ))}
        <Do
          id="outdent"
          name={t("Dışarı al (Shift Tab)", "Move out (Shift Tab)")}
          disabled={!isListed || !looks?.item?.depth}
          onClick={() => run("outdent")}
        >
          <Sign d={SIGNS.outdent} />
        </Do>
        <Do id="indent" name={t("İçeri al (Tab)", "Move in (Tab)")} disabled={!isListed} onClick={() => run("indent")}>
          <Sign d={SIGNS.indent} />
        </Do>
      </div>
      <div class="g">
        <Pop
          kind="opens foot"
          label={
            <>
              <Sign d={SIGNS.foot} />
              <span class="sr">{t("Dipnot", "Footnote")}</span>
            </>
          }
        >
          {(close) =>
            isText ? (
              <FootnoteForm
                take={(atom) => {
                  close();
                  run("atom", atom);
                }}
              />
            ) : (
              <NeedsPlace />
            )
          }
        </Pop>
        <Pop
          kind="opens cite"
          label={
            <>
              <Sign d={SIGNS.cite} />
              <span class="sr">{t("Kaynak göster", "Cite a source")}</span>
            </>
          }
        >
          {(close) =>
            isText ? (
              <SourcePicker
                citing={props.citing}
                take={(key, file) => {
                  close();
                  props.citing.cite(key, file);
                }}
              />
            ) : (
              <NeedsPlace />
            )
          }
        </Pop>
        <Pop
          kind="opens sum"
          label={
            <>
              <i aria-hidden="true">Σ</i>
              <span class="sr">{t("Satır içi formül", "Formula in the line")}</span>
            </>
          }
        >
          {(close) =>
            isText ? (
              <FormulaForm
                start=""
                button={t("Ekle", "Insert")}
                take={(formula) => {
                  close();
                  run("atom", `$${formula}$`);
                }}
              />
            ) : (
              <NeedsPlace />
            )
          }
        </Pop>
      </div>
      {isSmall && looks && <Tools {...props} />}
      <div class="g last">
        <Pop kind="opens add" end label={<>+ {t("Ekle", "Insert")}</>}>
          {(close) => <AddMenu {...props} close={close} />}
        </Pop>
      </div>
    </div>
  );
}
const NeedsPlace = () => (
  <p class="soft">{t("Önce yazıda, geleceği yere tıklayın.", "First click in the text where it should go.")}</p>
);

/** Over a selection: what is used most. */
export function Bubble({ looks, run, frame, ...rest }: Props & { frame: DOMRect; pages: Page[]; path: string }) {
  if (!looks?.isRange || looks.isHeld || looks.atom || !looks.box) return null;
  const { left, right, top, bottom } = looks.box;
  if (bottom < 0 || top > frame.height) return null;
  const x = Math.max(6, Math.min(frame.width - 420, (left + right) / 2 - 205));
  const y = top > 56 ? top - 50 : Math.min(bottom + 10, frame.height - 50);
  return (
    <div
      class="bubble"
      role="toolbar"
      aria-label={t("Seçilen yazı", "The selected text")}
      style={{ left: `${frame.left + x}px`, top: `${frame.top + y}px` }}
    >
      <MarkButtons looks={looks} run={run} />
      <ColourPop looks={looks} run={run} isShort />
      <LinkPop looks={looks} run={run} {...rest} />
      <Do id="clear" name={t("Biçimi temizle", "Clear the looks")} onClick={() => run("clear")}>
        <Sign d={SIGNS.clear} />
      </Do>
    </div>
  );
}

/** What can be done with the whole part. */
export function Tools({ looks, run, source }: Props & { source?: () => void }) {
  if (!looks) return null;
  return (
    <div class="tools" role="toolbar" aria-label={t("Bu parça", "This part")}>
      {looks.cell !== undefined && (
        <Pop
          kind="opens cells"
          end
          label={
            <>
              <Sign d={SIGNS.table} />
              <span class="sr">{t("Satır ve sütunlar", "Rows and columns")}</span>
            </>
          }
        >
          {(close) => (
            <CellMenu
              looks={looks}
              run={(name, value) => {
                close();
                run(name, value);
              }}
            />
          )}
        </Pop>
      )}
      {looks.item?.ordered && (
        <Pop
          kind="opens counts"
          end
          label={
            <>
              <span class="typ">{looks.numbering ?? "1."}</span>
              <span class="sr">{t("Numara biçimi", "How it counts")}</span>
            </>
          }
        >
          {(close) => (
            <CountMenu
              looks={looks}
              run={(name, value) => {
                close();
                run(name, value);
              }}
            />
          )}
        </Pop>
      )}
      <Do id="up" name={t("Yukarı taşı", "Move up")} onClick={() => run("move", "up")}>
        <Sign d={SIGNS.up} />
      </Do>
      <Do id="down" name={t("Aşağı taşı", "Move down")} onClick={() => run("move", "down")}>
        <Sign d={SIGNS.down} />
      </Do>
      <Do id="copy" name={t("Çoğalt", "Duplicate")} onClick={() => run("copy")}>
        <Sign d={SIGNS.copy} />
      </Do>
      <Do id="remove" name={t("Sil", "Delete")} onClick={() => run("remove")}>
        <Sign d={SIGNS.remove} />
      </Do>
      {source && looks.start !== undefined && (
        <Do id="source" name={t("Typst olarak düzenle", "Edit as Typst")} onClick={source}>
          <span class="typ">Typ</span>
        </Do>
      )}
    </div>
  );
}

/** What can be done with a cell, its row and column, and the lines. */
function CellMenu({ looks, run }: { looks: Looks; run: Run }) {
  const [to, setTo] = useState("cell");
  const { span, lines } = looks;
  const items: [string, string, boolean?][] = [
    ["row-before", t("Üste satır ekle", "Add a row above")],
    ["row-after", t("Alta satır ekle", "Add a row below")],
    ["column-before", t("Sola sütun ekle", "Add a column on the left")],
    ["column-after", t("Sağa sütun ekle", "Add a column on the right")],
    ["row-remove", t("Bu satırı sil", "Delete this row")],
    ["column-remove", t("Bu sütunu sil", "Delete this column")],
    ["merge-right", t("Sağdakiyle birleştir", "Merge with the right one"), !span?.right],
    ["merge-down", t("Alttakiyle birleştir", "Merge with the one below"), !span?.down],
    ["split", t("Hücreyi ayır", "Split the cell"), !span || span.columns * span.rows === 1],
  ];
  return (
    <div class="kinds cell-menu">
      <div class="cell-doing">
        {items.map(([id, name, isOff]) => (
          <button key={id} type="button" data-do={id} disabled={isOff} onClick={() => run("cells", id)}>
            {name}
          </button>
        ))}
      </div>
      <h2>{t("Arka plan rengi", "Colour behind it")}</h2>
      <div class="pair">
        {(
          [
            ["cell", t("Hücre", "Cell")],
            ["row", t("Satır", "Row")],
            ["column", t("Sütun", "Column")],
          ] as const
        ).map(([id, name]) => (
          <button key={id} type="button" data-to={id} aria-pressed={to === id} onClick={() => setTo(id)}>
            {name}
          </button>
        ))}
      </div>
      <Swatches id="cell-fill" list={BOXES()} now={span?.fill} take={(color) => run("cells", { fill: { color, to } })} />
      <div class="pair">
        <button type="button" data-do="no-fill" onClick={() => run("cells", { fill: { color: null, to } })}>
          {t("Rengi kaldır", "No colour")}
        </button>
      </div>
      {looks.kind === "table" && (
        <>
          <h2>{t("Tablonun çizgileri", "Lines of the table")}</h2>
          <div class="pair">
            {(
              [
                ["theme", t("Sitenin", "The site's")],
                ["all", t("Hepsi", "All")],
                ["rows", t("Yatay", "Between rows")],
                ["none", t("Çizgisiz", "None")],
              ] as const
            ).map(([id, name]) => (
              <button key={id} type="button" data-lines={id} aria-pressed={lines === id} onClick={() => run("cells", { lines: id })}>
                {name}
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

/** How a list with numbers counts, and from which number on. */
function CountMenu({ looks, run }: { looks: Looks; run: Run }) {
  const { numbering = "1.", item } = looks;
  const [first, setFirst] = useState(item?.first ?? 1);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        run("numbers", { numbering, first });
      }}
    >
      <h2>{t("Numara biçimi", "How it counts")}</h2>
      <div class="pair">
        {["1.", "1)", "a.", "a)", "A.", "i.", "I."].map((it) => (
          <button key={it} type="button" data-count={it} aria-pressed={numbering === it} onClick={() => run("numbers", { numbering: it, first })}>
            {it}
          </button>
        ))}
      </div>
      <div class="pair">
        <label>
          {t("Kaçtan başlasın?", "Start with")}
          <input
            class="input"
            type="number"
            name="first"
            min={1}
            max={9999}
            required
            value={first}
            onInput={(event) => setFirst(event.currentTarget.valueAsNumber || 1)}
          />
        </label>
        <button class="btn small first">{t("Uygula", "Apply")}</button>
      </div>
    </form>
  );
}

// ---- Putting something in. ----

const typstPart = (text: string) => [{ kind: "typst", runs: [{ text }] }];
const quoted = (text: string) => text.replace(/["\\]/g, "\\$&");

function AddMenu({
  run,
  pages,
  path,
  folder,
  looks,
  citing,
  note,
  close,
}: Props & { pages: Page[]; path: string; folder: string; citing: Citing; note: () => void; close: () => void }) {
  const [text, setText] = useState("");
  const [step, setStep] = useState("");
  const start = (kind: unknown) => () => {
    close();
    run("start", kind);
  };
  const put = (typst: string) => {
    close();
    run("insert", typstPart(typst));
  };
  const [writing, pictures, code, going] = [
    t("Yazı", "Text"),
    t("Görsel ve tablo", "Pictures and tables"),
    t("Kod ve formül", "Code and formulas"),
    t("Gezinme", "Finding the way"),
  ];
  const term = t("Terim", "Term");
  const meaning = t("Ne demek olduğu", "What it means");
  /** Its group, its id, its name, what it is for, and what it does or opens. */
  const all: [string, string, string, string, (() => void) | null][] = [
    [writing, "text", t("Metin", "Text"), t("Yeni bir paragraf", "A new paragraph"), start("text")],
    [writing, "heading1", t("Bölüm başlığı", "Section heading"), t("Büyük başlık", "A large heading"), start({ heading: 1 })],
    [writing, "heading2", t("Alt başlık", "Subheading"), t("Bölümün içinde", "Inside a section"), start({ heading: 2 })],
    [writing, "heading3", t("Küçük başlık", "Small heading"), t("En küçüğü", "The smallest"), start({ heading: 3 })],
    [writing, "quote", t("Alıntı", "Quotation"), t("Başkasının sözü", "Somebody else's words"), start("quote")],
    [writing, "box", t("Renkli kutu", "Coloured box"), t("Not, ipucu, uyarı", "A note, a hint, a warning"), null],
    [writing, "list", t("Liste", "List"), t("Noktalı maddeler", "Items with dots"), start({ item: { depth: 0, ordered: false } })],
    [writing, "numbers", t("Numaralı liste", "Numbered list"), t("Sıralı adımlar", "Steps in order"), start({ item: { depth: 0, ordered: true } })],
    [writing, "terms", t("Terim listesi", "List of terms"), t("Söz ve açıklaması", "A word and what it means"), () => put(`/ ${term}: ${meaning}`)],
    [writing, "divider", t("Ayırıcı çizgi", "Dividing line"), t("İki bölümün arasına", "Between two parts"), () => put("#divider()")],
    [
      writing,
      "note",
      t("Kendine not", "Note to yourself"),
      t("Yayımlanmaz, yalnız siz görürsünüz", "Not published, only you see it"),
      () => {
        close();
        note();
      },
    ],
    [pictures, "picture", t("Görsel", "Picture"), t("Siteden ya da bilgisayardan", "From the site or this computer"), null],
    [pictures, "table", t("Tablo", "Table"), t("Satır ve sütun seçilir", "Choose its rows and columns"), null],
    [pictures, "columns", t("Yan yana sütunlar", "Columns"), t("İki yazı yan yana", "Two texts side by side"), () => put("#grid(columns: (1fr, 1fr), gutter: 1.5em)[][]")],
    [pictures, "shape", t("Şekil", "Shape"), t("Daire, dikdörtgen, çizgi, ok", "Circle, rectangle, line, arrow"), null],
    [code, "code", t("Kod", "Code"), t("Program parçası", "A piece of a program"), () => put("```\n\n```")],
    [code, "formula", t("Formül", "Formula"), t("Kendi satırında ya da yazıda", "On its own line or in the text"), null],
    [code, "typst", t("Typst komutu", "Typst command"), t("Bilenler için", "For those who know it"), null],
    [going, "link", t("Sayfa bağlantısı", "Link to a page"), t("Sitenin başka sayfasına", "To another page of the site"), null],
    [going, "cite", t("Kaynak göster", "Cite a source"), t("Kitap, makale, web sayfası", "A book, an article, a web page"), null],
    [going, "contents", t("İçindekiler", "Table of contents"), t("Başlıklardan kendisi olur", "Made of the headings"), () => put("#outline()")],
  ];
  const wanted = low(text.trim().replace(/^\//, ""));
  const found = all.filter(([group, id, name, hint]) => low(`${name} ${hint} ${group} ${id}`).includes(wanted));
  const groups = [...new Set(found.map(([group]) => group))];
  const choose = ([, id, , , act]: (typeof all)[number]) => (act ? act() : setStep(id));
  if (step) {
    const isText = looks && !looks.isPicked;
    return (
      <div class="add-step" data-step={step}>
        <button type="button" class="act" onClick={() => setStep("")}>
          ← {all.find(([, id]) => id === step)?.[2]}
        </button>
        {step === "box" && <Swatches id="box" list={BOXES()} take={(box) => start({ box })()} />}
        {step === "picture" && (
          <PicturePicker
            folder={folder}
            take={(picture) => picture && put(`#image("${quoted(pathFrom(path, picture, ""))}", alt: "")`)}
          />
        )}
        {step === "table" && (
          <TablePicker
            take={(columns, rows) => {
              const row = Array.from({ length: columns }, () => "[]").join(", ");
              const others = `  ${row},\n`.repeat(rows - 1);
              put(`#table(\n  columns: ${columns},\n  table.header(${row}),\n${others})`);
            }}
          />
        )}
        {step === "formula" && (
          <FormulaPicker
            take={(formula, isBlock) => {
              if (isBlock || !isText) return put(`$ ${formula} $`);
              close();
              run("atom", `$${formula}$`);
            }}
          />
        )}
        {step === "shape" && (
          <div class="shapes">
            {SHAPES().map(([kind, name, sign]) => (
              <button key={kind} type="button" data-shape={kind} onClick={() => put(shapeAs(newShape(kind)))}>
                <Sign d={sign} />
                {name}
              </button>
            ))}
          </div>
        )}
        {step === "cite" &&
          (isText ? (
            <SourcePicker
              citing={citing}
              take={(key, file) => {
                close();
                citing.cite(key, file);
              }}
            />
          ) : (
            <NeedsPlace />
          ))}
        {step === "typst" && <SourceForm start="" button={t("Ekle", "Insert")} take={put} />}
        {step === "link" &&
          (isText ? (
            <PagePicker
              pages={pages}
              take={(page) => {
                close();
                run("link", { to: `typeset-page:${pathFrom(path, page.path, "")}`, text: titleOf(page) });
              }}
            />
          ) : (
            <NeedsPlace />
          ))}
      </div>
    );
  }
  return (
    <form
      class="adding"
      onSubmit={(event) => {
        event.preventDefault();
        if (found[0]) choose(found[0]);
      }}
    >
      <input
        class="input"
        value={text}
        placeholder={t("Ne eklensin?", "What should be put in?")}
        aria-label={t("Eklenecekleri ara", "Search what can be put in")}
        autocomplete="off"
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <div class="add-list">
        {groups.map((group) => (
          <section key={group}>
            <h2>{group}</h2>
            {found
              .filter(([own]) => own === group)
              .map((it) => (
                <button key={it[1]} type="button" data-add={it[1]} onClick={() => choose(it)}>
                  <b>{it[2]}</b>
                  <small>{it[3]}</small>
                </button>
              ))}
          </section>
        ))}
        {!found.length && <p class="soft">{t("Böyle bir şey yok.", "There is nothing like that.")}</p>}
      </div>
    </form>
  );
}

// ---- Forms. ----

const send = (event: KeyboardEvent) => {
  if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey)) return;
  event.preventDefault();
  (event.currentTarget as HTMLTextAreaElement).form?.requestSubmit();
};

function SourceForm({ start, button, take }: { start: string; button: string; take: (typst: string) => void }) {
  const [text, setText] = useState(start);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (text.trim()) take(text);
      }}
    >
      <textarea
        class="input mono"
        rows={Math.min(14, Math.max(4, text.split("\n").length + 1))}
        value={text}
        aria-label={t("Typst metni", "Typst text")}
        spellcheck={false}
        onKeyDown={send}
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <button class="btn small first">{button}</button>
    </form>
  );
}

/** The text of a new thing is written at once. */
const useFirst = <T extends HTMLElement>(isNew: boolean) => {
  const field = useRef<T>(null);
  useEffect(() => {
    if (isNew) field.current?.focus({ preventScroll: true });
  }, []);
  return field;
};

function FormulaForm({ start, button, take }: { start: string; button: string; take: (formula: string) => void }) {
  const [text, setText] = useState(start);
  const field = useFirst<HTMLInputElement>(!start);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (text.trim()) take(text.trim());
      }}
    >
      <input
        ref={field}
        class="input mono"
        value={text}
        placeholder="a^2 + b^2"
        aria-label={t("Formül", "Formula")}
        spellcheck={false}
        autocomplete="off"
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <Shown markup={text.trim() && `$${text.trim()}$`} />
      <Signs field={() => field.current} />
      <button class="btn small first">{button}</button>
    </form>
  );
}

function FootnoteForm({ start = "", take }: { start?: string; take: (atom: string) => void }) {
  const [text, setText] = useState(start);
  const field = useFirst<HTMLTextAreaElement>(!start);
  return (
    <form
      class="picking"
      onSubmit={(event) => {
        event.preventDefault();
        if (text.trim()) void asTypst(text.trim()).then((it) => take(`#footnote[${it}]`));
      }}
    >
      <textarea
        ref={field}
        class="input"
        rows={3}
        value={text}
        placeholder={t("Dipnotun yazısı", "The text of the footnote")}
        aria-label={t("Dipnotun yazısı", "The text of the footnote")}
        onKeyDown={send}
        onInput={(event) => setText(event.currentTarget.value)}
      />
      <button class="btn small first">{start ? t("Değiştir", "Change") : t("Ekle", "Insert")}</button>
    </form>
  );
}

// ---- The panel of a part. ----

const STRING = String.raw`"((?:[^"\\]|\\.)*)"`;
const PICTURE = new RegExp(
  String.raw`^image\(\s*${STRING}((?:\s*,\s*(?:alt:\s*"(?:[^"\\]|\\.)*"|width:\s*[\d.]+%))*)\s*,?\s*\)$`,
);
const LABEL = /\s*<[\p{L}\p{N}_:.-]+>$/u;
interface Picture {
  file: string;
  alt: string;
  width: string;
  /** Typst; not there in a picture without one. */
  caption?: string;
  label: string;
}
/** `#image(…)`, alone or in a figure with a caption. */
function pictureIn(source: string): Picture | undefined {
  const label = LABEL.exec(source)?.[0] ?? "";
  const text = source.slice(1, source.length - label.length).trim();
  const figure = /^figure\(\s*(image\([\s\S]*?\))\s*,\s*caption:\s*\[([\s\S]*)\]\s*,?\s*\)$/.exec(text);
  const image = PICTURE.exec(figure?.[1] ?? text);
  if (!image) return undefined;
  const plain = (text = "") => text.replace(/\\(["\\])/g, "$1");
  return {
    file: plain(image[1]),
    alt: plain(new RegExp(`alt:\\s*${STRING}`).exec(image[2] ?? "")?.[1]),
    width: /width:\s*([\d.]+)%/.exec(image[2] ?? "")?.[1] ?? "",
    caption: figure?.[2]?.trim(),
    label,
  };
}
function pictureAs({ file, alt, width, caption, label }: Picture) {
  const image = `image("${quoted(file)}", alt: "${quoted(alt)}"${width ? `, width: ${width}%` : ""})`;
  return caption ? `#figure(${image}, caption: [${caption}])${label}` : `#${image}`;
}
const CODE = /^(`{3,})([^\s`]*)[^\S\n]*\n([\s\S]*?)\n?[^\S\n]*\1$/;
const MATH = /^\$\s([\s\S]*)\s\$(\s*<[\p{L}\p{N}_:.-]+>)?$/u;

/** What is around a part that stands in the middle or on the right. */
const AROUND = /^(#align\(\w+\)\[\s*)([\s\S]*?)(\s*\])$/;

/**
 * The part that is chosen, with what it is made of. `isSource`: as Typst,
 * whatever it is.
 */
export function PartPanel({
  looks,
  source,
  isSource,
  run,
  path,
  folder,
  citing,
  close,
}: Props & {
  source: string;
  isSource: boolean;
  path: string;
  folder: string;
  citing: Citing;
  close: () => void;
}) {
  const [before = "", inner = source, after = ""] =
    (!isSource && looks?.align && AROUND.exec(source)?.slice(1)) || [];
  /** What this panel wrote last: anything else is news. */
  const mine = useRef(inner);
  const timer = useRef(0);
  const waiting = useRef<(() => void) | undefined>(undefined);
  const formula = useRef<HTMLTextAreaElement>(null);
  const [round, setRound] = useState(0);
  useEffect(() => {
    if (inner === mine.current) return;
    mine.current = inner;
    clearTimeout(timer.current);
    waiting.current = undefined;
    setRound((round) => round + 1);
  }, [inner]);
  // Who goes on elsewhere at once has written this all the same.
  useEffect(
    () => () => {
      clearTimeout(timer.current);
      waiting.current?.();
    },
    [],
  );
  const write = (typst: string, wait = 500) => {
    clearTimeout(timer.current);
    waiting.current = () => {
      waiting.current = undefined;
      if (typst === mine.current) return;
      mine.current = typst;
      run("write", { start: looks?.start, text: before + typst + after });
    };
    timer.current = window.setTimeout(() => waiting.current?.(), wait);
  };
  if (!looks) return null;
  const { atom } = looks;
  let form: ComponentChildren;
  let title = nameOf(looks);
  if (atom !== undefined) {
    const sum = /^\$([^\s][\s\S]*)\$$/.exec(atom)?.[1];
    const footnote = /^#footnote\[([\s\S]*)\]$/.exec(atom)?.[1];
    title = sum
      ? t("Formül", "Formula")
      : footnote !== undefined
        ? t("Dipnot", "Footnote")
        : CITE.test(atom)
          ? t("Kaynak", "Source")
          : t("Typst komutu", "Typst command");
    const command = (
      <SourceForm key={atom} start={atom} button={t("Değiştir", "Change")} take={(it) => run("atom", it.trim())} />
    );
    form = sum ? (
      <FormulaForm key={atom} start={sum} button={t("Değiştir", "Change")} take={(it) => run("atom", `$${it}$`)} />
    ) : footnote !== undefined ? (
      <Footnote typst={footnote} run={run} />
    ) : CITE.test(atom) ? (
      <CitePanel key={atom} atom={atom} citing={citing} take={(it) => run("atom", it)} other={command} />
    ) : (
      command
    );
  } else {
    const picture = isSource ? undefined : pictureIn(inner);
    const code = isSource ? undefined : CODE.exec(inner);
    const math = isSource ? undefined : MATH.exec(inner);
    const shape = isSource ? undefined : shapeIn(inner);
    if (picture) form = <PictureForm key={round} start={picture} write={write} path={path} folder={folder} />;
    else if (code) form = <CodeForm key={round} language={code[2] ?? ""} text={code[3] ?? ""} write={write} />;
    else if (shape) form = <ShapeForm key={round} start={shape} write={write} colours={COLOURS()} />;
    else if (looks.name === "bibliography" && !isSource) {
      form = <ListPanel key={round} source={inner} citing={citing} write={write} />;
    } else if (math) {
      form = (
        <>
        <label>
          {t("Formül", "Formula")}
          <textarea
            key={round}
            ref={formula}
            class="input mono"
            rows={2}
            spellcheck={false}
            onInput={(event) => {
              const text = event.currentTarget.value.trim();
              if (text) write(`$ ${text} $${math[2] ?? ""}`);
            }}
          >
            {math[1]?.trim()}
          </textarea>
        </label>
        <Signs field={() => formula.current} />
        </>
      );
    } else if (looks.name === "outline" || looks.name === "divider") {
      form = (
        <p class="soft">
          {looks.name === "outline"
            ? t("Başlıklardan kendisi oluşur ve onlarla değişir.", "It is made of the headings and follows them.")
            : t("Burada bir çizgi var; taşıyabilir ya da silebilirsiniz.", "There is a line here; you can move or delete it.")}
        </p>
      );
    } else {
      form = (
        <SourceForm
          key={source}
          start={source}
          button={t("Uygula", "Apply")}
          take={(it) => {
            if (isSource) close();
            run("write", { start: looks.start, text: it });
          }}
        />
      );
    }
  }
  return (
    <section class="part" aria-label={title}>
      <header>
        <h2>{title}</h2>
        <button type="button" class="close" aria-label={t("Kapat", "Close")} onClick={close}>
          <Sign d="M4 4l8 8M12 4l-8 8" />
        </button>
      </header>
      {form}
    </section>
  );
}

function Footnote({ typst, run }: { typst: string; run: Run }) {
  const [words, setWords] = useState<string | null>();
  useEffect(() => {
    let isLast = true;
    asWords(typst).then(
      (words) => isLast && setWords(words ?? null),
      () => isLast && setWords(null),
    );
    return () => {
      isLast = false;
    };
  }, [typst]);
  if (words === undefined) return null;
  if (words === null) {
    return (
      <SourceForm key={typst} start={typst} button={t("Değiştir", "Change")} take={(it) => run("atom", `#footnote[${it.trim()}]`)} />
    );
  }
  return <FootnoteForm key={typst} start={words} take={(atom) => run("atom", atom)} />;
}

function CodeForm({ language, text, write }: { language: string; text: string; write: (typst: string) => void }) {
  const now = useRef({ language, text });
  const change = (more: Partial<typeof now.current>) => {
    Object.assign(now.current, more);
    const longest = Math.max(2, ...(now.current.text.match(/`+/g) ?? []).map((it) => it.length));
    const fence = "`".repeat(longest + 1);
    write(`${fence}${now.current.language}\n${now.current.text}\n${fence}`);
  };
  return (
    <>
      <label>
        {t("Dil", "Language")}
        <input
          class="input mono"
          defaultValue={language}
          placeholder="python, rust, js"
          list="code-languages"
          autocomplete="off"
          spellcheck={false}
          onInput={(event) => change({ language: event.currentTarget.value.replace(/[\s`]/g, "") })}
        />
        <datalist id="code-languages">
          {"bash c cpp css go html java js json kotlin lua php python ruby rust sql swift toml ts typ xml yaml"
            .split(" ")
            .map((it) => (
              <option key={it} value={it} />
            ))}
        </datalist>
      </label>
      <label>
        {t("Kod", "Code")}
        <textarea
          class="input mono"
          rows={Math.min(12, Math.max(5, text.split("\n").length + 1))}
          spellcheck={false}
          onInput={(event) => change({ text: event.currentTarget.value })}
        >
          {text}
        </textarea>
      </label>
    </>
  );
}

function PictureForm({
  start,
  write,
  path,
  folder,
}: {
  start: Picture;
  write: (typst: string, wait?: number) => void;
  path: string;
  folder: string;
}) {
  const now = useRef(start);
  const [width, setWidth] = useState(start.width);
  const [isChoosing, setChoosing] = useState(false);
  /** The caption's words; null if there is more than words in it. */
  const [words, setWords] = useState<string | null>();
  useEffect(() => {
    asWords(start.caption ?? "").then(
      (words) => setWords(words ?? null),
      () => setWords(null),
    );
  }, []);
  const change = (more: Partial<Picture>, wait?: number) => {
    now.current = { ...now.current, ...more };
    write(pictureAs(now.current), wait);
  };
  if (isChoosing) {
    return (
      <PicturePicker
        folder={folder}
        take={(picture) => {
          setChoosing(false);
          if (picture) change({ file: pathFrom(path, picture, "") }, 0);
        }}
      />
    );
  }
  return (
    <>
      <label>
        {t("Görselde ne var?", "What is in the picture?")}
        <input
          class="input"
          name="alt"
          defaultValue={start.alt}
          placeholder={t("Görmeyenlere okunur", "Read to those who cannot see it")}
          onInput={(event) => change({ alt: event.currentTarget.value })}
        />
      </label>
      {words !== undefined && (
        <label>
          {t("Alt yazı", "Caption")}
          <input
            class="input"
            name="caption"
            defaultValue={words ?? start.caption}
            onInput={(event) => {
              const text = event.currentTarget.value.trim();
              if (words === null) change({ caption: text });
              else void asTypst(text).then((caption) => change({ caption }));
            }}
          />
        </label>
      )}
      <div class="pair" role="group" aria-label={t("Genişlik", "Width")}>
        {[
          ["", t("Kendi boyu", "Its own size")],
          ["100", t("Tam", "Full")],
          ["75", "¾"],
          ["50", "½"],
          ["33", "⅓"],
        ].map(([value = "", name]) => (
          <button
            key={value}
            type="button"
            data-width={value}
            aria-pressed={width === value}
            onClick={() => {
              setWidth(value);
              change({ width: value }, 0);
            }}
          >
            {name}
          </button>
        ))}
      </div>
      <button type="button" class="btn small" onClick={() => setChoosing(true)}>
        {t("Başka görsel seç", "Choose another picture")}
      </button>
    </>
  );
}
