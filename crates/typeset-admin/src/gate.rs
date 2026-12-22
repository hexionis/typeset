//! The way into the panel on a server, and from there into the preview.
//!
//! The preview has an address of its own, so the panel's cookie does not
//! reach it: scripts of the site are not the panel's. A browser without a
//! session there is sent to the panel, which sends it back with a ticket
//! (30 seconds, once) that starts one. It ends with the panel's.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use tokio_stream::StreamExt;

use crate::access::{cookies, text};
use crate::log::What;
use crate::login::{self, Attempt, Denied};
use crate::panel::Panel;
use crate::ui;

/// Where the panel sends a browser on to the preview, and where that goes.
pub(crate) const TO_SITE: &str = "/enter-site";
const ENTER: &str = "/__typeset/enter";

/// The preview's cookie.
const PREVIEW: &str = "__Host-typeset-preview";

/// Whether the request came to the proxy without HTTPS. Cloudflare tells it
/// apart from the way between it and the proxy.
pub(crate) fn is_plain(headers: &HeaderMap) -> bool {
    let said = |name: &'static str| {
        text(headers, &header::HeaderName::from_static(name)).unwrap_or_default()
    };
    let last = said("x-forwarded-proto").rsplit(',').next();
    last.is_some_and(|proto| proto.trim().eq_ignore_ascii_case("http"))
        && !said("cf-visitor").contains("\"https\"")
}

/// A place on the same address, to go on to; else its first page.
fn place(to: Option<&str>) -> HeaderValue {
    // Browsers drop tabs and line ends: `/<tab>/host` is another site.
    let is_strange = |c: char| c == '\\' || c.is_ascii_control();
    let to =
        to.filter(|to| to.starts_with('/') && !to.starts_with("//") && !to.contains(is_strange));
    to.and_then(|to| HeaderValue::from_str(to).ok())
        .unwrap_or(HeaderValue::from_static("/"))
}

/// `address` with the query `pairs`.
fn with_query(address: &str, pairs: &[(&str, &str)]) -> String {
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    format!("{address}?{}", query.extend_pairs(pairs).finish())
}

