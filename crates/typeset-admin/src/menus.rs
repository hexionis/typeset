//! The menus written in `site.toml`, for the panel. (Pages that put
//! themselves into one are in the overview.)

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use typeset_site::config::{CONFIG_FILE, Config};
use typeset_site::rewrite::{FROM, read_toml, rewrite_toml};

use crate::changes::{Changes, Edited};
use crate::data::expect;
use crate::files::SitePath;
use crate::pages::{PageError, refused};
use crate::panel::Panel;

#[derive(Debug, Serialize)]
pub(crate) struct Menus {
    /// The version of `site.toml` they are from.
    hash: String,
    menus: Vec<Menu>,
}

#[derive(Debug, PartialEq, Serialize)]
struct Menu {
    lang: String,
    name: String,
    /// It is the one of every language that has none of its own.
    shared: bool,
    items: Vec<Item>,
}

/// An item as the site orders them.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Item {
    /// Its place in the file; none for a new one.
    from: Option<usize>,
    title: String,
    url: String,
    #[serde(default)]
    weight: i64,
    #[serde(default)]
    children: Vec<Item>,
}

/// Where the menu `name` of `lang` is written in `site`: its own place, or
/// the shared one.
fn find<'a>(site: &'a Value, lang: &str, name: &str) -> (bool, Option<&'a Value>) {
    let own = site.pointer(&format!("/lang/{lang}/menu"));
    match own.and_then(|menu| menu.get(name)) {
        Some(menu) => (false, Some(menu)),
        None => (true, site.get("menu").and_then(|menu| menu.get(name))),
    }
}

fn items_of(value: Option<&Value>) -> Vec<Item> {
    let mut items: Vec<Item> = value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, item)| {
            let text = |name: &str| item.get(name).and_then(Value::as_str).unwrap_or_default();
            Item {
                from: Some(i),
                title: text("title").to_owned(),
                url: text("url").to_owned(),
                weight: item.get("weight").and_then(Value::as_i64).unwrap_or(0),
                children: items_of(item.get("children")),
            }
        })
        .collect();
    items.sort_by_key(|item| item.weight);
    items
}

fn all(site: &Value, config: &Config) -> Vec<Menu> {
    let names = |menus: Option<&Value>| -> Vec<String> {
        let menus = menus.and_then(Value::as_object);
        menus
            .into_iter()
            .flat_map(|it| it.keys().cloned())
            .collect()
    };
    let mut known = names(site.get("menu"));
    for lang in &config.languages {
        known.extend(names(site.pointer(&format!("/lang/{lang}/menu"))));
    }
    // Templates show this one.
    known.push("main".into());
    let mut seen = BTreeSet::new();
    known.retain(|name| seen.insert(name.clone()));
    let menu = |lang: &String, name: &String| {
        let (shared, value) = find(site, lang, name);
        Menu {
            lang: lang.clone(),
            name: name.clone(),
            shared,
            items: items_of(value),
        }
    };
    config
        .languages
        .iter()
        .flat_map(|lang| known.iter().map(move |name| menu(lang, name)))
        .collect()
}

fn read_site(text: &str) -> Result<Value, PageError> {
    read_toml(text).ok_or_else(|| refused("settings", format!("`{CONFIG_FILE}` cannot be read")))
}

pub(crate) fn list(panel: &Panel) -> Result<Menus, PageError> {
    let file = panel.files.read_text(&SitePath::new(CONFIG_FILE)?)?;
    let config = panel
        .config()
        .map_err(|message| refused("settings", message))?;
    Ok(Menus {
        menus: all(&read_site(&file.text)?, &config),
        hash: file.hash,
    })
}

/// A menu with other items.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NewMenu {
    /// The version of `site.toml` the items are from.
    base: String,
    lang: String,
    name: String,
    items: Vec<Item>,
}

pub(crate) fn save(panel: &Panel, new: &NewMenu) -> Result<Vec<Edited>, PageError> {
    let config = panel
        .config()
        .map_err(|message| refused("settings", message))?;
    if !config.languages.contains(&new.lang) {
        let message = format!("the site has no language `{}`", new.lang);
        return Err(refused("language", message));
    }
    let path = SitePath::new(CONFIG_FILE)?;
    let text = expect(&panel.files, &path, &new.base)?;
    let text = with_menu(&text, &config.default_lang, new)?;
    panel
        .check_config(&text)
        .map_err(|message| refused("invalid", message))?;
    let mut changes = Changes::new(&panel.files);
    changes.set(&path, Some(text))?;
    Ok(changes.make()?)
}

