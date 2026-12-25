// The signs of a formula, for whoever does not know what they are called.

import { useState } from "preact/hooks";

import { t } from "./_store";

/** What is seen, what is written, what it is. Between bars: what is selected
    afterwards, or what was selected before. */
type Sign = [string, string, string?];

const GROUPS = (): [string, string, Sign[]][] => [
  [
    "parts",
    t("Yapılar", "Parts"),
    [
      ["a⁄b", "(|a|)/(b)", t("Kesir", "Fraction")],
      ["xⁿ", "|x|^(n)", t("Üs", "Power")],
      ["xₙ", "|x|_(n)", t("Alt simge", "Subscript")],
      ["√x", "sqrt(|x|)", t("Karekök", "Square root")],
      ["∛x", "root(3, |x|)", t("Küpkök", "Cube root")],
      ["∑", "sum_(i=1)^n |x_i|", t("Toplam", "Sum")],
      ["∏", "product_(i=1)^n |x_i|", t("Çarpım", "Product")],
      ["∫", "integral_a^b |f(x)| dif x", t("İntegral", "Integral")],
      ["lim", "lim_(x -> 0) |f(x)|", t("Limit", "Limit")],
      ["|x|", "abs(|x|)", t("Mutlak değer", "Absolute value")],
      ["‖x‖", "norm(|x|)", t("Norm", "Norm")],
      ["⌊x⌋", "floor(|x|)", t("Aşağı yuvarlama", "Floor")],
      ["⌈x⌉", "ceil(|x|)", t("Yukarı yuvarlama", "Ceiling")],
      ["x⃗", "arrow(|x|)", t("Vektör oku", "Arrow above")],
      ["x̂", "hat(|x|)", t("Şapka", "Hat")],
      ["x̄", "overline(|x|)", t("Üst çizgi", "Line above")],
      ["x̱", "underline(|x|)", t("Alt çizgi", "Line below")],
      ["ẋ", "dot(|x|)", t("Üst nokta", "Dot above")],
      ["x̸", "cancel(|x|)", t("Üstünü çizme", "Struck out")],
      ["⏟", "underbrace(|x|, \"not\")", t("Altı süslü", "Brace below")],
      ["(ⁿₖ)", "binom(|n|, k)", t("Kombinasyon", "Binomial")],
      ["[⁚⁚]", "mat(|a|, b; c, d)", t("Matris", "Matrix")],
      ["(⁚)", "vec(|x|, y)", t("Sütun vektör", "Vector")],
      ["{⁚", "cases(|x| \"if\" x > 0, 0)", t("Parçalı", "Cases")],
    ],
  ],
  [
    "signs",
    t("İşaretler", "Signs"),
    [
      ["×", "times"], ["·", "dot"], ["÷", "div"], ["±", "plus.minus"], ["∓", "minus.plus"], ["∗", "ast"],
      ["≤", "<="], ["≥", ">="], ["≠", "!="], ["≈", "approx"], ["≡", "equiv"], ["∼", "tilde"], ["∝", "prop"],
      ["≪", "<<"], ["≫", ">>"], ["∞", "infinity"], ["∂", "partial"], ["∇", "nabla"], ["°", "degree"],
      ["→", "->"], ["←", "<-"], ["↔", "<->"], ["⇒", "=>"], ["⇔", "<=>"], ["↦", "|->"], ["↑", "arrow.t"], ["↓", "arrow.b"],
      ["∈", "in"], ["∉", "in.not"], ["⊂", "subset"], ["⊆", "subset.eq"], ["⊃", "supset"], ["∪", "union"], ["∩", "inter"],
      ["∅", "emptyset"], ["∖", "without"], ["∀", "forall"], ["∃", "exists"], ["¬", "not"], ["∧", "and"], ["∨", "or"],
      ["⊕", "plus.o"], ["⊗", "times.o"], ["∘", "compose"], ["⊥", "perp"], ["∥", "parallel"], ["∠", "angle"], ["△", "triangle"],
      ["∴", "therefore"], ["∵", "because"], ["…", "dots"], ["⋮", "dots.v"], ["′", "'"],
      ["ℕ", "NN"], ["ℤ", "ZZ"], ["ℚ", "QQ"], ["ℝ", "RR"], ["ℂ", "CC"],
    ],
  ],
  [
    "letters",
    t("Harfler", "Letters"),
    [
      ..."α alpha β beta γ gamma δ delta ε epsilon.alt ζ zeta η eta θ theta ι iota κ kappa λ lambda μ mu ν nu ξ xi π pi ρ rho σ sigma τ tau υ upsilon φ phi.alt χ chi ψ psi ω omega Γ Gamma Δ Delta Θ Theta Λ Lambda Ξ Xi Π Pi Σ Sigma Φ Phi Ψ Psi Ω Omega ℏ planck ℓ ell ϵ epsilon ϕ phi"
        .split(" ")
        .flatMap((sign, i, all): Sign[] => (i % 2 ? [] : [[sign, all[i + 1] ?? ""]])),
    ],
  ],
];

type Field = HTMLInputElement | HTMLTextAreaElement;

/** Puts `code` where the cursor is, and says so as if it was typed. */
function put(field: Field, code: string) {
  const [start, end] = [field.selectionStart ?? field.value.length, field.selectionEnd ?? field.value.length];
  const chosen = field.value.slice(start, end).trim();
  // `|->` has a bar of its own.
  const [before = "", inner, after = ""] = code.split(/\|(?!->)/).length === 3 ? code.split("|") : [code];
  // Two names side by side would be another one.
  const lead = code !== "'" && /[^\s([{,;_^]/.test(field.value[start - 1] ?? "") ? " " : "";
  const tail = /^[\p{L}\p{N}([_^]/u.test(field.value.slice(end)) ? " " : "";
  const middle = inner === undefined ? "" : chosen || inner;
  field.setRangeText(lead + before + middle + after + tail, start, end, "end");
  const at = start + lead.length + before.length;
  // The place that waits for something, or the end.
  if (inner !== undefined && !chosen) field.setSelectionRange(at, at + middle.length);
  field.focus({ preventScroll: true });
  field.dispatchEvent(new Event("input", { bubbles: true }));
}

export function Signs({ field }: { field: () => Field | null }) {
  const groups = GROUPS();
  const [open, setOpen] = useState("parts");
  return (
    <div class="signs">
      <div class="pair" role="group" aria-label={t("Formül işaretleri", "Signs for formulas")}>
        {groups.map(([id, name]) => (
          <button key={id} type="button" data-signs={id} aria-pressed={open === id} onClick={() => setOpen(id)}>
            {name}
          </button>
        ))}
      </div>
      <div class="sign-list">
        {groups
          .find(([id]) => id === open)?.[2]
          .map(([sign, code, name = code]) => (
            <button
              key={code}
              type="button"
              data-sign={code}
              title={name}
              aria-label={name}
              onPointerDown={(event) => event.preventDefault()}
              onClick={() => {
                const it = field();
                if (it) put(it, code);
              }}
            >
              {sign}
            </button>
          ))}
      </div>
    </div>
  );
}
