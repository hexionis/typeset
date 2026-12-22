//! Publishing: the site is built with what was chosen and nothing else; if
//! that goes well it becomes a commit, which is sent, and the server is told.
//! An error before the commit leaves everything as it was.

use std::fs;
use std::io;
use std::os::unix::fs::{OpenOptionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use typeset_site::Site;
use typeset_site::config::DEPLOY_VAR;
use typeset_typst::Diagnostic;

use crate::git::{self, Git, Tree};
use crate::log::What;
use crate::panel::{News, Panel, millis, now};

/// Where the panel keeps what is not for the repository.
const OURS: &str = ".typeset/admin";

/// How a publication goes, or how the last one went.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct Publication {
    running: bool,
    /// When it ended or began, in milliseconds since 1970.
    at: u64,
    /// How many files were chosen.
    files: usize,
    /// What the commit says; none if there was nothing to commit.
    note: Option<String>,
    /// How long each step took, for those that ended: check, commit, send,
    /// tell.
    ms: Vec<u64>,
    /// The pages of the site that was built.
    pages: usize,
    commit: Option<String>,
    /// Where it was sent: `origin/main`.
    sent: Option<String>,
    /// The server was told.
    told: bool,
    failed: Option<Failed>,
}

#[derive(Debug, Clone, Serialize)]
struct Failed {
    /// `behind`, `offline`, `errors`, `git`, `told`.
    code: &'static str,
    message: String,
    /// What is wrong with the site.
    errors: Vec<Diagnostic>,
}

impl Failed {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            errors: Vec::new(),
        }
    }
}

/// What is to be published.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Order {
    /// The files that are chosen, of those git says are changed. Files that
    /// are in a commit already go in any case.
    #[serde(default)]
    files: Vec<String>,
    /// Instead: the site as it was in this commit.
    back_to: Option<String>,
    #[serde(default)]
    note: String,
}

/// The one publication that can run.
#[derive(Default)]
pub(crate) struct Press(Mutex<Publication>);

