//! The site's repository, through the `git` program of this computer: what
//! it says, and what publishing asks of it. Nothing is ever forced.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

/// The site's repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Git {
    /// None without a branch (a commit is checked out).
    pub(crate) branch: Option<String>,
    /// The remote branch it is published to: `origin/main`.
    pub(crate) upstream: Option<String>,
    /// The remote repositories it knows.
    pub(crate) remotes: Vec<String>,
    /// Commits that are not there yet, and those only there (as of the last
    /// fetch).
    pub(crate) ahead: usize,
    pub(crate) behind: usize,
    /// The files that differ from what is there; without an upstream, from
    /// the last commit.
    pub(crate) changes: Vec<Change>,
    /// The last commits that are there, the newest first.
    releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Change {
    /// The file, relative to the site.
    pub(crate) path: String,
    kind: Kind,
    /// Where it was, if it was moved.
    pub(crate) from: Option<String>,
    /// All of it is in a commit already.
    pub(crate) committed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/// A commit with files of the site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct Release {
    id: String,
    /// When it was made, in milliseconds since 1970.
    at: i64,
    note: String,
    /// How many files it changed.
    files: usize,
}

/// How many commits are listed.
const RELEASES: &str = "12";

/// Reads the repository the site at `root` is in; none if it is in none, in a
/// folder its repository ignores, or this computer has no git.
pub(crate) fn read(root: &Path) -> Result<Option<Git>, String> {
    let prefix = match run(root, &["rev-parse", "--show-prefix"]) {
        Ok(prefix) => prefix.trim_end().to_owned(),
        Err(Failure::NoGit) => return Ok(None),
        Err(Failure::Said(message)) if message.contains("not a git repository") => {
            return Ok(None);
        }
        Err(Failure::Said(message)) => return Err(message),
    };
    if run(root, &["check-ignore", "--quiet", "."]).is_ok() {
        return Ok(None);
    }
    read_in(root, &prefix).map(Some).map_err(|err| match err {
        Failure::NoGit => "there is no git".to_owned(),
        Failure::Said(message) => message,
    })
}

fn read_in(root: &Path, prefix: &str) -> Result<Git, Failure> {
    let status = run(
        root,
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=all",
            "--",
            ".",
        ],
    )?;
    let header = |name: &str| {
        status
            .split('\0')
            .find_map(|line| line.strip_prefix("# branch.")?.strip_prefix(name))
            .map(|value| value.trim().to_owned())
    };
    let has_commits = header("oid").is_some_and(|id| id != "(initial)");
    let upstream = header("upstream").filter(|_| has_commits);
    let distance = header("ab").unwrap_or_default();
    let mut distance = distance
        .split(' ')
        .map(|count| count.trim_start_matches(['+', '-']).parse().unwrap_or(0));

    let mut changes = if has_commits {
        let base = match &upstream {
            // What both have: what came in there since is no change of ours.
            Some(upstream) => run(root, &["merge-base", "HEAD", upstream])?
                .trim()
                .to_owned(),
            None => "HEAD".to_owned(),
        };
        let diff = ["diff", "--name-status", "-z", "-M", "--relative", &base];
        let diff = run(root, &[&diff[..], &["--", "."]].concat())?;
        let mut changes = differences(&diff);
        let open = ["diff", "--name-only", "-z", "--relative", "HEAD", "--", "."];
        let open = run(root, &open)?;
        let open: HashSet<&str> = open.split_terminator('\0').collect();
        for change in &mut changes {
            let mut files = [Some(&change.path), change.from.as_ref()].into_iter();
            change.committed = !files.any(|it| it.is_some_and(|it| open.contains(it.as_str())));
        }
        changes
    } else {
        let files = run(root, &["ls-files", "-z", "--", "."])?;
        files
            .split_terminator('\0')
            .map(|path| Change::new(Kind::Added, path))
            .collect()
    };
    changes.extend(status.split('\0').filter_map(|line| {
        // Files git does not know yet, from the repository's folder.
        let path = line.strip_prefix("? ")?.strip_prefix(prefix)?;
        Some(Change::new(Kind::Added, path))
    }));
    changes.retain(|change| !change.path.starts_with(".typeset/"));
    changes.sort_by(|a, b| a.path.cmp(&b.path));

    let releases = if has_commits {
        let tip = upstream.as_deref().unwrap_or("HEAD");
        let format = "--format=%x01%h%x00%ct%x00%s%x00";
        let log = ["log", "-n", RELEASES, "--first-parent", format];
        let log = run(root, &[&log[..], &["--shortstat", tip, "--", "."]].concat())?;
        log.split('\x01').filter_map(release).collect()
    } else {
        Vec::new()
    };
    Ok(Git {
        branch: header("head").filter(|name| name != "(detached)"),
        upstream,
        remotes: run(root, &["remote"])?.lines().map(str::to_owned).collect(),
        ahead: distance.next().unwrap_or(0),
        behind: distance.next().unwrap_or(0),
        changes,
        releases,
    })
}

