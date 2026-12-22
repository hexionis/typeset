//! `typeset admin`: the admin panel, next to the development server, on the
//! owner's computer or, with `--address`, on a server.

use std::io::{BufRead, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
use typeset_admin::{Admin, NewLogin, Public, state_folder};
use typeset_server::{DevOptions, DevServer};
use typeset_site::config::{Config, LoadOptions, Override};
use url::Url;

use crate::site_cmd::{self, SiteArgs};
use crate::{dev, report};

/// Where the panel and the site are, unless told otherwise.
const PANEL_PORT: u16 = 1112;
const SITE_PORT: u16 = 1111;

#[derive(Debug, clap::Args)]
#[command(args_conflicts_with_subcommands = true)]
pub(crate) struct AdminArgs {
    #[command(subcommand)]
    command: Option<AdminCommand>,

    #[command(flatten)]
    site: SiteArgs,

    /// The port of the panel [default: 1112, or a free one if it is taken].
    #[arg(long)]
    port: Option<u16>,

    /// The port of the site, which the panel shows as a preview
    /// [default: 1111, or a free one if it is taken].
    #[arg(long)]
    site_port: Option<u16>,

    /// Do not open the panel in the web browser.
    #[arg(long)]
    no_open: bool,

    /// On a server: the panel's public address, `https://panel.example.com`.
    /// A proxy in front of it has the certificate. The owner comes in with
    /// the password that `typeset admin password` sets.
    #[arg(long, value_name = "URL", requires = "site_address")]
    address: Option<String>,

    /// On a server: the public address of the preview, another subdomain of
    /// the same domain. It asks for the panel's session too.
    #[arg(long, value_name = "URL", requires = "address")]
    site_address: Option<String>,

    /// On a server: where to listen; `0.0.0.0` in a container.
    #[arg(long, value_name = "IP", requires = "address", default_value_t = IpAddr::from(Ipv4Addr::LOCALHOST))]
    host: IpAddr,

    /// On a server: run `[hooks]`, and let the panel change them, npm
    /// packages and themes. A stolen session can then run programs there.
    #[arg(long, requires = "address")]
    allow_programs: bool,
}

#[derive(Debug, clap::Subcommand)]
enum AdminCommand {
    /// Set the password and the one-time codes for the panel on a server.
    /// Everybody who is in must then come in again.
    Password {
        /// The site folder (with `site.toml`). Defaults to the current directory.
        #[arg(long)]
        root: Option<PathBuf>,
    },
}

pub(crate) fn run(args: &AdminArgs) -> ExitCode {
    if let Some(AdminCommand::Password { root }) = &args.command {
        return match crate::root(root.as_ref()).and_then(|root| set_password(&root)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => report::setup_error(&message),
        };
    }
    if site_cmd::has_base_url(&args.site) {
        return report::setup_error(
            "--base-url has no effect with `typeset admin`: the site is served at the server's address",
        );
    }
    match start(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => report::setup_error(&message),
    }
}

fn start(args: &AdminArgs) -> Result<(), String> {
    let (_, mut published) = site_cmd::site_options(&args.site, "production")?;
    let (root, mut site) = site_cmd::site_options(&args.site, "development")?;
    site.dev = true;
    // The panel's preview is for who writes them.
    for key in ["build.drafts", "build.future"] {
        let shown = Override::new("typeset admin", key, true);
        site.config.overrides.push(shown);
    }
    let (Some(panel_url), Some(site_url)) = (&args.address, &args.site_address) else {
        let server = DevServer::bind(DevOptions {
            root,
            site,
            address: address(args.site_port, SITE_PORT),
            url: None,
        })?;
        let admin = Admin::bind(server, published, address(args.port, PANEL_PORT), None)?;
        return serve(admin, !args.no_open);
    };

    let (panel_url, site_url) = (
        public("--address", panel_url)?,
        public("--site-address", site_url)?,
    );
    if panel_url.origin() == site_url.origin() {
        return Err("--address and --site-address must be two addresses".into());
    }
    if domain(&panel_url) != domain(&site_url) {
        say(
            "warning: the two addresses are not of one domain; browsers may not show the preview in the panel\n",
        );
    }
    if !args.allow_programs {
        site.hooks = false;
        published.hooks = false;
    }
    let folder = state_folder(&root)?;
    if !folder.join("login.toml").exists() {
        say("the panel has no password yet: run `typeset admin password` here\n");
    }
    let at = |port: Option<u16>, usual| SocketAddr::from((args.host, port.unwrap_or(usual)));
    let server = DevServer::bind(DevOptions {
        root,
        site,
        address: at(args.site_port, SITE_PORT),
        url: Some(site_url.to_string()),
    })?;
    let public = Public {
        url: panel_url.to_string(),
        folder,
        programs: args.allow_programs,
    };
    let admin = Admin::bind(server, published, at(args.port, PANEL_PORT), Some(public))?;
    serve(admin, false)
}

fn serve(admin: Admin, opens: bool) -> Result<(), String> {
    say(&format!(
        "the panel is at {} (Ctrl+C to stop)\n",
        admin.link()
    ));
    if opens {
        dev::open_browser(&admin.link_once());
    }
    admin.run(Arc::new(|event| dev::show(event, false)))
}

fn say(message: &str) {
    let _ = anstream::stderr().lock().write_all(message.as_bytes());
}

/// The public address `text`, which `option` gives: HTTPS, but for trying it
/// out on this computer.
fn public(option: &str, text: &str) -> Result<Url, String> {
    let url = Url::parse(text).map_err(|err| format!("{option}: `{text}`: {err}"))?;
    let is_here = url.scheme() == "http" && url.host_str() == Some("localhost");
    if url.scheme() != "https" && !is_here {
        return Err(format!("{option}: `{text}` must begin with `https://`"));
    }
    let is_bare = url.path() == "/" && url.query().is_none() && url.fragment().is_none();
    if !is_bare || !url.username().is_empty() || url.password().is_some() {
        return Err(format!(
            "{option}: `{text}` must be a domain alone, without a path"
        ));
    }
    Ok(url)
}

/// The last two names of an address: `example.com`.
fn domain(url: &Url) -> Vec<&str> {
    let names = url.host_str().unwrap_or_default().rsplit('.');
    names.take(2).collect()
}

/// `typeset admin password`: asks for a password, shows the key of the codes
/// and keeps both once the app shows the right code.
fn set_password(root: &Path) -> Result<(), String> {
    let folder = state_folder(root)?;
    let password = ask_secret("New password (12 characters at least): ")?;
    let login = NewLogin::new(&password)?;
    if ask_secret("The same again: ")? != password {
        return Err("the two are not the same; nothing was changed".into());
    }
    drop(password);
    // What the app calls it.
    let site = Config::load(root, &LoadOptions::default()).ok();
    let site = site.map(|config| config.base_url);
    let site = site.as_ref().and_then(Url::host_str).unwrap_or("panel");
    say(
        "\nScan this with an authenticator app on your phone (Aegis, 2FAS, Google Authenticator…):\n\n",
    );
    let paper = anstyle::Style::new()
        .fg_color(Some(anstyle::AnsiColor::Black.into()))
        .bg_color(Some(anstyle::AnsiColor::BrightWhite.into()));
    for line in login.qr(site)?.lines() {
        say(&format!("{paper}{line}{paper:#}\n"));
    }
    say(&format!("\nOr type in this key: {}\n\n", login.key()));
    for _ in 0..5 {
        if login.accepts(&ask("The 6 digits that the app shows: ")?) {
            login.keep(&folder)?;
            say("The password is set. Everybody who was in must come in again.\n");
            return Ok(());
        }
        say("That is not the code. Is the clock of the phone and of this computer right?\n");
    }
    Err("the code was wrong five times; nothing was changed".into())
}

/// Asks for a line on the terminal.
fn ask(question: &str) -> Result<String, String> {
    say(question);
    let mut line = String::new();
    let read = std::io::stdin().lock().read_line(&mut line);
    match read.map_err(|err| format!("cannot read the answer: {err}"))? {
        0 => Err("no answer; nothing was changed".into()),
        _ => Ok(line.trim_end_matches(['\n', '\r']).to_owned()),
    }
}

/// The same without showing what is typed.
fn ask_secret(question: &str) -> Result<String, String> {
    let terminal = rustix::stdio::stdin();
    // None: the answers come from a pipe.
    let shown = tcgetattr(terminal).ok();
    if let Some(shown) = &shown {
        let mut hidden = shown.clone();
        hidden.local_modes.remove(LocalModes::ECHO);
        tcsetattr(terminal, OptionalActions::Flush, &hidden)
            .map_err(|err| format!("cannot hide what is typed: {err}"))?;
    }
    let answer = ask(question);
    if let Some(shown) = &shown {
        let _ = tcsetattr(terminal, OptionalActions::Flush, shown);
        say("\n");
    }
    answer
}

/// This computer only, at the port asked for; else at the `usual` one, or a
/// free one if that is taken (by the panel of another site).
fn address(asked: Option<u16>, usual: u16) -> SocketAddr {
    let at = |port| SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    asked.map(at).unwrap_or_else(|| {
        let is_free = TcpListener::bind(at(usual)).is_ok();
        at(if is_free { usual } else { 0 })
    })
}
