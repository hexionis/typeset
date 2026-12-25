//! What the panel knows: the site's files and how its last builds went.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tokio::sync::broadcast;
use typeset_server::{BuildThread, DevServer, Event, HookWindow};
use typeset_site::build::Build;
use typeset_site::data_form::DataProblem;
use typeset_site::discover::CONTENT_DIR;
use typeset_site::output::{DEFAULT_OUT_DIR, Output, OutputFile};
use typeset_site::site::slash_path;
use typeset_site::{Config, Site, SiteOptions, settings_form};
use typeset_typst::Diagnostic;

use crate::access::Access;
use crate::desk::Desk;
use crate::files::SiteFiles;
use crate::notes::NoteFiles;
use crate::overview::{Finding, HookRun, Overview};
use crate::preferences::Kept;
use crate::publish::{Press, Publication};
use crate::shapes::Shapes;
use crate::trash::Trash;

pub(crate) struct Panel {
    pub(crate) access: Access,
    /// The site's folder.
    pub(crate) root: PathBuf,
    pub(crate) files: SiteFiles,
    pub(crate) preferences: Kept,
    pub(crate) trash: Trash,
    pub(crate) notes: NoteFiles,
    pub(crate) desk: Desk,
    pub(crate) shapes: Shapes,
    /// Where the site is served.
    pub(crate) site_url: String,
    /// How the site is built to be published, for checking it.
    pub(crate) published: SiteOptions,
    pub(crate) build_thread: BuildThread,
    build: RwLock<Arc<BuildStatus>>,
    /// The files whose change is being built.
    changed: Mutex<Vec<String>>,
    seen: RwLock<Seen>,
    /// Held while themes or packages are installed.
    installing: Mutex<()>,
    pub(crate) press: Press,
    /// Where the built site is shown, once that was asked.
    pub(crate) shown: tokio::sync::Mutex<Option<Shown>>,
    pub(crate) news: broadcast::Sender<News>,
}

/// What open panels are told as it happens.
#[derive(Debug, Clone)]
pub(crate) enum News {
    /// A build started or ended.
    Build(Arc<BuildStatus>),
    /// These files changed, by whoever it was: the panel itself, another
    /// editor, git.
    Changed(Arc<[String]>),
    /// The site is being published, or was.
    Published(Arc<Publication>),
}

/// The server of the built site.
pub(crate) struct Shown {
    pub(crate) url: String,
    pub(crate) task: tokio::task::JoinHandle<()>,
}

/// How the last builds went.
#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct BuildStatus {
    state: BuildState,
    /// Whether a build went well so far: then that version is served.
    served: bool,
    /// The last builds, the newest first.
    builds: Vec<BuildRecord>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum BuildState {
    /// One is running.
    #[default]
    Building,
    /// The site is served as its files are now.
    Ready,
    /// It has errors; the last good version is served, if there was one.
    Failed,
}

#[derive(Debug, Clone, Serialize)]
struct BuildRecord {
    /// When it ended, in milliseconds since 1970.
    at: u64,
    /// How long it took, in milliseconds.
    ms: u64,
    /// How many pages the site has, with the lists typeset makes, and how
    /// many were made again.
    pages: usize,
    rebuilt: usize,
    /// Some of the files that changed before it, and how many did; none
    /// before the first build.
    changed: Vec<String>,
    changes: usize,
    succeeded: bool,
}

/// How many builds are remembered, and how many changed files of each.
const BUILDS: usize = 12;
const CHANGED: usize = 3;

/// What the last build and the last check found.
#[derive(Debug, Clone, Default)]
pub(crate) struct Seen {
    /// None before the first build ends.
    pub(crate) overview: Option<Arc<Overview>>,
    pub(crate) checked: Option<Checked>,
    pub(crate) written: Option<Written>,
}

/// The site as it was last written to its output folder.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Written {
    at: u64,
    ms: u64,
    pages: usize,
    files: usize,
    bytes: u64,
    /// The pages that load the most, and the largest files.
    pages_by_size: Vec<Weight>,
    largest: Vec<(String, u64)>,
}

/// What a page is made of, in bytes.
#[derive(Debug, Clone, Serialize)]
struct Weight {
    url: String,
    html: usize,
    /// Its scripts, compressed.
    scripts: usize,
}

/// How many pages and files a report names.
const HEAVIEST: usize = 8;

impl Written {
    pub(crate) fn at(&self) -> u64 {
        self.at
    }