impl Change {
    fn new(kind: Kind, path: &str) -> Self {
        Self {
            path: path.to_owned(),
            kind,
            from: None,
            committed: false,
        }
    }
}

/// The changes in the output of `git diff --name-status -z`: `M`, a path;
/// `R087`, two.
fn differences(diff: &str) -> Vec<Change> {
    let mut parts = diff.split_terminator('\0');
    let mut changes = Vec::new();
    while let (Some(status), Some(path)) = (parts.next(), parts.next()) {
        let change = match status.chars().next() {
            Some('A') => Change::new(Kind::Added, path),
            Some('D') => Change::new(Kind::Deleted, path),
            Some('R' | 'C') => Change {
                from: Some(path.to_owned()),
                ..Change::new(Kind::Renamed, parts.next().unwrap_or(path))
            },
            _ => Change::new(Kind::Modified, path),
        };
        changes.push(change);
    }
    changes
}

/// A commit in the output of `git log`: three fields, then ` 2 files
/// changed, …`.
fn release(text: &str) -> Option<Release> {
    let mut fields = text.splitn(4, '\0');
    let (id, at, note) = (fields.next()?, fields.next()?, fields.next()?);
    let files = fields.next()?.trim_start().split(' ').next();
    Some(Release {
        id: id.to_owned(),
        at: at.parse::<i64>().ok()? * 1000,
        note: note.to_owned(),
        files: files.and_then(|count| count.parse().ok()).unwrap_or(0),
    })
}

#[derive(Debug)]
enum Failure {
    /// This computer has no git.
    NoGit,
    Said(String),
}

impl From<Failure> for String {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::NoGit => "there is no git".to_owned(),
            Failure::Said(message) => message,
        }
    }
}

/// The output of `git <args>` in the site's folder.
fn run(root: &Path, args: &[&str]) -> Result<String, Failure> {
    // Only reading: no lock on the index.
    run_with(root, args, &[("GIT_OPTIONAL_LOCKS", "0")], None)
}

fn run_with(
    root: &Path,
    args: &[&str],
    env: &[(&str, &str)],
    input: Option<&[u8]>,
) -> Result<String, Failure> {
    let mut command = Command::new("git");
    command
        .args(args)
        .current_dir(root)
        // No question, one language.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        // The repository is that of the folder.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .envs(env.iter().copied())
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let said = |err: std::io::Error| match err.kind() {
        std::io::ErrorKind::NotFound => Failure::NoGit,
        _ => Failure::Said(err.to_string()),
    };
    let mut child = command.spawn().map_err(said)?;
    if let (Some(mut pipe), Some(input)) = (child.stdin.take(), input) {
        // It says itself why it did not read all of it.
        let _ = pipe.write_all(input);
    }
    let output = child.wait_with_output().map_err(said)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let said = String::from_utf8_lossy(&output.stderr);
        Err(Failure::Said(said.trim().to_owned()))
    }
}

/// Where the site is in its repository: ``, or `sites/mine/`.
pub(crate) fn prefix(root: &Path) -> Result<String, String> {
    Ok(run(root, &["rev-parse", "--show-prefix"])?
        .trim_end_matches('\n')
        .to_owned())
}

/// `git <args>` for another repository: ssh asks nothing either.
fn over_network(root: &Path, args: &[&str]) -> Result<String, String> {
    let has_ssh = std::env::var_os("GIT_SSH_COMMAND").is_some()
        || std::env::var_os("GIT_SSH").is_some()
        || run(root, &["config", "core.sshCommand"]).is_ok();
    let ssh = [(
        "GIT_SSH_COMMAND",
        "ssh -o BatchMode=yes -o ConnectTimeout=20",
    )];
    Ok(run_with(
        root,
        args,
        if has_ssh { &[] } else { &ssh },
        None,
    )?)
}

