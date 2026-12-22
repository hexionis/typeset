//! Who may use the panel on a server: its one owner, by a password and a
//! one-time code, from any browser.
//!
//! - What is secret is not in the site's folder, where a page could read it
//!   (`#read`), but in the user's state folder: `login.toml` (the password's
//!   Argon2id hash, the key of the codes) and `sessions.json` (hashes of the
//!   ids of sessions and devices). Only the user can read them.
//! - The password and the code are asked together, and nobody is told which
//!   one was wrong. A code works once.
//! - Wrong tries cost time, twice as much each. Behind a proxy an address
//!   says nothing about who asks, so all strangers wait together; a browser
//!   that was let in before waits on its own, or strangers could keep the
//!   owner out.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use serde::{Deserialize, Serialize};

use crate::access::random_hex;

/// The shortest and longest password, in characters and in bytes.
const PASSWORD: (usize, usize) = (12, 1024);

/// How long a one-time code is shown, in seconds, and its digits.
const STEP: u64 = 30;
const DIGITS: usize = 6;

const DAY: u64 = 24 * 60 * 60;
/// A session ends when it was not used for so long, and at the latest so long
/// after it began.
const IDLE: u64 = 3 * DAY;
const LONGEST: u64 = 14 * DAY;
/// How old the time of the last use may be on disk.
const FORGOTTEN: u64 = 5 * 60;

/// Wrong tries that cost nothing, and the longest wait after more.
const FREE: u32 = 3;
const LONGEST_WAIT: u64 = 15 * 60;

/// How many browsers are remembered, and how long a ticket to the preview
/// works.
const DEVICES: usize = 20;
const TICKET: u64 = 30;

/// Where the panel of the site at `root` keeps its login.
pub fn state_folder(root: &Path) -> Result<PathBuf, String> {
    let root =
        fs::canonicalize(root).map_err(|err| format!("cannot open `{}`: {err}", root.display()))?;
    let state = dirs::state_dir().ok_or("cannot tell where your home folder is")?;
    let site = blake3::hash(root.as_os_str().as_encoded_bytes()).to_hex();
    Ok(state.join("typeset/admin").join(&site[..16]))
}

/// `login.toml`.
#[derive(Clone, Serialize, Deserialize)]
struct Kept {
    /// Another one for each password: sessions belong to it.
    id: String,
    password: String,
    /// The key of the codes, in base 32.
    code: String,
}

/// A login that is being made, by `typeset admin password`.
pub struct NewLogin(Kept);

impl NewLogin {
    /// With a new key for the codes.
    pub fn new(password: &str) -> Result<Self, String> {
        if password.chars().count() < PASSWORD.0 || password.len() > PASSWORD.1 {
            return Err(format!(
                "the password must have at least {} characters",
                PASSWORD.0
            ));
        }
        let hash = Argon2::default()
            .hash_password(password.as_bytes())
            .map_err(|err| format!("cannot hash the password: {err}"))?;
        Ok(Self(Kept {
            id: random_hex::<16>(),
            password: hash.to_string(),
            code: base32(&crate::access::random::<20>()),
        }))
    }

    /// The key of the codes, for typing it into the app that shows them.
    pub fn key(&self) -> &str {
        &self.0.code
    }

    /// The same as a QR code for a terminal; `name` is what the app calls it.
    pub fn qr(&self, name: &str) -> Result<String, String> {
        let name: String = url::form_urlencoded::byte_serialize(name.as_bytes()).collect();
        let name = name.replace('+', "%20");
        let link = format!(
            "otpauth://totp/Typeset:{name}?secret={}&issuer=Typeset",
            self.0.code
        );
        let code = qrcode::QrCode::new(link).map_err(|err| err.to_string())?;
        Ok(code.render::<qrcode::render::unicode::Dense1x2>().build())
    }

    /// The code that the app with `key` shows `steps` times 30 seconds from
    /// now: for tests.
    #[doc(hidden)]
    pub fn code_after(key: &str, steps: u64) -> String {
        let key = from_base32(key).unwrap_or_default();
        code_at(&key, now() / STEP + steps)
    }

    /// Whether the app shows this code now: it has the key.
    pub fn accepts(&self, code: &str) -> bool {
        step_of(&self.0.code, code, now()).is_some()
    }

    /// Puts it in the place of the one before; all sessions end.
    pub fn keep(&self, folder: &Path) -> Result<(), String> {
        let text = toml::to_string(&self.0).map_err(|err| err.to_string())?;
        write_secret(folder, "login.toml", text.as_bytes())
            .map_err(|err| format!("cannot write in `{}`: {err}", folder.display()))
    }
}