fn see(location: HeaderValue) -> Response {
    (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response()
}

fn see_text(location: &str) -> Response {
    see(HeaderValue::from_str(location).unwrap_or(HeaderValue::from_static("/")))
}

#[derive(Deserialize)]
pub(crate) struct To {
    to: Option<String>,
}

/// `POST /login`: the password and the code, from the form.
pub(crate) async fn enter(
    State(panel): State<Arc<Panel>>,
    Query(To { to }): Query<To>,
    headers: HeaderMap,
    form: Bytes,
) -> Response {
    let (Some(login), Some(server)) = (panel.access.login().cloned(), &panel.files.on_server)
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !panel.access.is_from_here(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let (mut password, mut code) = (String::new(), String::new());
    for (name, value) in url::form_urlencoded::parse(&form) {
        match &*name {
            "password" => password = value.into_owned(),
            "code" => code = value.into_owned(),
            _ => {}
        }
    }
    let to = to.unwrap_or_default();
    let device = panel.access.device(&headers).map(str::to_owned);
    let browser = text(&headers, &header::USER_AGENT)
        .unwrap_or_default()
        .to_owned();
    let name = login::browser_name(&browser);
    let tried = tokio::task::spawn_blocking(move || {
        let it = Attempt {
            password: &password,
            code: &code,
            device: device.as_deref(),
            browser: &browser,
        };
        login.enter(&it, login::now())
    });
    let tried = tried
        .await
        .unwrap_or_else(|err| Err(Denied::Failed(err.to_string())));
    match tried {
        Ok(entered) => {
            server.log.note(What::Entered, &name);
            let mut response = see(place(Some(&to)));
            for cookie in panel.access.cookies(&entered) {
                if let Ok(cookie) = HeaderValue::from_str(&cookie) {
                    response.headers_mut().append(header::SET_COOKIE, cookie);
                }
            }
            response
        }
        Err(denied) => {
            if denied == Denied::Wrong {
                server.log.note(What::Refused, &name);
            }
            ui::login(&headers, &to, Some(&denied))
        }
    }
}

/// The login's page, for who asked for `uri`.
pub(crate) fn ask(panel: &Panel, headers: &HeaderMap, uri: &Uri) -> Response {
    let to = uri.path_and_query().map_or("/", |it| it.as_str());
    let closed = panel.access.login().is_some_and(|it| !it.has_password());
    ui::login(headers, to, closed.then_some(&Denied::NoPassword))
}

/// `GET /enter-site`: on to the preview, with a ticket.
pub(crate) async fn to_site(
    State(panel): State<Arc<Panel>>,
    Query(To { to }): Query<To>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let Some(login) = panel.access.login() else {
        return see_text(&panel.site_url);
    };
    let Some(session) = panel.access.session_hash(&headers) else {
        return ask(&panel, &headers, &uri);
    };
    let ticket = login.ticket(session, login::now());
    let site = panel.site_url.trim_end_matches('/');
    let to = to.unwrap_or_default();
    see_text(&with_query(
        &format!("{site}{ENTER}"),
        &[("ticket", &ticket), ("to", &to)],
    ))
}

/// Puts the gate before the preview, on a server.
pub(crate) fn guard(panel: Arc<Panel>) -> Box<dyn FnOnce(Router) -> Router + Send> {
    if panel.access.login().is_none() {
        return Box::new(|site| site);
    }
    Box::new(move |site| site.layer(from_fn_with_state(panel, only_with_a_session)))
}

#[derive(Default, Deserialize)]
struct Ticket {
    ticket: String,
    to: Option<String>,
}

async fn only_with_a_session(
    State(panel): State<Arc<Panel>>,
    request: Request,
    next: Next,
) -> Response {
    let mut response = pass(&panel, request, next).await;
    let headers = response.headers_mut();
    // No proxy may keep a copy: it would give it to anybody.
    let keep = HeaderValue::from_static("private, no-store");
    headers.insert(header::CACHE_CONTROL, keep);
    let robots = header::HeaderName::from_static("x-robots-tag");
    headers.insert(robots, HeaderValue::from_static("noindex"));
    headers.insert(header::STRICT_TRANSPORT_SECURITY, ui::HTTPS_ONLY);
    let frames = format!("frame-ancestors 'self' {}", panel.access.origin());
    if let Ok(frames) = HeaderValue::from_str(&frames) {
        headers.append(header::CONTENT_SECURITY_POLICY, frames);
    }
    response
}

async fn pass(panel: &Panel, request: Request, next: Next) -> Response {
    let Some(login) = panel.access.login().cloned() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if is_plain(request.headers()) {
        return ui::not_https(&panel.site_url);
    }
    let uri = request.uri();
    if uri.path() == ENTER {
        let Query(it) = Query::<Ticket>::try_from_uri(uri).unwrap_or_default();
        let to = place(it.to.as_deref());
        // A used ticket (the way back, a page opened again): ask once more.
        let Some(id) = login.redeem(&it.ticket, login::now()) else {
            return see(to);
        };
        let cookie = format!("{PREVIEW}={id}; Path=/; Secure; HttpOnly; SameSite=Lax");
        return ([(header::SET_COOKIE, cookie)], see(to)).into_response();
    }
    let ids = cookies(request.headers(), PREVIEW);
    let session = ids
        .filter_map(|id| login.of_preview(id, login::now()))
        .next();
    let Some(session) = session else {
        let mode = header::HeaderName::from_static("sec-fetch-mode");
        if text(request.headers(), &mode).is_some_and(|mode| mode != "navigate") {
            return StatusCode::UNAUTHORIZED.into_response();
        }
        let to = uri.path_and_query().map_or("/", |it| it.as_str());
        let panel = format!("{}{TO_SITE}", panel.access.origin());
        return see_text(&with_query(&panel, &[("to", to)]));
    };
    let response = next.run(request).await;
    let kind = text(response.headers(), &header::CONTENT_TYPE);
    if !kind.is_some_and(|kind| kind.starts_with("text/event-stream")) {
        return response;
    }
    // What goes on for long ends with the session.
    let (parts, body) = response.into_parts();
    let news = body.into_data_stream();
    let news = news.take_while(move |_| login.is_open(&session, login::now()));
    Response::from_parts(parts, Body::from_stream(news))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_on_to_places_of_the_same_address_only() {
        for to in ["/", "/edit/content/a.typ?x=1", "/%C3%A7/"] {
            assert_eq!(place(Some(to)), to);
        }
        for to in [
            "",
            "//evil.example",
            "/\\evil.example",
            "/\t/evil.example",
            "https://evil.example/",
            "/a\nb",
        ] {
            assert_eq!(place(Some(to)), "/", "{to}");
        }
        assert_eq!(place(None), "/");
    }

    #[test]
    fn https_is_told_by_the_proxy() {
        let plain = |pairs: &[(&'static str, &'static str)]| {
            let pairs = pairs.iter().map(|(name, value)| {
                (
                    header::HeaderName::from_static(name),
                    HeaderValue::from_static(value),
                )
            });
            is_plain(&pairs.collect())
        };
        assert!(!plain(&[]));
        assert!(!plain(&[("x-forwarded-proto", "https")]));
        assert!(plain(&[("x-forwarded-proto", "http")]));
        let tunnel = ("cf-visitor", "{\"scheme\":\"https\"}");
        assert!(!plain(&[("x-forwarded-proto", "http"), tunnel]));
    }
}
