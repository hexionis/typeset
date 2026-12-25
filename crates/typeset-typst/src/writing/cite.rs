//! The files a page reads its sources from.

use typst_syntax::{LinkedNode, SyntaxKind, ast, parse};

use super::change::{Change, Page, Refused, Said};
use super::read::child;
use crate::edit::string_literal;

/// The first `#bibliography` in `node`.
fn find<'a>(node: &LinkedNode<'a>) -> Option<LinkedNode<'a>> {
    let is_it = |it: &LinkedNode<'_>| {
        let call = it.cast::<ast::FuncCall<'_>>();
        call.is_some_and(
            |it| matches!(it.callee(), ast::Expr::Ident(name) if name.as_str() == "bibliography"),
        )
    };
    if is_it(node) {
        return Some(node.clone());
    }
    node.children().find_map(|it| find(&it))
}

/// The argument that says which files, and those; `None` if they are not
/// written there.
fn files<'a>(call: &LinkedNode<'a>) -> Option<(LinkedNode<'a>, Vec<String>)> {
    let args = child(call, SyntaxKind::Args)?;
    let is_files = |it: &LinkedNode<'_>| matches!(it.kind(), SyntaxKind::Str | SyntaxKind::Array);
    let arg = args.children().find(is_files)?;
    let text = |it: &LinkedNode<'_>| Some(it.cast::<ast::Str<'_>>()?.get().to_string());
    let all = match arg.kind() {
        SyntaxKind::Str => vec![text(&arg)?],
        _ => {
            let strings = arg.children().filter(|it| it.kind() == SyntaxKind::Str);
            strings.map(|it| text(&it)).collect::<Option<_>>()?
        }
    };
    Some((arg, all))
}

/// The files the page's sources are in, as it names them.
pub fn bibliography(text: &str) -> Vec<String> {
    let root = parse(text);
    let files = find(&LinkedNode::new(&root)).and_then(|call| files(&call));
    files.map(|(_, all)| all).unwrap_or_default()
}

impl Page<'_> {
    /// The page's sources come from the file `path` too. A page without a
    /// list of them gets one at its end.
    pub(super) fn cite(&self, path: &str) -> Result<Change, Refused> {
        let root = parse(self.text);
        let Some(call) = find(&LinkedNode::new(&root)) else {
            let text = format!("#bibliography({})", string_literal(path));
            let end = self.text.trim_end().len();
            let gap = if end == 0 { "" } else { "\n\n" };
            let from = self.count_before((self.blocks.len(), 0));
            return self.checked(from, 0, &[Said::Typst(text.clone())], |_| {
                (end..self.text.len(), format!("{gap}{text}\n"))
            });
        };
        let (arg, all) = files(&call).ok_or(Refused::Unsaid)?;
        if all.iter().any(|it| it == path) {
            return Err(Refused::Nothing);
        }
        let all: Vec<_> = all.iter().map(|it| string_literal(it)).collect();
        let text = format!("({}, {})", all.join(", "), string_literal(path));
        Ok(Change {
            start: arg.range().start,
            end: arg.range().end,
            text,
            fields: Vec::new(),
            offset: None,
        })
    }
}
