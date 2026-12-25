//! What a page was after each time it was saved, for going back to it: a
//! file for each page in `.typeset/admin/history/`, which neither git nor
//! `typeset clean` touches. A line of it says what a save changed; every now
//! and then one has the whole text, so that a line that got lost costs little.

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use typeset_typst::writing::blocks;

/// A larger file loses the saves that no bar stands for.
const MOST: usize = 4 * 1024 * 1024;

/// After so many changes there is a whole text again.
const WHOLE_EVERY: usize = 50;

/// What was saved within this time of a bar's first save is in that bar too,
/// and in the last hour within a shorter one.
const BAR: u64 = 5 * 60 * 1000;
const NEW_BAR: u64 = 60 * 1000;
const HOUR: u64 = 60 * 60 * 1000;

/// What a save took out if the bar before must show the text before it.
const MUCH: usize = 80;

/// A line of the file.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Line {
    /// In milliseconds since 1970.
    #[serde(default)]
    at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    /// These bytes of the text before became this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    change: Option<(usize, usize, String)>,
    /// The hash of the text after the change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hash: Option<String>,
    /// The page had this path until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    at: u64,
    text: String,
}

/// Several saves close to each other, as the strip of time shows them.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Bar {
    /// The last of them, which it shows.
    pub(crate) at: u64,
    pub(crate) words: usize,
    /// Since the bar before.
    pub(crate) added: usize,
    pub(crate) removed: usize,
}

pub(crate) struct History {
    folder: PathBuf,
    /// One line at a time.
    writing: Mutex<()>,
}

impl History {
    pub(crate) fn new(root: &Path) -> Self {
        Self {
            folder: root.join(".typeset/admin/history"),
            writing: Mutex::new(()),
        }
    }

    fn file(&self, path: &str) -> PathBuf {
        self.folder.join(format!("{}.jsonl", name_of(path)))
    }

    /// The page `path` was saved: `before` (from `since`) became `after`. Only
    /// what cannot be kept is lost; the save itself is done.
    pub(crate) fn saved(&self, path: &str, before: Option<(&str, u64)>, after: &str, now: u64) {
        if !path.ends_with(".typ") {
            return;
        }
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = self.add(path, before, Some(after), now);
    }

    /// The page is `text` now, whoever wrote it.
    pub(crate) fn seen(&self, path: &str, text: &str, since: u64, now: u64) {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = self.add(path, Some((text, since)), None, now);
    }

    fn add(
        &self,
        path: &str,
        before: Option<(&str, u64)>,
        after: Option<&str>,
        now: u64,
    ) -> std::io::Result<()> {
        let file = self.file(path);
        let old = fs::read(&file).unwrap_or_default();
        let (versions, since_whole) = replay(&old);
        let mut last = versions.last().cloned();
        let mut lines = Vec::new();
        // Somebody else wrote it, with another program.
        if let Some((text, since)) = before
            && last.as_ref().is_none_or(|it| it.text != text)
        {
            let least = last.as_ref().map_or(0, |it| it.at + 1);
            let version = Version {
                at: since.min(now.saturating_sub(1)).max(least),
                text: text.to_owned(),
            };
            lines.push(whole(&version));
            last = Some(version);
        }
        if let Some(text) = after
            && last.as_ref().is_none_or(|it| it.text != text)
        {
            let version = Version {
                at: last.as_ref().map_or(now, |it| now.max(it.at + 1)),
                text: text.to_owned(),
            };
            lines.push(match &last {
                Some(last) if lines.is_empty() && since_whole < WHOLE_EVERY => {
                    changed(last, &version)
                }
                _ => whole(&version),
            });
        }
        if lines.is_empty() {
            return Ok(());
        }
        fs::create_dir_all(&self.folder)?;
        let mut text = String::new();
        // The last line may be one that was not written to its end.
        if old.last().is_some_and(|byte| *byte != b'\n') {
            text.push('\n');
        }
        for line in &lines {
            text.push_str(&serde_json::to_string(line)?);
            text.push('\n');
        }
        if old.len() + text.len() > MOST {
            let mut all = old;
            all.extend(text.as_bytes());
            return write(&file, &thinned(&all, now)?);
        }
        let mut file = OpenOptions::new().append(true).create(true).open(file)?;
        file.write_all(text.as_bytes())
    }