fn with_menu(text: &str, default_lang: &str, new: &NewMenu) -> Result<String, PageError> {
    let site = read_site(text)?;
    let (shared, old) = find(&site, &new.lang, &new.name);
    let is_new = shared && new.lang != default_lang;
    let old = if is_new { None } else { old };
    let place: &[&str] = if shared && !is_new {
        &["menu", &new.name]
    } else {
        &["lang", &new.lang, "menu", &new.name]
    };
    let mut items = new.items.clone();
    order(&mut items);
    rewrite_toml(text, place, &values(&items, old)).map_err(|message| refused("invalid", message))
}

/// Gives the items weights in their order: those they had, each at its place,
/// so that the menu keeps its place among the pages that are in it too.
fn order(items: &mut [Item]) {
    let mut before = 0;
    for item in items.iter_mut() {
        if item.from.is_none() {
            item.weight = before;
        }
        before = item.weight;
        order(&mut item.children);
    }
    let mut weights: Vec<i64> = items.iter().map(|item| item.weight).collect();
    weights.sort_unstable();
    for (item, weight) in items.iter_mut().zip(weights) {
        item.weight = weight;
    }
}

/// The items for [`rewrite_toml`]; what they had besides stays.
fn values(items: &[Item], old: Option<&Value>) -> Value {
    let value = |item: &Item| {
        let old = item.from.and_then(|from| old?.get(from));
        let mut fields = old.and_then(Value::as_object).cloned().unwrap_or_default();
        fields.insert(
            FROM.into(),
            old.and(item.from).map_or(Value::Null, Value::from),
        );
        fields.insert("title".into(), json!(item.title.trim()));
        fields.insert("url".into(), json!(item.url.trim()));
        if item.weight != 0 || fields.contains_key("weight") {
            fields.insert("weight".into(), json!(item.weight));
        }
        let children = old.and_then(|old| old.get("children"));
        if item.children.is_empty() {
            fields.remove("children");
        } else {
            fields.insert("children".into(), values(&item.children, children));
        }
        Value::Object(Map::from_iter(fields))
    };
    items.iter().map(value).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(from: Option<usize>, title: &str, weight: i64) -> Item {
        Item {
            from,
            title: title.into(),
            url: format!("/{title}/"),
            weight,
            children: Vec::new(),
        }
    }

    fn menu(lang: &str, items: Vec<Item>) -> NewMenu {
        NewMenu {
            base: String::new(),
            lang: lang.into(),
            name: "main".into(),
            items,
        }
    }

    #[test]
    fn a_menu_is_written_where_it_is() {
        let text = "\
[menu]
main = [
  { title = \"a\", url = \"/a/\" }, # first
  { title = \"b\", url = \"/b/\" },
]

[lang.en]
title = \"T\"
menu.main = [{ title = \"x\", url = \"/x/\" }]
";
        let new = menu("tr", vec![item(Some(1), "b", 0), item(Some(0), "a", 0)]);
        let written = with_menu(text, "tr", &new).unwrap();
        assert!(
            written.contains(
                "main = [\n  { title = \"b\", url = \"/b/\" },\n  { title = \"a\", url = \"/a/\" }, # first\n]"
            ),
            "{written}"
        );
        let new = menu("en", vec![item(Some(0), "x", 0), item(None, "y", 0)]);
        let written = with_menu(text, "tr", &new).unwrap();
        assert!(
            written.ends_with(
                "menu.main = [{ title = \"x\", url = \"/x/\" }, { title = \"y\", url = \"/y/\" }]\n"
            ),
            "{written}"
        );
        // A language that showed the shared one gets its own.
        let new = menu("de", vec![item(Some(0), "a", 0)]);
        let written = with_menu(text, "tr", &new).unwrap();
        assert!(written.contains("# first"), "{written}");
        let site = read_toml(&written).unwrap();
        assert_eq!(site["lang"]["de"]["menu"]["main"][0]["title"], "a");
    }

    #[test]
    fn weights_stay_at_their_places() {
        let mut items = vec![
            item(Some(1), "b", 20),
            item(None, "n", 0),
            item(Some(0), "a", 10),
        ];
        order(&mut items);
        let weights: Vec<i64> = items.iter().map(|item| item.weight).collect();
        assert_eq!(weights, [10, 20, 20]);
    }
}
