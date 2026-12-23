//! Writing runs as Typst.
//!
//! Two ways: as a person would, with signs and few escapes, and strictly,
//! with a call for every look and an escape for every sign. Whoever asks
//! reads the first one again and takes the second if it says something else.

use std::fmt::Write as _;

use typst_syntax::{is_ident, link_prefix};

use super::read::{PAGE, is_color};
use super::runs::{Marks, Run, tidy};
use crate::edit::string_literal;

/// The addresses among plain letters become links, as Typst takes them.
pub(super) fn with_links(runs: &[Run]) -> Vec<Run> {
    let mut linked = Vec::new();
    for run in tidy(runs) {
        if run.atom.is_some() || run.marks.link.is_some() || run.marks.code {
            linked.push(run);
            continue;
        }
        let mut plain = 0;
        let mut at = 0;
        while let Some(found) = run.text[at..].find("http") {
            let start = at + found;
            at = start + 4;
            let rest = &run.text[start..];
            let is_word = run.text[..start]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
            if is_word || !(rest.starts_with("https://") || rest.starts_with("http://")) {
                continue;
            }
            let (link, _) = link_prefix(rest);
            if link.ends_with("://") {
                continue;
            }
            let mut marks = run.marks.clone();
            marks.link = Some(link.to_owned());
            linked.push(Run::text(&run.text[plain..start], &run.marks));
            linked.push(Run::text(link, &marks));
            at = start + link.len();
            plain = at;
        }
        linked.push(Run::text(&run.text[plain..], &run.marks));
    }
    tidy(&linked)
}

/// Whether `runs` hold only what can be written: colours that are colours,
/// sizes that are sizes.
pub(super) fn is_sound(runs: &[Run]) -> bool {
    runs.iter().all(|run| {
        let Marks {
            color,
            highlight,
            size,
            ..
        } = &run.marks;
        color.as_deref().is_none_or(is_color)
            && highlight
                .as_deref()
                .is_none_or(|it| it.is_empty() || is_color(it))
            && size.is_none_or(|size| size.is_finite() && size > 0.0 && size < 100.0)
            && !run.text.contains('\0')
    })
}

/// Tidy `runs` as Typst.
pub(super) fn write(runs: &[Run], is_strict: bool) -> String {
    let mut writer = Writer {
        out: String::new(),
        after_code: false,
        is_strict,
    };
    writer.runs(runs, None, None, 0);
    writer.out
}

/// `before`, which ends with a space or is empty, with tidy `runs` after it.
pub(super) fn write_after(before: &str, runs: &[Run]) -> String {
    let mut writer = Writer {
        out: before.to_owned(),
        after_code: false,
        is_strict: false,
    };
    writer.runs(runs, None, None, 0);
    writer.out
}

struct Writer {
    out: String,
    /// The last thing written is code that what follows could go on.
    after_code: bool,
    is_strict: bool,
}

/// The looks from the outside to the inside.
const LOOKS: usize = 13;

/// The call for the look `i` in `marks`, up to its content.
fn call(marks: &Marks, i: usize) -> Option<String> {
    let on = |is_on: bool, name: &str| is_on.then(|| format!("#{name}"));
    match i {
        0 => marks.link.as_deref().map(|to| {
            if to.starts_with('<') {
                format!("#link({to})")
            } else if let Some(page) = to.strip_prefix(PAGE) {
                format!("#page-link({})", string_literal(page))
            } else {
                format!("#link({})", string_literal(to))
            }
        }),
        1 => marks
            .color
            .as_deref()
            .map(|it| format!("#text(fill: rgb(\"{it}\"))")),
        2 => marks.size.map(|it| format!("#text(size: {it}em)")),
        3 => marks.highlight.as_deref().map(|it| match it {
            "" => "#highlight".to_owned(),
            _ => format!("#highlight(fill: rgb(\"{it}\"))"),
        }),
        4 => on(marks.underline, "underline"),
        5 => on(marks.overline, "overline"),
        6 => on(marks.strike, "strike"),
        7 => on(marks.smallcaps, "smallcaps"),
        8 => on(marks.sup, "super"),
        9 => on(marks.sub, "sub"),
        10 => on(marks.strong, "strong"),
        11 => on(marks.emph, "emph"),
        12 => on(marks.code, "raw"),
        _ => None,
    }
}

