//! Letters with their looks, and things that are not letters.

use serde::{Deserialize, Serialize};

/// Letters that look the same, or one thing among them that is no letter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The Typst of a formula, a footnote, a reference, a line break (`\`) or
    /// any command that is not one of the [`Marks`]. It has no `text`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atom: Option<String>,
    /// Where the atom was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<(usize, usize)>,
    #[serde(default, skip_serializing_if = "Marks::is_plain")]
    pub marks: Marks,
}

/// How letters look.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Marks {
    /// An address, or a label of the page (`<name>`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// `#rrggbb`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// In `em`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// `#rrggbb`, or empty for the theme's colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlight: Option<String>,
    #[serde(skip_serializing_if = "is_off")]
    pub underline: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub overline: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub strike: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub smallcaps: bool,
    #[serde(rename = "super", skip_serializing_if = "is_off")]
    pub sup: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub sub: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub strong: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub emph: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub code: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde passes a reference
fn is_off(on: &bool) -> bool {
    !on
}

impl Marks {
    fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// What both have.
    fn common(&self, other: &Self) -> Self {
        fn same<T: PartialEq + Clone>(a: &Option<T>, b: &Option<T>) -> Option<T> {
            a.clone().filter(|_| a == b)
        }
        Self {
            link: same(&self.link, &other.link),
            color: same(&self.color, &other.color),
            size: same(&self.size, &other.size),
            highlight: same(&self.highlight, &other.highlight),
            underline: self.underline && other.underline,
            overline: self.overline && other.overline,
            strike: self.strike && other.strike,
            smallcaps: self.smallcaps && other.smallcaps,
            sup: self.sup && other.sup,
            sub: self.sub && other.sub,
            strong: self.strong && other.strong,
            emph: self.emph && other.emph,
            code: false,
        }
    }
}

/// The line break.
pub(super) const BREAK: &str = "\\";

impl Run {
    pub(super) fn text(text: impl Into<String>, marks: &Marks) -> Self {
        Self {
            text: text.into(),
            marks: marks.clone(),
            ..Self::default()
        }
    }

    pub(super) fn atom(atom: impl Into<String>, at: (usize, usize), marks: &Marks) -> Self {
        Self {
            atom: Some(atom.into()),
            at: Some(at),
            marks: marks.clone(),
            ..Self::default()
        }
    }

    pub(super) fn is_break(&self) -> bool {
        self.atom.as_deref() == Some(BREAK)
    }

    /// Space that is no code: how much there is and how it looks makes no
    /// difference.
    pub(super) fn is_space(&self) -> bool {
        self.atom.is_none() && !self.marks.code && self.text.chars().all(is_space)
    }

    /// Its letters, each on its own; an atom is one.
    pub(super) fn letters(&self) -> Vec<Self> {
        if self.atom.is_some() {
            return vec![self.clone()];
        }
        let letters = self.text.chars();
        letters.map(|c| Self::text(c, &self.marks)).collect()
    }

    /// Whether both say the same, wherever they were read.
    pub(super) fn says(&self, other: &Self) -> bool {
        self.text == other.text && self.atom == other.atom && self.marks == other.marks
    }
}

/// What Typst takes as space between words.
pub(super) fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

/// The one way to say what `runs` say: one space between words, with the
/// looks both words have, none at the ends or around line breaks, and letters
/// that look the same in one run.
pub(super) fn tidy(runs: &[Run]) -> Vec<Run> {
    // Words and spaces apart.
    let mut parts: Vec<Run> = Vec::new();
    for run in runs {
        if run.atom.is_some() {
            parts.push(run.clone());
            continue;
        }
        if run.marks.code {
            // Code of several lines cannot be among words.
            let text = run.text.replace(['\n', '\r'], " ");
            parts.push(Run::text(text, &run.marks));
            continue;
        }
        let mut rest = run.text.as_str();
        while let Some(first) = rest.chars().next() {
            let kind = is_space(first);
            let end = rest.find(|c| is_space(c) != kind).unwrap_or(rest.len());
            let text = if kind { " " } else { &rest[..end] };
            parts.push(Run::text(text, &run.marks));
            rest = &rest[end..];
        }
    }
    parts.retain(|run| run.atom.is_some() || !run.text.is_empty());

    let mut tidy: Vec<Run> = Vec::new();
    let mut is_apart = false;
    for mut run in parts {
        if run.is_space() {
            is_apart = true;
            continue;
        }
        if run.is_break() {
            run.marks = Marks::default();
        }
        if let Some(last) = tidy.last_mut()
            && is_apart
            && !run.is_break()
            && !last.is_break()
        {
            let space = Run::text(" ", &last.marks.common(&run.marks));
            push(&mut tidy, space);
        }
        is_apart = false;
        push(&mut tidy, run);
    }
    while tidy.last().is_some_and(Run::is_break) {
        tidy.pop();
    }
    tidy
}

fn push(runs: &mut Vec<Run>, run: Run) {
    match runs.last_mut() {
        Some(last) if last.atom.is_none() && run.atom.is_none() && last.marks == run.marks => {
            last.text.push_str(&run.text);
        }
        _ => runs.push(run),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_look_like_the_words_around_them() {
        let strong = Marks {
            strong: true,
            ..Marks::default()
        };
        let plain = Marks::default();
        let runs = [
            Run::text(" a ", &plain),
            Run::text(" b  c ", &strong),
            Run::text("d ", &plain),
            Run::atom(BREAK, (0, 1), &strong),
        ];
        let tidied = tidy(&runs);
        let said: Vec<_> = tidied
            .iter()
            .map(|run| (run.text.as_str(), run.marks.strong))
            .collect();
        assert_eq!(said, [("a ", false), ("b c", true), (" d", false)]);
        assert_eq!(tidy(&tidied), tidied);
    }
}