    fn new(site: &Site, build: &Build, output: &Output) -> Self {
        let bytes = |file: &OutputFile| match file {
            OutputFile::Page { html, .. } => html.len() as u64,
            OutputFile::Data(data) => data.len() as u64,
            OutputFile::Copy(path) => std::fs::metadata(path).map_or(0, |it| it.len()),
        };
        let mut largest: Vec<(String, u64)> = output
            .files
            .iter()
            .map(|(path, file)| (path.clone(), bytes(file)))
            .collect();
        let total = largest.iter().map(|it| it.1).sum();
        largest.sort_by_key(|it| std::cmp::Reverse(it.1));
        largest.truncate(HEAVIEST);
        let scripts = site.script_weights(build);
        let mut pages: Vec<Weight> = output
            .files
            .values()
            .filter_map(|file| match file {
                OutputFile::Page { url, html } => Some(Weight {
                    url: url.clone(),
                    html: html.len(),
                    scripts: scripts
                        .iter()
                        .find(|it| it.url == *url)
                        .map_or(0, |it| it.total),
                }),
                _ => None,
            })
            .collect();
        pages.sort_by_key(|it| std::cmp::Reverse(it.html + it.scripts));
        pages.truncate(HEAVIEST);
        Self {
            at: now(),
            ms: 0,
            pages: build.index.pages.len(),
            files: output.files.len(),
            bytes: total,
            pages_by_size: pages,
            largest,
        }
    }
}

/// A check of the site as it is published: without drafts, with the
/// settings of production.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Checked {
    at: u64,
    ms: u64,
    pages: usize,
    /// What the builds of the panel do not find.
    findings: Vec<Finding>,
    hooks: Vec<HookRun>,
}

impl Panel {
    /// A page is somewhere else now: what is kept about it follows.
    pub(crate) fn follow(&self, from: &str, to: &str) {
        self.files.history.moved(from, to);
        self.notes.moved(from, to);
    }

    pub(crate) fn new(
        access: Access,
        files: SiteFiles,
        server: &DevServer,
        published: SiteOptions,
    ) -> Self {
        Self {
            access,
            files,
            preferences: Kept::open(server.root()),
            trash: Trash::new(server.root()),
            notes: NoteFiles::new(server.root()),
            desk: Desk::new(server),
            shapes: Shapes::default(),
            root: server.root().to_owned(),
            site_url: server.url().to_owned(),
            published,
            build_thread: server.build_thread(),
            build: RwLock::default(),
            changed: Mutex::default(),
            seen: RwLock::default(),
            installing: Mutex::default(),
            press: Press::default(),
            shown: tokio::sync::Mutex::default(),
            news: broadcast::channel(64).0,
        }
    }

    /// Whether the panel may do what can run programs: not on a server,
    /// unless that was allowed.
    pub(crate) fn runs_programs(&self) -> bool {
        self.files.on_server.as_ref().is_none_or(|it| it.programs)
    }

