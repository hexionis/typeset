//! Finds words in what the pages say.

use std::fs;
use std::path::Path;

use serde::Serialize;
use typeset_site::discover::CONTENT_DIR;
use unicode_normalization::UnicodeNormalization;

/// How many pages are told, and how much of a line.
const MOST: usize = 60;
const AROUND: usize = 28;
const LENGTH: usize = 96;

/// The first line of a page that has all the words.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Found {
    path: String,
    line: usize,
    text: String,
}

/// A letter without case and accents: `Ş` and `ş` are `s`, `İ` and `ı` are `i`.
fn plain(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let c = c.to_lowercase().next().unwrap_or(c);
    match std::iter::once(c).nfd().next() {
        Some('ı') => 'i',
        Some(c) => c,
        None => c,
    }
}

/// The text, letter for letter as long as it is.
fn fold(text: &str) -> Vec<char> {
    text.chars().map(plain).collect()
}

/// Where a word of the line begins with `word`.
fn position(line: &[char], word: &[char]) -> Option<usize> {
    let begins =
        |at: usize| at == 0 || !line[at - 1].is_alphanumeric() || !word[0].is_alphanumeric();
    let mut places = line.windows(word.len()).enumerate();
    places
        .find(|(at, it)| *it == word && begins(*at))
        .map(|it| it.0)
}

/// The pages below `root` with a line that has every word of `asked`.
pub(crate) fn find(root: &Path, asked: &str) -> Vec<Found> {
    let words: Vec<Vec<char>> = asked.split_whitespace().map(fold).collect();
    let mut found = Vec::new();
    if words.is_empty() {
        return found;
    }
    crate::media::each_file(&root.join(CONTENT_DIR), CONTENT_DIR, &mut |entry, path| {
        if found.len() == MOST || !path.ends_with(".typ") {
            return;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else {
            return;
        };
        for (i, line) in text.lines().enumerate() {
            let folded = fold(line);
            // None if one of them is not there.
            let Some(at) = words.iter().map(|it| position(&folded, it)).min().flatten() else {
                continue;
            };
            // From the start of a word a little before it.
            let mut from = at.saturating_sub(AROUND);
            if from > 0 {
                from += folded[from..at]
                    .iter()
                    .position(|c| *c == ' ')
                    .map_or(0, |n| n + 1);
            }
            found.push(Found {
                path,
                line: i + 1,
                text: line.chars().skip(from).take(LENGTH).collect(),
            });
            return;
        }
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_found_whatever_their_case_and_accents() {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, text: &str| {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("content/a.typ", "= Bir\nIŞIK ve İSTANBUL'un kâğıdı\n");
        write("content/b/c.typ", "istanbul\nışık\n");
        write("content/d.txt", "istanbul ışık");
        write("templates/e.typ", "istanbul ışık");
        let found = find(dir.path(), " isik  istanbul ");
        assert_eq!(
            found,
            [Found {
                path: "content/a.typ".into(),
                line: 2,
                text: "IŞIK ve İSTANBUL'un kâğıdı".into()
            }]
        );
        assert_eq!(find(dir.path(), "KAGIDI").len(), 1);
        assert_eq!(find(dir.path(), "  "), []);
        // The middle of a word says little.
        assert_eq!(find(dir.path(), "agidi"), []);

        // A long line is cut, near the word.
        write(
            "content/a.typ",
            &format!("{} hedef {}", "kelime ".repeat(40), "x".repeat(200)),
        );
        let found = find(dir.path(), "hedef");
        assert!(found[0].text.starts_with("kelime"), "{found:?}");
        assert!(found[0].text.contains("hedef") && found[0].text.chars().count() == LENGTH);
    }
}