/// Seconds since 1970.
pub(crate) fn now() -> u64 {
    crate::panel::now() / 1000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Session {
    /// The hash of its id.
    hash: String,
    browser: String,
    began: u64,
    used: u64,
}

/// `sessions.json`.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Sessions {
    /// The login they belong to.
    login: String,
    /// The step of the last code that was used.
    step: u64,
    sessions: Vec<Session>,
    /// The hashes of the ids of the browsers that were let in, the last first.
    devices: Vec<String>,
}

#[derive(Debug, Default)]
struct Tries {
    wrong: u32,
    /// Until then, nothing is tried.
    until: u64,
}

#[derive(Default)]
struct State {
    kept: Sessions,
    /// By known browser; all others together are `None`.
    tries: HashMap<Option<String>, Tries>,
    /// Tickets to the preview: hash, session, and until when.
    tickets: Vec<(String, String, u64)>,
    /// The preview's cookies, by hash, and the panel's session of each.
    previews: HashMap<String, String>,
}

pub(crate) struct Login {
    folder: PathBuf,
    state: Mutex<State>,
    /// Held while a password is tried: one takes 19 MB.
    trying: Mutex<()>,
}

/// What somebody typed, and from where.
pub(crate) struct Attempt<'a> {
    pub(crate) password: &'a str,
    pub(crate) code: &'a str,
    /// The id of a browser that was let in before.
    pub(crate) device: Option<&'a str>,
    /// What the browser calls itself.
    pub(crate) browser: &'a str,
}