    pub(crate) fn build(&self) -> Arc<BuildStatus> {
        self.build
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The settings of the site as it is published.
    pub(crate) fn config(&self) -> Result<Config, String> {
        Config::load(&self.root, &self.published.config).map_err(|err| err.to_string())
    }

    /// Whether `text` could be the site's settings.
    pub(crate) fn check_config(&self, text: &str) -> Result<(), String> {
        Config::parse(text, &self.published.config)
            .map(drop)
            .map_err(|err| err.to_string())
    }

    /// What is wrong with `text` as the site's settings.
    pub(crate) fn problems_of(&self, text: &str) -> Vec<DataProblem> {
        settings_form::check(&self.root, text, &self.published.config)
    }

    /// Waits for other themes and packages to be installed.
    pub(crate) fn installing(&self) -> MutexGuard<'_, ()> {
        self.installing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn seen(&self) -> Seen {
        self.seen
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Takes over what the server reports.
    pub(crate) fn note(&self, event: &Event<'_>) {
        if let Event::Changed(_) | Event::Built { .. } = event {
            self.desk.changed();
        }
        match event {
            Event::Changed(paths) => {
                let paths: Vec<String> = paths.iter().map(|path| slash_path(path)).collect();
                let _ = self.news.send(News::Changed(paths.as_slice().into()));
                *self.changed.lock().unwrap_or_else(PoisonError::into_inner) = paths;
                self.set(BuildStatus {
                    state: BuildState::Building,
                    ..(*self.build()).clone()
                });
            }
            Event::Built {
                site,
                build,
                rendered,
                reused,
                changed,
                elapsed,
                served,
            } => {
                let mut overview = Overview::new(site, build);
                if let Ok(config) = Config::load(&self.root, &self.published.config) {
                    overview.base_url = config.base_url.to_string();
                }
                self.look(overview, changed);
                self.ended(
                    millis(*elapsed),
                    *rendered,
                    rendered.saturating_sub(*reused),
                    *served,
                );
            }
            Event::LoadFailed(errors) => {
                let before = self.seen().overview;
                self.look(Overview::broken(before.as_deref(), errors), &[]);
                self.ended(0, 0, 0, false);
            }
            Event::Listening(_) | Event::SearchFailed(_) => {}
        }
    }

    /// Shows `overview` from now on. What the last check found about a file
    /// that `changed` since is gone.
    fn look(&self, overview: Overview, changed: &[PathBuf]) {
        let changed: Vec<String> = changed.iter().map(|path| slash_path(path)).collect();
        let mut seen = self.seen.write().unwrap_or_else(PoisonError::into_inner);
        if changed.iter().any(|path| !path.starts_with(CONTENT_DIR)) {
            // A template or a setting: it may be about every page.
            seen.checked = None;
        }
        if let Some(checked) = &mut seen.checked {
            checked.findings.retain(|finding| {
                let mut files = overview.files_of(finding);
                !files.any(|file| changed.iter().any(|it| it == file))
            });
        }
        seen.overview = Some(Arc::new(overview));
    }

    /// A build ended, after `ms` milliseconds.
    fn ended(&self, ms: u64, pages: usize, rebuilt: usize, succeeded: bool) {
        let mut changed =
            std::mem::take(&mut *self.changed.lock().unwrap_or_else(PoisonError::into_inner));
        let changes = changed.len();
        changed.truncate(CHANGED);
        let record = BuildRecord {
            at: now(),
            ms,
            pages,
            rebuilt,
            changed,
            changes,
            succeeded,
        };
        let before = self.build();
        let mut builds = before.builds.clone();
        builds.insert(0, record);
        builds.truncate(BUILDS);
        let state = if succeeded {
            BuildState::Ready
        } else {
            BuildState::Failed
        };
        self.set(BuildStatus {
            state,
            served: before.served || succeeded,
            builds,
        });
    }

    fn set(&self, build: BuildStatus) {
        let build = Arc::new(build);
        *self.build.write().unwrap_or_else(PoisonError::into_inner) = build.clone();
        let _ = self.news.send(News::Build(build));
    }

    /// Builds the site as it is published and keeps what only that finds;
    /// writes it to its output folder if it `writes` and there are no errors.
    /// On the build thread; returns when the hooks ran.
    pub(crate) fn check(&self, writes: bool) -> Vec<HookWindow> {
        let started = Instant::now();
        let found = typeset_typst::catch_panic("while checking the site", || {
            let site = Site::load(&self.root, &self.published)
                .map_err(|err| err.diagnostics(&self.root))?;
            let mut build = site.build();
            let windows = std::mem::take(&mut build.hook_windows);
            let mut written = None;
            if let (true, true, Some(output)) = (writes, build.succeeded(), &build.output) {
                match output.write(&site, Path::new(DEFAULT_OUT_DIR)) {
                    Ok(()) => written = Some(Written::new(&site, &build, output)),
                    Err(message) => build.errors.push(Diagnostic::error(message)),
                }
            }
            Ok((Overview::new(&site, &build), windows, written))
        })
        .unwrap_or_else(|crash| Err(vec![*crash]));
        let (overview, windows, written) =
            found.unwrap_or_else(|errors| (Overview::broken(None, &errors), Vec::new(), None));
        let mut seen = self.seen.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(written) = written {
            let ms = millis(started.elapsed());
            seen.written = Some(Written { ms, ..written });
        }
        let known = seen.overview.clone().unwrap_or_default();
        seen.checked = Some(Checked {
            at: now(),
            ms: millis(started.elapsed()),
            pages: overview.pages.len(),
            hooks: overview.hooks,
            findings: overview
                .findings
                .into_iter()
                .filter(|finding| !known.findings.iter().any(|it| it.is_same(finding)))
                .collect(),
        });
        windows
    }
}

pub(crate) fn millis(time: Duration) -> u64 {
    time.as_millis().try_into().unwrap_or(u64::MAX)
}

pub(crate) fn now() -> u64 {
    millis(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default(),
    )
}

/// Now in seconds, for the date of a new page.
pub(crate) fn seconds() -> i64 {
    (now() / 1000).try_into().unwrap_or(i64::MAX)
}