impl Press {
    pub(crate) fn now(&self) -> Publication {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Changes how it goes, and tells the open panels.
fn note(panel: &Panel, f: impl FnOnce(&mut Publication)) {
    let mut now = panel.press.0.lock().unwrap_or_else(PoisonError::into_inner);
    f(&mut now);
    let _ = panel.news.send(News::Published(Arc::new(now.clone())));
}

/// Starts to publish; what is wrong with the order itself is said at once.
pub(crate) fn start(panel: &Arc<Panel>, order: Order) -> Result<Publication, String> {
    let git = git::read(&panel.root)?.ok_or("the site is in no git repository")?;
    if git.branch.is_none() {
        return Err("no branch is checked out".into());
    }
    if order.back_to.as_ref().is_some_and(|id| !git::is_id(id)) {
        return Err("no such commit".into());
    }
    let mut paths = Vec::new();
    for file in &order.files {
        let change = git.changes.iter().find(|change| change.path == *file);
        let change = change.ok_or_else(|| format!("`{file}` has no changes"))?;
        if !change.committed {
            paths.push(change.path.clone());
            paths.extend(change.from.clone());
        }
    }
    let text = order.note.trim().to_owned();
    let commits = !paths.is_empty() || order.back_to.is_some();
    if commits && text.is_empty() {
        return Err("a commit needs a note".into());
    }
    // The server can be told again without anything new.
    let is_sent = git.ahead == 0 && (git.upstream.is_some() || git.remotes.is_empty());
    if !commits && is_sent && Server::read(&panel.root)?.is_none() {
        return Err("there is nothing to publish".into());
    }

    let mut first = panel.press.0.lock().unwrap_or_else(PoisonError::into_inner);
    if first.running {
        return Err("the site is being published already".into());
    }
    *first = Publication {
        running: true,
        at: now(),
        files: order.files.len(),
        note: commits.then(|| text.clone()),
        ..Publication::default()
    };
    let begun = first.clone();
    drop(first);
    let _ = panel.news.send(News::Published(Arc::new(begun.clone())));

    let panel = panel.clone();
    std::thread::spawn(move || {
        let work = || {
            publish(
                &panel,
                &git,
                &paths,
                order.back_to.as_deref(),
                &text,
                commits,
            )
        };
        let failed = match typeset_typst::catch_panic("while publishing the site", work) {
            Ok(done) => done.err(),
            Err(crash) => Some(Failed::new("git", crash.message.clone())),
        };
        // It is there, whether or not the server could be told.
        let is_sent = failed.as_ref().is_none_or(|it| it.code == "told");
        if let Some(server) = panel.files.on_server.as_ref().filter(|_| is_sent) {
            server.log.note(What::Published, &text);
        }
        note(&panel, |it| {
            it.running = false;
            it.at = now();
            it.failed = failed;
        });
    });
    Ok(begun)
}

fn publish(
    panel: &Arc<Panel>,
    git: &Git,
    paths: &[String],
    back_to: Option<&str>,
    text: &str,
    commits: bool,
) -> Result<(), Failed> {
    let root = &panel.root;
    let said = |message: String| Failed::new("git", message);
    let mut started = Instant::now();
    let mut ended = |more: &dyn Fn(&mut Publication)| {
        let ms = millis(started.elapsed());
        started = Instant::now();
        note(panel, |it| {
            it.ms.push(ms);
            more(it);
        });
    };

    git::fetch(root, git).map_err(|message| Failed::new("offline", message))?;
    let git = git::read(root)
        .map_err(said)?
        .ok_or_else(|| said("the repository is gone".into()))?;
    if git.behind > 0 {
        let message = format!("{} commits are only there", git.behind);
        return Err(Failed::new("behind", message));
    }
    let ours = root.join(OURS);
    fs::create_dir_all(&ours).map_err(|err| said(err.to_string()))?;
    let index = ours.join("publish.index");
    let tree = match back_to {
        Some(id) => Tree::back(root, id, index),
        None => Tree::with(root, paths, index),
    };
    let tree = tree.map_err(said)?;
    let pages = proof(panel, &tree)?;
    ended(&|it| it.pages = pages);

    let commit = match (commits, back_to) {
        (false, _) => None,
        (true, Some(_)) => Some(tree.commit(root, text).map_err(said)?),
        (true, None) => Some(git::commit(root, paths, text).map_err(said)?),
    };
    ended(&|it| it.commit.clone_from(&commit));

    let sent = git::push(root, &git).map_err(|message| Failed::new("offline", message))?;
    ended(&|it| it.sent.clone_from(&sent));

    if let Some(server) = Server::read(root).map_err(|message| Failed::new("told", message))? {
        server
            .tell()
            .map_err(|message| Failed::new("told", message))?;
        ended(&|it| it.told = true);
    }
    Ok(())
}

/// Builds the site as it is in `tree`, in a folder of its own, and gives how
/// many pages it has.
fn proof(panel: &Arc<Panel>, tree: &Tree) -> Result<usize, Failed> {
    let said = |err: io::Error| Failed::new("git", err.to_string());
    let folder = panel.root.join(OURS).join("publish");
    // What is kept for the next time: the pages that were compiled.
    let kept = panel.root.join(OURS).join("publish-cache");
    let prefix = git::prefix(&panel.root).map_err(|message| Failed::new("git", message))?;
    let site = folder.join(prefix.trim_end_matches('/'));
    clear(&folder).map_err(said)?;
    fs::create_dir_all(&site).map_err(said)?;
    tree.write_to(&panel.root, &folder)
        .map_err(|message| Failed::new("git", message))?;
    if kept.exists() && !site.join(".typeset").exists() {
        fs::rename(&kept, site.join(".typeset")).map_err(said)?;
    }
    let modules = panel.root.join("node_modules");
    if modules.is_dir() && !site.join("node_modules").exists() {
        symlink(modules, site.join("node_modules")).map_err(said)?;
    }

    let options = panel.published.clone();
    let place = site.clone();
    let (done, ended) = std::sync::mpsc::channel();
    // Between two builds: its hooks may use what those of the site use.
    panel.build_thread.run(move || {
        let made = typeset_typst::catch_panic("while checking the site", || {
            let site = Site::load(&place, &options).map_err(|err| err.diagnostics(&place))?;
            let build = site.build();
            if build.succeeded() {
                Ok(build.index.pages.len())
            } else {
                Err(build.errors)
            }
        });
        let _ = done.send(made.unwrap_or_else(|crash| Err(vec![*crash])));
        Vec::new()
    });
    let made = ended.recv();
    let _ = fs::remove_dir_all(&kept);
    let _ = fs::rename(site.join(".typeset"), &kept);
    let _ = clear(&folder);
    let made = made.map_err(|_| Failed::new("git", "the site could not be checked"))?;
    made.map_err(|errors| Failed {
        errors,
        ..Failed::new("errors", "the site has errors")
    })
}

fn clear(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// What is told that there is a new version. The address is a secret: who has
/// it can make the server work.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Server {
    url: String,
    /// Sent as `Authorization: Bearer …`.
    token: Option<String>,
}

/// What the interface knows of it.
#[derive(Debug, Serialize)]
pub(crate) struct Shown {
    host: Option<String>,
    has_token: bool,
    /// It comes from the variable, so the panel cannot change it.
    fixed: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Secrets {
    deploy: Option<Server>,
}

fn secrets(root: &Path) -> PathBuf {
    root.join(OURS).join("secrets.toml")
}

impl Server {
    fn read(root: &Path) -> Result<Option<Self>, String> {
        if let Some(url) = variable() {
            return Ok(Some(Self { url, token: None }));
        }
        match fs::read_to_string(secrets(root)) {
            Ok(text) => {
                // The error would show the line, and with it the secret.
                let secrets: Result<Secrets, _> = toml::from_str(&text);
                let secrets = secrets.map_err(|_| "`secrets.toml` cannot be read")?;
                Ok(secrets.deploy)
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    fn address(&self) -> Result<url::Url, String> {
        let url = url::Url::parse(&self.url).map_err(|_| "it is no address")?;
        if !matches!(url.scheme(), "https" | "http") || url.host().is_none() {
            return Err("the address begins with https://".into());
        }
        Ok(url)
    }

    fn tell(&self) -> Result<(), String> {
        let url = self.address()?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .user_agent(concat!("typeset/", env!("CARGO_PKG_VERSION")))
            .timeout_global(Some(Duration::from_secs(60)))
            .build()
            .into();
        let mut request = agent.post(url.as_str());
        if let Some(token) = &self.token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        request.send_empty().map(drop).map_err(|err| match err {
            ureq::Error::StatusCode(code) => format!("the server answered {code}"),
            // It may name the address.
            err => err.to_string().replace(url.as_str(), "the address"),
        })
    }
}

/// The address the variable has; it comes before the file.
fn variable() -> Option<String> {
    std::env::var(DEPLOY_VAR).ok().filter(|url| !url.is_empty())
}

pub(crate) fn server(root: &Path) -> Result<Shown, String> {
    let server = Server::read(root)?;
    let url = server.as_ref().and_then(|it| it.address().ok());
    Ok(Shown {
        host: url.and_then(|url| url.host_str().map(str::to_owned)),
        has_token: server.is_some_and(|it| it.token.is_some()),
        fixed: variable().is_some(),
    })
}

/// Keeps the server's address out of the repository; none forgets it.
pub(crate) fn keep_server(root: &Path, server: Option<Server>) -> Result<Shown, String> {
    let said = |err: io::Error| err.to_string();
    let server = server.map(|it| Server {
        url: it.url.trim().to_owned(),
        token: it
            .token
            .map(|it| it.trim().to_owned())
            .filter(|it| !it.is_empty()),
    });
    if let Some(server) = &server {
        server.address()?;
    }
    let path = secrets(root);
    let ours = root.join(OURS);
    fs::create_dir_all(&ours).map_err(said)?;
    // A site whose `.gitignore` leaves the folder out must not publish it.
    fs::write(ours.join(".gitignore"), "*\n").map_err(said)?;
    let text = toml::to_string(&Secrets { deploy: server }).map_err(|err| err.to_string())?;
    let new = ours.join(".secrets.new");
    let _ = fs::remove_file(&new);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .map_err(said)?;
    io::Write::write_all(&mut file, text.as_bytes()).map_err(said)?;
    fs::rename(new, path).map_err(said)?;
    self::server(root)
}