/// The ids for the cookies of a browser that was let in.
#[derive(Debug)]
pub(crate) struct Entered {
    pub(crate) session: String,
    pub(crate) device: String,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Denied {
    /// The password, the code or both.
    Wrong,
    /// Nothing was tried; wait so many seconds.
    Wait(u64),
    /// `typeset admin password` was not run yet.
    NoPassword,
    Failed(String),
}

/// A session as the panel lists it.
#[derive(Debug, Serialize)]
pub(crate) struct Listed {
    /// Enough of its hash to name it; of no use for entering.
    pub(crate) id: String,
    browser: String,
    began: u64,
    used: u64,
    /// The one that asks.
    here: bool,
}

impl Login {
    pub(crate) fn open(folder: PathBuf) -> Self {
        let kept = fs::read(folder.join("sessions.json"))
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default();
        Self {
            folder,
            state: Mutex::new(State {
                kept,
                ..State::default()
            }),
            trying: Mutex::new(()),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The login as it is now: the command can change it any time.
    fn login(&self) -> Option<Kept> {
        let text = fs::read_to_string(self.folder.join("login.toml")).ok()?;
        toml::from_str(&text).ok()
    }

    pub(crate) fn has_password(&self) -> bool {
        self.login().is_some()
    }

    fn save(&self, kept: &Sessions) -> Result<(), String> {
        let json = serde_json::to_vec(kept).map_err(|err| err.to_string())?;
        write_secret(&self.folder, "sessions.json", &json).map_err(|err| err.to_string())
    }

    /// Lets the owner in.
    pub(crate) fn enter(&self, it: &Attempt<'_>, now: u64) -> Result<Entered, Denied> {
        let Some(login) = self.login() else {
            return Err(Denied::NoPassword);
        };
        let who = it.device.map(hash_of);
        let who = who.filter(|it| self.state().kept.devices.contains(it));
        let may_try = || match self.state().tries.get(&who) {
            Some(tries) if tries.until > now => Err(Denied::Wait(tries.until - now)),
            _ => Ok(()),
        };
        may_try()?;
        let _one = match self.trying.try_lock() {
            Ok(one) => one,
            Err(TryLockError::Poisoned(one)) => one.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(Denied::Wait(1)),
        };
        // The one before may have been wrong.
        may_try()?;

        // Both are looked at, whatever the first says: the time it takes
        // tells nothing.
        let is_password = it.password.len() <= PASSWORD.1
            && PasswordHash::new(&login.password).is_ok_and(|hash| {
                let tried = Argon2::default().verify_password(it.password.as_bytes(), &hash);
                tried.is_ok()
            });
        let step = step_of(&login.code, it.code, now);

        let mut state = self.state();
        if state.kept.login != login.id {
            state.kept = Sessions {
                login: login.id,
                ..Sessions::default()
            };
        }
        let step = step.filter(|step| *step > state.kept.step);
        let (true, Some(step)) = (is_password, step) else {
            let tries = state.tries.entry(who).or_default();
            tries.wrong += 1;
            let more = tries.wrong.saturating_sub(FREE);
            if more > 0 {
                let wait = 2_u64.saturating_pow(more - 1).min(LONGEST_WAIT);
                tries.until = now + wait;
            }
            return Err(Denied::Wrong);
        };
        state.tries.remove(&who);
        state.kept.step = step;

        let session = random_hex::<32>();
        let device = random_hex::<32>();
        state.kept.sessions.retain(|it| is_alive(it, now));
        state.kept.sessions.insert(
            0,
            Session {
                hash: hash_of(&session),
                browser: browser_name(it.browser),
                began: now,
                used: now,
            },
        );
        // The browser has one id at a time.
        state.kept.devices.retain(|it| Some(it) != who.as_ref());
        state.kept.devices.insert(0, hash_of(&device));
        state.kept.devices.truncate(DEVICES);
        self.save(&state.kept).map_err(Denied::Failed)?;
        Ok(Entered { session, device })
    }

    /// The hash of the session `id`, if it is one now. That counts as use.
    pub(crate) fn session(&self, id: &str, now: u64) -> Option<String> {
        self.used(&hash_of(id), now)
    }

    fn used(&self, hash: &str, now: u64) -> Option<String> {
        let login = self.login()?;
        let mut state = self.state();
        if state.kept.login != login.id {
            return None;
        }
        let mut sessions = state.kept.sessions.iter_mut();
        let session = sessions.find(|it| it.hash == hash && is_alive(it, now))?;
        if now.saturating_sub(session.used) >= FORGOTTEN {
            session.used = now;
            // It is only the time that is lost.
            let _ = self.save(&state.kept);
        }
        Some(hash.to_owned())
    }

    /// The sessions there are; `here` is the hash of the one that asks.
    pub(crate) fn list(&self, here: &str, now: u64) -> Vec<Listed> {
        let state = self.state();
        let alive = state.kept.sessions.iter().filter(|it| is_alive(it, now));
        alive
            .map(|it| Listed {
                id: it.hash[..16].to_owned(),
                browser: it.browser.clone(),
                began: it.began,
                used: it.used,
                here: it.hash == here,
            })
            .collect()
    }

    /// Ends the session whose hash begins with `id`, or all.
    pub(crate) fn end(&self, id: Option<&str>) -> Result<(), String> {
        let mut state = self.state();
        match id {
            Some(id) if id.len() >= 16 => {
                state.kept.sessions.retain(|it| !it.hash.starts_with(id));
            }
            Some(_) => {}
            None => state.kept.sessions.clear(),
        }
        self.save(&state.kept)
    }

    // ---- The preview, at an address (so with a cookie) of its own. ----

    /// A ticket to the preview for the session with this hash.
    pub(crate) fn ticket(&self, session: String, now: u64) -> String {
        let ticket = random_hex::<32>();
        let mut state = self.state();
        state.tickets.retain(|(_, _, until)| *until > now);
        state
            .tickets
            .push((hash_of(&ticket), session, now + TICKET));
        ticket
    }

    /// The id for the preview's cookie, for a ticket: once.
    pub(crate) fn redeem(&self, ticket: &str, now: u64) -> Option<String> {
        let ticket = hash_of(ticket);
        let mut state = self.state();
        let i = state.tickets.iter().position(|(it, ..)| *it == ticket)?;
        let (_, session, until) = state.tickets.swap_remove(i);
        if until <= now {
            return None;
        }
        let State { kept, previews, .. } = &mut *state;
        previews.retain(|_, of| kept.sessions.iter().any(|it| it.hash == *of));
        let id = random_hex::<32>();
        previews.insert(hash_of(&id), session);
        Some(id)
    }

    /// The hash of the session that `id`, a cookie of the preview, belongs
    /// to, if that goes on.
    pub(crate) fn of_preview(&self, id: &str, now: u64) -> Option<String> {
        let session = self.state().previews.get(&hash_of(id)).cloned();
        self.used(&session?, now)
    }

    /// Whether the session with this hash goes on. That is no use of it.
    pub(crate) fn is_open(&self, hash: &str, now: u64) -> bool {
        let Some(login) = self.login() else {
            return false;
        };
        let state = self.state();
        let mut sessions = state.kept.sessions.iter();
        state.kept.login == login.id && sessions.any(|it| it.hash == hash && is_alive(it, now))
    }
}

fn is_alive(session: &Session, now: u64) -> bool {
    now < session.used + IDLE && now < session.began + LONGEST
}

fn hash_of(id: &str) -> String {
    blake3::hash(id.as_bytes()).to_hex().to_string()
}

/// "Firefox, Linux" of what the browser sends: enough to know it again.
pub(crate) fn browser_name(sent: &str) -> String {
    let first = |names: &[(&str, &'static str)]| {
        let found = names.iter().find(|(part, _)| sent.contains(part));
        found.map(|(_, name)| *name)
    };
    let browser = first(&[
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("Firefox/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ]);
    let system = first(&[
        ("Android", "Android"),
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Windows", "Windows"),
        ("Mac OS", "macOS"),
        ("Linux", "Linux"),
    ]);
    let known: Vec<&str> = [browser, system].into_iter().flatten().collect();
    known.join(", ")
}

/// Writes a file only the user can read, in one step.
fn write_secret(folder: &Path, name: &str, data: &[u8]) -> std::io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let new = folder.join(format!(".{name}.{}", random_hex::<8>()));
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)
        .and_then(|mut file| file.write_all(data).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&new, folder.join(name)));
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

// ---- One-time codes (RFC 6238). ----

/// The step at which `code` is shown, if that is now, or was or will be a
/// moment ago: clocks differ.
fn step_of(key: &str, code: &str, now: u64) -> Option<u64> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    let key = from_base32(key)?;
    let step = now / STEP;
    let hash = blake3::hash(code.as_bytes());
    // Hashes compare in constant time.
    (step.saturating_sub(1)..=step + 1)
        .find(|step| blake3::hash(code_at(&key, *step).as_bytes()) == hash)
}

fn code_at(key: &[u8], step: u64) -> String {
    let mac = hmac_sha1_compact::HMAC::mac(&step.to_be_bytes(), key);
    let at = usize::from(mac[19] & 15);
    let number = u32::from_be_bytes([mac[at] & 0x7f, mac[at + 1], mac[at + 2], mac[at + 3]]);
    format!("{:0DIGITS$}", number % 10_u32.pow(DIGITS as u32))
}

const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// `data`, whose length is a multiple of five.
fn base32(data: &[u8]) -> String {
    data.chunks(5)
        .flat_map(|five| {
            let bits = five
                .iter()
                .fold(0_u64, |bits, byte| bits << 8 | u64::from(*byte));
            (0..8).map(move |i| char::from(BASE32[(bits >> (35 - 5 * i) & 31) as usize]))
        })
        .collect()
}

fn from_base32(text: &str) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    for eight in text.as_bytes().chunks(8) {
        let bits = eight.iter().try_fold(0_u64, |bits, letter| {
            let value = BASE32.iter().position(|it| it == letter)?;
            Some(bits << 5 | value as u64)
        })?;
        data.extend_from_slice(&bits.to_be_bytes()[3..]);
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASS: &str = "correct horse battery";
    const NOW: u64 = 1_800_000_000;

    /// A login in a folder of its own, and the key of its codes.
    fn made() -> (tempfile::TempDir, Login, String) {
        let dir = tempfile::tempdir().unwrap();
        let new = NewLogin::new(PASS).unwrap();
        new.keep(dir.path()).unwrap();
        let login = Login::open(dir.path().to_owned());
        (dir, login, new.key().to_owned())
    }

    fn code(key: &str, now: u64) -> String {
        code_at(&from_base32(key).unwrap(), now / STEP)
    }

    fn enter(
        login: &Login,
        password: &str,
        code: &str,
        device: Option<&str>,
        now: u64,
    ) -> Result<Entered, Denied> {
        let browser = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";
        let it = Attempt {
            password,
            code,
            device,
            browser,
        };
        login.enter(&it, now)
    }

    #[test]
    fn codes_are_those_of_the_standard() {
        // RFC 6238, appendix B (its last six digits).
        let key = b"12345678901234567890";
        for (at, code) in [
            (59, "287082"),
            (1_111_111_109, "081804"),
            (1_234_567_890, "005924"),
            (20_000_000_000, "353130"),
        ] {
            assert_eq!(code_at(key, at / STEP), code);
        }
        assert_eq!(base32(key), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
        assert_eq!(from_base32(&base32(key)).unwrap(), key);
        assert!(from_base32("1!").is_none());
    }

    #[test]
    fn both_are_needed_and_a_code_works_once() {
        let (_dir, login, key) = made();
        let right = code(&key, NOW);
        let other = code(&key, NOW + 40 * STEP);
        assert_eq!(
            enter(&login, "wrong", &right, None, NOW).unwrap_err(),
            Denied::Wrong
        );
        assert_eq!(
            enter(&login, PASS, &other, None, NOW).unwrap_err(),
            Denied::Wrong
        );
        let entered = enter(&login, PASS, &right, None, NOW).unwrap();
        assert!(login.session(&entered.session, NOW).is_some());
        assert!(login.session(&entered.device, NOW).is_none());
        // Somebody saw it being typed.
        assert_eq!(
            enter(&login, PASS, &right, None, NOW).unwrap_err(),
            Denied::Wrong
        );
        // Neither does one from before it.
        let before = code(&key, NOW - STEP);
        assert_eq!(
            enter(&login, PASS, &before, None, NOW).unwrap_err(),
            Denied::Wrong
        );
    }

    #[test]
    fn wrong_tries_cost_time_but_not_the_owners() {
        let (_dir, login, key) = made();
        let device = enter(&login, PASS, &code(&key, NOW), None, NOW)
            .unwrap()
            .device;
        let mut waits = Vec::new();
        let mut now = NOW + STEP;
        for _ in 0..FREE {
            enter(&login, "wrong", "000000", None, now).unwrap_err();
        }
        for _ in 0..13 {
            assert_eq!(
                enter(&login, "wrong", "000000", None, now).unwrap_err(),
                Denied::Wrong
            );
            let Err(Denied::Wait(wait)) = enter(&login, PASS, &code(&key, now), None, now) else {
                panic!("not asked to wait");
            };
            waits.push(wait);
            now += wait;
        }
        assert_eq!(waits[..5], [1, 2, 4, 8, 16]);
        assert_eq!(waits.last(), Some(&LONGEST_WAIT));
        enter(&login, "wrong", "000000", None, now).unwrap_err();
        let right = code(&key, now);
        assert!(matches!(
            enter(&login, PASS, &right, None, now),
            Err(Denied::Wait(_))
        ));
        assert!(matches!(
            enter(&login, PASS, &right, Some("made up"), now),
            Err(Denied::Wait(_))
        ));
        assert!(enter(&login, PASS, &right, Some(&device), now).is_ok());
    }

    #[test]
    fn sessions_last_over_a_restart_and_end() {
        let (dir, login, key) = made();
        let first = enter(&login, PASS, &code(&key, NOW), None, NOW)
            .unwrap()
            .session;
        let now = NOW + STEP;
        let second = enter(&login, PASS, &code(&key, now), None, now)
            .unwrap()
            .session;
        let kept = fs::read_to_string(dir.path().join("sessions.json")).unwrap();
        assert!(!kept.contains(&first));
        let login = Login::open(dir.path().to_owned());
        let hash = login.session(&first, now).unwrap();
        let list = login.list(&hash, now);
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].browser, "Firefox, Linux");
        assert!(list[1].here && !list[0].here);
        login.end(Some(&list[0].id)).unwrap();
        assert!(login.session(&second, now).is_none());
        assert!(login.session(&first, NOW + IDLE - 1).is_some());
        assert!(login.session(&first, now + 2 * IDLE).is_none());
        // Used every day, it still ends.
        let (_dir, login, key) = made();
        let used = enter(&login, PASS, &code(&key, NOW), None, NOW)
            .unwrap()
            .session;
        let days = (1..20).take_while(|day| login.session(&used, NOW + day * DAY).is_some());
        assert_eq!(days.count() as u64, LONGEST / DAY - 1);
        // Another password ends all.
        let (dir, login, key) = made();
        let entered = enter(&login, PASS, &code(&key, NOW), None, NOW).unwrap();
        NewLogin::new("another long password")
            .unwrap()
            .keep(dir.path())
            .unwrap();
        assert!(login.session(&entered.session, NOW).is_none());
        assert!(NewLogin::new("too short").is_err());
    }

    #[test]
    fn a_ticket_leads_to_the_preview_once_and_as_long_as_the_session() {
        let (_dir, login, key) = made();
        let session = enter(&login, PASS, &code(&key, NOW), None, NOW)
            .unwrap()
            .session;
        let hash = login.session(&session, NOW).unwrap();
        let ticket = login.ticket(hash.clone(), NOW);
        let id = login.redeem(&ticket, NOW).unwrap();
        assert!(login.redeem(&ticket, NOW).is_none());
        assert!(login.of_preview(&id, NOW).is_some());
        assert!(login.of_preview(&session, NOW).is_none());
        let late = login.ticket(hash, NOW);
        assert!(login.redeem(&late, NOW + TICKET).is_none());
        login.end(None).unwrap();
        assert!(login.of_preview(&id, NOW).is_none());
    }

    #[test]
    fn only_the_user_can_read_what_is_kept() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, login, key) = made();
        enter(&login, PASS, &code(&key, NOW), None, NOW).unwrap();
        for name in ["login.toml", "sessions.json"] {
            let file = dir.path().join(name);
            assert_eq!(
                fs::metadata(&file).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert!(!fs::read_to_string(file).unwrap().contains(PASS));
        }
    }
}
