//! What the panel does not do on a server, where a stolen session must not
//! become a program that runs there, or where the site is built next.
//!
//! - Only the site's source folders and `site.toml` are written: no scripts
//!   beside them, no `package.json`, no `Dockerfile`, no hidden files.
//! - `[hooks]` stay as they are, in every profile, and so do the files that
//!   they name.
//!
//! Every write of the panel's goes through [`crate::files::SiteFiles`], which
//! asks here. `typeset admin --allow-programs` lifts the limits.

use std::sync::Arc;

use toml::{Table, Value};
use typeset_site::config::CONFIG_FILE;

use crate::log::{Log, What};

/// The folders of a site's source.
const SOURCES: [&str; 7] = [
    "assets",
    "content",
    "data",
    "i18n",
    "static",
    "templates",
    "themes",
];

/// The panel's place is a server.
pub(crate) struct OnServer {
    pub(crate) log: Arc<Log>,
    /// Whether the panel may change what runs programs.
    pub(crate) programs: bool,
}

impl OnServer {
    /// Whether `path` may become `new` (none: be deleted). `settings` is
    /// `site.toml` as it is.
    pub(crate) fn allows(&self, path: &str, new: Option<&[u8]>, settings: Option<&str>) -> bool {
        if self.programs {
            return true;
        }
        let before = settings.map_or(Some(Vec::new()), hooks_of);
        if path == CONFIG_FILE {
            let after = new
                .and_then(|new| std::str::from_utf8(new).ok())
                .and_then(hooks_of);
            return after.is_some() && before == after;
        }
        let (first, rest) = path.split_once('/').unwrap_or((path, ""));
        if rest.is_empty() || !SOURCES.contains(&first) || rest.split('/').any(is_special) {
            return false;
        }
        // Settings that cannot be read may name anything.
        before.is_some_and(|hooks| !hooks.iter().any(|(_, hooks)| names(hooks, path)))
    }

    pub(crate) fn wrote(&self, path: &str) {
        self.log.note(What::Wrote, path);
    }

    pub(crate) fn deleted(&self, path: &str) {
        self.log.note(What::Deleted, path);
    }
}

/// What programs read as their settings, wherever it is.
fn is_special(name: &str) -> bool {
    name.starts_with('.') || name.eq_ignore_ascii_case("package.json")
}

/// `[hooks]` of each profile (`""`: of all); none if `text` is no TOML.
fn hooks_of(text: &str) -> Option<Vec<(String, Value)>> {
    let settings: Table = text.parse().ok()?;
    let profiles = settings.get("env").and_then(Value::as_table);
    let profiles = profiles.into_iter().flatten();
    let of = |name: &str, table: Option<&Value>| Some((name.to_owned(), table?.clone()));
    let mut found: Vec<_> = of("", settings.get("hooks")).into_iter().collect();
    found.extend(profiles.filter_map(|(name, profile)| of(name, profile.get("hooks"))));
    Some(found)
}

/// Whether a command in `hooks` has `path` in one of its words.
fn names(hooks: &Value, path: &str) -> bool {
    match hooks {
        Value::String(text) => text.contains(path),
        Value::Array(items) => items.iter().any(|item| names(item, path)),
        Value::Table(table) => table.values().any(|item| names(item, path)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETTINGS: &str = "title = \"T\"\n[hooks]\npre_build = [\"node assets/make.mjs\"]\n\
                            [env.production.hooks]\npost_build = [[\"sh\", \"./data/send.sh\"]]\n";

    fn limited(programs: bool) -> (tempfile::TempDir, OnServer) {
        let dir = tempfile::tempdir().unwrap();
        let log = Arc::new(Log::new(dir.path()));
        (dir, OnServer { log, programs })
    }

    #[test]
    fn only_the_sites_sources_are_written() {
        let (_dir, server) = limited(false);
        let may = |path: &str| server.allows(path, Some(b"x"), Some(SETTINGS));
        for path in [
            "content/a.typ",
            "assets/css/main.css",
            "themes/t/templates/p.html",
        ] {
            assert!(may(path), "{path}");
        }
        for path in [
            "package.json",
            "Dockerfile",
            "build.sh",
            "scripts/a.sh",
            "content",
            "content/.gitattributes",
            "assets/.x/a.js",
            "assets/package.json",
            "themes/t/Package.json",
            // Hooks run these.
            "assets/make.mjs",
            "data/send.sh",
        ] {
            assert!(!may(path), "{path}");
        }
        assert!(!server.allows("content/a.typ", Some(b"x"), Some("[")));
        let (_dir, free) = limited(true);
        assert!(free.allows("scripts/a.sh", Some(b"x"), Some(SETTINGS)));
    }

    #[test]
    fn hooks_stay_as_they_are() {
        let (_dir, server) = limited(false);
        let may = |new: &str| server.allows(CONFIG_FILE, Some(new.as_bytes()), Some(SETTINGS));
        assert!(may(&SETTINGS.replace("\"T\"", "\"Other\"")));
        assert!(!may(&SETTINGS.replace("make.mjs", "other.mjs")));
        assert!(!may(&SETTINGS.replace("send.sh", "other.sh")));
        assert!(!may(&format!(
            "{SETTINGS}\n[env.x.hooks]\nruntime = \"bun\"\n"
        )));
        assert!(!may(&format!("hooks.timeout = 1\n{SETTINGS}")));
        assert!(!may("title = \"T\"\n"));
        assert!(!server.allows(CONFIG_FILE, None, Some(SETTINGS)));
        assert!(server.allows(CONFIG_FILE, Some(b"title = \"N\""), Some("title = \"T\"")));
        assert!(!server.allows(CONFIG_FILE, Some(b"env.a.hooks.pre_build = [\"x\"]"), None));
    }
}