    fn versions(&self, path: &str) -> Vec<Version> {
        let lines = fs::read(self.file(path)).unwrap_or_default();
        let (mut versions, _) = replay(&lines);
        versions.sort_by_key(|it| it.at);
        versions
    }

    /// The page's saves, the oldest first.
    pub(crate) fn bars(&self, path: &str, now: u64) -> Vec<Bar> {
        let mut bars = Vec::new();
        let mut before: Vec<String> = Vec::new();
        for (i, Version { at, text }) in ends(self.versions(path), now).into_iter().enumerate() {
            let words = words(&text);
            let (added, removed) = if i == 0 {
                (words.len(), 0)
            } else {
                difference(&before, &words)
            };
            bars.push(Bar {
                at,
                words: words.len(),
                added,
                removed,
            });
            before = words;
        }
        bars
    }

    /// The page as it was saved at `at`.
    pub(crate) fn text(&self, path: &str, at: u64) -> Option<String> {
        let versions = self.versions(path);
        versions
            .into_iter()
            .find(|it| it.at == at)
            .map(|it| it.text)
    }

    /// The page is somewhere else now, and its history with it.
    pub(crate) fn moved(&self, from: &str, to: &str) {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let (old, new) = (self.file(from), self.file(to));
        let Ok(mut lines) = fs::read(&old) else {
            return;
        };
        let note = Line {
            from: Some(from.to_owned()),
            ..Line::default()
        };
        let Ok(note) = serde_json::to_string(&note) else {
            return;
        };
        lines.extend(format!("\n{note}\n").as_bytes());
        // What was there before stays there.
        lines.extend(fs::read(&new).unwrap_or_default());
        if write(&new, &lines).is_ok() {
            let _ = fs::remove_file(old);
        }
    }

    /// Where the page came from when it moved last.
    pub(crate) fn origin(&self, path: &str) -> Option<String> {
        let lines = fs::read(self.file(path)).ok()?;
        read(&lines).filter_map(|line| line.from).last()
    }

    /// The page is gone for good.
    pub(crate) fn forget(&self, path: &str) {
        let _one = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = fs::remove_file(self.file(path));
    }
}

/// What a page's own files are called in the panel's folders.
pub(crate) fn name_of(path: &str) -> String {
    blake3::hash(path.as_bytes()).to_hex()[..32].to_owned()
}

/// Puts `data` in the place of a file in one step.
pub(crate) fn write(file: &Path, data: &[u8]) -> std::io::Result<()> {
    let new = file.with_extension("new");
    fs::write(&new, data)?;
    fs::rename(new, file)
}

fn read(lines: &[u8]) -> impl Iterator<Item = Line> {
    let lines = lines.split(|byte| *byte == b'\n');
    lines.filter_map(|line| serde_json::from_slice(line).ok())
}

/// The versions that `lines` say, and how many changes there are since the
/// last whole text. What cannot be read is left out, with what builds on it.
fn replay(lines: &[u8]) -> (Vec<Version>, usize) {
    let mut versions: Vec<Version> = Vec::new();
    let mut now: Option<String> = None;
    let mut count = 0;
    for line in read(lines) {
        if let Some(text) = line.text {
            now = Some(text);
            count = 0;
        } else if let (Some(text), Some((from, to, put))) = (&mut now, line.change) {
            let is_there = from <= to && text.is_char_boundary(from) && text.is_char_boundary(to);
            if is_there {
                text.replace_range(from..to, &put);
            }
            if !is_there || line.hash.as_ref() != Some(&hash(text)) {
                now = None;
                count = WHOLE_EVERY;
                continue;
            }
            count += 1;
        } else {
            continue;
        }
        versions.extend(now.clone().map(|text| Version { at: line.at, text }));
    }
    if now.is_none() {
        count = WHOLE_EVERY;
    }
    (versions, count)
}

fn hash(text: &str) -> String {
    blake3::hash(text.as_bytes()).to_hex()[..16].to_owned()
}

fn whole(version: &Version) -> Line {
    Line {
        at: version.at,
        text: Some(version.text.clone()),
        ..Line::default()
    }
}

