//! The panel's interface: `ui/`, TypeScript and Preact compiled by typeset's
//! own asset pipeline into `bundle/`, whose files `build.rs` puts into the
//! binary. `cargo test -p typeset-admin --test bundle` says when the bundle
//! is older than its sources, and makes a new one with `UPDATE_BUNDLE=1`.

use std::io::Write;

use axum::extract::Path;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};

use flate2::Compression;
use flate2::write::GzEncoder;

use crate::access::random_hex;
use crate::login::Denied;
use crate::panel::Panel;
use crate::preferences::Lang;

/// The parameter of the link that holds the key.
pub(crate) const KEY_PARAMETER: &str = "key";

/// The compiled interface: path and content.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/bundle.rs"));

/// The published path of the asset `name` (`app.css`), whose file name also
/// has the hash of its contents: `assets/app.3f9a1c2b7d.css`.
fn published(name: &str) -> &'static str {
    let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
    FILES
        .iter()
        .map(|(path, _)| *path)
        .find(|path| {
            path.strip_prefix("assets/")
                .and_then(|path| path.strip_prefix(stem)?.strip_prefix('.'))
                .and_then(|path| path.strip_suffix(extension)?.strip_suffix('.'))
                .is_some_and(|hash| !hash.contains(['.', '/']))
        })
        .unwrap_or_default()
}

/// The interface's page, for the session with `token`: in the language and
/// colours chosen, from its first moment on.
pub(crate) fn page(panel: &Panel, token: &str, headers: &HeaderMap) -> Response {
    let preferences = panel.preferences.get();
    let lang = preferences.lang.unwrap_or_else(|| {
        let accepted = headers.get(header::ACCEPT_LANGUAGE);
        Lang::of_browser(accepted.and_then(|it| it.to_str().ok()).unwrap_or_default())
    });
    let mut root = format!("lang=\"{}\"", lang.code());
    if let Some(theme) = preferences.theme {
        root += &format!(" data-theme=\"{}\"", theme.name());
    }
    if !preferences.letters {
        root += " data-letters=\"off\"";
    }
    if panel.files.on_server.is_some() {
        root += " data-place=\"server\"";
    }
    if !panel.runs_programs() {
        root += " data-programs=\"off\"";
    }
    let head = format!(
        "<meta name=\"typeset-token\" content=\"{token}\">\n\
         <script type=\"module\" src=\"/{}\"></script>",
        published("app.js")
    );
    html(
        StatusCode::OK,
        &root,
        &head,
        "<div id=\"app\"></div>",
        // The site's frame starts here, on a server ([`crate::gate`]).
        &format!("'self' {}", panel.site_url.trim_end_matches('/')),
    )
}

/// What is shown without a session.
pub(crate) fn locked() -> Response {
    html(
        StatusCode::UNAUTHORIZED,
        "lang=\"en\"",
        "",
        "<main class=\"locked\"><h1>Typeset</h1>\n\
         <p lang=\"tr\">Panel kilitli. <code>typeset admin</code> komutunun gösterdiği bağlantıyı açın.</p>\n\
         <p lang=\"en\">The panel is locked. Open the link that <code>typeset admin</code> shows.</p></main>",
        "",
    )
}

/// The browser asks for the address with HTTPS from now on.
pub(crate) const HTTPS_ONLY: HeaderValue = HeaderValue::from_static("max-age=31536000");

/// What is shown at an address that was asked for without HTTPS.
pub(crate) fn not_https(address: &str) -> Response {
    let link = escaped(address);
    html(
        StatusCode::FORBIDDEN,
        "lang=\"en\"",
        "",
        &format!(
            "<main class=\"locked\"><h1>Typeset</h1>\n\
             <p lang=\"tr\">Bu adres yalnızca HTTPS ile açılır: <a href=\"{link}\">{link}</a></p>\n\
             <p lang=\"en\">This address opens with HTTPS only.</p></main>"
        ),
        "",
    )
}

