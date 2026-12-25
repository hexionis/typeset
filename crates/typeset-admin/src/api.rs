//! The panel's addresses: the interface and its JSON API, `/api/v1/`.
//!
//! | Request | Answer |
//! |---|---|
//! | `GET status` | the versions, where the site is served, the last builds |
//! | `GET events` | Server-Sent Events: `build` (how the last builds went), `changed` (paths) |
//! | `GET overview` | the pages and what needs correcting ([`crate::overview`]); `null` before the first build ends |
//! | `GET git` | the repository ([`crate::git`]); `null` without one |
//! | `GET files/<path>` | a text file: `path`, `text`, `hash` |
//! | `PUT files/<path>` | saves `text` over the version `base` (a new file without it): `hash` |
//! | `DELETE files/<path>` | deletes the version `base` |
//! | `GET thumbnail/<path>` | a small copy of a picture of the site; the picture with `?full` |
//! | `GET media` | the pictures and where they are used ([`crate::media`]): `pictures` |
//! | `PUT media/<path>` | takes in a picture, the body: `path`, where it is now |
//! | `GET copies/<path>` | the copies of a picture that are published: `copies` |
//! | `POST pages` | a new page, a draft called `title`, at `path`: `hash` |
//! | `POST moves` | moves pages ([`crate::pages`]), all or none: `moved`, `files`; only `moved` when `dry` |
//! | `POST copies` | a copy of a page, a draft called `title`, at `to`: `files` |
//! | `POST translations` | starts the translation of a page into `lang`: `path`, `files` |
//! | `POST links` | the files that link to each of `paths`: `links` |
//! | `GET data` | the data files ([`crate::data`]): `files` |
//! | `GET data/<path>` | a data file: `text`, `hash`, its `value` and what can be in it |
//! | `POST data` | writes `value` or `text` into one: `text`, `problems`, `files` |
//! | `GET menus` | the menus of `site.toml` ([`crate::menus`]): `menus`, `hash` |
//! | `POST menus` | gives a menu other `items`: `files` |
//! | `POST terms` | renames, merges or deletes a term ([`crate::terms`]): what changes, `files` |
//! | `GET settings` | `site.toml` ([`crate::settings`]): `text`, `hash`, its `value`, `fields` and `problems` |
//! | `POST settings` | writes `value` or `text` into it: `text`, `problems`, `files` |
//! | `POST look` | a page with settings that are not saved: where it is `shown` |
//! | `GET theme` | the themes, and the settings and files of the one in use ([`crate::theme`]) |
//! | `POST theme/add`, `theme/remove`, `theme/upgrade`, `theme/eject` | what `typeset theme` does |
//! | `GET packages` | the npm packages ([`crate::packages`]); `GET packages/latest`: their latest versions |
//! | `POST packages` | adds or removes some: the packages |
//! | `POST find` | the pages that say all words of `text`, and the line |
//! | `GET publish` | how the last publication went ([`crate::publish`]) |
//! | `POST publish` | starts one: `files`, `note`; or `back_to` a commit |
//! | `POST pull` | takes in what others published |
//! | `POST difference` | how a file differs from what is published, or from a commit |
//! | `GET history/<path>` | the commits that changed a file; `GET release/<id>`: the files of one |
//! | `POST version` | writes a file as it was: `files`, for undoing it |
//! | `GET server`, `PUT server` | what is told of a new version; its address is never given |
//! | `POST build` | writes the site to its output folder; `GET report`: what was written |
//! | `POST preview` | serves that folder: `url` |
//! | `GET doctor` | what `typeset doctor` says |
//! | `GET trash` | the deleted pages ([`crate::trash`]) |
//! | `POST trash` | deletes the pages `paths`: `deleted` |
//! | `POST trash/picture` | deletes the picture `path`: `deleted` |
//! | `POST trash/restore` | puts `ids` back |
//! | `POST trash/empty` | deletes `ids` for good |
//! | `GET saves/<path>` | what each save of a page brought ([`crate::history`]); `POST saves`: its `text` `at` one |
//! | `GET notes/<path>`, `PUT notes/<path>` | what the author noted about a page ([`crate::notes`]) |
//! | `POST edits` | makes corrections ([`crate::edits`]), all or none: `files` |
//! | `POST undo` | takes `files`, as another request returned them, back: `files` |
//! | `POST check` | builds the site as it is published; `overview` has what that found |
//! | `GET sessions` | on a server: the open `sessions` and what happened, the `log` |
//! | `POST sessions` | ends the session `id`, or all without one |
//! | `POST leave` | ends the session that asks |
//! | `PUT preferences` | how the panel looks ([`crate::preferences`]) |
//!
//! An error is `{ "error": { "code", "message" } }`; the interface has its
//! own words for each code. A save over a file that changed since it was
//! opened answers 409 `conflict` with the file as it is now (`current`).

