// Typst for CodeMirror: its colours, its indentation, what folds, and
// writing it with less typing.

import {
  autocompletion,
  type Completion,
  type CompletionContext,
  type CompletionResult,
  snippetCompletion,
} from "@codemirror/autocomplete";
import {
  foldService,
  HighlightStyle,
  StreamLanguage,
  type StringStream,
  syntaxHighlighting,
} from "@codemirror/language";
import { Tag } from "@lezer/highlight";

import { t } from "./_store";

// ---- Colours. The markup steps back, the words stay ink. ----

const NAMES = [
  "head",
  "fn",
  "key",
  "str",
  "num",
  "note",
  "emph",
  "bold",
  "sign",
  "math",
  "raw",
  "cite",
] as const;
type Name = (typeof NAMES)[number];
const tags = Object.fromEntries(NAMES.map((name) => [name, Tag.define(name)])) as Record<Name, Tag>;

/** A part of the text and what ends it: a bracket, or the line. */
interface Frame {
  is: "markup" | "code" | "math";
  end: ")" | "]" | "}" | "$" | "line";
}

interface Mode {
  frames: Frame[];
  /** The backquotes that end this raw text. */
  raw: string;
  /** How deep in block comments. */
  comments: number;
  /** After a function in markup: its arguments may follow. */
  called: boolean;
}

const WORD = /^[\p{L}_][\p{L}\p{N}_-]*/u;
const KEYWORDS =
  /^(let|set|show|import|include|if|else|for|in|while|break|continue|return|context|not|and|or|as)(?![\p{L}\p{N}_-])/u;
const VALUES = /^(none|auto|true|false)(?![\p{L}\p{N}_-])/u;
const NUMBER = /^\d+(\.\d+)?(pt|mm|cm|in|em|deg|rad|fr|%)?/;

function raw(stream: StringStream, mode: Mode): Name {
  if (stream.skipTo(mode.raw)) {
    stream.match(mode.raw);
    mode.raw = "";
  } else {
    stream.skipToEnd();
  }
  return "raw";
}

function comment(stream: StringStream, mode: Mode): Name {
  while (mode.comments && !stream.eol()) {
    if (stream.match("/*")) mode.comments += 1;
    else if (stream.match("*/")) mode.comments -= 1;
    else stream.next();
  }
  return "note";
}

const ENDS = { "(": ")", "[": "]", "{": "}" } as const;

/** Opens what a bracket opens: `[` is markup wherever it is, the others are code. */
function open(stream: StringStream, mode: Mode): Name {
  const bracket = stream.next() as keyof typeof ENDS;
  mode.frames.push({ is: bracket === "[" ? "markup" : "code", end: ENDS[bracket] });
  return "sign";
}