impl Writer {
    /// Writes `runs`; `before` and `after` are the characters around them on
    /// the page, `look` the first look that is not written yet.
    fn runs(&mut self, runs: &[Run], before: Option<char>, after: Option<char>, look: usize) {
        if look == LOOKS {
            for (i, run) in runs.iter().enumerate() {
                let before = runs[..i].last().map_or(before, last_char);
                let after = runs.get(i + 1).map_or(after, first_char);
                self.run(run, before, after);
            }
            return;
        }
        let mut start = 0;
        while let Some(first) = runs.get(start) {
            let call_of = call(&first.marks, look);
            let count = runs[start..]
                .iter()
                .take_while(|it| call(&it.marks, look) == call_of);
            let end = start + count.count();
            let part = &runs[start..end];
            let before = runs[..start].last().map_or(before, last_char);
            let after = runs.get(end).map_or(after, first_char);
            start = end;
            let Some(call) = call_of else {
                self.runs(part, before, after, look + 1);
                continue;
            };
            match look {
                0 if self.address(part, before, after, &call) => {}
                10 | 11 => self.emphasis(part, before, after, look, &call),
                12 => part.iter().for_each(|run| self.code(run)),
                _ => self.called(part, look, &call),
            }
        }
    }

    fn called(&mut self, runs: &[Run], look: usize, call: &str) {
        self.sign(call);
        self.out.push('[');
        self.runs(runs, None, None, look + 1);
        self.out.push(']');
        self.after_code = true;
        self.close();
    }

    /// `*strong*` and `_emph_`, unless a letter is next to it.
    fn emphasis(
        &mut self,
        runs: &[Run],
        before: Option<char>,
        after: Option<char>,
        look: usize,
        call: &str,
    ) {
        let is_letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        if self.is_strict || is_letter(before) || is_letter(after) {
            return self.called(runs, look, call);
        }
        let sign = if look == 10 { '*' } else { '_' };
        self.sign("");
        self.out.push(sign);
        self.runs(runs, None, None, look + 1);
        self.sign("");
        self.out.push(sign);
    }

    /// A link that shows its own address. Returns whether it is one.
    fn address(
        &mut self,
        runs: &[Run],
        before: Option<char>,
        after: Option<char>,
        call: &str,
    ) -> bool {
        let [run] = runs else { return false };
        let is_alone = Marks {
            link: None,
            ..run.marks.clone()
        } == Marks::default();
        if !is_alone
            || run.marks.link.as_deref() != Some(&run.text)
            || run.text.starts_with('<')
            || run.text.starts_with(PAGE)
        {
            return false;
        }
        let is_plain = !self.is_strict
            && (run.text.starts_with("https://") || run.text.starts_with("http://"))
            && link_prefix(&run.text) == (&run.text, true)
            && !before.is_some_and(char::is_alphanumeric)
            && after.is_none_or(|c| c == ' ');
        if is_plain {
            self.sign("");
            self.out.push_str(&run.text);
        } else {
            self.sign(call);
            self.after_code = true;
            self.close();
        }
        true
    }

    fn code(&mut self, run: &Run) {
        if run.atom.is_some() {
            return self.run(run, None, None);
        }
        let is_plain = !self.is_strict && !run.text.contains('`');
        if is_plain {
            self.sign("");
            let _ = write!(self.out, "`{}`", run.text);
        } else {
            self.sign(&format!("#raw({})", string_literal(&run.text)));
            self.after_code = true;
            self.close();
        }
    }

