//! Who may use the panel: on the owner's computer, who has the link; on a
//! server, who knows the password (`login.rs`).
//!
//! The panel changes the site's files, and `[hooks]` in `site.toml` run
//! programs: whoever can use it can do what its owner can. So:
//!
//! - A session starts with the link `typeset admin` shows. Its key is
//!   random, and new each time the panel starts. The session's id is in a
//!   cookie that scripts cannot read (`HttpOnly`) and that other sites'
//!   requests do not carry (`SameSite=Strict`).
//! - Every request must name the panel's own address (`Host`), or a website
//!   whose name points here (DNS rebinding) could read the panel.
//! - The site is served at another port, so its own scripts, and those of
//!   the npm packages in it, are not the panel's. Cookies do not tell ports
//!   apart, so the browser's word for where a request comes from
//!   (`Sec-Fetch-Site`) is checked.
//! - A request that changes something must also come from the panel's origin
//!   (`Origin`) and carry the session's token, which only the panel's own
//!   page can read.
//! - On a server the same holds for the panel's public address, which is
//!   HTTPS. The cookies are bound to it (`__Host-`), and are sent when a link
//!   elsewhere leads to the panel (`SameSite=Lax`): looking changes nothing.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::{HeaderMap, HeaderName, Method, header};
use url::{Position, Url};

use crate::login::{self, Entered, Login};

/// Carries the session's token in requests that change something.
pub(crate) const TOKEN_HEADER: HeaderName = HeaderName::from_static("x-typeset-token");

const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

/// Why a request is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// `Host` is not the panel's address.
    OtherHost,
    /// No session: the link was not used, or the panel was started again.
    NoSession,
    /// Sent by another site, or without the session's token.
    Forged,
}

/// The panel's address and its sessions.
pub(crate) struct Access {
    /// `http://127.0.0.1:1112`.
    origin: String,
    /// `127.0.0.1:1112`.
    host: String,
    /// The cookie's name.
    cookie: String,
    by: By,
}

/// How a session starts.
enum By {
    Link(Link),
    Password(Arc<Login>),
}

struct Link {
    /// The hash of its key.
    key: blake3::Hash,
    /// That of a key that works once.
    once: Mutex<Option<blake3::Hash>>,
    /// The hashes of the session ids.
    sessions: Mutex<HashSet<blake3::Hash>>,
}

/// The cookie of a browser that was let in once.
const DEVICE: &str = "__Host-typeset-device";

impl Access {
    /// Access to the panel at `url`, and the link's key.
    pub(crate) fn new(url: &Url) -> (Self, String) {
        let key = random_hex::<32>();
        let access = Self {
            origin: url.origin().ascii_serialization(),
            host: url[Position::BeforeHost..Position::AfterPort].to_owned(),
            // With the port: panels of two sites share cookies.
            cookie: format!("typeset_admin_{}", url.port_or_known_default().unwrap_or(0)),
            by: By::Link(Link {
                key: blake3::hash(key.as_bytes()),
                once: Mutex::default(),
                sessions: Mutex::default(),
            }),
        };
        (access, key)
    }

    /// Access to the panel on a server, at its public address.
    pub(crate) fn by_password(url: &Url, login: Arc<Login>) -> Self {
        Self {
            origin: url.origin().ascii_serialization(),
            host: url[Position::BeforeHost..Position::AfterPort].to_owned(),
            cookie: "__Host-typeset".to_owned(),
            by: By::Password(login),
        }
    }