function code(stream: StringStream, mode: Mode): Name | null {
  if (stream.eatSpace()) return null;
  if (stream.match(/^"(\\.|[^"\\])*"?/)) return "str";
  if (stream.match(/^[([{]/, false)) return open(stream, mode);
  if (stream.eat("$")) {
    mode.frames.push({ is: "math", end: "$" });
    return "sign";
  }
  if (stream.match(NUMBER)) return "num";
  if (stream.match(KEYWORDS)) return "fn";
  if (stream.match(VALUES)) return "num";
  if (stream.match(WORD)) {
    if (stream.match(/^\s*:(?!=)/, false)) return "key";
    return stream.match(/^[([]/, false) ? "fn" : null;
  }
  if (stream.eat(";") && mode.frames.at(-1)?.end === "line") mode.frames.pop();
  else stream.next();
  return "sign";
}

function math(stream: StringStream): Name {
  if (stream.match(/^"[^"]*"?/)) return "str";
  if (stream.match(/^#[\p{L}][\w-]*/u)) return "fn";
  if (!stream.match(/^[^$"#\\]+/)) {
    stream.eat("\\");
    stream.next();
  }
  return "math";
}

function markup(stream: StringStream, mode: Mode): Name | null {
  const isStart = stream.sol();
  if (isStart && stream.match(/^\s*=+(?=\s)/)) {
    stream.match(/^[^#$<\]]*/);
    return "head";
  }
  if (isStart && stream.match(/^\s*([-+/]|\d+\.)\s/)) return "sign";
  if (stream.eatSpace()) return null;
  if (stream.eat("\\")) {
    stream.next();
    return "sign";
  }
  if (stream.eat("$")) {
    mode.frames.push({ is: "math", end: "$" });
    return "sign";
  }
  if (stream.eat("#")) {
    if (stream.match(KEYWORDS)) {
      mode.frames.push({ is: "code", end: "line" });
      return "fn";
    }
    if (stream.match(/^[\p{L}_][\p{L}\p{N}_-]*(\.[\p{L}_][\p{L}\p{N}_-]*)*/u)) {
      mode.called = true;
      return "fn";
    }
    if (stream.match(/^[([{]/, false)) return open(stream, mode);
    return "sign";
  }
  if (stream.match(/^<[\w:.-]+>/)) return "cite";
  if (stream.match(/^@[\w][\w:.-]*/)) return "cite";
  if (stream.match(/^\*[^\s*][^*]*\*/)) return "bold";
  if (stream.match(/^_[^\s_][^_]*_(?![\p{L}\p{N}])/u)) return "emph";
  if (stream.match(/^[\p{L}\p{N}]+/u)) return null;
  if (stream.eat("[")) {
    mode.frames.push({ is: "markup", end: "]" });
    return "sign";
  }
  stream.next();
  return null;
}

const language = StreamLanguage.define<Mode>({
  name: "typst",
  startState: () => ({ frames: [], raw: "", comments: 0, called: false }),
  copyState: (mode) => ({ ...mode, frames: [...mode.frames] }),
  token(stream, mode) {
    if (mode.raw) return raw(stream, mode);
    if (mode.comments) return comment(stream, mode);
    if (stream.sol()) mode.called = false;
    if (stream.sol() && mode.frames.at(-1)?.end === "line") mode.frames.pop();
    const top = mode.frames.at(-1);
    if (mode.called) {
      mode.called = false;
      // `#link("…")[…]`: one bracket right after the other.
      if (stream.match(/^[([]/, false)) {
        const name = open(stream, mode);
        return name;
      }
    }
    if (top && top.end !== "line" && stream.eat(top.end)) {
      mode.frames.pop();
      mode.called = mode.frames.at(-1)?.is !== "code" && top.end !== "$";
      return "sign";
    }
    if (stream.match(/^\/\/.*/)) return "note";
    if (stream.match("/*")) {
      mode.comments = 1;
      return comment(stream, mode);
    }
    const fence = top?.is === "math" ? null : (stream.match(/^`{3,}|^`/) as RegExpMatchArray | null);
    if (fence) {
      mode.raw = fence[0];
      return raw(stream, mode);
    }
    if (top?.is === "code") return code(stream, mode);
    if (top?.is === "math") return math(stream);
    return markup(stream, mode);
  },
  // By the brackets still open; elsewhere as the line before.
  indent(mode, after, { unit }) {
    const depth = mode.frames.filter(({ end }) => end !== "line" && end !== "$").length;
    if (!depth || mode.raw) return null;
    return Math.max(0, depth - (/^\s*[)\]}]/.test(after) ? 1 : 0)) * unit;
  },
  tokenTable: tags,
  languageData: {
    commentTokens: { line: "//", block: { open: "/*", close: "*/" } },
    closeBrackets: { brackets: ["(", "[", "{", '"', "$"] },
    indentOnInput: /^\s*[)\]}]$/,
  },
});

const colours = HighlightStyle.define(
  NAMES.map((name) => ({ tag: tags[name], class: `ty-${name}` })),
);

// ---- What folds: a section, and a bracket over several lines. ----

const folding = foldService.of((state, from, to) => {
  const line = state.sliceDoc(from, to);
  const level = /^(=+)\s/.exec(line)?.[1]?.length;
  const after = state.doc.lineAt(from).number + 1;
  if (level) {
    let end = to;
    for (let n = after; n <= state.doc.lines; n += 1) {
      const { text, to: last } = state.doc.line(n);
      if ((/^(=+)\s/.exec(text)?.[1]?.length ?? Infinity) <= level) break;
      if (text.trim()) end = last;
    }
    return end > to ? { from: to, to: end } : null;
  }
  if (!/[([{]\s*$/.test(line)) return null;
  // It ends at the first line that is not further in.
  const deep = /^\s*/.exec(line)?.[0].length ?? 0;
  for (let n = after; n <= state.doc.lines; n += 1) {
    const { text, from: start } = state.doc.line(n);
    const inside = /^\s*/.exec(text)?.[0].length ?? 0;
    if (!text.trim() || inside > deep) continue;
    return /^\s*[)\]}]/.test(text) && start - 1 > to ? { from: to, to: start + inside } : null;
  }
  return null;
});

export const typst = [language, syntaxHighlighting(colours), folding];

// ---- Completion. ----

/** What can be named in a text, besides Typst's own functions. */
export interface Names {
  /** The pages and pictures as this page writes them, with what they are. */
  pages: [path: string, title: string][];
  pictures: string[];
}

/** The import of `name` from typeset's package, unless `text` has it. */
export function missingImport(text: string, name: string): string | undefined {
  for (const [, names = ""] of text.matchAll(/#import\s+"@typeset\/web:[\d.]+"\s*:\s*([^\n]*)/g)) {
    if (names.includes("*") || new RegExp(`(^|[\\s,(])${name}($|[\\s,)])`).test(names)) {
      return undefined;
    }
  }
  return `#import "@typeset/web:0.1.0": ${name}\n`;
}

/** The functions of typeset's package. */
export const OWN = [
  "class",
  "raw-html",
  "as-svg",
  "script",
  "data",
  "island",
  "site",
  "page",
  "pages",
  "group-by",
  "data-file",
  "item",
  "page-link",
  "collection",
  "terms",
  "menu",
];

/** Writes a snippet, and the import its function needs. */
function own(name: string, snippet: string, detail: string): Completion {
  const plain = snippetCompletion(snippet, { label: name, detail });
  const { apply } = plain;
  return {
    ...plain,
    apply(view, completion, from, to) {
      if (typeof apply === "function") apply(view, completion, from, to);
      const line = missingImport(view.state.doc.toString(), name);
      if (line) view.dispatch({ changes: { from: 0, insert: line } });
    },
  };
}

function functions(): Completion[] {
  const file = t("dosya.jpg", "file.jpg");
  const what = t("görselde ne var", "what is in it");
  const text = t("metin", "text");
  const typsts: [string, string, string][] = [
    ["image", `image("\${${file}}", alt: "\${${what}}")`, t("görsel", "picture")],
    [
      "figure",
      `figure(\n  image("\${${file}}", alt: "\${${what}}"),\n  caption: [\${${text}}],\n)`,
      t("açıklamalı görsel", "picture with a caption"),
    ],
    ["link", `link("\${https://}")[\${${text}}]`, t("başka bir site", "another site")],
    ["footnote", `footnote[\${${text}}]`, t("dipnot", "footnote")],
    [
      "quote",
      `quote(block: true, attribution: [\${${t("kimden", "whose")}}])[\${${text}}]`,
      t("alıntı", "quote"),
    ],
    ["table", "table(\n  columns: ${2},\n  [${1}], [${2}],\n)", t("tablo", "table")],
    ["strong", `strong[\${${text}}]`, t("kalın", "bold")],
    ["emph", `emph[\${${text}}]`, t("eğik", "italic")],
    ["underline", `underline[\${${text}}]`, t("altı çizili", "underlined")],
    ["strike", `strike[\${${text}}]`, t("üstü çizili", "struck out")],
    ["highlight", `highlight[\${${text}}]`, t("işaretli", "marked")],
    ["sub", `sub[\${${text}}]`, t("alt simge", "below the line")],
    ["super", `super[\${${text}}]`, t("üst simge", "above the line")],
    ["outline", "outline()", t("içindekiler", "contents")],
    ["bibliography", 'bibliography("${kaynaklar.bib}")', t("kaynakça", "bibliography")],
    ["let", "let ${ad} = ${değer}", t("bir ad ver", "name something")],
    ["set", "set ${text}(${})", t("varsayılanı değiştir", "change a default")],
    ["show", "show ${heading}: ${it => it}", t("görünüşü değiştir", "change how it looks")],
    ["import", 'import "${dosya.typ}": ${*}', t("başka dosyadan al", "take from another file")],
    ["include", 'include "${dosya.typ}"', t("başka dosyayı koy", "put in another file")],
  ];
  return [
    ...typsts.map(([label, snippet, detail]) => snippetCompletion(snippet, { label, detail })),
    own("page-link", `page-link("\${}")[\${${text}}]`, t("bu sitedeki bir sayfa", "a page here")),
    own("class", `class("\${${t("ad", "name")}}")[\${${text}}]`, t("stil sınıfı", "style class")),
    own("pages", "pages()", t("sitenin sayfaları", "pages of the site")),
    own("page", "page()", t("bu sayfanın bilgileri", "this page's details")),
    own("collection", 'collection("${}")', t("bir koleksiyon", "a collection")),
    own("terms", 'terms("${tags}")', t("etiketler", "tags")),
    own("data-file", 'data-file("${}")', t("bir veri dosyası", "a data file")),
    own("island", 'island("${}")', t("etkileşimli parça", "interactive part")),
  ];
}

const BLANK = { validFor: /^[^"]*$/ };

export const completion = (names: () => Names) =>
  autocompletion({
    icons: false,
    maxRenderedOptions: 40,
    override: [
      (context: CompletionContext): CompletionResult | null => {
        const path = context.matchBefore(/(page-link|image|include|import)\s*\(?\s*"[^"]*/);
        if (path) {
          const from = path.from + path.text.indexOf('"') + 1;
          const { pages, pictures } = names();
          if (path.text.startsWith("page-link")) {
            return {
              from,
              options: pages.map(([label, detail]) => ({ label, detail })),
              ...BLANK,
            };
          }
          if (!path.text.startsWith("image")) return null;
          return { from, options: pictures.map((label) => ({ label })), ...BLANK };
        }
        const label = context.matchBefore(/@[\w:.-]*/);
        if (label) {
          const text = context.state.doc.toString();
          const found = [...text.matchAll(/<([\w][\w:.-]*)>/g)].flatMap(([, it]) => it ?? []);
          const options = [...new Set(found)]
            .filter((it) => it !== "frontmatter")
            .map((it) => ({ label: it, detail: t("bu yazıda", "on this page") }));
          return options.length ? { from: label.from + 1, options, validFor: /^[\w:.-]*$/ } : null;
        }
        const call = context.matchBefore(/#[\w-]*/);
        if (!call) return null;
        const mine = [...context.state.doc.toString().matchAll(/#let\s+([\p{L}_][\p{L}\p{N}_-]*)/gu)];
        const options = [
          ...functions(),
          ...mine.flatMap(([, label]) =>
            label ? { label, detail: t("bu yazıda", "on this page") } : [],
          ),
        ];
        return { from: call.from + 1, options, validFor: /^[\w-]*$/ };
      },
    ],
  });