fn changed(before: &Version, after: &Version) -> Line {
    let (old, new) = (&before.text, &after.text);
    let same = |(a, b): &(char, char)| a == b;
    let size = |pairs: usize, chars: &mut dyn Iterator<Item = char>| {
        chars.take(pairs).map(char::len_utf8).sum::<usize>()
    };
    let start = old.chars().zip(new.chars()).take_while(same).count();
    let start = size(start, &mut old.chars());
    let (old_rest, new_rest) = (&old[start..], &new[start..]);
    let pairs = old_rest.chars().rev().zip(new_rest.chars().rev());
    let end = pairs.take_while(same).count();
    let end = size(end, &mut old_rest.chars().rev());
    Line {
        at: after.at,
        change: Some((
            start,
            old.len() - end,
            new[start..new.len() - end].to_owned(),
        )),
        hash: Some(hash(new)),
        ..Line::default()
    }
}

/// The last version of each bar.
fn ends(versions: Vec<Version>, now: u64) -> Vec<Version> {
    let mut ends: Vec<Version> = Vec::new();
    let mut first = 0;
    for version in versions {
        let time = if version.at + HOUR > now {
            NEW_BAR
        } else {
            BAR
        };
        let before = ends.last().map(|it| it.text.len());
        if before.is_none_or(|before| version.text.len() + MUCH < before)
            || version.at >= first + time
        {
            first = version.at;
        } else {
            ends.pop();
        }
        ends.push(version);
    }
    ends
}

/// `lines` with only what the bars show; the older half of them goes too if
/// that is still too much.
fn thinned(lines: &[u8], now: u64) -> std::io::Result<Vec<u8>> {
    let mut kept = ends(replay(lines).0, now);
    loop {
        let mut out = Vec::new();
        for (i, version) in kept.iter().enumerate() {
            let line = if i % WHOLE_EVERY == 0 {
                whole(version)
            } else {
                changed(&kept[i - 1], version)
            };
            out.extend(serde_json::to_vec(&line)?);
            out.push(b'\n');
        }
        if out.len() <= MOST / 2 || kept.len() < 2 {
            return Ok(out);
        }
        kept.drain(..kept.len() / 2);
    }
}

/// The words somebody reads in a page.
fn words(text: &str) -> Vec<String> {
    let blocks = blocks(text);
    let fields = blocks.iter().flat_map(|block| &block.fields);
    fields
        .flat_map(|field| {
            let text: String = field.runs.iter().map(|run| run.text.as_str()).collect();
            let is_word = |word: &&str| word.contains(char::is_alphanumeric);
            let words = text.split_whitespace().filter(is_word);
            words.map(str::to_owned).collect::<Vec<_>>()
        })
        .collect()
}