    /// The login, on a server.
    pub(crate) fn login(&self) -> Option<&Arc<Login>> {
        match &self.by {
            By::Link(_) => None,
            By::Password(login) => Some(login),
        }
    }

    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }

    /// A key that works once, for starting the browser: others who use the
    /// computer can see what a program was started with.
    pub(crate) fn once(&self) -> String {
        let key = random_hex::<32>();
        if let By::Link(link) = &self.by {
            let hash = blake3::hash(key.as_bytes());
            *link.once.lock().unwrap_or_else(PoisonError::into_inner) = Some(hash);
        }
        key
    }

    /// Starts a session for a key: the `Set-Cookie` header.
    pub(crate) fn start(&self, key: &str) -> Option<String> {
        let By::Link(link) = &self.by else {
            return None;
        };
        // Hashes compare in constant time.
        let key = blake3::hash(key.as_bytes());
        let is_once = |once: &mut blake3::Hash| *once == key;
        let mut once = link.once.lock().unwrap_or_else(PoisonError::into_inner);
        if once.take_if(is_once).is_none() && key != link.key {
            return None;
        }
        drop(once);
        let id = random_hex::<32>();
        link.sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(blake3::hash(id.as_bytes()));
        Some(format!(
            "{}={id}; Path=/; HttpOnly; SameSite=Strict",
            self.cookie
        ))
    }

    /// The `Set-Cookie` headers of who was let in by the password.
    pub(crate) fn cookies(&self, entered: &Entered) -> [String; 2] {
        const YEAR: u64 = 365 * 24 * 60 * 60;
        let kept = |name: &str, value: &str| {
            format!("{name}={value}; Path=/; Max-Age={YEAR}; Secure; HttpOnly; SameSite=Lax")
        };
        [
            kept(&self.cookie, &entered.session),
            kept(DEVICE, &entered.device),
        ]
    }

    /// The id of the browser, if it was let in before.
    pub(crate) fn device<'a>(&self, headers: &'a HeaderMap) -> Option<&'a str> {
        cookies(headers, DEVICE).next()
    }

    /// Whether the request comes from a page of the panel, by the browser's
    /// word: for a form, which cannot send the token.
    pub(crate) fn is_from_here(&self, headers: &HeaderMap) -> bool {
        text(headers, &header::ORIGIN) == Some(self.origin.as_str())
    }

    /// Whether the request names the panel's address.
    pub(crate) fn check_host(&self, headers: &HeaderMap) -> Result<(), Refusal> {
        if text(headers, &header::HOST) == Some(self.host.as_str()) {
            Ok(())
        } else {
            Err(Refusal::OtherHost)
        }
    }

    /// The session of a request, as its token.
    pub(crate) fn session(&self, headers: &HeaderMap) -> Option<String> {
        let mut ids = cookies(headers, &self.cookie);
        let id = match &self.by {
            By::Link(link) => {
                let sessions = link.sessions.lock().unwrap_or_else(PoisonError::into_inner);
                ids.find(|id| sessions.contains(&blake3::hash(id.as_bytes())))
            }
            By::Password(login) => ids.find(|id| login.session(id, login::now()).is_some()),
        };
        id.map(token)
    }

    /// The hash of the session of a request, on a server.
    pub(crate) fn session_hash(&self, headers: &HeaderMap) -> Option<String> {
        let login = self.login()?;
        cookies(headers, &self.cookie).find_map(|id| login.session(id, login::now()))
    }

    /// Whether the request may use the API.
    pub(crate) fn check(&self, method: &Method, headers: &HeaderMap) -> Result<(), Refusal> {
        self.check_host(headers)?;
        // Browsers always send it; other programs have no cookies to abuse.
        if text(headers, &SEC_FETCH_SITE).is_some_and(|site| site != "same-origin") {
            return Err(Refusal::Forged);
        }
        let token = self.session(headers).ok_or(Refusal::NoSession)?;
        if method.is_safe() {
            return Ok(());
        }
        let same_origin = text(headers, &header::ORIGIN) == Some(self.origin.as_str());
        let sent = text(headers, &TOKEN_HEADER).unwrap_or_default();
        if same_origin && blake3::hash(sent.as_bytes()) == blake3::hash(token.as_bytes()) {
            Ok(())
        } else {
            Err(Refusal::Forged)
        }
    }
}

/// The token of the session `id`: known only to who knows the id, and of no
/// use for finding it.
fn token(id: &str) -> String {
    let token = blake3::derive_key("typeset admin 2026-12-12 request token", id.as_bytes());
    blake3::Hash::from_bytes(token).to_hex().to_string()
}

/// The values of the cookies called `name`.
pub(crate) fn cookies<'a>(
    headers: &'a HeaderMap,
    name: &'a str,
) -> impl Iterator<Item = &'a str> + 'a {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .filter(move |(it, _)| *it == name)
        .map(|(_, value)| value)
}

pub(crate) fn text<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