    fn run(&mut self, run: &Run, before: Option<char>, after: Option<char>) {
        let Some(atom) = &run.atom else {
            return self.text(&run.text, before, after);
        };
        if run.is_break() {
            self.sign("");
            // After a space, and before one: `\ `.
            if !self.out.is_empty() && !self.out.ends_with([' ', '\n']) {
                self.out.push(' ');
            }
            self.out.push_str("\\ ");
            return;
        }
        self.sign(atom);
        self.after_code = atom.starts_with('#') && !atom.ends_with(';');
        if atom.starts_with("//") {
            self.out.push('\n');
        }
        self.close();
    }

    /// Writes something that is no letter.
    fn sign(&mut self, sign: &str) {
        self.after_code = false;
        self.out.push_str(sign);
    }

    fn close(&mut self) {
        if self.is_strict && std::mem::take(&mut self.after_code) {
            self.out.push(';');
        }
    }

    fn text(&mut self, text: &str, before: Option<char>, after: Option<char>) {
        let mut last = before;
        let mut chars = text.char_indices().peekable();
        while let Some((at, c)) = chars.next() {
            let next = chars.peek().map(|(_, c)| *c).or(after);
            // Code goes on with these.
            if std::mem::take(&mut self.after_code) {
                let rest = &text[at..];
                let is_field = rest
                    .strip_prefix('.')
                    .and_then(|rest| rest.chars().next())
                    .is_some_and(|c| is_ident(c.encode_utf8(&mut [0; 4])));
                let is_name = self
                    .out
                    .ends_with(|c: char| c.is_alphanumeric() || c == '_')
                    && (c.is_alphanumeric() || c == '_' || c == '-');
                if matches!(c, '(' | ';') || is_field || is_name {
                    self.out.push(';');
                }
            }
            // A line that starts so is no paragraph.
            let line = self
                .out
                .rsplit('\n')
                .next()
                .unwrap_or_default()
                .trim_start();
            let is_marker = line.is_empty()
                && (matches!(c, '-' | '+' | '/') && next.is_none_or(|c| c == ' ')
                    || c == '=' && text[at..].trim_start_matches('=').starts_with([' ', '\0'])
                    || c == '=' && text[at..].chars().all(|c| c == '='));
            let is_number = c == '.'
                && next.is_none_or(|c| c == ' ')
                && !line.is_empty()
                && line.bytes().all(|b| b.is_ascii_digit());
            let is_word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
            let is_sign = match c {
                '\\' | '#' | '$' | '`' | '[' | ']' | '~' => true,
                '*' | '_' => !(is_word(last) && is_word(next)),
                '<' | '@' => next.is_some_and(|c| c.is_alphanumeric() || c == '_'),
                '/' => matches!(next, Some('/' | '*')),
                '-' => {
                    matches!(next, Some('-' | '?'))
                        || next.is_some_and(|c| c.is_ascii_digit()) && !is_word(last)
                }
                '.' => text[at..].starts_with("..."),
                _ => false,
            };
            let is_escaped = is_sign
                || is_marker
                || is_number
                || self.is_strict && c.is_ascii_punctuation() && !matches!(c, '"' | '\'');
            match c {
                '\u{a0}' if !self.is_strict => self.out.push('~'),
                '\u{a0}' | '\u{ad}' | '\u{2028}' | '\u{2029}' | '\u{85}' | '\x0b' | '\x0c' => {
                    let _ = write!(self.out, "\\u{{{:x}}}", u32::from(c));
                }
                _ => {
                    if is_escaped {
                        self.out.push('\\');
                    }
                    self.out.push(c);
                }
            }
            last = Some(c);
        }
    }
}

fn first_char(run: &Run) -> Option<char> {
    run.text.chars().next()
}

fn last_char(run: &Run) -> Option<char> {
    run.text.chars().next_back()
}
