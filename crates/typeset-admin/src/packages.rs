//! The npm packages of the site's scripts: what `typeset add` and
//! `typeset remove` do, for the panel.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use typeset_site::npm::{Npm, Package};

use crate::panel::Panel;

#[derive(Debug, Serialize)]
pub(crate) struct Packages {
    packages: Vec<Package>,
    /// Another tool that manages them: then the panel only shows them.
    manager: Option<&'static str>,
}

fn npm(panel: &Panel) -> Npm {
    Npm::new(&panel.root, true)
}

pub(crate) fn list(panel: &Panel) -> Result<Packages, String> {
    let npm = npm(panel);
    Ok(Packages {
        packages: npm.packages()?,
        manager: npm.manager(),
    })
}

/// The latest version of each, from the registry.
pub(crate) fn latest(panel: &Panel) -> Result<BTreeMap<String, String>, String> {
    let npm = npm(panel);
    let names: Vec<String> = npm.packages()?.into_iter().map(|it| it.name).collect();
    npm.latest(&names)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Change {
    /// `name` or `name@^1.2`.
    #[serde(default)]
    add: Vec<String>,
    #[serde(default)]
    dev: bool,
    #[serde(default)]
    remove: Vec<String>,
}

pub(crate) fn change(panel: &Panel, it: &Change) -> Result<Packages, String> {
    let _only = panel.installing();
    let npm = npm(panel);
    if let Some(tool) = npm.manager() {
        return Err(format!("the packages are managed by {tool}"));
    }
    if !it.remove.is_empty() {
        npm.remove(&it.remove)?;
    }
    if !it.add.is_empty() {
        npm.add(&it.add, it.dev)?;
    }
    list(panel)
}
