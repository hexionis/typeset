//! The panel on a server, asked over the network as browsers and strangers
//! do: nothing is seen without the login, and nobody runs a program there.

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use typeset_admin::{Admin, NewLogin, Public};
use typeset_server::{DevOptions, DevServer, Event};
use typeset_site::{LoadOptions, SiteOptions};

const PASSWORD: &str = "correct horse battery";
const PANEL: &str = "panel.example.com";
const SITE: &str = "preview.example.com";
const SETTINGS: &str = "schema_version = 1\ntitle = \"T\"\nbase_url = \"https://example.com/\"\n";

/// A site with its panel, both behind a proxy that is not there.
struct Server {
    dir: tempfile::TempDir,
    login: NewLogin,
    panel: SocketAddr,
    site: SocketAddr,
}

struct Answer {
    status: u16,
    head: String,
    body: String,
}

impl Answer {
    fn header<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        self.headers(name).next()
    }

    fn headers<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        let lines = self.head.lines().filter_map(|line| line.split_once(": "));
        lines
            .filter(move |(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value)
    }

    /// `name=value` of the cookies it sets.
    fn cookies(&self) -> String {
        let pairs = self.headers("set-cookie");
        let pairs: Vec<_> = pairs.filter_map(|it| it.split(';').next()).collect();
        pairs.join("; ")
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|err| panic!("{err}: {}", self.body))
    }
}

/// What a browser that is in the panel has.
struct Browser {
    cookies: String,
    token: String,
}

fn free() -> SocketAddr {
    let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.local_addr().unwrap()
}

