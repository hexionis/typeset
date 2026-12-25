//! How the lists with numbers count.

use typst_syntax::{SyntaxKind, ast, parse};

use super::change::{Change, Page, Refused, Said};
use super::{BlockKind, Field, read};
use crate::edit::string_literal;

/// `a)` in `#set enum(numbering: "a)")`, if the rule says only that.
pub(super) fn numbering(rule: &str) -> Option<String> {
    let root = parse(rule);
    let rule = root
        .children()
        .find(|it| it.kind() == SyntaxKind::SetRule)?;
    let rule = rule.cast::<ast::SetRule<'_>>()?;
    let mut args = rule.args().items();
    let (ast::Expr::Ident(name), Some(ast::Arg::Named(arg)), None) =
        (rule.target(), args.next(), args.next())
    else {
        return None;
    };
    match arg.expr() {
        ast::Expr::Str(pattern)
            if name.as_str() == "enum" && arg.name().as_str() == "numbering" =>
        {
            Some(pattern.get().to_string())
        }
        _ => None,
    }
}

/// `list` counting so.
pub(super) fn counted(list: &str, numbering: &str) -> String {
    let numbering = string_literal(numbering);
    format!("#[\n#set enum(numbering: {numbering})\n{list}\n]")
}

/// Says of each item which number its list starts with.
pub(super) fn count(fields: &mut [Field]) {
    for i in 0..fields.len() {
        let first = first_of(fields, i).and_then(|it| fields[it].item);
        if let (Some(first), Some(item)) = (first, &mut fields[i].item) {
            item.first = Some(first.number.unwrap_or(1));
        }
    }
}

/// The first item of the numbered list that the field `i` is in.
fn first_of(fields: &[Field], i: usize) -> Option<usize> {
    let item = |i: usize| fields[i].item;
    let own = (0..=i).rev().find_map(item)?;
    let mut first = None;
    for at in (0..=i).rev() {
        match item(at) {
            Some(it) if it.depth < own.depth || it.depth == own.depth && !it.ordered => break,
            Some(it) if it.depth == own.depth => first = Some(at),
            _ => {}
        }
    }
    first
}

impl Page<'_> {
    /// The list the field at `start` is in counts so, from this number on.
    pub(super) fn numbers(
        &self,
        start: usize,
        numbering: &str,
        from: u64,
    ) -> Result<Change, Refused> {
        let at = self.field(start)?;
        let block = &self.blocks[at.0];
        if block.kind != BlockKind::List {
            return Err(Refused::Nothing);
        }
        let first = first_of(&block.fields, at.1).ok_or(Refused::Nothing)?;
        let marker = block.fields[first].item.ok_or(Refused::Nothing)?.start;
        let list = block.inner.clone().unwrap_or(block.start..block.end);
        let digits = self.text[marker..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        // `+`, or a number with its dot.
        let rest = marker + if digits > 0 { digits + 1 } else { 1 };
        let marker = &self.text[list.start..marker];
        let number = if from == 1 {
            "+".to_owned()
        } else {
            format!("{from}.")
        };
        let list = [marker, &number, &self.text[rest..list.end]].concat();
        let text = match numbering {
            "1." => list,
            _ => counted(&list, numbering),
        };

        let said: Vec<_> = block
            .fields
            .iter()
            .map(|it| Said::Runs(it.runs.clone()))
            .collect();
        let before = self.count_before((at.0, 0));
        let mut change = self.checked(before, said.len(), &said, |_| {
            (block.start..block.end, text.clone())
        })?;
        change.fields = change.fields.get(at.1).copied().into_iter().collect();
        let after = read::blocks(&self.with(&change));
        let now = after.iter().find(|it| {
            let mut fields = it.fields.iter();
            fields.any(|field| change.fields.contains(&field.start))
        });
        let is_it = now.is_some_and(|it| {
            let item = it.fields[first].item;
            it.numbering.as_deref().unwrap_or("1.") == numbering
                && item.and_then(|it| it.first) == Some(from)
        });
        if !is_it {
            return Err(Refused::Unsaid);
        }
        Ok(self.smallest(change))
    }
}
