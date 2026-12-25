// Simple shapes: a circle, a rectangle, a line, an arrow. Each is one command
// that this form can read again; what somebody else wrote stays Typst.

import { useRef, useState } from "preact/hooks";

import { t } from "./_store";

export type ShapeKind = "circle" | "rect" | "line" | "arrow";
export interface Shape {
  kind: ShapeKind;
  colour: string;
  /** In points; `weight` is how thick a line is. */
  width: number;
  height: number;
  weight: number;
  isFilled: boolean;
  turn: number;
}

export const SHAPES = (): [ShapeKind, string, string][] => [
  ["circle", t("Daire", "Circle"), "M8 2a6 6 0 1 0 .01 0z"],
  ["rect", t("Dikdörtgen", "Rectangle"), "M2 4h12v8H2z"],
  ["line", t("Çizgi", "Line"), "M2 8h12"],
  ["arrow", t("Ok", "Arrow"), "M2 8h12M10 4l4 4-4 4"],
];

export const newShape = (kind: ShapeKind): Shape => ({
  kind,
  colour: "#1f74d6",
  width: kind === "circle" ? 80 : 160,
  height: 80,
  weight: kind === "arrow" ? 6 : 2,
  isFilled: true,
  turn: 0,
});

export function shapeAs({ kind, colour, width, height, weight, isFilled, turn }: Shape) {
  const paint = `rgb("${colour}")`;
  const look = isFilled ? `fill: ${paint}` : `stroke: ${weight}pt + ${paint}`;
  const head = 3 * weight;
  const points = [
    [0, weight], [width - head, weight], [width - head, 0], [width, 1.5 * weight],
    [width - head, head], [width - head, 2 * weight], [0, 2 * weight],
  ];
  const shape = {
    circle: `circle(width: ${width}pt, ${look})`,
    rect: `rect(width: ${width}pt, height: ${height}pt, ${look})`,
    line: `line(length: ${width}pt, stroke: ${weight}pt + ${paint})`,
    arrow: `polygon(fill: ${paint}, ${points.map((it) => `(${it.map((n) => `${n}pt`).join(", ")})`).join(", ")})`,
  }[kind];
  return turn ? `#rotate(${turn}deg, reflow: true, ${shape})` : `#${shape}`;
}

/** The shape that `source` is, if this form can say it. */
export function shapeIn(source: string): Shape | undefined {
  const turned = /^#rotate\((-?\d+)deg, reflow: true, ([\s\S]*)\)$/.exec(source);
  const text = turned?.[2] ?? source.slice(1);
  const name = /^(circle|rect|line|polygon)\(/.exec(text)?.[1];
  if (!name) return undefined;
  const kind = name === "polygon" ? "arrow" : (name as ShapeKind);
  const number = (from: RegExp) => Number(from.exec(text)?.[1]);
  const start = newShape(kind);
  const shape: Shape = {
    kind,
    colour: /rgb\("(#[0-9a-f]{6})"\)/.exec(text)?.[1] ?? "",
    width: kind === "arrow" ? Math.max(...[...text.matchAll(/\(([\d.]+)pt/g)].map((it) => Number(it[1]))) : number(/(?:width|length): ([\d.]+)pt/),
    height: number(/height: ([\d.]+)pt/) || start.height,
    weight: (kind === "arrow" ? number(/\(0pt, ([\d.]+)pt/) : number(/stroke: ([\d.]+)pt/)) || start.weight,
    isFilled: /fill: /.test(text) || kind === "line",
    turn: Number(turned?.[1] ?? 0),
  };
  return shapeAs(shape) === source ? shape : undefined;
}

export function ShapeForm({
  start,
  write,
  colours,
}: {
  start: Shape;
  write: (typst: string, wait?: number) => void;
  colours: string[][];
}) {
  const [shape, setShape] = useState(start);
  const now = useRef(start);
  const change = (more: Partial<Shape>, wait = 150) => {
    now.current = { ...now.current, ...more };
    setShape(now.current);
    write(shapeAs(now.current), wait);
  };
  const { kind, isFilled } = shape;
  const isLine = kind === "line" || kind === "arrow";
  const slide = (id: "width" | "height" | "weight" | "turn", name: string, least: number, most: number, step: number, unit = "") => (
    <label class="slide">
      <span>
        {name}
        <b>
          {shape[id]}
          {unit}
        </b>
      </span>
      <input
        type="range"
        name={id}
        min={least}
        max={most}
        step={step}
        value={shape[id]}
        onInput={(event) => change({ [id]: event.currentTarget.valueAsNumber })}
      />
    </label>
  );
  return (
    <>
      <div class="swatches" role="group" aria-label={t("Renk", "Colour")}>
        {colours.map(([colour = "", name]) => (
          <button
            key={colour}
            type="button"
            data-shape={colour}
            style={{ "--it": colour }}
            title={name}
            aria-label={name}
            aria-pressed={shape.colour === colour}
            onClick={() => change({ colour }, 0)}
          />
        ))}
      </div>
      {!isLine && (
        <div class="pair" role="group" aria-label={t("İçi", "Inside")}>
          {(
            [
              [true, t("İçi dolu", "Filled")],
              [false, t("Yalnız kenarı", "Only its edge")],
            ] as const
          ).map(([is, name]) => (
            <button key={name} type="button" data-filled={is} aria-pressed={isFilled === is} onClick={() => change({ isFilled: is }, 0)}>
              {name}
            </button>
          ))}
        </div>
      )}
      {slide("width", isLine ? t("Uzunluk", "Length") : kind === "circle" ? t("Boy", "Size") : t("Genişlik", "Width"), 40, 500, 10)}
      {kind === "rect" && slide("height", t("Yükseklik", "Height"), 20, 400, 10)}
      {(isLine || !isFilled) && slide("weight", t("Kalınlık", "Thickness"), 1, 12, 1)}
      {kind !== "circle" && slide("turn", t("Döndürme", "Turn"), -180, 180, 15, "°")}
    </>
  );
}
