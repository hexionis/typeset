//! The panel's addresses, asked over the network as a browser (or somebody
//! else) would.

use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use typeset_admin::Admin;
use typeset_server::{DevOptions, DevServer, Event};
use typeset_site::config::Override;
use typeset_site::{LoadOptions, SiteOptions};

/// A site with its panel running, for as long as the test does.
struct Panel {
    dir: tempfile::TempDir,
    /// `127.0.0.1:43210`.
    host: String,
    key: String,
    cookie: String,
    token: String,
}

struct Answer {
    status: u16,
    head: String,
    body: String,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_str(&self.body)
            .unwrap_or_else(|err| panic!("{err}: {} {}", self.status, self.body))
    }

    fn error(&self) -> (u16, String) {
        let code = self.json()["error"]["code"].as_str().unwrap().to_owned();
        (self.status, code)
    }

    fn header(&self, name: &str) -> Option<&str> {
        self.head.lines().find_map(|line| {
            let (key, value) = line.split_once(": ")?;
            key.eq_ignore_ascii_case(name).then_some(value)
        })
    }
}

impl Panel {
    /// The panel of a small site, once that is built, and a session in it.
    fn start(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let site = "schema_version = 1\ntitle = \"T\"\nbase_url = \"https://example.com/\"\n";
        let basics = [("site.toml", site), ("content/index.typ", "Home")];
        for (path, text) in basics.iter().chain(files) {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let local = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let options = |profile: &str, dev, overrides: &[&str]| SiteOptions {
            config: LoadOptions {
                default_profile: profile.into(),
                overrides: overrides
                    .iter()
                    .map(|key| Override::new("test", *key, true))
                    .collect(),
                ..LoadOptions::default()
            },
            offline: true,
            dev,
            ..SiteOptions::default()
        };
        let all = ["build.drafts", "build.future"];
        let server = DevServer::bind(DevOptions {
            root: dir.path().to_owned(),
            site: options("development", true, &all),
            address: local,
            url: None,
        })
        .unwrap();
        let admin = Admin::bind(server, options("production", false, &[]), local, None).unwrap();
        let link = admin.link().to_owned();
        let (send, listening) = mpsc::channel();
        std::thread::spawn(move || {
            admin.run(Arc::new(move |event| {
                if matches!(event, Event::Listening(_)) {
                    let _ = send.send(());
                }
            }))
        });
        listening.recv_timeout(Duration::from_secs(60)).unwrap();

        let (host, key) = link
            .strip_prefix("http://")
            .and_then(|link| link.split_once("/?key="))
            .unwrap();
        let mut panel = Self {
            dir,
            host: host.to_owned(),
            key: key.to_owned(),
            cookie: String::new(),
            token: String::new(),
        };
        (panel.cookie, panel.token) = panel.session();
        panel
    }

    /// What the site itself serves at `path`.
    fn site(&self, path: &str) -> String {
        let status = self.api("GET", "status", &Value::Null).json();
        let site = status["site_url"].as_str().unwrap();
        let host = site.trim_start_matches("http://").trim_end_matches('/');
        let mut stream = TcpStream::connect(host).unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap()
    }

    /// Uses the link: a session's cookie and token.
    fn session(&self) -> (String, String) {
        let host = ("Host", self.host.as_str());
        let opened = self.send("GET", &format!("/?key={}", self.key), &[host], "");
        assert_eq!(opened.status, 303, "{}", opened.head);
        assert_eq!(opened.header("location"), Some("/"));
        let cookie = opened.header("set-cookie").unwrap();
        let cookie = cookie.split(';').next().unwrap().to_owned();
        let page = self.send("GET", "/", &[host, ("Cookie", &cookie)], "");
        assert_eq!(page.status, 200);
        let (_, token) = page
            .body
            .split_once("name=\"typeset-token\" content=\"")
            .unwrap();
        (cookie, token.split('"').next().unwrap().to_owned())
    }

    /// Any request, with just these headers.
    fn send(&self, method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> Answer {
        let mut stream = TcpStream::connect(&self.host).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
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

    /// A request to the API as the interface sends it.
    fn api(&self, method: &str, path: &str, body: &Value) -> Answer {
        let origin = format!("http://{}", self.host);
        let headers = [
            ("Host", self.host.as_str()),
            ("Origin", &origin),
            ("Cookie", &self.cookie),
            ("X-Typeset-Token", &self.token),
            ("Content-Type", "application/json"),
            ("Sec-Fetch-Site", "same-origin"),
        ];
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        self.send(method, &format!("/api/v1/{path}"), &headers, &body)
    }

    fn open(&self, path: &str) -> Answer {
        self.api("GET", &format!("files/{path}"), &Value::Null)
    }

    /// What the first screen shows, once `is_so` of it.
    fn overview(&self, is_so: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let seen = self.api("GET", "overview", &Value::Null).json();
            if is_so(&seen) {
                return seen;
            }
            assert!(Instant::now() < deadline, "{seen:#}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn save(&self, path: &str, text: &str, base: Option<&str>) -> Answer {
        let body = json!({ "text": text, "base": base });
        self.api("PUT", &format!("files/{path}"), &body)
    }
}

#[test]
fn only_the_link_opens_the_panel() {
    let panel = Panel::start(&[]);
    let host = ("Host", panel.host.as_str());

    let locked = panel.send("GET", "/", &[host], "");
    assert_eq!(locked.status, 401);
    assert!(locked.body.contains("typeset admin"), "{}", locked.body);
    assert!(!locked.body.contains("typeset-token"), "{}", locked.body);
    let wrong = format!("/?key={}", "0".repeat(64));
    let wrong = panel.send("GET", &wrong, &[host], "");
    assert_eq!((wrong.status, wrong.header("set-cookie")), (401, None));

    // With the session, every address is the interface.
    let cookie = ("Cookie", panel.cookie.as_str());
    for path in ["/", "/content/index.typ"] {
        let page = panel.send("GET", path, &[host, cookie], "");
        assert_eq!(page.status, 200);
        let policy = page.header("content-security-policy").unwrap();
        assert!(policy.starts_with("default-src 'none'; script-src 'self';"));
        assert!(policy.contains("frame-ancestors 'none'"), "{policy}");
        assert_eq!(page.header("x-frame-options"), Some("DENY"));
        assert_eq!(page.header("referrer-policy"), Some("no-referrer"));
        assert_eq!(page.header("cache-control"), Some("no-store"));
        // Its files are served.
        let (_, script) = page.body.split_once("type=\"module\" src=\"").unwrap();
        let script = script.split('"').next().unwrap();
        let script = panel.send("GET", script, &[host], "");
        assert_eq!(script.status, 200);
        let kind = script.header("content-type");
        assert_eq!(kind, Some("text/javascript; charset=utf-8"));
    }
    assert_eq!(panel.send("GET", "/assets/x.js", &[host], "").status, 404);

    // A page elsewhere whose name points here.
    let rebound = [("Host", "evil.example"), cookie];
    assert_eq!(
        panel.send("GET", "/", &rebound, "").error(),
        (421, "other_host".into())
    );
}

#[test]
fn the_api_is_only_for_the_interface() {
    let panel = Panel::start(&[]);
    let host = ("Host", panel.host.as_str());
    let cookie = ("Cookie", panel.cookie.as_str());
    let token = ("X-Typeset-Token", panel.token.as_str());
    let origin = format!("http://{}", panel.host);
    let origin = ("Origin", origin.as_str());
    let kind = ("Content-Type", "application/json");
    let error = |method: &str, headers: &[(&str, &str)]| {
        let body = json!({ "text": "Changed", "base": null }).to_string();
        let path = "/api/v1/files/content/new.typ";
        panel.send(method, path, headers, &body).error()
    };

    let no_session = (401, "no_session".to_owned());
    assert_eq!(error("GET", &[host]), no_session);
    assert_eq!(error("PUT", &[host, origin, token, kind]), no_session);
    // The site's own scripts: another port of this address.
    let site = ("Sec-Fetch-Site", "same-site");
    let forged = (403, "forged".to_owned());
    assert_eq!(error("GET", &[host, cookie, site]), forged);
    let there = ("Origin", "http://127.0.0.1:1");
    assert_eq!(error("PUT", &[host, cookie, there, token, kind]), forged);
    // A form or a script without the token.
    assert_eq!(error("PUT", &[host, cookie, origin, kind]), forged);
    assert_eq!(error("PUT", &[host, cookie, token, kind]), forged);
    assert!(!panel.root().join("content/new.typ").exists());

    // Another session's token is of no use here.
    let (_, other) = panel.session();
    let other = ("X-Typeset-Token", other.as_str());
    assert_eq!(error("PUT", &[host, cookie, origin, other, kind]), forged);

    let unknown = panel.api("GET", "nothing", &Value::Null);
    assert_eq!(unknown.error(), (404, "unknown".into()));
}

#[test]
fn files_are_saved_over_the_version_they_were_opened_as() {
    let panel = Panel::start(&[]);
    let page = panel.root().join("content/index.typ");
    fs::set_permissions(&page, fs::Permissions::from_mode(0o640)).unwrap();

    let opened = panel.open("content/index.typ");
    assert_eq!(opened.status, 200);
    let opened = opened.json();
    assert_eq!(opened["path"], "content/index.typ");
    assert_eq!(opened["text"], "Home");
    let first = opened["hash"].as_str().unwrap().to_owned();

    let saved = panel.save("content/index.typ", "Evim ğüşiöç\r\n", Some(&first));
    assert_eq!(saved.status, 200, "{}", saved.body);
    assert_eq!(panel.read("content/index.typ"), "Evim ğüşiöç\r\n");
    let mode = fs::metadata(&page).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
    let second = saved.json()["hash"].as_str().unwrap().to_owned();
    assert_eq!(panel.open("content/index.typ").json()["hash"], *second);

    // Another editor was faster: the panel gets what is there now.
    fs::write(&page, "Elsewhere").unwrap();
    let late = panel.save("content/index.typ", "Mine", Some(&second));
    assert_eq!(late.error(), (409, "conflict".into()));
    let current = &late.json()["error"]["current"];
    assert_eq!(current["text"], "Elsewhere");
    assert_eq!(panel.read("content/index.typ"), "Elsewhere");
    let base = current["hash"].as_str().unwrap();
    assert_eq!(
        panel.save("content/index.typ", "Both", Some(base)).status,
        200
    );
    assert_eq!(panel.read("content/index.typ"), "Both");

    // Gone meanwhile.
    fs::remove_file(&page).unwrap();
    let late = panel.save("content/index.typ", "Mine", Some(base));
    assert_eq!(late.error(), (409, "conflict".into()));
    assert_eq!(late.json()["error"]["current"], Value::Null);

    // New files, with their folders; never over one that is there.
    let new = panel.save("content/haber/%C3%A7ay%20saati/index.typ", "A", None);
    assert_eq!(new.status, 200, "{}", new.body);
    assert_eq!(panel.read("content/haber/çay saati/index.typ"), "A");
    let again = panel.save("content/haber/%C3%A7ay%20saati/index.typ", "B", None);
    assert_eq!(again.error(), (409, "conflict".into()));
    assert_eq!(panel.read("content/haber/çay saati/index.typ"), "A");

    // Nothing else is left behind.
    let names = |path: &str| {
        let entries = fs::read_dir(panel.root().join(path)).unwrap();
        let mut names: Vec<_> = entries.map(|entry| entry.unwrap().file_name()).collect();
        names.sort();
        names
    };
    assert_eq!(names("content"), ["haber"]);
    assert_eq!(names("content/haber/çay saati"), ["index.typ"]);
}

#[test]
fn nothing_outside_the_sites_source_can_be_reached() {
    let outside = tempfile::tempdir().unwrap();
    let secret = outside.path().join("secret.typ");
    fs::write(&secret, "secret").unwrap();
    let panel = Panel::start(&[
        (".git/config", "secret"),
        (".typeset/admin/secrets.toml", "secret"),
        (".env", "secret"),
        ("node_modules/a/index.js", "secret"),
        ("dist/index.html", "secret"),
        ("themes/t/theme.toml", "name = \"t\"\n"),
        ("themes/t/.git/config", "secret"),
        ("static/.well-known/security.txt", "fine"),
    ]);
    let content = panel.root().join("content");
    symlink(&secret, content.join("link.typ")).unwrap();
    symlink(outside.path(), content.join("folder")).unwrap();
    symlink(content.join("index.typ"), content.join("inside.typ")).unwrap();
    let absolute = secret.to_str().unwrap().replace('/', "%2F");

    for path in [
        "../secret.typ",
        "..%2Fsecret.typ",
        "content/../../secret.typ",
        "content/%2E%2E/%2E%2E/secret.typ",
        "content/./index.typ",
        "content//index.typ",
        "content%5Cindex.typ",
        "content/index.typ%00.png",
        &absolute,
        ".git/config",
        ".GIT/config",
        "themes/t/.git/config",
        ".typeset/admin/secrets.toml",
        ".env",
        "node_modules/a/index.js",
        "dist/index.html",
        "content/link.typ",
        "content/folder/secret.typ",
        "content/inside.typ",
    ] {
        let read = panel.open(path);
        assert_eq!(read.error(), (403, "closed".into()), "{path}");
        let hash = blake3::hash(b"secret").to_hex();
        for base in [None, Some(hash.as_str())] {
            let saved = panel.save(path, "changed", base);
            assert_eq!(saved.error(), (403, "closed".into()), "{path}");
        }
    }
    assert_eq!(fs::read_to_string(&secret).unwrap(), "secret");
    assert_eq!(panel.read(".git/config"), "secret");
    // A new file in a folder that leads out.
    let saved = panel.save("content/folder/new.typ", "x", None);
    assert_eq!(saved.error(), (403, "closed".into()));
    assert!(!outside.path().join("new.typ").exists());

    let hidden = panel.open("static/.well-known/security.txt");
    assert_eq!(hidden.json()["text"], "fine");
}

#[test]
fn only_text_files_are_opened() {
    let panel = Panel::start(&[]);
    fs::write(panel.root().join("content/a.png"), b"\x89PNG\r\n\x1a\n\0").unwrap();
    let png = panel.open("content/a.png");
    assert_eq!(png.error(), (415, "not_text".into()));
    assert_eq!(panel.open("content").error(), (404, "missing".into()));
    assert_eq!(
        panel.open("content/no.typ").error(),
        (404, "missing".into())
    );
    let below_a_file = panel.save("content/index.typ/x.typ", "x", None);
    assert_eq!(below_a_file.error(), (404, "missing".into()));
    // Neither opening nor saving waits for the other end of a pipe.
    let pipe = panel.root().join("content/pipe.typ");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    assert_eq!(
        panel.open("content/pipe.typ").error(),
        (404, "missing".into())
    );

    fs::write(
        panel.root().join("content/long.typ"),
        "x".repeat(8 * 1024 * 1024 + 1),
    )
    .unwrap();
    let long = panel.open("content/long.typ");
    assert_eq!(long.error(), (413, "too_large".into()));
    let bad = panel.api("PUT", "files/content/a.typ", &json!({ "text": 1 }));
    assert_eq!(bad.error(), (422, "invalid".into()));
}

#[test]
fn the_panel_hears_of_changes_and_builds() {
    let panel = Panel::start(&[]);
    let status = panel.api("GET", "status", &Value::Null).json();
    assert_eq!(status["build"]["state"], "ready", "{status}");
    assert_eq!(status["build"]["served"], true);
    let first = &status["build"]["builds"][0];
    // With the 404 page typeset makes.
    assert_eq!((&first["pages"], &first["rebuilt"]), (&json!(2), &json!(2)));
    assert_eq!(
        (&first["changes"], &first["succeeded"]),
        (&json!(0), &json!(true))
    );
    let site = status["site_url"].as_str().unwrap();
    assert!(site.starts_with("http://127.0.0.1:"), "{site}");
    assert_ne!(site, format!("http://{}/", panel.host));

    let mut stream = TcpStream::connect(&panel.host).unwrap();
    write!(
        stream,
        "GET /api/v1/events HTTP/1.1\r\nHost: {}\r\nCookie: {}\r\n\r\n",
        panel.host, panel.cookie
    )
    .unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .unwrap();
    let mut events = Events {
        stream,
        received: String::new(),
    };
    // How it is now, at once.
    let (name, now) = events.next();
    assert_eq!((name.as_str(), &now["state"]), ("build", &json!("ready")));

    // Somebody else's change is told before it is built.
    fs::write(panel.root().join("content/index.typ"), "#let x =").unwrap();
    let (name, changed) = events.next();
    assert_eq!(name, "changed");
    assert_eq!(changed, json!(["content/index.typ"]));
    assert_eq!(events.next().1["state"], "building");
    let (name, failed) = events.next();
    assert_eq!(
        (name.as_str(), &failed["state"]),
        ("build", &json!("failed"))
    );
    assert_eq!(failed["builds"][0]["changed"], json!(["content/index.typ"]));
    assert_eq!(failed["builds"][0]["succeeded"], false);
    // The version before is still there.
    assert_eq!(failed["served"], true);
    let found = &panel.api("GET", "overview", &Value::Null).json()["findings"][0];
    assert_eq!(found["message"], "expected expression");
    assert_eq!(found["places"][0]["file"], "content/index.typ");

    // The panel's own, without the file it was written as.
    let base = panel.open("content/index.typ").json()["hash"].clone();
    let saved = panel.save("content/index.typ", "Fixed", base.as_str());
    assert_eq!(saved.status, 200);
    assert_eq!(events.next().1, json!(["content/index.typ"]));
    assert_eq!(events.next().1["state"], "building");
    let ready = events.next().1;
    assert_eq!(ready["state"], "ready");
    let last = &ready["builds"][0];
    assert_eq!((&last["pages"], &last["rebuilt"]), (&json!(2), &json!(1)));
}

#[test]
fn the_first_screen_knows_the_pages_and_what_to_correct() {
    let panel = Panel::start(&[
        ("content/notes/_collection.toml", "title = \"Notes\"\n"),
        (
            "content/notes/a.typ",
            "#metadata((title: \"A\", date: datetime(year: 2026, month: 1, day: 2)))<frontmatter>\n\
             One two three #link(\"/gone/\")[four]",
        ),
        (
            "content/notes/bad.typ",
            "#metadata((title: \"Bad\"))<frontmatter>\n#let x =",
        ),
        (
            "content/notes/draft.typ",
            "#metadata((title: \"Draft\", draft: true, summary: \"S\"))<frontmatter>\n\
             #image(\"../dot.svg\")",
        ),
        (
            "content/notes/later.typ",
            "#metadata((title: \"Later\", date: datetime(year: 2999, month: 1, day: 2)))<frontmatter>\nx",
        ),
        (
            "content/dot.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"/>",
        ),
    ]);
    let seen = panel.overview(Value::is_object);
    assert_eq!(seen["title"], "T");
    assert_eq!(seen["base_url"], "https://example.com/");
    assert_eq!(seen["unreadable"], false);
    assert_eq!(
        seen["collections"],
        json!([{ "name": "notes", "lang": "en", "title": "Notes", "url": "/notes/",
                 "fields": [] }])
    );
    assert_eq!(
        seen["folders"],
        json!([
            { "collection": null, "lang": "en", "path": "content", "suffix": "" },
            { "collection": "notes", "lang": "en", "path": "content/notes", "suffix": "" },
        ])
    );
    let pages = seen["pages"].as_array().unwrap();
    let look = |page: &Value| {
        let is = |name: &str| page[name].as_bool().unwrap();
        (
            page["url"].as_str().unwrap().to_owned(),
            page["title"].as_str().map(str::to_owned),
            [is("draft"), is("later"), is("failed"), is("has_summary")],
        )
    };
    let page =
        |url: &str, title: Option<&str>, looks| (url.into(), title.map(str::to_owned), looks);
    assert_eq!(
        pages.iter().map(look).collect::<Vec<_>>(),
        [
            page("/", None, [false, false, false, false]),
            page("/notes/a/", Some("A"), [false, false, false, false]),
            page("/notes/bad/", Some("Bad"), [false, false, true, true]),
            page("/notes/draft/", Some("Draft"), [true, false, false, true]),
            page("/notes/later/", Some("Later"), [false, true, false, false]),
        ]
    );
    assert_eq!(pages[1]["path"], "content/notes/a.typ");
    assert_eq!(pages[1]["words"], 4);
    assert_eq!(pages[2]["collection"], "notes");
    assert!(pages[3]["modified"].is_u64());

    let findings = seen["findings"].as_array().unwrap();
    let find = |kind: &str| findings.iter().find(|it| it["kind"] == kind).unwrap();
    assert_eq!(findings.len(), 3, "{findings:#?}");
    assert_eq!(find("failed")["pages"], json!(["/notes/bad/"]));
    let broken = find("broken_link");
    assert_eq!(broken["severity"], "error");
    assert_eq!(broken["target"], "/gone/");
    assert_eq!(broken["pages"], json!(["/notes/a/"]));
    let place = &broken["places"][0];
    assert_eq!(place["file"], "content/notes/a.typ");
    assert_eq!((&place["line"], &place["column"]), (&json!(2), &json!(21)));
    let alt = find("image_alt");
    assert_eq!(alt["severity"], "warning");
    assert_eq!(alt["written"], "../dot.svg");
    assert_eq!(alt["image"], "content/dot.svg");

    // Corrected where they are written, and undone.
    let correct = |edits: Value| panel.api("POST", "edits", &json!({ "edits": edits }));
    let corrected = correct(json!([
        { "kind": "text", "path": "content/notes/a.typ", "from": "/gone/", "to": "/notes/draft/" },
        { "kind": "alt", "path": "content/notes/draft.typ", "image": "../dot.svg",
          "line": alt["places"][0]["line"], "column": alt["places"][0]["column"],
          "value": "A dot" },
    ]));
    assert_eq!(corrected.status, 200, "{}", corrected.body);
    assert!(
        panel
            .read("content/notes/draft.typ")
            .contains("alt: \"A dot\"")
    );
    let left = |seen: &Value| seen["findings"].as_array().unwrap().len();
    panel.overview(|seen| left(seen) == 1);
    let again = correct(json!([
        { "kind": "text", "path": "content/notes/a.typ", "from": "/gone/", "to": "/" },
    ]));
    assert_eq!(again.error(), (409, "not_there".into()));

    // What only the published site has: no drafts.
    assert_eq!(panel.overview(|_| true)["checked"], Value::Null);
    assert_eq!(panel.api("POST", "check", &Value::Null).status, 200);
    let checked = panel.overview(|_| true)["checked"].clone();
    assert_eq!(
        checked["findings"].as_array().unwrap().len(),
        1,
        "{checked:#}"
    );
    assert_eq!(checked["findings"][0]["target"], "/notes/draft/");
    // Until its page changes.
    let files = corrected.json()["files"].clone();
    let (path, hash) = (files[0]["path"].as_str(), files[0]["hash"].as_str());
    let undone = panel.save(path.unwrap(), files[0]["before"].as_str().unwrap(), hash);
    assert_eq!(undone.status, 200, "{}", undone.body);
    // A build that was already running can read the new text before it is told
    // of the change; the next one is.
    panel.overview(|seen| left(seen) == 2 && seen["checked"]["findings"] == json!([]));
}

#[test]
fn new_pages_are_drafts_beside_the_others() {
    let panel = Panel::start(&[("content/notes/_collection.toml", "")]);
    let make = |path: &str| {
        let page = json!({ "title": " Bir \"yazı\" ", "path": path });
        panel.api("POST", "pages", &page)
    };
    let made = make("content/notes/bir-yazi.typ");
    assert_eq!(made.status, 200, "{}", made.body);
    let text = panel.read("content/notes/bir-yazi.typ");
    assert!(text.contains("title: \"Bir \\\"yazı\\\"\""), "{text}");
    assert!(text.contains("draft: true"), "{text}");
    assert_eq!(
        make("content/notes/bir-yazi.typ").error(),
        (409, "conflict".into())
    );
    for path in [
        "static/a.typ",
        "content/a.txt",
        "content/.typ",
        "content/notes",
    ] {
        assert_eq!(make(path).error(), (422, "invalid".into()), "{path}");
    }
    assert_eq!(make("content/../a.typ").error(), (403, "closed".into()));

    // Undone, unless it was written to.
    let delete = |base: &str| {
        let body = json!({ "base": base });
        panel.api("DELETE", "files/content/notes/bir-yazi.typ", &body)
    };
    assert_eq!(delete(&"0".repeat(64)).error(), (409, "conflict".into()));
    assert_eq!(delete(made.json()["hash"].as_str().unwrap()).status, 200);
    assert!(!panel.root().join("content/notes/bir-yazi.typ").exists());
    assert!(panel.root().join("content/notes/_collection.toml").exists());
}

const TWO_LANGUAGES: &str = "schema_version = 1\ntitle = \"T\"\n\
    base_url = \"https://example.com/\"\ndefault_lang = \"tr\"\nlanguages = [\"tr\", \"en\"]\n\
    # The menu\n[[menu.main]]\ntitle = \"A\"\nurl = \"/notes/a/\"\n";

const DOT: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"/>";

/// The errors of the last build.
fn errors(seen: &Value) -> Vec<String> {
    let findings = seen["findings"].as_array().unwrap().iter();
    findings
        .filter(|it| it["severity"] == "error")
        .map(|it| it["message"].to_string())
        .collect()
}

fn has_page(seen: &Value, url: &str) -> bool {
    let mut pages = seen["pages"].as_array().unwrap().iter();
    pages.any(|page| page["url"] == url)
}

#[test]
fn a_page_that_moves_takes_its_links_along() {
    let a = "#metadata((title: \"A\"))<frontmatter>\n\
             #image(\"dot.svg\", alt: \"Dot\") #link(\"/notes/a/#x\")[me]\n= X";
    let b = "#import \"@typeset/web:0.1.0\": page-link\n\
             #page-link(\"a.typ\")[1] #link(\"/notes/a/\")[2] `\"/notes/a/\"`";
    let panel = Panel::start(&[
        ("site.toml", TWO_LANGUAGES),
        ("content/notes/_collection.toml", ""),
        ("content/notes/dot.svg", DOT),
        ("content/notes/a.typ", a),
        ("content/notes/b.typ", b),
        ("content/essays/_collection.toml", ""),
        (
            "content/en/notes/a.typ",
            "#metadata((title: \"A\"))<frontmatter>\nEnglish",
        ),
    ]);
    let seen = panel.overview(Value::is_object);
    assert_eq!(errors(&seen), Vec::<String>::new());
    let page = |seen: &Value, path: &str| {
        let mut pages = seen["pages"].as_array().unwrap().iter();
        pages.find(|page| page["path"] == path).unwrap().clone()
    };
    assert_eq!(
        page(&seen, "content/notes/a.typ")["group"],
        page(&seen, "content/en/notes/a.typ")["group"]
    );

    let go = |to: &str, dry: bool| {
        let moves = json!([{ "path": "content/notes/a.typ", "to": to }]);
        panel.api(
            "POST",
            "moves",
            &json!({ "moves": moves, "links": true, "dry": dry }),
        )
    };
    // First only what would happen.
    let to = "content/essays/first.typ";
    let told = go(to, true);
    assert_eq!(told.status, 200, "{}", told.body);
    let told = told.json();
    assert_eq!(told["files"], Value::Null);
    assert_eq!(
        told["moved"],
        json!([{ "path": "content/notes/a.typ", "to": to, "url": "/notes/a/",
                 "to_url": "/essays/first/", "alias": true,
                 "links": [{ "file": "content/notes/b.typ", "count": 2 },
                           { "file": "site.toml", "count": 1 }] }])
    );
    assert_eq!(panel.read("content/notes/a.typ"), a);

    let moved = go(to, false).json();
    assert_eq!(moved["moved"], told["moved"]);
    assert!(!panel.root().join("content/notes/a.typ").exists());
    assert_eq!(
        panel.read(to),
        "#metadata((title: \"A\", aliases: (\"/notes/a/\",), translation_key: \"notes/a\"))\
         <frontmatter>\n#image(\"../notes/dot.svg\", alt: \"Dot\") \
         #link(\"/essays/first/#x\")[me]\n= X"
    );
    assert_eq!(
        panel.read("content/notes/b.typ"),
        "#import \"@typeset/web:0.1.0\": page-link\n\
         #page-link(\"../essays/first.typ\")[1] #link(\"/essays/first/\")[2] `\"/notes/a/\"`"
    );
    assert!(panel.read("site.toml").contains("# The menu"));
    assert!(panel.read("site.toml").contains("url = \"/essays/first/\""));
    let seen =
        panel.overview(|seen| has_page(seen, "/essays/first/") && !has_page(seen, "/notes/ilk/"));
    assert_eq!(errors(&seen), Vec::<String>::new());
    assert_eq!(page(&seen, to)["translations"], json!(["en"]));

    // Taken back, all of it.
    let undone = panel.api("POST", "undo", &json!({ "files": moved["files"] }));
    assert_eq!(undone.status, 200, "{}", undone.body);
    assert_eq!(panel.read("content/notes/a.typ"), a);
    assert_eq!(panel.read("content/notes/b.typ"), b);
    assert_eq!(panel.read("site.toml"), TWO_LANGUAGES);
    assert!(!panel.root().join(to).exists());
    panel.overview(|seen| has_page(seen, "/notes/a/") && !has_page(seen, "/essays/first/"));

    for (to, code) in [
        ("content/notes/b.typ", "taken"),
        ("content/notes/a.typ", "same"),
        ("content/en/b.typ", "language"),
        ("content/essays/index.typ", "index"),
        ("content/_a.typ", "invalid"),
        ("static/a.typ", "invalid"),
    ] {
        assert_eq!(go(to, false).error(), (422, code.into()), "{to}");
    }
    assert_eq!(
        go("content/../a.typ", false).error(),
        (403, "closed".into())
    );
}

#[test]
fn a_page_can_go_back_and_drafts_leave_nothing() {
    let panel = Panel::start(&[
        (
            "content/a.typ",
            "#metadata((title: \"A\", slug: \"s\"))<frontmatter>",
        ),
        (
            "content/d.typ",
            "#metadata((title: \"D\", draft: true))<frontmatter>",
        ),
    ]);
    let go = |path: &str, to: &str| {
        let body = json!({ "moves": [{ "path": path, "to": to }], "links": true });
        let moved = panel.api("POST", "moves", &body);
        assert_eq!(moved.status, 200, "{}", moved.body);
        moved.json()["moved"][0].clone()
    };
    panel.overview(Value::is_object);
    // Its slug stays, so its address does.
    let moved = go("content/a.typ", "content/b.typ");
    assert_eq!(
        (&moved["to_url"], &moved["alias"]),
        (&json!("/s/"), &json!(false))
    );
    let moved = go("content/d.typ", "content/x/d.typ");
    assert_eq!(
        (&moved["to_url"], &moved["alias"]),
        (&json!("/x/d/"), &json!(false))
    );
    assert!(!panel.read("content/x/d.typ").contains("aliases"));

    let at = |url: &'static str| panel.overview(move |seen| has_page(seen, url));
    let there = |path: &'static str| {
        panel.overview(move |seen| {
            let mut pages = seen["pages"].as_array().unwrap().iter();
            pages.any(|page| page["path"] == path)
        })
    };
    there("content/b.typ");
    go("content/b.typ", "content/x/b.typ");
    at("/x/s/");
    assert!(
        panel
            .read("content/x/b.typ")
            .contains("aliases: (\"/s/\",)")
    );
    go("content/x/b.typ", "content/b.typ");
    there("content/b.typ");
    assert!(
        panel
            .read("content/b.typ")
            .contains("aliases: (\"/x/s/\",)")
    );
}

#[test]
fn copies_translations_and_the_trash() {
    let a = "#metadata((\n  title: \"A\",\n  slug: \"ilk\",\n  aliases: \"/old/\",\n))<frontmatter>\n\
             #image(\"dot.svg\", alt: \"D\")";
    let panel = Panel::start(&[
        ("site.toml", TWO_LANGUAGES),
        ("content/notes/_collection.toml", ""),
        ("content/notes/dot.svg", DOT),
        ("content/notes/a.typ", a),
        ("content/notes/b.typ", "#link(\"/notes/ilk/\")[a]"),
    ]);
    panel.overview(Value::is_object);
    let copy = json!({ "path": "content/notes/a.typ", "to": "content/notes/c.typ", "title": "C" });
    let copied = panel.api("POST", "copies", &copy);
    assert_eq!(copied.status, 200, "{}", copied.body);
    assert_eq!(
        panel.read("content/notes/c.typ"),
        "#metadata((\n  title: \"C\",\n  draft: true,\n))<frontmatter>\n\
         #image(\"dot.svg\", alt: \"D\")"
    );
    assert_eq!(
        panel.api("POST", "copies", &copy).error(),
        (422, "taken".into())
    );

    let translate = |lang: &str| {
        let body = json!({ "path": "content/notes/a.typ", "lang": lang, "to": null });
        panel.api("POST", "translations", &body)
    };
    let started = translate("en");
    assert_eq!(started.status, 200, "{}", started.body);
    assert_eq!(started.json()["path"], "content/en/notes/a.typ");
    assert_eq!(
        panel.read("content/en/notes/a.typ"),
        "#metadata((\n  title: \"A\",\n  draft: true,\n))<frontmatter>\n\
         #image(\"../../notes/dot.svg\", alt: \"D\")"
    );
    let seen = panel.overview(|seen| has_page(seen, "/en/notes/a/"));
    let mut pages = seen["pages"].as_array().unwrap().iter();
    let original = pages
        .find(|page| page["path"] == "content/notes/a.typ")
        .unwrap();
    assert_eq!(original["translations"], json!(["en"]));
    assert_eq!(translate("en").error(), (422, "taken".into()));
    assert_eq!(translate("de").error(), (422, "language".into()));

    // The trash: who links to it, gone, back, gone for good.
    let paths = json!({ "paths": ["content/notes/a.typ"] });
    assert_eq!(
        panel.api("POST", "links", &paths).json()["links"],
        json!([[{ "file": "content/notes/b.typ", "count": 1 }]])
    );
    let trash = || panel.api("GET", "trash", &Value::Null).json()["deleted"].clone();
    assert_eq!(trash(), json!([]));
    let deleted = panel.api("POST", "trash", &paths);
    assert_eq!(deleted.status, 200, "{}", deleted.body);
    assert!(!panel.root().join("content/notes/a.typ").exists());
    assert_eq!(trash(), deleted.json()["deleted"]);
    assert_eq!(trash()[0]["title"], "A");
    // Deleting asks the last build which pages there are: each change is
    // waited for.
    panel.overview(|seen| !has_page(seen, "/notes/ilk/"));
    let ids = json!({ "ids": [trash()[0]["id"]] });
    assert_eq!(panel.api("POST", "trash/restore", &ids).status, 200);
    assert_eq!(panel.read("content/notes/a.typ"), a);
    assert_eq!(trash(), json!([]));
    assert_eq!(
        panel.api("POST", "trash/restore", &ids).error(),
        (404, "missing".into())
    );
    panel.overview(|seen| has_page(seen, "/notes/ilk/"));

    let id = panel.api("POST", "trash", &paths).json()["deleted"][0]["id"].clone();
    fs::write(panel.root().join("content/notes/a.typ"), "New").unwrap();
    let ids = json!({ "ids": [id] });
    assert_eq!(
        panel.api("POST", "trash/restore", &ids).error(),
        (409, "conflict".into())
    );
    assert_eq!(panel.api("POST", "trash/empty", &ids).status, 200);
    assert_eq!(trash(), json!([]));
    let bad = json!({ "ids": ["../preferences"] });
    assert_eq!(panel.api("POST", "trash/empty", &bad).status, 200);
}

/// What is done on the page itself comes back as a change of its text.
#[test]
fn writing_on_the_page_changes_its_text() {
    let panel = Panel::start(&[("site.toml", TWO_LANGUAGES)]);
    let write = |edit: Value| {
        let body = json!({ "text": "= İ\n\nOne *two*", "edit": edit });
        panel.api("POST", "write", &body)
    };
    let parts = json!([
        { "runs": [{ "text": "One" }] },
        { "runs": [{ "text": "two", "marks": { "strong": true } }] },
    ]);
    let done = write(json!({ "do": "replace", "first": 5, "last": 5, "parts": parts })).json();
    assert_eq!(
        done["change"],
        json!({ "start": 5, "end": 14, "text": "One\n\n*two*", "fields": [5, 10], "offset": null })
    );
    let starts: Vec<_> = done["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|it| &it["start"])
        .collect();
    assert_eq!(starts, [0, 5, 10]);

    // Without anything done, it only says what the text is made of.
    let read = write(Value::Null).json();
    assert_eq!(read["blocks"].as_array().unwrap().len(), 2);
    assert_eq!(
        (&read["change"], &read["refused"]),
        (&Value::Null, &Value::Null)
    );

    let done = write(json!({ "do": "back", "field": 99 })).json();
    assert_eq!(
        (&done["refused"], &done["change"]),
        (&json!("stale"), &Value::Null)
    );
    assert_eq!(done["blocks"].as_array().unwrap().len(), 2);
    assert_eq!(write(json!({ "do": "dance" })).status, 422);
}

/// What the editor shows of a text that is not saved.
#[test]
fn a_page_is_shown_before_it_is_saved() {
    let saved = "#metadata((\n  title: \"A\",\n))<frontmatter>\n\nSaved\n";
    let panel = Panel::start(&[
        ("site.toml", TWO_LANGUAGES),
        (
            "content/notes/_collection.toml",
            "[schema.level]\ntype = \"enum\"\nvalues = [\"easy\", \"hard\"]\n",
        ),
        ("content/notes/dot.svg", DOT),
        ("content/notes/a.typ", saved),
    ]);
    let site = panel.api("GET", "status", &Value::Null).json()["site_url"].clone();
    let site = site.as_str().unwrap().trim_start_matches("http://");
    let site = site.trim_end_matches('/').to_owned();
    let visit = |path: &str| {
        let mut stream = TcpStream::connect(&site).unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nHost: {site}\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = Vec::new();
        stream.read_to_end(&mut answer).unwrap();
        String::from_utf8_lossy(&answer).into_owned()
    };
    let proof = |text: &str, pdf: bool| {
        let body = json!({
            "path": "content/notes/a.typ", "text": text, "pdf": pdf, "name": "desk1",
        });
        panel.api("POST", "proof", &body)
    };

    // A picture no page of the site has yet comes along.
    let text = saved.replace("Saved", "Not *yet*\n\n#image(\"dot.svg\", alt: \"D\")");
    let seen = proof(&text, false).json();
    assert_eq!(seen["shown"], "/_typeset/draft/desk1", "{seen:#}");
    assert_eq!((&seen["errors"], &seen["words"]), (&json!([]), &json!(2)));
    assert_eq!(seen["frontmatter"]["title"], "A");
    assert_eq!(seen["blocks"][1]["fields"][0]["runs"][0]["text"], "Not ");
    let page = visit("/_typeset/draft/desk1");
    let at = saved.find("Saved").unwrap();
    let paragraph = format!(
        "<p data-typeset-line=\"5\" data-typeset-at=\"{at}\">Not <strong data-typeset-at=\"{}\">",
        at + 4
    );
    assert!(page.contains(&paragraph), "{page}");
    let (_, picture) = page.split_once("<img src=\"").unwrap();
    let picture = visit(picture.split('"').next().unwrap());
    assert!(picture.starts_with("HTTP/1.1 200"), "{picture}");
    assert_eq!(panel.read("content/notes/a.typ"), saved);

    // An error is at its line, and the last good version stays.
    let seen = proof(&text.replace("Not", "#not-there"), false).json();
    assert_eq!(seen["shown"], Value::Null);
    assert_eq!(seen["errors"][0]["location"]["line"], 5, "{seen:#}");
    assert_eq!(seen["frontmatter"]["title"], "A");
    assert!(visit("/_typeset/draft/desk1").contains(">yet</strong>"));

    assert_eq!(proof(&text, true).json()["shown"], "/_typeset/draft/desk1");
    assert!(visit("/_typeset/draft/desk1").contains("application/pdf"));

    let gone = json!({ "path": "content/x.typ", "text": "", "pdf": false, "name": "d" });
    assert_eq!(
        panel.api("POST", "proof", &gone).error(),
        (404, "missing".into())
    );
    let name = json!({ "path": "content/notes/a.typ", "text": "", "pdf": false, "name": "../x" });
    assert_eq!(
        panel.api("POST", "proof", &name).error(),
        (400, "name".into())
    );

    // Its form, and a value written by it.
    let form = panel
        .api("GET", "form/content/notes/a.typ", &Value::Null)
        .json();
    let fields = form["fields"].as_array().unwrap();
    let field = |name: &str| fields.iter().find(|field| field["name"] == name).unwrap();
    assert_eq!(fields[0]["name"], "title");
    assert_eq!(field("date")["type"], "date");
    assert_eq!(field("level")["options"], json!(["easy", "hard"]));
    let value = json!({ "text": text, "name": "level", "value": "hard" });
    let written = panel.api("POST", "field", &value).json();
    assert_eq!(
        written["text"].as_str().unwrap(),
        text.replace("\"A\",\n", "\"A\",\n  level: \"hard\",\n")
    );

    let formula = panel
        .api("POST", "snippet", &json!({ "markup": "$x^2$" }))
        .json();
    assert!(
        formula["html"].as_str().unwrap().contains("<math"),
        "{formula}"
    );
    let wrong = panel.api("POST", "snippet", &json!({ "markup": "$x" }));
    assert_eq!(wrong.error().0, 422);
    let pictures = panel.api("GET", "pictures", &Value::Null).json();
    assert_eq!(pictures["pictures"], json!(["content/notes/dot.svg"]));
}

/// A source is written with a form, and a page can cite it at once.
#[test]
fn sources_are_written_and_cited() {
    let bib = "@book{ada, title={Notes}, author={Lovelace, Ada}, year={1843}}";
    let page =
        "#metadata((title: \"A\"))<frontmatter>\n\nText @ada.\n\n#bibliography(\"refs.bib\")\n";
    let path = "content/notes/a.typ";
    let panel = Panel::start(&[(path, page), ("content/notes/refs.bib", bib)]);
    let list = |text: &str| {
        let answer = panel.api("POST", "sources", &json!({ "path": path, "text": text }));
        answer.json()["files"].as_array().unwrap().clone()
    };
    let files = list(page);
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], "/content/notes/refs.bib");
    assert_eq!(files[0]["is_read"], true);
    assert_eq!(files[0]["sources"][0]["title"], "Notes");
    assert_eq!(
        (&files[1]["is_own"], &files[1]["is_read"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(files[1]["sources"], json!([]));

    let source =
        json!({ "kind": "book", "title": "Cosmos", "authors": ["Sagan, Carl"], "date": "1980" });
    let new = json!({ "source": source, "taken": ["ada"] });
    let key = panel.api("PUT", "sources", &new).json()["key"].clone();
    assert_eq!(key, "sagan1980");
    assert!(panel.read("data/sources.yml").contains("title: Cosmos"));
    let edit = json!({ "do": "cite", "file": "/data/sources.yml" });
    let written = panel
        .api("POST", "write", &json!({ "text": page, "edit": edit }))
        .json();
    let wanted = "(\"refs.bib\", \"/data/sources.yml\")";
    assert_eq!(written["change"]["text"], wanted, "{written}");
    let text = page
        .replace("\"refs.bib\"", wanted)
        .replace("@ada.", "@ada and @sagan1980[p. 5].");
    let files = list(&text);
    assert_eq!((files.len(), &files[1]["is_read"]), (2, &json!(true)));
    let proof = json!({ "path": path, "text": text, "name": "a", "pdf": false });
    let proof = panel.api("POST", "proof", &proof).json();
    assert_eq!(proof["errors"], json!([]), "{proof}");
    let shown = panel.site(proof["shown"].as_str().unwrap());
    assert!(
        shown.contains("Cosmos") && shown.contains("p. 5"),
        "{shown}"
    );

    let wrong = json!({ "source": { "kind": "web", "title": "X", "url": "nowhere" } });
    assert_eq!(
        panel.api("PUT", "sources", &wrong).error(),
        (422, "unwritable".into())
    );
}

#[test]
fn pictures_have_small_copies() {
    let panel = Panel::start(&[("static/a.svg", "<svg/>")]);
    let photo = include_bytes!("../../../examples/showcase/content/rehber/manzara.jpg");
    fs::write(panel.root().join("content/photo.jpg"), photo).unwrap();
    let ask = |path: &str| panel.api("GET", &format!("thumbnail/{path}"), &Value::Null);
    let small = ask("content/photo.jpg");
    assert_eq!(small.status, 200);
    assert_eq!(small.header("content-type"), Some("image/jpeg"));
    let length: usize = small.header("content-length").unwrap().parse().unwrap();
    assert!(length < photo.len() / 2, "{length}");
    // One that a browser shows at any size; no script runs in it.
    let drawing = ask("static/a.svg");
    assert_eq!(drawing.body, "<svg/>");
    let policy = drawing.header("content-security-policy").unwrap();
    assert!(policy.starts_with("default-src 'none';"), "{policy}");
    assert!(policy.ends_with("sandbox"), "{policy}");

    assert_eq!(
        ask("content/index.typ").error(),
        (415, "not_picture".into())
    );
    assert_eq!(ask("content/no.png").error(), (404, "missing".into()));
    assert_eq!(ask("../a.png").error(), (403, "closed".into()));
}

#[test]
fn the_panel_looks_as_it_was_chosen() {
    let panel = Panel::start(&[]);
    let root = |accepted: &str| {
        let headers = [
            ("Host", panel.host.as_str()),
            ("Cookie", &panel.cookie),
            ("Accept-Language", accepted),
        ];
        let page = panel.send("GET", "/", &headers, "").body;
        page.lines().nth(1).unwrap().to_owned()
    };
    assert_eq!(root("tr-TR,tr;q=0.9,en;q=0.8"), "<html lang=\"tr\">");
    let chosen = json!({ "lang": "en", "theme": "dark", "letters": false });
    assert_eq!(panel.api("PUT", "preferences", &chosen).status, 200);
    assert_eq!(
        root("tr"),
        "<html lang=\"en\" data-theme=\"dark\" data-letters=\"off\">"
    );
    let unknown = json!({ "theme": "pink" });
    let unknown = panel.api("PUT", "preferences", &unknown);
    assert_eq!(unknown.error(), (422, "invalid".into()));
    // No repository is nothing wrong.
    let git = panel.api("GET", "git", &Value::Null);
    assert_eq!((git.status, git.json()), (200, Value::Null));
}

#[test]
fn a_site_that_cannot_be_read_keeps_its_pages() {
    let panel = Panel::start(&[]);
    let settings = panel.open("site.toml").json();
    let base = settings["hash"].as_str();
    let broken = panel.save("site.toml", "title = ", base).json();
    let seen = panel.overview(|seen| seen["unreadable"] == true);
    assert_eq!(seen["title"], "T");
    assert_eq!(seen["pages"].as_array().unwrap().len(), 1);
    assert_eq!(seen["findings"][0]["places"][0]["file"], "site.toml");
    let status = panel.api("GET", "status", &Value::Null).json();
    assert_eq!(status["build"]["state"], "failed");
    let build = &status["build"]["builds"][0];
    assert_eq!(build["changed"], json!(["site.toml"]));

    let text = settings["text"].as_str().unwrap();
    let fixed = panel.save("site.toml", text, broken["hash"].as_str());
    assert_eq!(fixed.status, 200, "{}", fixed.body);
    panel.overview(|seen| seen["unreadable"] == false);
}

struct Events {
    stream: TcpStream,
    received: String,
}

impl Events {
    /// The next event: its name and data.
    fn next(&mut self) -> (String, Value) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            if let Some(start) = self.received.find("event: ")
                && let Some(length) = self.received[start..].find("\n\n")
            {
                let event = self.received[start..start + length].to_owned();
                self.received.drain(..start + length + 2);
                let line = |name: &str| event.lines().find_map(|line| line.strip_prefix(name));
                let data = serde_json::from_str(line("data: ").unwrap()).unwrap();
                return (line("event: ").unwrap().to_owned(), data);
            }
            assert!(Instant::now() < deadline, "no event: {}", self.received);
            let mut buffer = [0; 4096];
            let read = self.stream.read(&mut buffer).expect("an event in time");
            assert!(read > 0, "the events ended: {}", self.received);
            self.received += &String::from_utf8_lossy(&buffer[..read]);
        }
    }
}

#[test]
fn pictures_are_taken_in_described_and_deleted() {
    let panel = Panel::start(&[(
        "content/notes/a.typ",
        "#image(\"dot.svg\")\n#image(\"dot.svg\", alt: \"Old\")\n",
    )]);
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"4\" height=\"4\"/>";
    let upload = |path: &str, data: &str| {
        let origin = format!("http://{}", panel.host);
        let headers = [
            ("Host", panel.host.as_str()),
            ("Cookie", panel.cookie.as_str()),
            ("X-Typeset-Token", panel.token.as_str()),
            ("Origin", origin.as_str()),
        ];
        panel.send("PUT", &format!("/api/v1/media/{path}"), &headers, data)
    };
    let up = upload("content/notes/dot.svg", svg);
    assert_eq!(
        (up.status, up.json()["path"].as_str()),
        (200, Some("content/notes/dot.svg"))
    );
    assert_eq!(
        upload("content/notes/dot.svg", &svg.replace('4', "5")).json()["path"],
        "content/notes/dot-2.svg"
    );
    assert_eq!(upload("content/a.png", svg).error().1, "not_picture");
    assert_eq!(upload(".typeset/a.svg", svg).status, 415);

    let seen = panel.api("GET", "media", &Value::Null).json();
    let pictures = seen["pictures"].as_array().unwrap();
    let dot = pictures
        .iter()
        .find(|it| it["path"] == "content/notes/dot.svg")
        .unwrap();
    assert_eq!(dot["uses"][0]["alt"], json!({ "is": "missing" }));
    assert_eq!(
        dot["uses"][1]["alt"],
        json!({ "is": "text", "text": "Old" })
    );
    let edits: Vec<Value> = [Value::Null, json!("Old")]
        .into_iter()
        .zip([1, 2])
        .map(|(was, line)| {
            json!({ "kind": "alt", "path": "content/notes/a.typ", "image": "dot.svg",
                                   "line": line, "column": 2, "was": was, "value": "A dot" })
        })
        .collect();
    assert_eq!(
        panel
            .api("POST", "edits", &json!({ "edits": edits }))
            .status,
        200
    );
    let text = "#image(\"dot.svg\", alt: \"A dot\")\n".repeat(2);
    assert_eq!(panel.read("content/notes/a.typ"), text);
    // Nothing is made of an SVG.
    assert_eq!(
        panel
            .api("GET", "copies/content/notes/dot.svg", &Value::Null)
            .json()["copies"],
        json!([])
    );

    let deleted = panel
        .api(
            "POST",
            "trash/picture",
            &json!({ "path": "content/notes/dot.svg" }),
        )
        .json();
    assert!(!panel.root().join("content/notes/dot.svg").exists());
    assert_eq!(deleted["deleted"]["is_picture"], true);
    let ids = json!({ "ids": [deleted["deleted"]["id"]] });
    // Another took its place: neither is lost.
    fs::write(panel.root().join("content/notes/dot.svg"), "<svg/>").unwrap();
    assert_eq!(panel.api("POST", "trash/restore", &ids).error().1, "exists");
    fs::remove_file(panel.root().join("content/notes/dot.svg")).unwrap();
    assert_eq!(panel.api("POST", "trash/restore", &ids).status, 200);
    assert_eq!(panel.read("content/notes/dot.svg"), svg);
    assert_eq!(
        panel.api("GET", "trash", &Value::Null).json()["deleted"],
        json!([])
    );
}

#[test]
fn data_files_are_written_value_by_value() {
    let team = "# The team\n\n[[members]]\nname = \"Ada\" # first\nsince = 2025-03-01\n";
    let panel = Panel::start(&[
        ("content/index.typ", "#data-file(\"team\")"),
        ("data/team.toml", team),
        (
            "data/team.schema.toml",
            "[members]\ntype = \"list\"\n[members.items]\ntype = \"object\"\n\
             [members.items.fields]\nname = { type = \"string\", required = true }\n\
             since = \"date\"\n",
        ),
        ("data/org/units.csv", "name,size\nA,1\nB,2\n"),
        ("data/notes.yaml", "- a # kept\n"),
    ]);
    let listed = panel.api("GET", "data", &Value::Null).json();
    let files = listed["files"].as_array().unwrap();
    let names: Vec<&str> = files
        .iter()
        .map(|it| it["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["notes", "org/units", "team"]);
    assert_eq!(files[1]["count"], 2);
    assert_eq!(files[2]["used_in"], json!(["content/index.typ"]));

    let opened = panel.api("GET", "data/data/team.toml", &Value::Null).json();
    let field = &opened["input"]["fields"][0]["items"]["fields"][1];
    assert_eq!(
        (&field["name"], &field["type"]),
        (&json!("since"), &json!("date"))
    );
    let mut value = opened["value"].clone();
    assert_eq!(value["members"][0]["since"]["$date"], "2025-03-01");
    let write = |value: &Value, dry: bool| {
        let body = json!({
            "path": "data/team.toml", "base": opened["hash"], "value": value, "dry": dry,
        });
        panel.api("POST", "data", &body)
    };
    let new = json!({ "$from": null, "name": "Can" });
    value["members"].as_array_mut().unwrap().insert(0, new);
    value["members"][1]["$from"] = json!(0);
    let dry = write(&value, true).json();
    assert_eq!(dry["files"], Value::Null);
    assert_eq!(panel.read("data/team.toml"), team);
    let mut wrong = value.clone();
    wrong["members"][0].as_object_mut().unwrap().remove("name");
    let refused = write(&wrong, false).json();
    assert_eq!(refused["files"], Value::Null);
    assert_eq!(
        refused["problems"][0]["path"],
        json!(["members", "0", "name"])
    );
    assert_eq!(write(&value, false).json()["files"][0]["before"], team);
    assert_eq!(
        panel.read("data/team.toml"),
        "# The team\n\n[[members]]\nname = \"Can\"\n\n\
         [[members]]\nname = \"Ada\" # first\nsince = 2025-03-01\n"
    );
    assert_eq!(write(&value, false).error(), (409, "conflict".into()));

    let notes = panel
        .api("GET", "data/data/notes.yaml", &Value::Null)
        .json();
    assert_eq!(notes["writable"], false);
    let text = |text: &str| {
        let body = json!({ "path": "data/notes.yaml", "base": notes["hash"], "text": text });
        panel.api("POST", "data", &body).json()
    };
    assert_eq!(text("- a\n- [b\n")["files"], Value::Null);
    assert!(text("- a # kept\n- b\n")["files"].is_array());
    assert_eq!(
        panel
            .api("GET", "data/data/other.toml", &Value::Null)
            .error(),
        (404, "missing".into())
    );
    assert_eq!(
        panel.api("GET", "data/site.toml", &Value::Null).error(),
        (404, "missing".into())
    );
}

#[test]
fn menus_are_written_into_the_settings() {
    let panel = Panel::start(&[
        (
            "content/index.typ",
            "#metadata((title: \"Home\", menu: \"main\"))<frontmatter>",
        ),
        ("content/a.typ", "A"),
    ]);
    let seen = panel.overview(|seen| has_page(seen, "/"));
    let home = seen["pages"].as_array().unwrap();
    let home = home.iter().find(|page| page["url"] == "/").unwrap();
    assert_eq!(home["menu"][0]["name"], "main");
    let menus = panel.api("GET", "menus", &Value::Null).json();
    assert_eq!(menus["menus"][0]["name"], "main");
    assert_eq!(menus["menus"][0]["items"], json!([]));
    let before = panel.read("site.toml");
    let lang = menus["menus"][0]["lang"].clone();
    let save = |url: &str| {
        let body = json!({
            "base": menus["hash"], "lang": lang, "name": "main",
            "items": [{ "from": null, "title": "A", "url": url }],
        });
        panel.api("POST", "menus", &body)
    };
    assert_eq!(save("a").error(), (422, "invalid".into()));
    assert_eq!(panel.read("site.toml"), before);
    assert_eq!(save("/a/").status, 200);
    let now = panel.read("site.toml");
    assert!(now.starts_with(&before), "{now}");
    assert!(
        now.ends_with("[menu]\nmain = [\n  { title = \"A\", url = \"/a/\" },\n]\n"),
        "{now}"
    );
    assert_eq!(save("/b/").error(), (409, "conflict".into()));
}

#[test]
fn a_term_is_renamed_merged_and_deleted_on_its_pages() {
    let page = |tags: &str, more: &str| {
        format!("#metadata((\n  title: \"T\",\n  tags: {tags},{more}\n))<frontmatter>\n")
    };
    let panel = Panel::start(&[
        ("content/index.typ", "Home"),
        ("content/a.typ", &page("(\"Typst\", \"web\")", "")),
        ("content/b.typ", &page("(\"typst\",)", "\n  draft: true,")),
        ("content/c.typ", &page("(\"rust\",)", "")),
        ("content/d.typ", &page("(\"ty\" + \"pst\",)", "")),
    ]);
    let seen = panel.overview(|seen| has_page(seen, "/d/"));
    let term = &seen["taxonomies"].as_array().unwrap();
    let tags = term.iter().find(|it| it["name"] == "tags").unwrap();
    let typst = tags["terms"].as_array().unwrap();
    let typst = typst.iter().find(|it| it["name"] == "Typst").unwrap();
    assert_eq!(typst["spellings"], json!(["Typst", "typst"]));
    let lang = seen["lang"].clone();
    let change = |term: &str, to: Option<&str>, dry: bool| {
        let body = json!({
            "taxonomy": "tags", "lang": lang, "term": term, "to": to, "dry": dry,
        });
        panel.api("POST", "terms", &body)
    };
    let dry = change("typst", Some("Yazı"), true).json();
    assert_eq!(dry["files"], Value::Null);
    assert_eq!(
        dry["change"]["pages"],
        json!(["content/a.typ", "content/b.typ"])
    );
    assert_eq!(dry["change"]["skipped"], json!(["content/d.typ"]));
    assert_eq!(dry["change"]["redirects"], false);
    assert_eq!(dry["change"]["merges"], false);

    let done = change("web", Some("RUST"), false).json();
    assert_eq!(done["change"]["to"], "rust");
    assert_eq!(done["change"]["merges"], true);
    assert_eq!(done["change"]["redirects"], true);
    assert_eq!(
        panel.read("content/a.typ"),
        page("(\"Typst\", \"rust\")", "")
    );
    assert!(
        panel
            .read("site.toml")
            .contains("tags = { renamed = { web = \"rust\" } }")
    );
    panel.overview(|seen| {
        let pages = seen["pages"].as_array().unwrap();
        let a = pages.iter().find(|page| page["url"] == "/a/");
        a.is_some_and(|a| a["terms"]["tags"] == json!(["Typst", "rust"]))
    });
    assert_eq!(change("rust", None, false).status, 200);
    assert_eq!(panel.read("content/a.typ"), page("(\"Typst\",)", ""));
    assert!(!panel.read("content/c.typ").contains("tags"));
    assert_eq!(
        change("typst", Some("!"), false).error(),
        (422, "invalid".into())
    );
}

#[test]
fn settings_are_written_value_by_value_and_shown_before() {
    let panel = Panel::start(&[
        (
            "site.toml",
            "# My site\nschema_version = 1\ntitle = \"T\" # short\nbase_url = \"https://example.com/\"\n\n[build]\nminify = false\n",
        ),
        (
            "templates/page.html",
            "<title>{{ site.title }}</title>{{ page.content }}",
        ),
    ]);
    let opened = panel.api("GET", "settings", &Value::Null).json();
    assert_eq!(opened["value"]["build"]["minify"], false);
    assert_eq!(opened["fields"][0]["name"], "title");
    assert_eq!(opened["problems"], json!([]));
    let write = |value: &Value, dry: bool| {
        let body = json!({ "base": opened["hash"], "value": value, "dry": dry });
        panel.api("POST", "settings", &body).json()
    };
    let mut value = opened["value"].clone();
    value["title"] = json!("");
    let refused = write(&value, false);
    assert_eq!(refused["files"], Value::Null);
    assert_eq!(refused["problems"][0]["path"], json!(["title"]));
    assert_eq!(refused["problems"][0]["line"], 3);

    value["title"] = json!("New");
    value["images"] = json!({ "quality": 50 });
    // A page shows it before it is saved.
    let body = json!({
        "path": "content/index.typ", "name": "look",
        "settings": { "base": opened["hash"], "value": value },
    });
    let shown = panel.api("POST", "look", &body).json();
    assert_eq!(shown["errors"], json!([]));
    let page = panel.site(shown["shown"].as_str().unwrap());
    assert!(page.contains("<title>New</title>"), "{page}");

    let written = write(&value, true);
    assert_eq!(written["files"], Value::Null);
    assert!(panel.read("site.toml").contains("title = \"T\""));
    assert_eq!(write(&value, false)["files"].as_array().unwrap().len(), 1);
    assert_eq!(
        panel.read("site.toml"),
        "# My site\nschema_version = 1\ntitle = \"New\" # short\nbase_url = \"https://example.com/\"\n\n[build]\nminify = false\n\n[images]\nquality = 50\n"
    );
}

#[test]
fn themes_are_installed_copied_from_and_removed() {
    let theme = "schema_version = 1\nname = \"paper\"\nversion = \"1.0.0\"\n\n[options.accent]\ntype = \"color\"\ndefault = \"#112233\"\n";
    let panel = Panel::start(&[
        ("elsewhere/paper/theme.toml", theme),
        (
            "elsewhere/paper/templates/page.html",
            "{% block a %}{{ page.content }}{% endblock %}",
        ),
    ]);
    let post = |path: &str, body: Value| panel.api("POST", path, &body);
    let added = post("theme/add", json!({ "source": "./elsewhere/paper" })).json();
    assert_eq!(added["name"], "paper");
    let again = post("theme/add", json!({ "source": "./elsewhere/paper" }));
    assert_eq!(again.error(), (422, "install".into()));
    let themes = panel.api("GET", "theme", &Value::Null).json();
    assert_eq!(themes["used"], Value::Null);
    assert_eq!(
        themes["themes"][0]["options"]["fields"][0]["name"],
        "accent"
    );
    assert_eq!(themes["themes"][0]["changed"], false);

    let opened = panel.api("GET", "settings", &Value::Null).json();
    let mut value = opened["value"].clone();
    value["theme"] = json!({ "name": "paper", "options": { "accent": "red" } });
    let write = |value: &Value| {
        post(
            "settings",
            json!({ "base": opened["hash"], "value": value }),
        )
        .json()
    };
    let path = write(&value)["problems"][0]["path"].clone();
    assert_eq!(path, json!(["theme", "options", "accent"]));
    value["theme"]["options"]["accent"] = json!("#ff0000");
    assert_eq!(write(&value)["problems"], json!([]));

    let used = post("theme/remove", json!({ "name": "paper" }));
    assert_eq!(used.error(), (422, "install".into()));
    let outside = json!({ "name": "../elsewhere/paper", "file": "templates/page.html" });
    assert_eq!(post("theme/eject", outside).status, 422);
    let file = json!({ "name": "paper", "file": "templates/page.html", "extend": true });
    assert_eq!(post("theme/eject", file).status, 200);
    assert!(
        panel
            .read("templates/page.html")
            .contains("@theme/page.html")
    );
    let themes = panel.api("GET", "theme", &Value::Null).json();
    assert_eq!(themes["used"], "paper");
    assert_eq!(
        themes["files"][0],
        json!({ "path": "templates/page.html", "own": true })
    );

    let new = theme.replace("1.0.0", "1.1.0");
    fs::write(panel.root().join("elsewhere/paper/theme.toml"), new).unwrap();
    let plan = json!({ "name": "paper", "dry": true });
    let plan = post("theme/upgrade", plan).json();
    assert_eq!(
        (&plan["from"], &plan["to"]),
        (&json!("1.0.0"), &json!("1.1.0"))
    );
    assert!(panel.read("themes/paper/theme.toml").contains("1.0.0"));
    assert_eq!(
        post("theme/upgrade", json!({ "name": "paper" })).status,
        200
    );
    assert!(panel.read("themes/paper/theme.toml").contains("1.1.0"));
}

#[test]
fn packages_are_listed() {
    let panel = Panel::start(&[]);
    let none = panel.api("GET", "packages", &Value::Null).json();
    assert_eq!(none, json!({ "packages": [], "manager": null }));
    let manifest =
        "{ \"dependencies\": { \"b\": \"^1\" }, \"devDependencies\": { \"a\": \"^2\" } }";
    fs::write(panel.root().join("package.json"), manifest).unwrap();
    fs::write(panel.root().join("yarn.lock"), "").unwrap();
    let found = panel.api("GET", "packages", &Value::Null).json();
    assert_eq!(found["manager"], "yarn");
    let first = json!({ "name": "a", "range": "^2", "dev": true, "version": null });
    assert_eq!(found["packages"][0], first);
    let add = panel.api("POST", "packages", &json!({ "add": ["c"] }));
    assert_eq!(add.error(), (422, "install".into()));
}

/// `git <args>` in `dir`, with nobody's settings.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {said}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Puts the site into a repository that is published to a folder beside it.
fn published(panel: &Panel) -> tempfile::TempDir {
    let there = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = panel.root();
    git(there.path(), &["init", "-q", "--bare", "-b", "main"]);
    fs::write(root.join(".gitignore"), "/.typeset/\n/dist/\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "user.name", "Test"]);
    git(root, &["config", "user.email", "test@example.com"]);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "First"]);
    let url = there.path().to_str().unwrap();
    git(root, &["remote", "add", "origin", url]);
    git(root, &["push", "-q", "-u", "origin", "main"]);
    there
}

impl Panel {
    /// Publishes, and gives how it went once it ended.
    fn publish(&self, order: &Value) -> Value {
        let begun = self.api("POST", "publish", order);
        assert_eq!(begun.status, 200, "{}", begun.body);
        for _ in 0..600 {
            let now = self.api("GET", "publish", &Value::Null).json();
            if now["running"] == false {
                return now;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("it is still being published");
    }
}

#[test]
fn only_what_is_chosen_is_published_and_only_if_it_builds() {
    let panel = Panel::start(&[
        ("content/index.typ", "Home"),
        ("content/a.typ", "One two three"),
        ("content/b.typ", "B"),
    ]);
    let there = published(&panel);
    let write = |path: &str, text: &str| fs::write(panel.root().join(path), text).unwrap();
    write("content/a.typ", "One TWO three");
    write("content/b.typ", "#nothing-there");
    write("content/c.typ", "= New");
    // Something of the owner's that waits in git's index stays there.
    write("notes.txt", "x");
    git(panel.root(), &["add", "notes.txt"]);

    let body = json!({ "path": "content/a.typ", "from": null, "of": null });
    let found = panel.api("POST", "difference", &body).json();
    let line = json!([[" ", "One "], ["-", "two"], ["+", "TWO"], [" ", " three"]]);
    assert_eq!(found["hunks"][0][0]["pieces"], line);

    // A page with an error stops it, and nothing has changed.
    let head = git(panel.root(), &["rev-parse", "HEAD"]);
    let order = json!({ "files": ["content/a.typ", "content/b.typ"], "note": "All" });
    let ended = panel.publish(&order);
    assert_eq!(ended["failed"]["code"], "errors", "{ended:#}");
    let file = &ended["failed"]["errors"][0]["location"]["file"];
    assert_eq!(file, "content/b.typ", "{ended:#}");
    assert_eq!(git(panel.root(), &["rev-parse", "HEAD"]), head);

    let order = json!({ "files": ["content/a.typ", "content/c.typ"], "note": "A and c" });
    let ended = panel.publish(&order);
    assert_eq!(ended["failed"], Value::Null, "{ended:#}");
    assert_eq!(ended["sent"], "origin/main");
    assert_eq!(ended["pages"], 4);
    let log = git(
        there.path(),
        &["log", "-1", "--format=%s", "--name-only", "main"],
    );
    assert_eq!(log, "A and c\n\ncontent/a.typ\ncontent/c.typ");
    let status = git(panel.root(), &["status", "--porcelain"]);
    assert_eq!(status, "M content/b.typ\nA  notes.txt");
    let none = json!({ "files": ["content/a.typ"], "note": "x" });
    assert_eq!(panel.api("POST", "publish", &none).error().0, 422);

    // The page as it was, which is a change to be undone or published.
    let history = panel
        .api("GET", "history/content/a.typ", &Value::Null)
        .json();
    assert_eq!(history[0]["note"], "A and c");
    let body = json!({ "path": "content/a.typ", "from": null, "of": history[1]["id"] });
    let made = panel.api("POST", "version", &body).json();
    assert_eq!(panel.read("content/a.typ"), "One two three");
    assert_eq!(panel.api("POST", "undo", &made).status, 200);
    assert_eq!(panel.read("content/a.typ"), "One TWO three");

    // The site as it was; the files of this computer stay.
    let ended = panel.publish(&json!({ "back_to": head, "note": "Back" }));
    assert_eq!(ended["failed"], Value::Null, "{ended:#}");
    assert_eq!(
        git(there.path(), &["show", "main:content/a.typ"]),
        "One two three"
    );
    assert_eq!(panel.read("content/a.typ"), "One TWO three");
    assert_eq!(panel.read("content/c.typ"), "= New");
    let files = git(there.path(), &["ls-tree", "-r", "--name-only", "main"]);
    assert!(
        !files.contains("content/c.typ") && !files.contains(".typeset"),
        "{files}"
    );
}

#[test]
fn what_others_published_comes_first() {
    let panel = Panel::start(&[("content/index.typ", "Home"), ("content/a.typ", "A")]);
    let there = published(&panel);
    let other = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    git(
        other.path(),
        &["clone", "-q", there.path().to_str().unwrap(), "."],
    );
    git(other.path(), &["config", "user.name", "Other"]);
    git(other.path(), &["config", "user.email", "other@example.com"]);
    fs::write(other.path().join("content/theirs.typ"), "T").unwrap();
    git(other.path(), &["add", "-A"]);
    git(other.path(), &["commit", "-qm", "Theirs"]);
    git(other.path(), &["push", "-q"]);

    fs::write(panel.root().join("content/a.typ"), "Mine").unwrap();
    let order = json!({ "files": ["content/a.typ"], "note": "Mine" });
    assert_eq!(panel.publish(&order)["failed"]["code"], "behind");
    assert_eq!(panel.api("POST", "pull", &json!({})).status, 200);
    assert_eq!(panel.read("content/theirs.typ"), "T");
    assert_eq!(panel.read("content/a.typ"), "Mine");
    assert_eq!(panel.publish(&order)["failed"], Value::Null);

    // The same line on both sides: nothing changes here.
    fs::write(other.path().join("content/index.typ"), "Theirs").unwrap();
    git(other.path(), &["pull", "-q"]);
    git(other.path(), &["commit", "-qam", "Theirs too"]);
    git(other.path(), &["push", "-q"]);
    fs::write(panel.root().join("content/index.typ"), "Mine too").unwrap();
    assert_eq!(
        panel.api("POST", "pull", &json!({})).error(),
        (422, "git".into())
    );
    assert_eq!(panel.read("content/index.typ"), "Mine too");
}

#[test]
fn the_server_is_told_and_its_address_is_kept_secret() {
    let panel = Panel::start(&[("content/index.typ", "Home")]);
    let _there = published(&panel);
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/deploy?uuid=hidden", server.local_addr().unwrap());
    let told = std::thread::spawn(move || {
        // The first time it is out of order.
        let (mut stream, _) = server.accept().unwrap();
        let _ = stream.read(&mut [0; 2048]).unwrap();
        stream
            .write_all(b"HTTP/1.1 503 Busy\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        let (mut stream, _) = server.accept().unwrap();
        let mut request = vec![0; 2048];
        let length = stream.read(&mut request).unwrap();
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        String::from_utf8_lossy(&request[..length]).into_owned()
    });
    let bad = json!({ "url": "file:///etc/passwd", "token": null });
    assert_eq!(panel.api("PUT", "server", &bad).status, 422);
    let kept = panel.api("PUT", "server", &json!({ "url": url, "token": "t0ken" }));
    assert_eq!(
        kept.json(),
        json!({ "host": "127.0.0.1", "has_token": true, "fixed": false })
    );
    let shown = panel.api("GET", "server", &Value::Null).body;
    assert!(
        !shown.contains("hidden") && !shown.contains("t0ken"),
        "{shown}"
    );
    fs::write(panel.root().join("content/index.typ"), "Home 2").unwrap();
    let ended = panel.publish(&json!({ "files": ["content/index.typ"], "note": "Two" }));
    assert_eq!(ended["failed"]["code"], "told", "{ended:#}");
    let ended = panel.publish(&json!({ "files": [] }));
    assert_eq!(ended["told"], true, "{ended:#}");
    let request = told.join().unwrap();
    assert!(
        request.starts_with("POST /deploy?uuid=hidden "),
        "{request}"
    );
    assert!(
        request
            .to_lowercase()
            .contains("authorization: bearer t0ken"),
        "{request}"
    );
    assert!(git(panel.root(), &["status", "--porcelain", "--ignored"]).contains(".typeset/"));
}

#[test]
fn the_site_is_written_and_shown_as_it_is_published() {
    let panel = Panel::start(&[
        ("content/index.typ", "Home"),
        (
            "content/d.typ",
            "#metadata((title: \"D\", draft: true))<frontmatter>\nDraft",
        ),
    ]);
    assert_eq!(panel.api("GET", "report", &Value::Null).json(), Value::Null);
    assert_eq!(panel.api("POST", "preview", &json!({})).status, 422);
    let report = panel.api("POST", "build", &json!({})).json();
    assert_eq!(report["pages"], 1, "{report:#}");
    assert_eq!(
        report["pages_by_size"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|it| it["url"] == "/")
            .count(),
        1
    );
    let url = panel.api("POST", "preview", &json!({})).json()["url"].clone();
    let again = panel.api("POST", "preview", &json!({})).json()["url"].clone();
    assert_eq!(url, again);
    let host = url
        .as_str()
        .unwrap()
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let mut stream = TcpStream::connect(host).unwrap();
    write!(
        stream,
        "GET / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    assert!(answer.contains("Home"), "{answer}");
    let found = panel.api("GET", "doctor", &Value::Null).json();
    assert_eq!(found[0]["topic"], "site");

    // With an error nothing is written; the check says what it is.
    fs::write(panel.root().join("content/index.typ"), "#nope").unwrap();
    assert_eq!(panel.api("POST", "build", &json!({})).json(), Value::Null);
    assert_eq!(panel.api("GET", "report", &Value::Null).json()["pages"], 1);
}

#[test]
fn a_difference_tells_only_of_what_git_would_publish() {
    let panel = Panel::start(&[("content/index.typ", "Home")]);
    let _there = published(&panel);
    let root = panel.root();
    let secret = json!({ "url": "https://example.com/hidden", "token": null });
    assert_eq!(panel.api("PUT", "server", &secret).status, 200);
    fs::write(root.join(".gitignore"), "/.typeset/\n/dist/\n/.env\n").unwrap();
    fs::write(root.join(".env"), "KEY=hidden").unwrap();
    let outside = tempfile::NamedTempFile::new_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    fs::write(outside.path(), "hidden").unwrap();
    symlink(outside.path(), root.join("content/link.typ")).unwrap();
    for path in [
        ".typeset/admin/secrets.toml",
        ".env",
        ".git/config",
        "content/link.typ",
        "content/../.env",
        "/etc/passwd",
    ] {
        let body = json!({ "path": path, "from": null, "of": null });
        let found = panel.api("POST", "difference", &body);
        assert!(!found.body.contains("\"+\""), "{path}: {}", found.body);
    }
    fs::write(root.join("content/new.typ"), "New").unwrap();
    let body = json!({ "path": "content/new.typ", "from": null, "of": null });
    let found = panel.api("POST", "difference", &body).json();
    assert_eq!(found["hunks"][0][0]["pieces"], json!([["+", "New"]]));
}