/// How many words of `new` are not in `old`, and the other way round.
fn difference(old: &[String], new: &[String]) -> (usize, usize) {
    let mut counts: HashMap<&str, isize> = HashMap::new();
    for word in new {
        *counts.entry(word).or_default() += 1;
    }
    for word in old {
        *counts.entry(word).or_default() -= 1;
    }
    let sum = |sign: isize| counts.values().map(|it| (it * sign).max(0)).sum::<isize>();
    (sum(1).unsigned_abs(), sum(-1).unsigned_abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "content/a.typ";
    const MINUTE: u64 = 60 * 1000;

    fn history() -> (tempfile::TempDir, History) {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path());
        (dir, history)
    }

    fn texts(history: &History, path: &str) -> Vec<(u64, String)> {
        let versions = history.versions(path).into_iter();
        versions.map(|it| (it.at, it.text)).collect()
    }

    #[test]
    fn each_save_can_be_read_again() {
        let (_dir, history) = history();
        let mut before = "bir şey".to_owned();
        history.saved(PAGE, Some((&before, 5)), "iki şey", 1000);
        assert_eq!(history.text(PAGE, 5).as_deref(), Some("bir şey"));
        before = "iki şey".to_owned();
        for i in 0..120 {
            let after = format!("{before} ğ{i}");
            history.saved(PAGE, Some((&before, 0)), &after, 2000 + i);
            before = after;
        }
        let all = texts(&history, PAGE);
        assert_eq!(all.len(), 122);
        assert!(all.windows(2).all(|it| it[0].0 < it[1].0));
        assert_eq!(history.text(PAGE, 2119), Some(before.clone()));
        // The same again is no save, and one at the same time is still later.
        history.saved(PAGE, Some((&before, 0)), &before, 9000);
        history.saved(PAGE, Some((&before, 0)), "x", 2119);
        let all = texts(&history, PAGE);
        assert_eq!((all.len(), all[122].0), (123, 2120));
        // Changes are short.
        let lines = fs::read_to_string(history.file(PAGE)).unwrap();
        assert!(lines.lines().filter(|it| it.contains("\"text\"")).count() < 5);
    }

    #[test]
    fn a_line_that_got_lost_costs_only_what_builds_on_it() {
        let (_dir, history) = history();
        history.saved(PAGE, None, "a", 1);
        history.saved(PAGE, Some(("a", 1)), "ab", 2);
        history.saved(PAGE, Some(("ab", 2)), "abc", 3);
        let file = history.file(PAGE);
        let lines = fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = lines.lines().collect();
        // The computer went off while the last one was written.
        fs::write(
            &file,
            format!("{}\n{}\n{}", lines[0], lines[1], &lines[2][..9]),
        )
        .unwrap();
        history.saved(PAGE, Some(("abc", 3)), "abcd", 4);
        let seen: Vec<String> = texts(&history, PAGE).into_iter().map(|it| it.1).collect();
        assert_eq!(seen, ["a", "ab", "abc", "abcd"]);
        // A line in the middle.
        fs::write(&file, format!("{}\n{}\n", lines[0], lines[2])).unwrap();
        assert_eq!(texts(&history, PAGE).len(), 1);
        history.saved(PAGE, Some(("abc", 3)), "abcd", 4);
        assert_eq!(history.text(PAGE, 4).as_deref(), Some("abcd"));
    }

    #[test]
    fn bars_are_saves_close_to_each_other() {
        let (_dir, history) = history();
        history.saved(PAGE, None, "one two three", MINUTE);
        history.saved(PAGE, Some(("one two three", 0)), "one two", 2 * MINUTE);
        history.saved(PAGE, Some(("one two", 0)), "one four *five*", 7 * MINUTE);
        let bar = |at, words, added, removed| Bar {
            at: at * MINUTE,
            words,
            added,
            removed,
        };
        let day = 24 * HOUR;
        assert_eq!(history.bars(PAGE, day), [bar(2, 2, 2, 0), bar(7, 3, 2, 1)]);
        // A short time ago they are told apart better.
        assert_eq!(history.bars(PAGE, 8 * MINUTE).len(), 3);
        // What another program wrote is there too.
        history.seen(PAGE, "= Title", 20 * MINUTE, 30 * MINUTE);
        assert_eq!(history.bars(PAGE, day)[2], bar(20, 1, 1, 3));
        history.seen(PAGE, "= Title", 40 * MINUTE, 50 * MINUTE);
        assert_eq!(history.bars(PAGE, day).len(), 3);
        // The text before much of it was deleted can always be found.
        let long = "word ".repeat(40);
        history.saved(PAGE, Some(("= Title", 0)), &long, 60 * MINUTE);
        history.saved(PAGE, Some((&long, 0)), "word", 60 * MINUTE + 10);
        assert_eq!(history.bars(PAGE, day).len(), 5);
    }

    #[test]
    fn a_page_that_moves_takes_its_history_along() {
        let (_dir, history) = history();
        let to = "content/b.typ";
        history.saved(PAGE, None, "a", 1);
        history.saved(to, None, "a", 5);
        history.moved(PAGE, to);
        assert_eq!(history.origin(to).as_deref(), Some(PAGE));
        assert_eq!(texts(&history, to), [(1, "a".into()), (5, "a".into())]);
        assert!(history.versions(PAGE).is_empty());
        history.forget(to);
        assert!(history.versions(to).is_empty());
    }

    #[test]
    fn a_long_history_gets_thinner() {
        let (_dir, history) = history();
        let text = |i: u64| format!("{i} {}", "word ".repeat(40_000));
        let mut before = text(0);
        for i in 1..60 {
            // Different from the first letter to the last.
            let after = format!("{}{i}", text(i));
            history.saved(PAGE, Some((&before, 0)), &after, i * MINUTE);
            before = after;
        }
        assert!(fs::metadata(history.file(PAGE)).unwrap().len() <= MOST as u64);
        assert_eq!(history.text(PAGE, 59 * MINUTE), Some(before));
        assert!(history.bars(PAGE, 60 * MINUTE).len() > 2);
    }
}