fn send(to: SocketAddr, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
    let mut stream = TcpStream::connect(to).unwrap();
    let wait = Some(Duration::from_secs(30));
    stream.set_read_timeout(wait).unwrap();
    let mut request = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    for (name, value) in headers {
        request += &format!("{name}: {value}\r\n");
    }
    request += &format!("Content-Length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).unwrap();
    let answer = String::from_utf8_lossy(&answer);
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    Answer {
        status: head[9..12].parse().unwrap(),
        head: head.to_owned(),
        body: body.to_owned(),
    }
}

impl Server {
    fn start(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("site");
        let basics = [
            ("site.toml", SETTINGS),
            ("content/index.typ", "Secret draft"),
        ];
        for (path, text) in basics.iter().chain(files) {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let login = NewLogin::new(PASSWORD).unwrap();
        let folder = dir.path().join("state");
        login.keep(&folder).unwrap();
        let options = |profile: &str, dev| SiteOptions {
            config: LoadOptions {
                default_profile: profile.into(),
                ..LoadOptions::default()
            },
            offline: true,
            dev,
            ..SiteOptions::default()
        };
        let (panel, site) = (free(), free());
        let server = DevServer::bind(DevOptions {
            root,
            site: options("development", true),
            address: site,
            url: Some(format!("https://{SITE}/")),
        })
        .unwrap();
        let public = Public {
            url: format!("https://{PANEL}/"),
            folder,
            programs: false,
        };
        let admin = Admin::bind(server, options("production", false), panel, Some(public)).unwrap();
        assert_eq!(admin.link(), format!("https://{PANEL}/"));
        let (send, built) = mpsc::channel();
        std::thread::spawn(move || {
            admin.run(Arc::new(move |event| {
                if matches!(event, Event::Built { .. }) {
                    let _ = send.send(());
                }
            }))
        });
        built.recv_timeout(Duration::from_secs(60)).unwrap();
        Self {
            dir,
            login,
            panel,
            site,
        }
    }

    fn root(&self) -> std::path::PathBuf {
        self.dir.path().join("site")
    }

    fn log(&self) -> String {
        fs::read_to_string(self.dir.path().join("state/log.jsonl")).unwrap()
    }

    /// Sends the login's form.
    fn try_login(&self, password: &str, code: &str, more: &[(&str, &str)]) -> Answer {
        let origin = format!("https://{PANEL}");
        let mut headers = vec![("Host", PANEL), ("Origin", &*origin)];
        headers.extend(more);
        let form = format!("password={}&code={code}", password.replace(' ', "+"));
        send(self.panel, "POST", "/login?to=%2Fcontent", &headers, &form)
    }

    fn enter(&self, steps: u64) -> Browser {
        let entered = self.try_login(
            PASSWORD,
            &NewLogin::code_after(self.login.key(), steps),
            &[],
        );
        assert_eq!(entered.status, 303, "{}", entered.body);
        assert_eq!(entered.header("location"), Some("/content"));
        let cookies = entered.cookies();
        let page = self.page(&cookies);
        let (_, token) = page.body.split_once("typeset-token\" content=\"").unwrap();
        Browser {
            cookies,
            token: token.split('"').next().unwrap().to_owned(),
        }
    }

    fn page(&self, cookies: &str) -> Answer {
        send(
            self.panel,
            "GET",
            "/",
            &[("Host", PANEL), ("Cookie", cookies)],
            "",
        )
    }

    fn api(&self, browser: &Browser, method: &str, path: &str, body: &Value) -> Answer {
        let origin = format!("https://{PANEL}");
        let headers = [
            ("Host", PANEL),
            ("Origin", &*origin),
            ("Cookie", &*browser.cookies),
            ("X-Typeset-Token", &*browser.token),
            ("Content-Type", "application/json"),
            ("Sec-Fetch-Site", "same-origin"),
        ];
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        send(
            self.panel,
            method,
            &format!("/api/v1/{path}"),
            &headers,
            &body,
        )
    }

    fn preview(&self, path: &str, cookies: &str) -> Answer {
        let headers = [("Host", SITE), ("Cookie", cookies)];
        send(self.site, "GET", path, &headers, "")
    }

    /// Follows the way into the preview: its cookie.
    fn enter_preview(&self, browser: &Browser) -> (String, String) {
        let sent = self.preview("/", "");
        assert_eq!(sent.status, 303);
        let to_panel = sent.header("location").unwrap().to_owned();
        let path = to_panel.strip_prefix(&format!("https://{PANEL}")).unwrap();
        let headers = [("Host", PANEL), ("Cookie", &*browser.cookies)];
        let sent = send(self.panel, "GET", path, &headers, "");
        assert_eq!(sent.status, 303, "{}", sent.body);
        let to_site = sent.header("location").unwrap();
        let path = to_site.strip_prefix(&format!("https://{SITE}")).unwrap();
        let entered = self.preview(path, "");
        assert_eq!(entered.status, 303);
        assert_eq!(entered.header("location"), Some("/"));
        (entered.cookies(), path.to_owned())
    }
}

#[test]
fn nothing_is_seen_without_the_login() {
    let server = Server::start(&[]);
    let page = server.page("");
    assert_eq!(page.status, 200);
    assert!(page.body.contains("name=\"password\""));
    assert!(!page.body.contains("typeset-token"));
    // A form from the page tells where it comes from.
    assert_eq!(page.header("referrer-policy"), Some("same-origin"));
    assert!(page.header("strict-transport-security").is_some());

    for path in [
        "status",
        "overview",
        "files/site.toml",
        "events",
        "sessions",
    ] {
        let headers = [("Host", PANEL)];
        let asked = send(
            server.panel,
            "GET",
            &format!("/api/v1/{path}"),
            &headers,
            "",
        );
        assert_eq!(asked.status, 401, "{path}");
    }
    for path in ["/", "/index.html", "/search/", "/__typeset/events"] {
        let shown = server.preview(path, "");
        assert_eq!(shown.status, 303, "{path}");
        assert!(!shown.body.contains("Secret"));
        assert_eq!(shown.header("cache-control"), Some("private, no-store"));
        let asked = [("Host", SITE), ("Sec-Fetch-Mode", "cors")];
        assert_eq!(send(server.site, "GET", path, &asked, "").status, 401);
    }
    // By another name, or without HTTPS, there is not even the login.
    assert_eq!(
        send(server.panel, "GET", "/", &[("Host", "x")], "").status,
        421
    );
    let plain = [("Host", PANEL), ("X-Forwarded-Proto", "http")];
    let plain = send(server.panel, "GET", "/", &plain, "");
    assert_eq!(plain.status, 403);
    assert!(!plain.body.contains("name=\"password\""));
    // There is no link with a key.
    let key = send(server.panel, "GET", "/?key=", &[("Host", PANEL)], "");
    assert!(key.header("set-cookie").is_none());
}

#[test]
fn the_password_and_the_code_let_the_owner_in() {
    let server = Server::start(&[]);
    let code = NewLogin::code_after(server.login.key(), 0);
    let foreign = [("Host", PANEL), ("Origin", "https://evil.example")];
    let form = format!("password={}&code={code}", PASSWORD.replace(' ', "+"));
    assert_eq!(
        send(server.panel, "POST", "/login", &foreign, &form).status,
        403
    );
    assert_eq!(
        send(server.panel, "POST", "/login", &foreign[..1], &form).status,
        403
    );

    let wrong = server.try_login("wrong", &code, &[("Accept-Language", "tr")]);
    assert_eq!(wrong.status, 401);
    assert!(wrong.body.contains("Parola ya da kod yanlış"));
    assert!(wrong.header("set-cookie").is_none());

    let entered = server.try_login(PASSWORD, &code, &[]);
    assert_eq!(entered.status, 303);
    for cookie in entered.headers("set-cookie") {
        assert!(cookie.starts_with("__Host-"), "{cookie}");
        assert!(cookie.contains("; Path=/;"), "{cookie}");
        assert!(
            cookie.ends_with("; Secure; HttpOnly; SameSite=Lax"),
            "{cookie}"
        );
    }
    assert!(
        server
            .page(&entered.cookies())
            .body
            .contains("data-programs=\"off\"")
    );

    // The same code again; then all strangers wait.
    for _ in 0..4 {
        assert_eq!(server.try_login(PASSWORD, &code, &[]).status, 401);
    }
    // The first wait is one second and may be over by now; each one after a
    // further wrong try is twice as long.
    let mut refused = 5;
    let last = loop {
        let status = server.try_login(PASSWORD, &code, &[]).status;
        if status != 401 || refused == 8 {
            break status;
        }
        refused += 1;
    };
    assert_eq!(last, 429);

    let log = server.log();
    assert_eq!(log.matches("\"entered\"").count(), 1);
    assert_eq!(log.matches("\"refused\"").count(), refused);
    assert!(!log.contains(PASSWORD) && !log.contains(&code));
}

#[test]
fn sessions_are_listed_and_ended() {
    let server = Server::start(&[]);
    let (first, second) = (server.enter(0), server.enter(1));
    let (preview, _) = server.enter_preview(&second);
    assert_eq!(server.preview("/", &preview).status, 200);
    let listed = server.api(&first, "GET", "sessions", &Value::Null).json();
    let sessions = listed["sessions"].as_array().unwrap();
    assert_eq!(sessions.len(), 2);
    let other = sessions.iter().find(|it| it["here"] == false).unwrap();

    let ended = server.api(&first, "POST", "sessions", &json!({ "id": other["id"] }));
    assert_eq!(ended.status, 200);
    assert_eq!(
        server.api(&second, "GET", "status", &Value::Null).status,
        401
    );
    assert_eq!(server.preview("/", &preview).status, 303);
    assert_eq!(
        server.api(&first, "GET", "status", &Value::Null).status,
        200
    );
    assert_eq!(
        server.api(&first, "POST", "leave", &Value::Null).status,
        200
    );
    assert_eq!(
        server.api(&first, "GET", "status", &Value::Null).status,
        401
    );
}

#[test]
fn the_preview_opens_from_the_panel() {
    let server = Server::start(&[]);
    let browser = server.enter(0);
    let (cookie, ticket) = server.enter_preview(&browser);
    let page = server.preview("/", &cookie);
    assert_eq!(page.status, 200);
    assert!(page.body.contains("Secret draft"));
    assert_eq!(page.header("cache-control"), Some("private, no-store"));
    let framed = format!("frame-ancestors 'self' https://{PANEL}");
    assert!(
        page.headers("content-security-policy")
            .any(|it| it == framed)
    );
    // The panel's cookie is of no use there, nor the preview's in the panel.
    assert_eq!(server.preview("/", &browser.cookies).status, 303);
    assert!(server.page(&cookie).body.contains("name=\"password\""));
    // Once.
    assert!(server.preview(&ticket, "").header("set-cookie").is_none());
    // It leads nowhere else.
    let headers = [("Host", PANEL), ("Cookie", &*browser.cookies)];
    let away = "/enter-site?to=%2F%2Fevil.example";
    let sent = send(server.panel, "GET", away, &headers, "");
    let to = sent.header("location").unwrap();
    let path = to.strip_prefix(&format!("https://{SITE}")).unwrap();
    assert_eq!(server.preview(path, "").header("location"), Some("/"));
}

#[test]
fn a_session_runs_no_program() {
    let hooks = format!("{SETTINGS}[hooks]\npre_build = [\"sh assets/make.sh\"]\n");
    let server = Server::start(&[("site.toml", &hooks), ("assets/make.sh", "touch ran\n")]);
    let browser = server.enter(0);
    let refused = |method: &str, path: &str, body: Value| {
        let answer = server.api(&browser, method, path, &body);
        assert_eq!(answer.status, 403, "{path}: {}", answer.body);
        assert_eq!(answer.json()["error"]["code"], "locked", "{path}");
    };
    let hash = |path: &str| {
        let file = server.api(&browser, "GET", &format!("files/{path}"), &Value::Null);
        file.json()["hash"].clone()
    };
    let changed = hooks.replace("make.sh", "other.sh");
    let base = hash("site.toml");
    refused(
        "PUT",
        "files/site.toml",
        json!({ "text": changed, "base": base }),
    );
    refused(
        "POST",
        "settings",
        json!({ "text": changed, "base": base, "dry": false }),
    );
    let script = hash("assets/make.sh");
    refused(
        "PUT",
        "files/assets/make.sh",
        json!({ "text": "x", "base": script }),
    );
    for path in ["package.json", "Dockerfile", "scripts/x.sh"] {
        refused(
            "PUT",
            &format!("files/{path}"),
            json!({ "text": "{}", "base": null }),
        );
    }
    refused("POST", "packages", json!({ "add": ["left-pad"] }));
    refused("POST", "theme/add", json!({ "source": "default" }));
    refused(
        "PUT",
        "server",
        json!({ "url": "https://example.com/", "token": null }),
    );
    refused("POST", "preview", Value::Null);

    // What a site is made of can be written, and that is noted.
    let titled = hooks.replace("\"T\"", "\"New\"");
    let saved = json!({ "text": titled, "base": base });
    assert_eq!(
        server
            .api(&browser, "PUT", "files/site.toml", &saved)
            .status,
        200
    );
    let page = json!({ "text": "New", "base": null });
    assert_eq!(
        server
            .api(&browser, "PUT", "files/content/new.typ", &page)
            .status,
        200
    );
    assert_eq!(server.log().matches("\"wrote\"").count(), 2);
    assert!(server.log().contains("content/new.typ"));
    assert!(Path::new(&server.root().join("content/new.typ")).exists());
}