/// The remote of an upstream like `origin/main`.
fn remote_of(git: &Git) -> Option<&str> {
    match &git.upstream {
        Some(upstream) => git
            .remotes
            .iter()
            .filter(|it| {
                upstream
                    .strip_prefix(it.as_str())
                    .is_some_and(|it| it.starts_with('/'))
            })
            .max_by_key(|it| it.len())
            .map(String::as_str),
        None if git.remotes.len() == 1 => git.remotes.first().map(String::as_str),
        None => None,
    }
}

/// Learns what is in the repository it is published to.
pub(crate) fn fetch(root: &Path, git: &Git) -> Result<(), String> {
    match (remote_of(git), &git.upstream) {
        (Some(remote), Some(_)) => over_network(root, &["fetch", "--quiet", remote]).map(drop),
        _ => Ok(()),
    }
}

/// Sends the commits of the branch; gives where. None if there is nowhere.
pub(crate) fn push(root: &Path, git: &Git) -> Result<Option<String>, String> {
    let Some(remote) = remote_of(git) else {
        return Ok(None);
    };
    let branch = git.branch.as_deref().ok_or("no branch is checked out")?;
    let name = |upstream: &str| upstream.strip_prefix(remote).map(|it| it[1..].to_owned());
    let to = git.upstream.as_deref().and_then(name);
    let to = to.unwrap_or_else(|| branch.to_owned());
    let refs = format!("refs/heads/{branch}:refs/heads/{to}");
    over_network(root, &["push", "--quiet", "--set-upstream", remote, &refs])?;
    Ok(Some(format!("{remote}/{to}")))
}

/// Takes in what others published. The files of this computer that are not in
/// a commit stay as they are; if that cannot be, nothing changes.
pub(crate) fn pull(root: &Path) -> Result<(), String> {
    let git = read(root)?.ok_or("the site is in no git repository")?;
    fetch(root, &git)?;
    let upstream = git.upstream.ok_or("the branch is published nowhere")?;
    let merged = run_with(
        root,
        &["merge", "--quiet", "--no-edit", &upstream],
        &[],
        None,
    );
    merged.map(drop).map_err(|failure| {
        // Fails if no merge had begun.
        let _ = run_with(root, &["merge", "--abort"], &[], None);
        failure.into()
    })
}

/// A version of the repository's files that is in no commit yet.
pub(crate) struct Tree {
    id: String,
    /// Its index, for writing the files out.
    index: PathBuf,
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.index);
    }
}