/// `N` random bytes from the system, in hexadecimal.
pub(crate) fn random_hex<const N: usize>() -> String {
    random::<N>()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `N` random bytes from the system.
pub(crate) fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let mut filled = 0;
    while filled < N {
        filled +=
            rustix::rand::getrandom(&mut bytes[filled..], rustix::rand::GetRandomFlags::empty())
                .unwrap_or(0);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "http://127.0.0.1:1112/";

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            let name = HeaderName::from_bytes(name.as_bytes()).unwrap();
            headers.append(name, value.parse().unwrap());
        }
        headers
    }

    /// The panel and the cookie of a session in it.
    fn opened() -> (Access, String) {
        let (access, key) = Access::new(&Url::parse(URL).unwrap());
        let set = access.start(&key).unwrap();
        let cookie = set.split(';').next().unwrap().to_owned();
        (access, cookie)
    }

    #[test]
    fn only_the_key_starts_a_session() {
        let (access, key) = Access::new(&Url::parse(URL).unwrap());
        assert_eq!(key.len(), 64);
        assert_eq!(access.start(""), None);
        assert_eq!(access.start(&key[1..]), None);
        let set = access.start(&key).unwrap();
        assert!(set.starts_with("typeset_admin_1112="), "{set}");
        assert!(
            set.ends_with("; Path=/; HttpOnly; SameSite=Strict"),
            "{set}"
        );
        // The link works again, for a session of its own.
        assert_ne!(access.start(&key), Some(set));
    }

    #[test]
    fn the_browsers_key_works_once() {
        let (access, key) = Access::new(&Url::parse(URL).unwrap());
        let once = access.once();
        assert_eq!(access.start("other"), None);
        assert!(access.start(&once).is_some());
        assert_eq!(access.start(&once), None);
        assert!(access.start(&key).is_some());
    }

    #[test]
    fn reading_needs_the_address_and_a_session() {
        let (access, cookie) = opened();
        let check = |pairs: &[(&str, &str)]| access.check(&Method::GET, &headers(pairs));
        let host = ("host", "127.0.0.1:1112");
        assert_eq!(check(&[host, ("cookie", &cookie)]), Ok(()));
        let others = format!("typeset_admin_1112=x; a=b; {cookie}");
        assert_eq!(check(&[host, ("cookie", &others)]), Ok(()));
        assert_eq!(check(&[host]), Err(Refusal::NoSession));
        let wrong = "typeset_admin_1112=0123";
        assert_eq!(check(&[host, ("cookie", wrong)]), Err(Refusal::NoSession));
        // Another name for this address, or none.
        let rebound = ("host", "evil.example:1112");
        assert_eq!(
            check(&[rebound, ("cookie", &cookie)]),
            Err(Refusal::OtherHost)
        );
        assert_eq!(check(&[("cookie", &cookie)]), Err(Refusal::OtherHost));
        // The site, on another port of the same address.
        let site = ("sec-fetch-site", "same-site");
        assert_eq!(
            check(&[host, site, ("cookie", &cookie)]),
            Err(Refusal::Forged)
        );
        let own = ("sec-fetch-site", "same-origin");
        assert_eq!(check(&[host, own, ("cookie", &cookie)]), Ok(()));
    }

    #[test]
    fn changing_needs_the_origin_and_the_token() {
        let (access, cookie) = opened();
        let host = ("host", "127.0.0.1:1112");
        let origin = ("origin", "http://127.0.0.1:1112");
        let token = access.session(&headers(&[("cookie", &cookie)])).unwrap();
        let token = ("x-typeset-token", token.as_str());
        let cookie = ("cookie", cookie.as_str());
        let check = |pairs: &[(&str, &str)]| access.check(&Method::PUT, &headers(pairs));
        assert_eq!(check(&[host, cookie, origin, token]), Ok(()));
        assert_eq!(check(&[host, cookie, origin]), Err(Refusal::Forged));
        assert_eq!(check(&[host, cookie, token]), Err(Refusal::Forged));
        let site = ("origin", "http://127.0.0.1:1111");
        assert_eq!(check(&[host, cookie, site, token]), Err(Refusal::Forged));
        assert_eq!(check(&[host, origin, token]), Err(Refusal::NoSession));
        // A token of another session.
        let (_, other) = opened();
        let other = access.session(&headers(&[("cookie", &other)]));
        assert_eq!(other, None);
    }
}