use std::convert::Infallible;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::rejection::{BytesRejection, JsonRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::access::Refusal;
use crate::changes::{self, Changes, Edited};
use crate::data::{self, DataError, NewData};
use crate::desk;
use crate::edits::{self, Edit, EditError};
use crate::files::{FileError, MAX_TEXT, SitePath};
use crate::log::What;
use crate::media::{self, MAX_PICTURE};
use crate::menus::{self, NewMenu};
use crate::notes::Note;
use crate::overview::Overview;
use crate::pages::{Move, PageError, Pages};
use crate::panel::{Checked, News, Panel, Seen};
use crate::preferences::Preferences;
use crate::settings::{self, NewSettings};
use crate::sources::{self, NewSource, ToList};
use crate::terms::NewTerm;
use crate::{find, gate, git, login, packages, panel, publish, theme, thumbnail, ui};
use typeset_site::output::DEFAULT_OUT_DIR;
use typeset_site::preview::PreviewKind;
use typeset_typst::Diagnostic;
use typeset_typst::writing;

/// The largest request: a text file as JSON, where a line break takes two
/// bytes.
const MAX_BODY: usize = 2 * MAX_TEXT;

/// Headers of every answer: nothing is kept, guessed, framed or told on.
const HEADERS: [(header::HeaderName, &str); 6] = [
    (header::CACHE_CONTROL, "no-store"),
    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (header::X_FRAME_OPTIONS, "DENY"),
    (header::REFERRER_POLICY, "no-referrer"),
    (
        header::HeaderName::from_static("cross-origin-resource-policy"),
        "same-origin",
    ),
    (
        header::HeaderName::from_static("cross-origin-opener-policy"),
        "same-origin",
    ),
];

/// The panel's app.
pub(crate) fn app(panel: Arc<Panel>) -> Router {
    let api = Router::new()
        .route("/status", get(status))
        .route("/events", get(events))
        .route("/overview", get(overview))
        .route("/shapes", get(shapes))
        .route("/git", get(read_git))
        .route(
            "/files/{*path}",
            get(open_file).put(save_file).delete(delete_file),
        )
        .route("/thumbnail/{*path}", get(show_thumbnail))
        .route("/media", get(list_media))
        .route(
            "/media/{*path}",
            put(upload).layer(DefaultBodyLimit::max(MAX_PICTURE)),
        )
        .route("/copies/{*path}", get(copies))
        .route("/pages", post(new_page))
        .route("/moves", post(move_pages))
        .route("/copies", post(copy_page))
        .route("/translations", post(translate_page))
        .route("/links", post(links))
        .route("/data", get(list_data).post(write_data))
        .route("/data/{*path}", get(open_data))
        .route("/menus", get(list_menus).post(save_menu))
        .route("/terms", post(change_term))
        .route("/settings", get(open_settings).post(write_settings))
        .route("/look", post(look))
        .route("/theme", get(list_themes))
        .route("/theme/add", post(add_theme))
        .route("/theme/remove", post(remove_theme))
        .route("/theme/upgrade", post(upgrade_theme))
        .route("/theme/eject", post(eject_file))
        .route("/packages", get(list_packages).post(change_packages))
        .route("/packages/latest", get(latest_packages))
        .route("/find", post(find_words))
        .route("/publish", get(publication).post(start_publishing))
        .route("/pull", post(pull))
        .route("/difference", post(difference))
        .route("/history/{*path}", get(history))
        .route("/release/{id}", get(release))
        .route("/version", post(version))
        .route("/server", get(open_server).put(keep_server))
        .route("/build", post(build))
        .route("/report", get(report))
        .route("/preview", post(preview))
        .route("/doctor", get(examine))
        .route("/trash", get(list_trash).post(delete_pages))
        .route("/trash/picture", post(delete_picture))
        .route("/trash/restore", post(restore_pages))
        .route("/trash/empty", post(empty_trash))
        .route("/edits", post(correct))
        .route("/undo", post(undo))
        .route("/check", post(check))
        .route("/proof", post(proof))
        .route("/write", post(write))
        .route("/form/{*path}", get(form))
        .route("/field", post(field))
        .route("/snippet", post(snippet))
        .route("/sources", post(list_sources).put(save_source))
        .route("/saves", post(saved_text))
        .route("/saves/{*path}", get(saves))
        .route("/notes/{*path}", get(notes).put(save_notes))
        .route("/pictures", get(pictures))
        .route("/preferences", put(prefer))
        .route("/sessions", get(sessions).post(end_sessions))
        .route("/leave", post(leave))
        .fallback(|| async { ApiError::new(StatusCode::NOT_FOUND, "unknown", "no such request") })
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(from_fn_with_state(panel.clone(), only_the_interface));
    Router::new()
        .nest("/api/v1", api)
        .route("/assets/{*path}", get(ui::asset))
        .route(
            "/login",
            post(gate::enter)
                .get(page)
                .layer(DefaultBodyLimit::max(16 * 1024)),
        )
        .route(gate::TO_SITE, get(gate::to_site))
        .fallback(get(page))
        .layer(from_fn_with_state(panel.clone(), at_this_address))
        .with_state(panel)
}

/// Refuses requests that name another address, and puts [`HEADERS`] on
/// every answer.
async fn at_this_address(
    State(panel): State<Arc<Panel>>,
    request: Request,
    next: Next,
) -> Response {
    let is_public = panel.access.login().is_some();
    let mut response = match panel.access.check_host(request.headers()) {
        Ok(()) if is_public && gate::is_plain(request.headers()) => {
            ui::not_https(panel.access.origin())
        }
        Ok(()) => next.run(request).await,
        Err(refusal) => ApiError::from(refusal).into_response(),
    };
    for (name, value) in HEADERS {
        response
            .headers_mut()
            .entry(name)
            .or_insert(HeaderValue::from_static(value));
    }
    if is_public {
        let headers = response.headers_mut();
        headers.insert(header::STRICT_TRANSPORT_SECURITY, ui::HTTPS_ONLY);
    }
    response
}

/// Refuses requests to the API that are not the interface's own.
async fn only_the_interface(
    State(panel): State<Arc<Panel>>,
    request: Request,
    next: Next,
) -> Response {
    match panel.access.check(request.method(), request.headers()) {
        Ok(()) => next.run(request).await,
        Err(refusal) => ApiError::from(refusal).into_response(),
    }
}

#[derive(Deserialize)]
struct PageQuery {
    key: Option<String>,
}

/// The interface, at every address of its own. The link with the key starts
/// a session and goes on to the address without it.
async fn page(
    State(panel): State<Arc<Panel>>,
    Query(query): Query<PageQuery>,
    request: Request,
) -> Response {
    if let Some(key) = query.key {
        return match panel.access.start(&key) {
            Some(cookie) => (
                StatusCode::SEE_OTHER,
                [
                    (header::SET_COOKIE, cookie),
                    (header::LOCATION, "/".to_owned()),
                ],
            )
                .into_response(),
            None => ui::locked(),
        };
    }
    match panel.access.session(request.headers()) {
        Some(_) if request.uri().path() == "/login" => {
            (StatusCode::SEE_OTHER, [(header::LOCATION, "/")]).into_response()
        }
        Some(token) => ui::page(&panel, &token, request.headers()),
        None if panel.access.login().is_some() => {
            gate::ask(&panel, request.headers(), request.uri())
        }
        None => ui::locked(),
    }
}

async fn status(State(panel): State<Arc<Panel>>) -> Response {
    Json(serde_json::json!({
        "typeset": env!("CARGO_PKG_VERSION"),
        "typst": typeset_typst::TYPST_VERSION,
        "site_url": panel.site_url,
        "build": panel.build(),
    }))
    .into_response()
}

async fn events(
    State(panel): State<Arc<Panel>>,
    headers: HeaderMap,
) -> Sse<impl tokio_stream::Stream<Item = Result<SseEvent, Infallible>>> {
    let news = BroadcastStream::new(panel.news.subscribe()).filter_map(Result::ok);
    let now = tokio_stream::iter([News::Build(panel.build())]);
    // It goes on for long, but ends with the session.
    let login = panel.access.login().cloned();
    let session = login.zip(panel.access.session_hash(&headers));
    let is_open = move |_: &News| {
        let session = session.as_ref();
        session.is_none_or(|(login, hash)| login.is_open(hash, login::now()))
    };
    let stream = now.chain(news).take_while(is_open).map(|news| {
        let (name, data) = match news {
            News::Build(build) => ("build", serde_json::to_string(&*build)),
            News::Changed(paths) => ("changed", serde_json::to_string(&*paths)),
            News::Published(it) => ("published", serde_json::to_string(&*it)),
        };
        Ok(SseEvent::default()
            .event(name)
            .data(data.unwrap_or_default()))
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

/// The last build and check as one object.
#[derive(Serialize)]
struct Found<'a> {
    #[serde(flatten)]
    overview: &'a Overview,
    checked: Option<&'a Checked>,
}

async fn overview(State(panel): State<Arc<Panel>>) -> Response {
    let Seen {
        overview, checked, ..
    } = panel.seen();
    Json(overview.as_deref().map(|overview| Found {
        overview,
        checked: checked.as_ref(),
    }))
    .into_response()
}

/// What the pages look like from far away, by path.
async fn shapes(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let shapes = blocking(move || {
        let overview = panel.seen().overview;
        let pages = overview.iter().flat_map(|overview| &overview.pages);
        let paths = pages.filter(|page| page.from.is_none());
        panel
            .shapes
            .of(&panel.files, paths.map(|page| page.path.clone()))
    })
    .await?;
    Ok(Json(shapes).into_response())
}

async fn read_git(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let found = blocking(move || git::read(&panel.root))
        .await?
        .map_err(|message| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "git", message))?;
    Ok(Json(found).into_response())
}

async fn open_file(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let path = SitePath::new(&path)?;
    let file = blocking(move || panel.files.read_text(&path)).await??;
    Ok(Json(file).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    text: String,
    /// The hash of the version it was made from; none for a new file.
    base: Option<String>,
}

async fn save_file(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
    save: Result<Json<Save>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(save) = save?;
    let path = SitePath::new(&path)?;
    let hash = blocking(move || {
        panel
            .files
            .save_text(&path, &save.text, save.base.as_deref())
    })
    .await??;
    Ok(Json(serde_json::json!({ "hash": hash })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Delete {
    base: String,
}

async fn delete_file(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
    delete: Result<Json<Delete>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(delete) = delete?;
    let path = SitePath::new(&path)?;
    blocking(move || panel.files.delete(&path, &delete.base)).await??;
    Ok(Json(serde_json::json!({})).into_response())
}

#[derive(Deserialize)]
struct ThumbnailQuery {
    full: Option<String>,
}

async fn show_thumbnail(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
    Query(query): Query<ThumbnailQuery>,
) -> Result<Response, ApiError> {
    let path = SitePath::new(&path)?;
    blocking(move || thumbnail::answer(&panel, &path, query.full.is_some()))
        .await?
        .map_err(ApiError::from)
}

async fn list_media(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let pictures = blocking(move || media::list(&panel.root)).await?;
    Ok(Json(serde_json::json!({ "pictures": pictures })).into_response())
}

async fn upload(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
    data: Result<Bytes, BytesRejection>,
) -> Result<Response, ApiError> {
    let data = data.map_err(|err| {
        let code = if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
            "too_large"
        } else {
            "invalid"
        };
        ApiError::new(err.status(), code, err.body_text())
    })?;
    let path = blocking(move || media::upload(&panel.files, &path, &data)).await??;
    Ok(Json(serde_json::json!({ "path": path })).into_response())
}

async fn copies(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let path = SitePath::new(&path)?;
    let copies = blocking(move || media::copies(&panel, &path)).await??;
    Ok(Json(serde_json::json!({ "copies": copies })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewPage {
    title: String,
    /// Its file: `content/notes/new.typ`.
    path: String,
}

async fn new_page(
    State(panel): State<Arc<Panel>>,
    page: Result<Json<NewPage>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(page) = page?;
    let path = SitePath::new(&page.path)?;
    let below = page
        .path
        .strip_prefix("content/")
        .and_then(|path| path.strip_suffix(".typ"))
        .filter(|path| !path.is_empty() && !path.ends_with('/'))
        .map(std::path::PathBuf::from)
        .ok_or_else(|| {
            let message = "a page is a `.typ` file in `content/`";
            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid", message)
        })?;
    let hash = blocking(move || {
        let now = panel::seconds();
        let source =
            typeset_site::new_page::source(&panel.root, &below, page.title.trim(), now, None)
                .map_err(|message| {
                    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "schema", message)
                })?;
        Ok::<_, ApiError>(panel.files.save_text(&path, &source, None)?)
    })
    .await??;
    Ok(Json(serde_json::json!({ "hash": hash })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edits {
    edits: Vec<Edit>,
}

async fn correct(
    State(panel): State<Arc<Panel>>,
    edits: Result<Json<Edits>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Edits { edits }) = edits?;
    let files = blocking(move || edits::make(&panel.files, &edits)).await??;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Undo {
    files: Vec<Edited>,
}

async fn undo(
    State(panel): State<Arc<Panel>>,
    undo: Result<Json<Undo>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Undo { files }) = undo?;
    let files = blocking(move || {
        let done = changes::undo(&panel.files, &files)?;
        // A page that moved is where it was again.
        for new in files.iter().filter(|it| it.before.is_none()) {
            let from = panel.files.history.origin(&new.path);
            if let Some(from) = from.filter(|from| done.iter().any(|it| it.path == *from)) {
                panel.follow(&new.path, &from);
            }
        }
        Ok::<_, FileError>(done)
    })
    .await??;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

/// Runs `f` with the pages of the last build, off the server's threads.
async fn with_pages<T: Send + 'static>(
    panel: Arc<Panel>,
    f: impl FnOnce(&Panel, &Pages<'_>) -> Result<T, PageError> + Send + 'static,
) -> Result<T, ApiError> {
    blocking(move || {
        let overview = panel.seen().overview.ok_or_else(|| {
            let message = "the site is being built for the first time";
            ApiError::new(StatusCode::CONFLICT, "building", message)
        })?;
        let config = panel.config().map_err(|message| {
            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "settings", message)
        })?;
        let pages = Pages::new(&panel.root, &panel.files, config, &overview);
        Ok(f(&panel, &pages)?)
    })
    .await?
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Moves {
    moves: Vec<Move>,
    /// Whether links to the pages follow them.
    links: bool,
    /// Only says what would happen.
    #[serde(default)]
    dry: bool,
}

async fn move_pages(
    State(panel): State<Arc<Panel>>,
    moves: Result<Json<Moves>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Moves { moves, links, dry }) = moves?;
    let (moved, files) = with_pages(panel, move |panel, pages| {
        let (changes, moved) = pages.move_all(&moves, links)?;
        if dry {
            return Ok((moved, None));
        }
        let files = changes.make()?;
        for it in &moved {
            panel.follow(&it.path, &it.to);
        }
        Ok((moved, Some(files)))
    })
    .await?;
    Ok(Json(serde_json::json!({ "moved": moved, "files": files })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Copy {
    path: String,
    to: String,
    title: String,
}

async fn copy_page(
    State(panel): State<Arc<Panel>>,
    copy: Result<Json<Copy>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(copy) = copy?;
    let files = with_pages(panel, move |_, pages| {
        let changes = pages.copy(&copy.path, &copy.to, copy.title.trim(), panel::seconds())?;
        Ok(changes.make()?)
    })
    .await?;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Translate {
    path: String,
    lang: String,
    /// Its file; where the pages of that language are without one.
    to: Option<String>,
}

async fn translate_page(
    State(panel): State<Arc<Panel>>,
    translate: Result<Json<Translate>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = translate?;
    let (path, files) = with_pages(panel, move |_, pages| {
        let (changes, path) = pages.translate(&it.path, &it.lang, it.to.as_deref())?;
        Ok((path, changes.make()?))
    })
    .await?;
    Ok(Json(serde_json::json!({ "path": path, "files": files })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Paths {
    paths: Vec<String>,
}

async fn links(
    State(panel): State<Arc<Panel>>,
    paths: Result<Json<Paths>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Paths { paths }) = paths?;
    let links = with_pages(panel, move |_, pages| pages.linked(&paths)).await?;
    Ok(Json(serde_json::json!({ "links": links })).into_response())
}

async fn list_data(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let files = blocking(move || data::list(&panel.root)).await?;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

async fn open_data(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let opened = blocking(move || data::open(&panel, &path)).await??;
    Ok(Json(opened).into_response())
}

async fn write_data(
    State(panel): State<Arc<Panel>>,
    new: Result<Json<NewData>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(new) = new?;
    let written = blocking(move || data::write(&panel, &new)).await??;
    Ok(Json(written).into_response())
}

async fn list_menus(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let menus = blocking(move || menus::list(&panel)).await??;
    Ok(Json(menus).into_response())
}

async fn save_menu(
    State(panel): State<Arc<Panel>>,
    new: Result<Json<NewMenu>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(new) = new?;
    let files = blocking(move || menus::save(&panel, &new)).await??;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

async fn change_term(
    State(panel): State<Arc<Panel>>,
    new: Result<Json<NewTerm>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(new) = new?;
    let (change, files) = with_pages(panel, move |_, pages| {
        let (changes, change) = pages.change_term(&new)?;
        let files = if new.dry { None } else { Some(changes.make()?) };
        Ok((change, files))
    })
    .await?;
    Ok(Json(serde_json::json!({ "change": change, "files": files })).into_response())
}

async fn open_settings(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let found = blocking(move || settings::open(&panel)).await??;
    Ok(Json(found).into_response())
}

async fn write_settings(
    State(panel): State<Arc<Panel>>,
    new: Result<Json<NewSettings>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(new) = new?;
    let written = blocking(move || settings::write(&panel, &new)).await??;
    Ok(Json(written).into_response())
}

#[derive(Deserialize)]
struct ToLook {
    path: String,
    /// What the interface calls the draft; the next one takes its place.
    name: String,
    settings: NewSettings,
}

async fn look(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<ToLook>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    check_draft(&it.name)?;
    let path = SitePath::new(&it.path)?;
    let proof = blocking(move || {
        let text = it.settings.text(&panel)?;
        Ok::<_, DataError>(panel.desk.look(path.as_str(), text, &it.name))
    })
    .await??;
    proof.map_or_else(|| Err(no_page()), |proof| Ok(Json(proof).into_response()))
}

/// What `f` does to the site's themes or packages, off the server's threads.
/// Its errors are in its own words.
async fn install<T: Serialize + Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<Response, ApiError> {
    let done = blocking(f)
        .await?
        .map_err(|message| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "install", message))?;
    Ok(Json(done).into_response())
}

async fn list_themes(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    install(move || theme::list(&panel)).await
}

async fn add_theme(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<theme::Add>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    needs_programs(&panel)?;
    install(move || theme::add(&panel, &it)).await
}

async fn remove_theme(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<theme::Remove>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    install(move || theme::remove(&panel, &it)).await
}

async fn upgrade_theme(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<theme::Upgrade>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    needs_programs(&panel)?;
    install(move || theme::upgrade(&panel, &it)).await
}

async fn eject_file(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<theme::Eject>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    install(move || theme::eject(&panel, &it)).await
}

async fn list_packages(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    install(move || packages::list(&panel)).await
}

async fn latest_packages(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    install(move || packages::latest(&panel)).await
}

async fn change_packages(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<packages::Change>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    needs_programs(&panel)?;
    install(move || packages::change(&panel, &it)).await
}

async fn list_trash(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let deleted = blocking(move || panel.trash.list()).await?;
    Ok(Json(serde_json::json!({ "deleted": deleted })).into_response())
}

async fn delete_pages(
    State(panel): State<Arc<Panel>>,
    paths: Result<Json<Paths>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Paths { paths }) = paths?;
    let deleted = with_pages(panel, move |panel, pages| {
        let titled = pages.titled(&paths)?;
        Ok(panel.trash.put(&panel.files, &titled, panel::now())?)
    })
    .await?;
    Ok(Json(serde_json::json!({ "deleted": deleted })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ids {
    ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OnePath {
    path: String,
}

async fn delete_picture(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<OnePath>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(OnePath { path }) = it?;
    let deleted =
        blocking(move || panel.trash.put_picture(&panel.files, &path, panel::now())).await??;
    Ok(Json(serde_json::json!({ "deleted": deleted })).into_response())
}

async fn restore_pages(
    State(panel): State<Arc<Panel>>,
    ids: Result<Json<Ids>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Ids { ids }) = ids?;
    blocking(move || panel.trash.restore(&panel.files, &ids)).await??;
    Ok(Json(serde_json::json!({})).into_response())
}

async fn empty_trash(
    State(panel): State<Arc<Panel>>,
    ids: Result<Json<Ids>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Ids { ids }) = ids?;
    blocking(move || {
        for path in panel.trash.empty(&panel.files, &ids) {
            panel.files.history.forget(&path);
            panel.notes.forget(&path);
        }
    })
    .await?;
    Ok(Json(serde_json::json!({})).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToProof {
    path: String,
    text: String,
    pdf: bool,
    /// What the editor calls the draft; the next one takes its place.
    name: String,
}

/// The page with a text that is not saved.
async fn proof(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<ToProof>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    check_draft(&it.name)?;
    let kind = if it.pdf {
        PreviewKind::Pdf
    } else {
        PreviewKind::Page
    };
    let proof = blocking(move || panel.desk.proof(&it.path, it.text, kind, &it.name)).await?;
    proof.map_or_else(|| Err(no_page()), |proof| Ok(Json(proof).into_response()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToWrite {
    text: String,
    /// Without it, only the blocks of the text are asked for.
    edit: Option<writing::Edit>,
}

/// What something done on the page changes in its text. Nothing is saved.
async fn write(it: Result<Json<ToWrite>, JsonRejection>) -> Result<Response, ApiError> {
    let Json(it) = it?;
    let written = blocking(move || desk::write(&it.text, it.edit.as_ref())).await?;
    Ok(Json(written).into_response())
}

fn check_draft(name: &str) -> Result<(), ApiError> {
    let letters = |c: char| c.is_ascii_alphanumeric();
    if name.is_empty() || name.len() > 32 || !name.chars().all(letters) {
        let message = "the name of a draft is up to 32 letters and digits";
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "name", message));
    }
    Ok(())
}

fn no_page() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "missing", "there is no such page")
}

/// What was wrong, in one message.
fn unreadable(errors: Vec<Diagnostic>) -> ApiError {
    let messages: Vec<String> = errors.into_iter().map(|error| error.message).collect();
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "unreadable",
        messages.join("; "),
    )
}

/// The fields the page can have.
async fn form(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let form = blocking(move || panel.desk.form(&path))
        .await?
        .map_err(unreadable)?
        .ok_or_else(no_page)?;
    Ok(Json(serde_json::json!({ "fields": form })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewValue {
    text: String,
    name: String,
    value: serde_json::Value,
}

/// A text with another value in its frontmatter.
async fn field(it: Result<Json<NewValue>, JsonRejection>) -> Result<Response, ApiError> {
    let Json(it) = it?;
    let text = blocking(move || desk::with_field(&it.text, &it.name, &it.value))
        .await?
        .ok_or_else(|| {
            let message = "the frontmatter is not written in the page";
            ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "frontmatter", message)
        })?;
    Ok(Json(serde_json::json!({ "text": text })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snippet {
    markup: String,
}

async fn snippet(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<Snippet>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(it) = it?;
    let html = blocking(move || panel.desk.snippet(&it.markup))
        .await?
        .map_err(unreadable)?;
    Ok(Json(serde_json::json!({ "html": html })).into_response())
}

/// The page's saves, the oldest first.
async fn saves(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let path = SitePath::new(&path)?;
    let saves = blocking(move || panel.files.bars(&path)).await??;
    Ok(Json(serde_json::json!({ "saves": saves })).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewNotes {
    notes: Vec<Note>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Saved {
    path: String,
    at: u64,
}

/// The page as one of them left it.
async fn saved_text(
    State(panel): State<Arc<Panel>>,
    saved: Result<Json<Saved>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(Saved { path, at }) = saved?;
    let text = blocking(move || {
        let text = panel.files.history.text(&path, at);
        text.ok_or(FileError::Missing(path))
    })
    .await??;
    Ok(Json(serde_json::json!({ "text": text })).into_response())
}

async fn notes(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    let notes = blocking(move || panel.notes.read(&path)).await?;
    Ok(Json(serde_json::json!({ "notes": notes })).into_response())
}

/// All notes of a page, in place of those before.
async fn save_notes(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
    notes: Result<Json<NewNotes>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(NewNotes { notes }) = notes?;
    let path = SitePath::new(&path)?;
    blocking(move || {
        // Only of a page that is there.
        panel.files.read_text(&path)?;
        panel.notes.save(path.as_str(), notes)
    })
    .await??;
    Ok(Json(serde_json::json!({})).into_response())
}

/// The sources that a page with this text can cite.
async fn list_sources(
    State(panel): State<Arc<Panel>>,
    page: Result<Json<ToList>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(page) = page?;
    let files = blocking(move || sources::list(&panel.files, &page)).await??;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

async fn save_source(
    State(panel): State<Arc<Panel>>,
    new: Result<Json<NewSource>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(new) = new?;
    let key = blocking(move || {
        let key = sources::save(&panel.files, &new)?;
        // The next draft reads it already.
        panel.desk.changed();
        Ok::<_, DataError>(key)
    })
    .await??;
    Ok(Json(serde_json::json!({ "key": key })).into_response())
}

async fn pictures(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let pictures = blocking(move || media::paths(&panel.root)).await?;
    Ok(Json(serde_json::json!({ "pictures": pictures })).into_response())
}

async fn check(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    make(panel, false).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

/// Builds the site as it is published, and writes it if it `writes`.
async fn make(panel: Arc<Panel>, writes: bool) -> Result<(), ApiError> {
    let (done, ended) = tokio::sync::oneshot::channel();
    let making = panel.clone();
    panel.build_thread.run(move || {
        let windows = making.check(writes);
        let _ = done.send(());
        windows
    });
    ended.await.map_err(|_| {
        let message = "the site could not be built";
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "failed", message)
    })
}

async fn build(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let before = panel.seen().written.map(|it| it.at());
    make(panel.clone(), true).await?;
    let written = panel.seen().written;
    // None if it has errors: nothing was written.
    let written = written.filter(|it| Some(it.at()) != before);
    Ok(Json(written).into_response())
}

async fn report(State(panel): State<Arc<Panel>>) -> Response {
    Json(panel.seen().written).into_response()
}

/// Serves the output folder as the published site is served, on this
/// computer. The one before ends: the redirects may be others.
async fn preview(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    if panel.files.on_server.is_some() {
        // It has no public address, and no gate.
        return Err(locked("the built site is not shown on a server"));
    }
    let failed =
        |message: String| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "preview", message);
    let app = typeset_server::preview_app(&panel.root.join(DEFAULT_OUT_DIR)).map_err(failed)?;
    let mut shown = panel.shown.lock().await;
    let mut port = 0;
    if let Some(before) = shown.take() {
        before.task.abort();
        let _ = before.task.await;
        // An open tab goes on at the same address.
        port = before
            .url
            .rsplit(':')
            .next()
            .and_then(|it| it.trim_end_matches('/').parse().ok())
            .unwrap_or(0);
    }
    let here = std::net::Ipv4Addr::LOCALHOST;
    let mut listener = tokio::net::TcpListener::bind((here, port)).await;
    // A program that starts just now (git) holds on to the port for a moment.
    for _ in 0..50 {
        if listener.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        listener = tokio::net::TcpListener::bind((here, port)).await;
    }
    let listener = match listener {
        Ok(listener) => Ok(listener),
        Err(_) => tokio::net::TcpListener::bind((here, 0)).await,
    };
    let listener = listener.map_err(|err| failed(err.to_string()))?;
    let address = listener
        .local_addr()
        .map_err(|err| failed(err.to_string()))?;
    let url = format!("http://{address}/");
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    *shown = Some(panel::Shown {
        url: url.clone(),
        task,
    });
    Ok(Json(serde_json::json!({ "url": url })).into_response())
}

async fn examine(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    let found = blocking(move || {
        let mut options = panel.published.clone();
        options.offline = true;
        typeset_site::doctor::examine(&panel.root, &options, std::path::Path::new(DEFAULT_OUT_DIR))
    })
    .await?;
    Ok(Json(found).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    text: String,
}

async fn find_words(
    State(panel): State<Arc<Panel>>,
    asked: Result<Json<Asked>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(asked) = asked?;
    let found = blocking(move || find::find(&panel.root, &asked.text)).await?;
    Ok(Json(found).into_response())
}

/// What `f` says of the repository, off the server's threads.
async fn with_git<T: Serialize + Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<Response, ApiError> {
    let done = blocking(f)
        .await?
        .map_err(|message| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "git", message))?;
    Ok(Json(done).into_response())
}

async fn publication(State(panel): State<Arc<Panel>>) -> Response {
    Json(panel.press.now()).into_response()
}

async fn start_publishing(
    State(panel): State<Arc<Panel>>,
    order: Result<Json<publish::Order>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(order) = order?;
    with_git(move || publish::start(&panel, order)).await
}

async fn pull(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    with_git(move || {
        git::pull(&panel.root)?;
        if let Some(server) = &panel.files.on_server {
            server.log.note(What::Pulled, "");
        }
        Ok(())
    })
    .await
}

/// A file, and a commit it is compared to or taken from.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OfFile {
    path: String,
    /// Where it was then.
    from: Option<String>,
    /// None: as it is published.
    of: Option<String>,
}

impl OfFile {
    fn checked(it: Result<Json<Self>, JsonRejection>) -> Result<Self, ApiError> {
        let Json(it) = it?;
        for path in [Some(&it.path), it.from.as_ref()].into_iter().flatten() {
            is_inside(path)?;
        }
        if it.of.as_ref().is_some_and(|id| !git::is_id(id)) {
            return Err(no_commit());
        }
        Ok(it)
    }
}

/// Git tells of files the panel does not open; all are in the site.
fn is_inside(path: &str) -> Result<(), ApiError> {
    let mut parts = std::path::Path::new(path).components();
    if !path.is_empty() && parts.all(|part| matches!(part, std::path::Component::Normal(_))) {
        return Ok(());
    }
    let message = "the path is not inside the site";
    Err(ApiError::new(StatusCode::BAD_REQUEST, "path", message))
}

fn no_commit() -> ApiError {
    ApiError::new(StatusCode::BAD_REQUEST, "git", "no such commit")
}

async fn difference(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<OfFile>, JsonRejection>,
) -> Result<Response, ApiError> {
    let it = OfFile::checked(it)?;
    with_git(move || git::difference(&panel.root, &it.path, it.from.as_deref(), it.of.as_deref()))
        .await
}

async fn history(
    State(panel): State<Arc<Panel>>,
    Path(path): Path<String>,
) -> Result<Response, ApiError> {
    is_inside(&path)?;
    with_git(move || git::history(&panel.root, &path)).await
}

async fn release(
    State(panel): State<Arc<Panel>>,
    Path(id): Path<String>,
) -> Result<Response, ApiError> {
    if !git::is_id(&id) {
        return Err(no_commit());
    }
    with_git(move || git::files_of(&panel.root, &id)).await
}

async fn version(
    State(panel): State<Arc<Panel>>,
    it: Result<Json<OfFile>, JsonRejection>,
) -> Result<Response, ApiError> {
    let it = OfFile::checked(it)?;
    let path = SitePath::new(&it.path)?;
    let files = blocking(move || {
        let from = it.from.as_deref().unwrap_or(&it.path);
        let text = git::text_of(&panel.root, from, it.of.as_deref())
            .map_err(|message| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "git", message))?;
        let mut changes = Changes::new(&panel.files);
        changes.set(&path, Some(text))?;
        Ok::<_, ApiError>(changes.make()?)
    })
    .await??;
    Ok(Json(serde_json::json!({ "files": files })).into_response())
}

async fn open_server(State(panel): State<Arc<Panel>>) -> Result<Response, ApiError> {
    with_git(move || publish::server(&panel.root)).await
}

async fn keep_server(
    State(panel): State<Arc<Panel>>,
    server: Result<Json<Option<publish::Server>>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(server) = server?;
    needs_programs(&panel)?;
    with_git(move || publish::keep_server(&panel.root, server)).await
}

async fn prefer(
    State(panel): State<Arc<Panel>>,
    preferences: Result<Json<Preferences>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(preferences) = preferences?;
    blocking(move || panel.preferences.set(preferences))
        .await?
        .map_err(|err| {
            let message = format!("cannot keep the preferences: {err}");
            ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "io", message)
        })?;
    Ok(Json(serde_json::json!({})).into_response())
}

/// The login, and the hash of the session that asks.
fn session_of(panel: &Panel, headers: &HeaderMap) -> Result<(Arc<login::Login>, String), ApiError> {
    let login = panel.access.login().cloned();
    login
        .zip(panel.access.session_hash(headers))
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "unknown", "no such request"))
}

async fn sessions(
    State(panel): State<Arc<Panel>>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let (login, here) = session_of(&panel, &headers)?;
    let found = blocking(move || {
        let server = panel.files.on_server.as_ref();
        serde_json::json!({
            "sessions": login.list(&here, login::now()),
            "log": server.map(|server| server.log.last()),
        })
    })
    .await?;
    Ok(Json(found).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WhichSession {
    id: Option<String>,
}

async fn end_sessions(
    State(panel): State<Arc<Panel>>,
    headers: HeaderMap,
    which: Result<Json<WhichSession>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(WhichSession { id }) = which?;
    let (login, _) = session_of(&panel, &headers)?;
    end(&panel, &login, id.as_deref(), What::Ended, &headers)
}

async fn leave(State(panel): State<Arc<Panel>>, headers: HeaderMap) -> Result<Response, ApiError> {
    let (login, here) = session_of(&panel, &headers)?;
    end(&panel, &login, Some(&here), What::Left, &headers)
}

fn end(
    panel: &Panel,
    login: &login::Login,
    id: Option<&str>,
    what: What,
    headers: &HeaderMap,
) -> Result<Response, ApiError> {
    login
        .end(id)
        .map_err(|message| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "io", message))?;
    if let Some(server) = &panel.files.on_server {
        let browser = headers.get(header::USER_AGENT);
        let browser = browser.and_then(|it| it.to_str().ok()).unwrap_or_default();
        server.log.note(what, &login::browser_name(browser));
    }
    Ok(Json(serde_json::json!({})).into_response())
}

/// Refuses what could run a program on a server.
fn needs_programs(panel: &Panel) -> Result<(), ApiError> {
    if panel.runs_programs() {
        return Ok(());
    }
    Err(locked("this is not done from a panel on a server"))
}

fn locked(message: &str) -> ApiError {
    ApiError::new(StatusCode::FORBIDDEN, "locked", message)
}

/// Runs `f`, which waits for the disk, off the server's threads.
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f).await.map_err(|err| {
        let message = format!("the panel failed: {err}");
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "failed", message)
    })
}

/// An error answer.
#[derive(Debug)]
pub(crate) struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
    /// More fields of the answer's `error`.
    more: serde_json::Map<String, serde_json::Value>,
}

impl ApiError {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            more: serde_json::Map::new(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut error = self.more;
        error.insert("code".into(), self.code.into());
        error.insert("message".into(), self.message.into());
        (self.status, Json(serde_json::json!({ "error": error }))).into_response()
    }
}

impl From<FileError> for ApiError {
    fn from(err: FileError) -> Self {
        let (status, code) = match &err {
            FileError::Closed(_) => (StatusCode::FORBIDDEN, "closed"),
            FileError::Locked(_) => (StatusCode::FORBIDDEN, "locked"),
            FileError::Missing(_) => (StatusCode::NOT_FOUND, "missing"),
            FileError::NotText(_) => (StatusCode::UNSUPPORTED_MEDIA_TYPE, "not_text"),
            FileError::NotPicture(_) => (StatusCode::UNSUPPORTED_MEDIA_TYPE, "not_picture"),
            FileError::Exists(_) => (StatusCode::CONFLICT, "exists"),
            FileError::TooLarge(_) => (StatusCode::PAYLOAD_TOO_LARGE, "too_large"),
            FileError::Conflict { .. } => (StatusCode::CONFLICT, "conflict"),
            FileError::Io { .. } => (StatusCode::INTERNAL_SERVER_ERROR, "io"),
        };
        let mut error = Self::new(status, code, err.to_string());
        if let FileError::Conflict { current } = err {
            let current = serde_json::to_value(current).unwrap_or_default();
            error.more.insert("current".into(), current);
        }
        error
    }
}

impl From<EditError> for ApiError {
    fn from(err: EditError) -> Self {
        match err {
            EditError::File(err) => err.into(),
            EditError::NotThere(_) => Self::new(StatusCode::CONFLICT, "not_there", err.to_string()),
        }
    }
}

impl From<DataError> for ApiError {
    fn from(err: DataError) -> Self {
        match err {
            DataError::File(err) => err.into(),
            DataError::Unwritable(message) => {
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, "unwritable", message)
            }
        }
    }
}

impl From<PageError> for ApiError {
    fn from(err: PageError) -> Self {
        match err {
            PageError::File(err) => err.into(),
            PageError::Refused { code, message } => {
                Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
            }
        }
    }
}

impl From<Refusal> for ApiError {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::OtherHost => Self::new(
                StatusCode::MISDIRECTED_REQUEST,
                "other_host",
                "this is not the panel's address",
            ),
            Refusal::NoSession => Self::new(
                StatusCode::UNAUTHORIZED,
                "no_session",
                "open the link that `typeset admin` shows",
            ),
            Refusal::Forged => Self::new(
                StatusCode::FORBIDDEN,
                "forged",
                "the request does not come from the panel",
            ),
        }
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        let code = if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
            "too_large"
        } else {
            "invalid"
        };
        Self::new(rejection.status(), code, rejection.body_text())
    }
}
