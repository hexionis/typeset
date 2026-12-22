//! The themes of the site: what `typeset theme` does, for the panel. Their
//! settings are in `site.toml` ([`crate::settings`]).

use std::fs;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use typeset_site::form::{Input, in_written_order};
use typeset_site::install;
use typeset_site::lock::{self, Lock};
use typeset_site::rewrite::read_toml;
use typeset_site::templates::THEMES_DIR;
use typeset_site::theme::{THEME_FILE, Theme};
use typeset_site::upgrade;

use crate::panel::Panel;

#[derive(Debug, Serialize)]
pub(crate) struct Themes {
    /// The one the site has.
    used: Option<String>,
    themes: Vec<ThemeInfo>,
    /// What can be set in the one the site has; none if it cannot be read.
    options: Option<Input>,
    /// Its files, and whether the site has its own instead.
    files: Vec<ThemeFile>,
}

#[derive(Debug, Serialize)]
struct ThemeInfo {
    name: String,
    /// None if it has no `theme.toml` that can be read.
    version: Option<String>,
    description: Option<String>,
    homepage: Option<String>,
    /// Where it was installed from; none if it is the site's own.
    source: Option<String>,
    /// Its files are not as they were installed.
    changed: bool,
    /// It is written in the lock file, but not there.
    missing: bool,
    /// Others that are built on it.
    base_of: Vec<String>,
    options: Option<Input>,
}

#[derive(Debug, Serialize)]
struct ThemeFile {
    path: String,
    own: bool,
}

pub(crate) fn list(panel: &Panel) -> Result<Themes, String> {
    let root = &panel.root;
    let lock = Lock::read_or_default(root)?;
    let manifests = install::installed_manifests(root);
    let mut themes = Vec::new();
    for (name, manifest) in &manifests {
        let locked = lock.get(name);
        let changed = locked.is_some_and(|locked| {
            let hash = lock::tree_hash(&root.join(THEMES_DIR).join(name));
            hash.ok().as_ref() != Some(&locked.hash)
        });
        let base_of = manifests.iter().filter(|(_, it)| {
            let extends = it.as_ref().and_then(|it| it.extends.as_ref());
            extends == Some(name)
        });
        themes.push(ThemeInfo {
            version: manifest.as_ref().map(|it| it.version.to_string()),
            description: manifest.as_ref().and_then(|it| it.description.clone()),
            homepage: manifest.as_ref().and_then(|it| it.homepage.clone()),
            source: locked.map(lock::source_with_ref),
            changed,
            missing: false,
            base_of: base_of.map(|(name, _)| name.clone()).collect(),
            options: options(panel, name),
            name: name.clone(),
        });
    }
    for locked in &lock.themes {
        if !manifests.iter().any(|(name, _)| *name == locked.name) {
            themes.push(ThemeInfo {
                name: locked.name.clone(),
                version: Some(locked.version.clone()),
                description: None,
                homepage: None,
                source: Some(lock::source_with_ref(locked)),
                changed: false,
                missing: true,
                base_of: Vec::new(),
                options: None,
            });
        }
    }
    let used = install::site_theme(root);
    let files = used.as_deref().map(|name| {
        let mut files = lock::files(&root.join(THEMES_DIR).join(name)).unwrap_or_default();
        files.retain(|path| path != THEME_FILE);
        let file = |path: String| ThemeFile {
            own: root.join(&path).exists(),
            path,
        };
        files.into_iter().map(file).collect()
    });
    Ok(Themes {
        options: used.as_deref().and_then(|name| options(panel, name)),
        files: files.unwrap_or_default(),
        used,
        themes,
    })
}

fn options(panel: &Panel, name: &str) -> Option<Input> {
    let theme = Theme::load(&panel.root, name).ok()?;
    let mut fields = panel
        .desk
        .with_or_without_site(|site| Some(site?.fields(&theme.schema)))?;
    let written = fs::read_to_string(panel.root.join(&theme.dir).join(THEME_FILE));
    let written = written.ok().and_then(|text| read_toml(&text));
    in_written_order(&mut fields, &written.unwrap_or_default()["options"]);
    Some(Input::Object { fields })
}

/// Refuses a name that is no folder in `themes/`.
fn check_name(panel: &Panel, name: &str) -> Result<(), String> {
    let themes = install::installed_manifests(&panel.root);
    if themes.iter().any(|(theme, _)| theme == name) {
        return Ok(());
    }
    Err(format!("there is no theme `{name}` in `{THEMES_DIR}/`"))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Add {
    /// As `typeset theme add` takes it.
    source: String,
}

/// Installs a theme beside the others; the site keeps the one it has.
pub(crate) fn add(panel: &Panel, it: &Add) -> Result<Value, String> {
    let _only = panel.installing();
    let source = it.source.trim();
    if source.is_empty() {
        return Err("no source".into());
    }
    let installed = install::install(&panel.root, source, &panel.root)?;
    Ok(json!({
        "name": installed.name,
        "version": installed.version,
        "missing_parent": installed.missing_parent,
        "missing_npm": installed.missing_npm,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Remove {
    name: String,
}

/// Deletes a theme nothing uses.
pub(crate) fn remove(panel: &Panel, it: &Remove) -> Result<(), String> {
    let _only = panel.installing();
    check_name(panel, &it.name)?;
    let users = install::users(&panel.root, &it.name);
    if !users.is_empty() {
        let users = users.join(" and ");
        return Err(format!("the theme `{}` is used by {users}", it.name));
    }
    install::remove(&panel.root, &it.name)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Upgrade {
    name: String,
    /// Another tag, branch or commit.
    to: Option<String>,
    /// Changes made to its files by hand may be lost.
    #[serde(default)]
    force: bool,
    #[serde(default)]
    dry: bool,
}

pub(crate) fn upgrade(panel: &Panel, it: &Upgrade) -> Result<Value, String> {
    let _only = panel.installing();
    check_name(panel, &it.name)?;
    let to = it.to.as_deref().map(str::trim).filter(|to| !to.is_empty());
    let plan = upgrade::plan(&panel.root, &it.name, to)?;
    let overridden: Vec<Value> = plan
        .overridden
        .iter()
        .map(|file| json!({ "path": file.path, "diff": file.diff }))
        .collect();
    let answer = json!({
        "from": plan.old_version,
        "to": plan.new_version,
        "same": plan.is_same(),
        "added": plan.added,
        "changed": plan.changed,
        "removed": plan.removed,
        "overridden": overridden,
        "changed_by_hand": plan.changed_by_hand,
        "errors": plan.errors,
        "renames": plan.renames,
        "notes": plan.notes,
        "done": !it.dry,
    });
    if !it.dry {
        plan.apply(&panel.root, it.force)?;
    }
    Ok(answer)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Eject {
    name: String,
    file: String,
    /// A template that only adds to the theme's.
    #[serde(default)]
    extend: bool,
}

/// Copies a file of the theme into the site, which then has its own.
pub(crate) fn eject(panel: &Panel, it: &Eject) -> Result<Value, String> {
    let _only = panel.installing();
    check_name(panel, &it.name)?;
    let path = upgrade::eject(&panel.root, &it.name, &it.file, it.extend)?;
    Ok(json!({ "path": path }))
}