impl Tree {
    /// The last commit with the files at `paths` as they are now. `index` is
    /// a file for its use.
    pub(crate) fn with(root: &Path, paths: &[String], index: PathBuf) -> Result<Self, String> {
        let tree = Self {
            id: String::new(),
            index,
        };
        let _ = std::fs::remove_file(&tree.index);
        if run(root, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_ok() {
            tree.run(root, &["read-tree", "HEAD"], None)?;
        }
        if !paths.is_empty() {
            let add = [&["--literal-pathspecs", "add", "--all"][..], &FROM_INPUT].concat();
            tree.run(root, &add, Some(&listed(paths)))?;
        }
        tree.written(root)
    }

    /// The last commit with the site as it was in the commit `id`.
    pub(crate) fn back(root: &Path, id: &str, index: PathBuf) -> Result<Self, String> {
        let tree = Self {
            id: String::new(),
            index,
        };
        let _ = std::fs::remove_file(&tree.index);
        let prefix = prefix(root)?;
        if prefix.is_empty() {
            tree.run(root, &["read-tree", id], None)?;
        } else {
            tree.run(root, &["read-tree", "HEAD"], None)?;
            tree.run(root, &["rm", "-r", "--cached", "--quiet", "--", "."], None)?;
            let of_site = format!("{id}:{}", prefix.trim_end_matches('/'));
            tree.run(
                root,
                &["read-tree", &format!("--prefix={prefix}"), &of_site],
                None,
            )?;
        }
        tree.written(root)
    }

    fn run(&self, root: &Path, args: &[&str], input: Option<&[u8]>) -> Result<String, String> {
        let index = self.index.to_string_lossy();
        Ok(run_with(root, args, &[("GIT_INDEX_FILE", &index)], input)?)
    }

    fn written(mut self, root: &Path) -> Result<Self, String> {
        self.id = self.run(root, &["write-tree"], None)?.trim().to_owned();
        Ok(self)
    }

    /// Writes the site's files into `folder`, where the site is as deep as it
    /// is in the repository.
    pub(crate) fn write_to(&self, root: &Path, folder: &Path) -> Result<(), String> {
        let to = format!("--prefix={}/", folder.display());
        self.run(
            root,
            &["checkout-index", "--all", "--force", "--quiet", &to],
            None,
        )?;
        Ok(())
    }

    /// Makes it the next commit of the branch. The files of this computer
    /// stay as they are.
    pub(crate) fn commit(&self, root: &Path, note: &str) -> Result<String, String> {
        let head = run(root, &["rev-parse", "HEAD"])?.trim().to_owned();
        let made = ["commit-tree", &self.id, "-p", &head, "-F", "-"];
        let made = run_with(root, &made, &[], Some(note.as_bytes()))?
            .trim()
            .to_owned();
        // Only if the branch is where it was.
        run_with(
            root,
            &["update-ref", "-m", "typeset: back", "HEAD", &made, &head],
            &[],
            None,
        )?;
        run_with(root, &["reset", "--quiet", "--", "."], &[], None)?;
        Ok(made)
    }
}

const FROM_INPUT: [&str; 2] = ["--pathspec-from-file=-", "--pathspec-file-nul"];

fn listed(paths: &[String]) -> Vec<u8> {
    paths.join("\0").into_bytes()
}

/// A commit of the files at `paths` as they are now, and of nothing else.
pub(crate) fn commit(root: &Path, paths: &[String], note: &str) -> Result<String, String> {
    let list = listed(paths);
    // Git commits only files it knows.
    let add = [&["--literal-pathspecs", "add", "--all"][..], &FROM_INPUT].concat();
    run_with(root, &add, &[], Some(&list))?;
    // The note cannot come the same way as the paths.
    let note = format!("--message={note}");
    let commit = [
        "--literal-pathspecs",
        "commit",
        "--quiet",
        "--only",
        "--cleanup=whitespace",
        &note,
    ];
    run_with(root, &[&commit[..], &FROM_INPUT].concat(), &[], Some(&list))?;
    Ok(run(root, &["rev-parse", "HEAD"])?.trim().to_owned())
}

/// Whether `id` is what git calls a commit, and nothing else git may read.
pub(crate) fn is_id(id: &str) -> bool {
    (4..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit())
}

/// The version the site's files are compared to: what is published.
fn base(root: &Path) -> Result<Option<String>, String> {
    if run(root, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_err() {
        return Ok(None);
    }
    let base = run(root, &["merge-base", "HEAD", "@{upstream}"]);
    Ok(Some(base.map_or_else(
        |_| "HEAD".to_owned(),
        |id| id.trim().to_owned(),
    )))
}

/// How a file differs from another version of it.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Difference {
    /// Runs of lines, only those near a change.
    hunks: Vec<Vec<Line>>,
    /// It is no text.
    binary: bool,
    /// There is more than is told.
    cut: bool,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
struct Line {
    /// Its number in the file as it is now.
    line: usize,
    /// Its parts: ` ` in both, `-` only before, `+` only now.
    pieces: Vec<(char, String)>,
}

/// How many lines of a difference are told.
const LINES: usize = 600;

/// How the file at `path` differs from what it was in the commit `of`, at
/// `from` if it was there; without a commit, from what is published.
pub(crate) fn difference(
    root: &Path,
    path: &str,
    from: Option<&str>,
    of: Option<&str>,
) -> Result<Difference, String> {
    let of = match of {
        Some(of) => Some(of.to_owned()),
        None => base(root)?,
    };
    let known = run(
        root,
        &[
            "--literal-pathspecs",
            "ls-files",
            "--error-unmatch",
            "--",
            path,
        ],
    );
    let words = [
        "diff",
        "--word-diff=porcelain",
        "-U1",
        "--no-color",
        "--no-ext-diff",
    ];
    let found = match &of {
        Some(of) if known.is_ok() || !root.join(path).exists() => {
            let mut args = vec!["--literal-pathspecs"];
            args.extend(words);
            args.extend(["-M", "--relative", of, "--"]);
            args.extend(from);
            args.push(path);
            run(root, &args)?
        }
        _ => {
            // All of it is new. Only what git would take: not what it is told
            // to leave out, which can be secret, and not where a link goes.
            let others = ["--literal-pathspecs", "ls-files", "-z", "--others"];
            let others = [&others[..], &["--exclude-standard", "--", path]].concat();
            let is_new = run(root, &others)?
                .split_terminator('\0')
                .any(|it| it == path);
            let file = root.join(path);
            if !(is_new || known.is_ok())
                || path.starts_with(".typeset/")
                || !file.symlink_metadata().is_ok_and(|it| it.is_file())
            {
                return Ok(Difference::default());
            }
            let Ok(data) = std::fs::read(file) else {
                return Ok(Difference::default());
            };
            return Ok(all_new(&data));
        }
    };
    Ok(read_words(&found))
}

fn all_new(data: &[u8]) -> Difference {
    let Ok(text) = std::str::from_utf8(data) else {
        return Difference {
            binary: true,
            ..Difference::default()
        };
    };
    let line = |(i, text): (usize, &str)| Line {
        line: i + 1,
        pieces: vec![('+', text.to_owned())],
    };
    let hunk: Vec<Line> = text.lines().take(LINES).enumerate().map(line).collect();
    Difference {
        cut: text.lines().nth(LINES).is_some(),
        hunks: if hunk.is_empty() {
            Vec::new()
        } else {
            vec![hunk]
        },
        binary: false,
    }
}

/// Reads `git diff --word-diff=porcelain`: a part of a line on each line, `~`
/// where one ends.
fn read_words(text: &str) -> Difference {
    let mut found = Difference::default();
    let (mut in_hunk, mut lines) = (false, 0);
    let mut number = 1;
    for row in text.lines() {
        if row.starts_with("diff --git ") {
            in_hunk = false;
        } else if !in_hunk && row.starts_with("Binary files ") {
            found.binary = true;
        } else if let Some(at) = row.strip_prefix("@@ -") {
            // `1,2 +3,4 @@ …`: from line 3 on.
            let start = at.split_once('+').map_or("", |it| it.1);
            let start = start.split([',', ' ']).next().unwrap_or_default();
            number = start.parse().unwrap_or(1).max(1);
            in_hunk = true;
            found.hunks.push(vec![Line {
                line: number,
                pieces: Vec::new(),
            }]);
        } else if in_hunk && let Some(hunk) = found.hunks.last_mut() {
            if row == "~" {
                lines += 1;
                if lines == LINES {
                    found.cut = true;
                    break;
                }
                // A line that is gone has no number now.
                let is_gone = hunk.last().is_some_and(|line| {
                    !line.pieces.is_empty() && line.pieces.iter().all(|it| it.0 == '-')
                });
                number += usize::from(!is_gone);
                hunk.push(Line {
                    line: number,
                    pieces: Vec::new(),
                });
            } else if let (Some(line), Some(kind @ (' ' | '-' | '+'))) =
                (hunk.last_mut(), row.chars().next())
            {
                line.pieces.push((kind, row[1..].to_owned()));
            }
        }
    }
    for hunk in &mut found.hunks {
        if hunk.last().is_some_and(|line| line.pieces.is_empty()) {
            hunk.pop();
        }
    }
    found.hunks.retain(|hunk| !hunk.is_empty());
    found
}

/// A version of one file.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Version {
    #[serde(flatten)]
    commit: Commit,
    /// Where the file was then.
    path: String,
    /// It is not there anymore in this one.
    gone: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Commit {
    id: String,
    at: i64,
    note: String,
}

/// The commits that changed the file at `path`, the newest first.
pub(crate) fn history(root: &Path, path: &str) -> Result<Vec<Version>, String> {
    if base(root)?.is_none() {
        return Ok(Vec::new());
    }
    let log = run(
        root,
        &[
            "--literal-pathspecs",
            "-c",
            "core.quotePath=false",
            "log",
            "-n",
            "50",
            "--follow",
            "--relative",
            "--name-status",
            "--format=%x01%h%x00%ct%x00%s%x00",
            "--",
            path,
        ],
    )?;
    Ok(log
        .split('\x01')
        .filter_map(|text| {
            let mut fields = text.splitn(4, '\0');
            let (id, at, note) = (fields.next()?, fields.next()?, fields.next()?);
            let status = fields.next()?.trim();
            Some(Version {
                commit: Commit {
                    id: id.to_owned(),
                    at: at.parse::<i64>().ok()? * 1000,
                    note: note.to_owned(),
                },
                path: status.rsplit('\t').next().unwrap_or(path).to_owned(),
                gone: status.starts_with('D'),
            })
        })
        .collect())
}

/// The files of the site that a commit changed.
pub(crate) fn files_of(root: &Path, id: &str) -> Result<Vec<String>, String> {
    let args = [
        "show",
        "--format=",
        "--name-only",
        "-z",
        "--relative",
        "--first-parent",
        id,
        "--",
        ".",
    ];
    let files = run(root, &args)?;
    Ok(files
        .split_terminator('\0')
        .map(|it| it.trim_start().to_owned())
        .collect())
}

/// The text of the file at `path` in the commit `of`; without one, as it is
/// published.
pub(crate) fn text_of(root: &Path, path: &str, of: Option<&str>) -> Result<String, String> {
    let of = match of {
        Some(of) => of.to_owned(),
        None => base(root)?.ok_or("there is no commit yet")?,
    };
    let text = run(root, &["show", &format!("{of}:./{path}")])?;
    if text.contains(['\0', '\u{fffd}']) {
        return Err(format!("`{path}` is no text"));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// Runs git as somebody, whatever this computer's settings are.
    fn git(dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.com"])
            .args([
                "-c",
                "init.defaultBranch=main",
                "-c",
                "commit.gpgSign=false",
            ])
            .args(args)
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
    }

    fn write(dir: &Path, path: &str, text: &str) {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn kinds(git: &Git) -> Vec<(&str, Kind)> {
        git.changes
            .iter()
            .map(|change| (change.path.as_str(), change.kind))
            .collect()
    }

    #[test]
    fn a_site_in_a_folder_of_a_repository() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("work/site");
        write(
            &root,
            "content/a.typ",
            "A\nand more, so that it is found again\n",
        );
        write(&root, "content/b.typ", "B\n");
        write(&root, "content/ç d.typ", "D\n");
        // No repository, then one without a commit.
        assert_eq!(read(&root).unwrap(), None);
        let work = dir.path().join("work");
        git(&work, &["init", "-q"]);
        let site = read(&root).unwrap().unwrap();
        assert_eq!(site.branch.as_deref(), Some("main"));
        assert_eq!(site.changes.len(), 3);
        assert_eq!(site.releases, []);

        git(&work, &["add", "."]);
        git(&work, &["commit", "-qm", "İlk sürüm"]);
        let site = read(&root).unwrap().unwrap();
        assert_eq!((site.upstream.as_deref(), &*site.changes), (None, &[][..]));
        assert_eq!(site.releases[0].note, "İlk sürüm");
        assert_eq!(site.releases[0].files, 3);

        // Published: from then on, what differs from there counts.
        let remote = dir.path().join("remote.git");
        git(dir.path(), &["init", "-q", "--bare", "remote.git"]);
        git(
            &work,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        git(&work, &["push", "-qu", "origin", "main"]);
        write(&work, "README.md", "not the site's");
        fs::rename(root.join("content/a.typ"), root.join("content/new.typ")).unwrap();
        write(&root, "content/b.typ", "B2\n");
        git(&work, &["add", "."]);
        git(&work, &["commit", "-qm", "Second"]);
        fs::remove_file(root.join("content/ç d.typ")).unwrap();
        write(&root, "content/e.typ", "E\n");
        let site = read(&root).unwrap().unwrap();
        assert_eq!(site.upstream.as_deref(), Some("origin/main"));
        assert_eq!((site.ahead, site.behind), (1, 0));
        assert_eq!(
            kinds(&site),
            [
                ("content/b.typ", Kind::Modified),
                ("content/e.typ", Kind::Added),
                ("content/new.typ", Kind::Renamed),
                ("content/ç d.typ", Kind::Deleted),
            ]
        );
        assert_eq!(site.changes[2].from.as_deref(), Some("content/a.typ"));
        // The commit that is not there yet is none of its releases.
        assert_eq!(site.releases.len(), 1);

        // The repository keeps nothing of a folder it ignores.
        let ignored = work.join("target/site");
        write(&ignored, "content/a.typ", "A\n");
        write(&work, ".gitignore", "/target\n");
        assert_eq!(read(&ignored).unwrap(), None);
    }
}
