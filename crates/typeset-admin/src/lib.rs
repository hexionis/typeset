//! The admin panel: `typeset admin` (KR-16).
//!
//! The panel edits the site's own files; they and git stay the only truth.
//! It runs next to the development server of `typeset dev` ([`DevServer`]),
//! in one process with one watcher and one build: the server shows the site
//! as it is, the panel changes it.
//!
//! - The panel has an address of its own, apart from the site's. To a
//!   browser they are two origins, so the site's scripts cannot use the
//!   panel ([`access`] says who can).
//! - `/api/v1/` is the panel's JSON API ([`api`]). It is internal: only the
//!   interface this crate ships uses it, and it changes with it.
//! - Everything else is the interface ([`ui`]): TypeScript and Preact,
//!   compiled by typeset's own asset pipeline and put into the binary.
//!
//! On a server ([`Public`]) the owner comes in with a password and a code
//! ([`login`]), and the panel does less ([`limits`]).
//!
//! Nothing here is used by `typeset build`: the published site has no panel.

use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;

use typeset_server::{Companion, DevServer, Event, Reporter};
use typeset_site::SiteOptions;

mod access;
mod api;
mod changes;
mod data;
mod desk;
mod edits;
mod files;
mod find;
mod gate;
mod git;
mod history;
mod limits;
mod log;
mod login;
mod media;
mod menus;
mod notes;
mod overview;
mod packages;
mod pages;
mod panel;
mod preferences;
mod publish;
mod settings;
mod shapes;
mod sources;
mod terms;
mod theme;
mod thumbnail;
mod trash;
mod ui;

use access::Access;
use files::SiteFiles;
use limits::OnServer;
use log::Log;
use login::Login;
use panel::Panel;

pub use login::{NewLogin, state_folder};

/// The panel on a server, for browsers elsewhere.
pub struct Public {
    /// Its address, behind a proxy with HTTPS: `https://panel.example.com/`.
    pub url: String,
    /// Where its login is ([`state_folder`]).
    pub folder: PathBuf,
    /// Whether it may change what runs programs on the server.
    pub programs: bool,
}

/// The panel, listening but not yet serving.
pub struct Admin {
    server: DevServer,
    listener: TcpListener,
    panel: Arc<Panel>,
    link: String,
}

impl Admin {
    /// The panel of the site `server` serves, listening at `address`.
    /// `published` is how the site is built to be published, `public` where
    /// browsers reach the panel if that is not on this computer.
    pub fn bind(
        server: DevServer,
        published: SiteOptions,
        address: SocketAddr,
        public: Option<Public>,
    ) -> Result<Self, String> {
        let listener = TcpListener::bind(address)
            .map_err(|err| format!("cannot listen at {address}: {err}"))?;
        let address = listener
            .local_addr()
            .map_err(|err| format!("cannot read the panel's address: {err}"))?;
        let url = public.as_ref().map(|it| it.url.clone());
        let url = url::Url::parse(&url.unwrap_or_else(|| format!("http://{address}/")))
            .map_err(|err| format!("the panel's address is not valid: {err}"))?;
        let mut files = SiteFiles::open(server.root())
            .map_err(|err| format!("cannot open `{}`: {err}", server.root().display()))?;
        let (access, link) = match public {
            None => {
                let (access, key) = Access::new(&url);
                (access, format!("{url}?{}={key}", ui::KEY_PARAMETER))
            }
            Some(public) => {
                files.on_server = Some(OnServer {
                    log: Arc::new(Log::new(&public.folder)),
                    programs: public.programs,
                });
                let login = Arc::new(Login::open(public.folder));
                (Access::by_password(&url, login), url.to_string())
            }
        };
        Ok(Self {
            link,
            panel: Arc::new(Panel::new(access, files, &server, published)),
            server,
            listener,
        })
    }

    /// The link that opens the panel. On the owner's computer it holds the
    /// key: only for the owner.
    pub fn link(&self) -> &str {
        &self.link
    }

    /// A link that opens the panel once, for starting the browser with.
    pub fn link_once(&self) -> String {
        let address = self.link.split('?').next().unwrap_or_default();
        format!(
            "{address}?{}={}",
            ui::KEY_PARAMETER,
            self.panel.access.once()
        )
    }

    /// Serves the panel and the site until Ctrl+C.
    pub fn run(self, report: Reporter) -> Result<(), String> {
        let app = api::app(self.panel.clone());
        let companion = Companion {
            listener: self.listener,
            app,
            guard: gate::guard(self.panel.clone()),
        };
        let panel = self.panel;
        let both: Reporter = Arc::new(move |event: Event<'_>| {
            panel.note(&event);
            report(event);
        });
        self.server.run(Some(companion), both)
    }
}