/// The login's page. It says nothing about the site. After it, the browser
/// goes on to `to`.
pub(crate) fn login(headers: &HeaderMap, to: &str, denied: Option<&Denied>) -> Response {
    let accepted = headers.get(header::ACCEPT_LANGUAGE);
    let lang = Lang::of_browser(accepted.and_then(|it| it.to_str().ok()).unwrap_or_default());
    let t = |tr: &'static str, en: &'static str| match lang {
        Lang::Tr => tr,
        Lang::En => en,
    };
    let status = match denied {
        None => StatusCode::OK,
        Some(Denied::Wrong) => StatusCode::UNAUTHORIZED,
        Some(Denied::Wait(_)) => StatusCode::TOO_MANY_REQUESTS,
        Some(Denied::NoPassword) => StatusCode::SERVICE_UNAVAILABLE,
        Some(Denied::Failed(_)) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let said = denied.map(|denied| match denied {
        Denied::Wrong => t(
            "Parola ya da kod yanlış. Kod bir kez kullanılır; yenisini bekleyin.",
            "The password or the code is wrong. A code works once; wait for the next.",
        )
        .to_owned(),
        Denied::Wait(seconds) => {
            let (minutes, seconds) = (seconds.div_ceil(60), *seconds);
            match lang {
                Lang::Tr if seconds < 60 => {
                    format!("Çok fazla yanlış deneme oldu. {seconds} saniye sonra yeniden deneyin.")
                }
                Lang::Tr => {
                    format!("Çok fazla yanlış deneme oldu. {minutes} dakika sonra yeniden deneyin.")
                }
                Lang::En if seconds < 60 => {
                    format!("There were too many wrong tries. Try again in {seconds} s.")
                }
                Lang::En => format!("There were too many wrong tries. Try again in {minutes} min."),
            }
        }
        Denied::NoPassword => t(
            "Bu panelin parolası henüz yok. Sunucuda <code>typeset admin password</code> komutunu çalıştırın.",
            "This panel has no password yet. Run <code>typeset admin password</code> on the server.",
        )
        .to_owned(),
        Denied::Failed(_) => t(
            "Giriş yapılamadı; nedeni sunucudaki kayıtta yazıyor.",
            "It did not work; the server's log says why.",
        )
        .to_owned(),
    });
    if let Some(Denied::Failed(why)) = denied {
        let _ = writeln!(std::io::stderr(), "cannot let the owner in: {why}");
    }
    let said = said.map_or_else(String::new, |said| {
        format!("<p class=\"hint bad\" role=\"alert\">{said}</p>\n")
    });
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("to", to)
        .finish();
    let body = format!(
        "<main class=\"login\">\n<h1>{enter}</h1>\n{said}\
         <form method=\"post\" action=\"/login?{query}\">\n\
         <label for=\"password\">{password}</label>\n\
         <input class=\"input\" id=\"password\" name=\"password\" type=\"password\" autocomplete=\"current-password\" required autofocus>\n\
         <label for=\"code\">{code}</label>\n\
         <input class=\"input mono\" id=\"code\" name=\"code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" \
         maxlength=\"7\" aria-describedby=\"where\" required>\n\
         <p class=\"hint\" id=\"where\">{app}</p>\n\
         <button class=\"btn first\">{enter}</button>\n</form>\n</main>",
        query = escaped(&query),
        enter = t("Panele gir", "Open the panel"),
        password = t("Parola", "Password"),
        code = t("Tek kullanımlık kod", "One-time code"),
        app = t(
            "Telefonunuzdaki doğrulama uygulamasının gösterdiği 6 rakam",
            "The 6 digits that the authenticator app on your phone shows",
        ),
    );
    let mut response = html(status, &format!("lang=\"{}\"", lang.code()), "", &body, "");
    // Else browsers do not say where the form comes from.
    let policy = HeaderValue::from_static("same-origin");
    response
        .headers_mut()
        .insert(header::REFERRER_POLICY, policy);
    response
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

/// A page with the panel's policy: nothing but the panel's own files, and
/// `frames` (the site, for the preview). `root` are the attributes of
/// `<html>`.
fn html(status: StatusCode, root: &str, head: &str, body: &str, frames: &str) -> Response {
    // For the styles the editor makes at run time.
    let nonce = random_hex::<16>();
    let policy = format!(
        "default-src 'none'; script-src 'self'; style-src 'self' 'nonce-{nonce}'; \
         font-src 'self'; img-src 'self' blob: data:; connect-src 'self'; \
         frame-src {frames}; form-action 'self'; base-uri 'none'; frame-ancestors 'none'",
        frames = if frames.is_empty() { "'none'" } else { frames },
    );
    let page = format!(
        "<!doctype html>\n<html {root}>\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"typeset-nonce\" content=\"{nonce}\">\n\
         <title>Typeset</title>\n\
         <link rel=\"stylesheet\" href=\"/{styles}\">\n{head}\n</head>\n\
         <body>\n{body}\n</body>\n</html>\n",
        styles = published("app.css"),
    );
    (
        status,
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8".to_owned()),
            (header::CONTENT_SECURITY_POLICY, policy),
        ],
        page,
    )
        .into_response()
}

/// `/assets/…`: a file of the interface. Its name changes with its contents.
pub(crate) async fn asset(Path(path): Path<String>, headers: HeaderMap) -> Response {
    let path = format!("assets/{path}");
    match FILES.binary_search_by_key(&path.as_str(), |(path, _)| path) {
        Ok(found) => {
            let data = FILES[found].1;
            let about = [
                (header::CONTENT_TYPE, typeset_server::content_type(&path)),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
                (header::VARY, "accept-encoding"),
            ];
            let accepted = headers.get(header::ACCEPT_ENCODING);
            let accepted = accepted.and_then(|it| it.to_str().ok()).unwrap_or_default();
            // Fonts are compressed already.
            if accepted.contains("gzip") && !path.ends_with(".woff2") {
                let mut small = GzEncoder::new(Vec::new(), Compression::default());
                if let Ok(small) = small.write_all(data).and_then(|()| small.finish()) {
                    return (about, [(header::CONTENT_ENCODING, "gzip")], small).into_response();
                }
            }
            (about, data).into_response()
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}
