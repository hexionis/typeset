//! `site.toml` as a form, for an editor: what can be in it and what is wrong
//! with a text it is to become. ([`crate::rewrite`] writes it.)

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value as Json};

use crate::config::{CONFIG_FILE, Config, ConfigError, LoadOptions};
use crate::data_form::{DataProblem, infer};
use crate::form::{FormField, Input, fields_of, in_written_order};
use crate::rewrite::read_toml;
use crate::schema::{self, Context, Schema};
use crate::theme::Theme;

const KNOWN: &str = include_str!("settings.toml");

/// The settings whose values do not depend on the site.
fn known() -> Schema {
    let table = toml::from_str(KNOWN).expect("settings.toml is TOML");
    Schema::parse(&table, &[]).expect("settings.toml is a schema")
}

fn field(name: &str, tr: &str, en: &str, input: Input) -> FormField {
    FormField {
        name: name.to_owned(),
        label: BTreeMap::from([("tr".into(), tr.into()), ("en".into(), en.into())]),
        description: BTreeMap::new(),
        input,
        required: false,
        default: None,
        deprecated: None,
        own: false,
    }
}

const fn text() -> Input {
    Input::String {
        min: None,
        max: None,
        pattern: None,
    }
}

const fn number() -> Input {
    Input::Int {
        min: Some(1),
        max: None,
    }
}

/// A text for each language.
fn by_language(languages: &[String], input: fn() -> Input) -> Input {
    let field = |lang: &String| FormField {
        label: BTreeMap::new(),
        ..field(lang, "", "", input())
    };
    Input::Object {
        fields: languages.iter().map(field).collect(),
    }
}

/// What can be in `site.toml`, whose values are `value`. Its menus and theme
/// are not here: they have forms of their own.
pub fn fields(value: &Json) -> Vec<FormField> {
    let schema = known();
    let mut fields = fields_of(&schema, &|_, _| Vec::new());
    in_written_order(&mut fields, &read_toml(KNOWN).unwrap_or_default());
    let languages = languages(value);

    let inside = |fields: &mut Vec<FormField>, name: &str, f: &dyn Fn(&mut Vec<FormField>)| {
        let found = fields.iter_mut().find(|field| field.name == name);
        if let Some(Input::Object { fields }) = found.map(|field| &mut field.input) {
            f(fields);
        }
    };
    inside(&mut fields, "build", &|build| {
        // One number, or one for each language.
        if value
            .pointer("/build/reading_speed")
            .is_some_and(Json::is_object)
        {
            let speed = build.iter_mut().find(|field| field.name == "reading_speed");
            if let Some(speed) = speed {
                speed.input = by_language(&languages, number);
                speed.default = None;
            }
        }
    });
    // What is not set follows another setting.
    let of_site = |name: &str, default: bool| {
        let set = value.pointer(&format!("/build/{name}"));
        Some(Json::Bool(set.and_then(Json::as_bool).unwrap_or(default)))
    };
    inside(&mut fields, "scripts", &|scripts| {
        if let Some(minify) = scripts.iter_mut().find(|field| field.name == "minify") {
            minify.default = of_site("minify", true);
        }
        let mut env = field(
            "env",
            "Betiklere verilen değerler",
            "Values for scripts",
            Input::Map {
                items: Box::new(text()),
            },
        );
        env.description = BTreeMap::from([
            ("tr".into(), "Betikte import.meta.env.AD diye okunur. Herkes görebilir: buraya parola yazmayın.".into()),
            ("en".into(), "Scripts read them as import.meta.env.NAME. Everybody can see them: no passwords here.".into()),
        ]);
        scripts.push(env);
    });
    inside(&mut fields, "hooks", &|hooks| {
        for field in hooks {
            // One with arguments is a list; it is edited in the file.
            let commands = value.pointer(&format!("/hooks/{}", field.name));
            let commands = commands.and_then(Json::as_array).into_iter().flatten();
            if let Input::List { items, .. } = &mut field.input
                && !commands.clone().all(Json::is_string)
            {
                **items = Input::Other;
            }
        }
    });

    if languages.len() > 1 {
        let own = |code: &String| FormField {
            label: BTreeMap::new(),
            ..field(
                code,
                "",
                "",
                Input::Object {
                    fields: vec![field("title", "Sitenin adı", "Name of the site", text())],
                },
            )
        };
        let own = languages.iter().map(own).collect();
        fields.push(field(
            "lang",
            "Dillere göre",
            "By language",
            Input::Object { fields: own },
        ));
    }

    let taxonomy = |titles: Option<&Json>| Input::Object {
        fields: vec![
            field(
                "title",
                "Görünen adı",
                "Shown as",
                match titles {
                    Some(Json::Object(_)) => by_language(&languages, text),
                    _ => text(),
                },
            ),
            field(
                "paginate",
                "Bir sayfada kaç yazı",
                "Pages on one list",
                number(),
            ),
            field("feed", "Beslemesi olsun", "Has a feed", Input::Bool),
        ],
    };
    // Those with a title for each language have other fields.
    let taxonomies = value.get("taxonomies").and_then(Json::as_object);
    let by_lang = taxonomies.and_then(|all| {
        all.values()
            .filter_map(|it| it.get("title"))
            .find(|title| title.is_object())
    });
    let mut list = field(
        "taxonomies",
        "Etiket türleri",
        "Kinds of terms",
        Input::Map {
            items: Box::new(taxonomy(by_lang)),
        },
    );
    list.default = Some(serde_json::json!({ "tags": {}, "categories": {} }));
    fields.push(list);

    let profile = Input::Object {
        fields: vec![
            field("base_url", "Adresi", "Address", Input::Url),
            field(
                "build",
                "Derleme",
                "Build",
                Input::Object {
                    fields: [
                        ("drafts", "Taslaklar", "Drafts", false),
                        ("future", "Tarihi gelmemişler", "Dated in the future", false),
                        ("minify", "Küçültme", "Minify", true),
                    ]
                    .map(|(name, tr, en, default)| FormField {
                        default: of_site(name, default),
                        ..field(name, tr, en, Input::Bool)
                    })
                    .into(),
                },
            ),
        ],
    };
    fields.push(field(
        "env",
        "Profiller",
        "Profiles",
        Input::Map {
            items: Box::new(profile),
        },
    ));
    if let Some(extra) = value.get("extra") {
        fields.push(field(
            "extra",
            "Şablonların kendi değerleri",
            "Values for templates",
            infer(&[extra]),
        ));
    }
    fields
}

/// The languages of the site, as far as they can be read.
fn languages(value: &Json) -> Vec<String> {
    let text = |value: &Json| value.as_str().map(str::to_owned);
    let all = value.get("languages").and_then(Json::as_array);
    let mut languages: Vec<String> = all.into_iter().flatten().filter_map(text).collect();
    if languages.is_empty() {
        languages.extend(value.get("default_lang").and_then(text));
    }
    languages
}

/// What is wrong with `text` as the settings of the site at `root`; nothing
/// if the site can be read with it.
pub fn check(root: &Path, text: &str, options: &LoadOptions) -> Vec<DataProblem> {
    let problem = |path: Vec<String>, message: String| DataProblem {
        line: schema::locate(text, &path).map(|at| at.0),
        path,
        message,
    };
    if let Ok(table) = toml::from_str::<toml::Table>(text) {
        let schema = known();
        let mut values = Map::new();
        for (name, _) in &schema.fields {
            if let Some(value) = table.get(name) {
                values.insert(name.clone(), schema::json_from_toml(value));
            }
        }
        // What only [`Config`] knows.
        for (section, name, is_known) in [
            (
                "build",
                "reading_speed",
                Json::is_object as fn(&Json) -> bool,
            ),
            ("scripts", "env", |_| true),
            ("hooks", "pre_build", |_| true),
            ("hooks", "post_build", |_| true),
        ] {
            if let Some(Json::Object(fields)) = values.get_mut(section)
                && fields.get(name).is_some_and(is_known)
            {
                fields.remove(name);
            }
        }
        let errors = schema.check(&values, &Context::default()).errors;
        if !errors.is_empty() {
            return errors
                .into_iter()
                .map(|issue| problem(issue.path, issue.message))
                .collect();
        }
    }
    let config = match Config::parse(text, options) {
        Ok(config) => config,
        Err(ConfigError::Invalid {
            origin,
            location,
            message,
        }) => {
            let path = named_in(&message);
            let mut found = problem(path, message);
            if found.line.is_none() {
                found.path.clear();
                found.line = location.map(|at| at.0);
            }
            if origin != CONFIG_FILE {
                found.message = format!("{origin}: {}", found.message);
            }
            return vec![found];
        }
        Err(err) => return vec![problem(Vec::new(), err.to_string())],
    };
    let Some(name) = &config.theme else {
        return Vec::new();
    };
    let theme = match Theme::load(root, name) {
        Ok(theme) => theme,
        Err(err) => return vec![problem(vec!["theme".into()], err.to_string())],
    };
    let values = config.theme_options.clone();
    let Json::Object(values) = schema::json_from_toml(&toml::Value::Table(values)) else {
        return Vec::new();
    };
    let errors = theme.schema.check(&values, &Context::default()).errors;
    errors
        .into_iter()
        .map(|issue| {
            let mut path = vec!["theme".to_owned(), "options".to_owned()];
            path.extend(issue.path);
            problem(path, issue.message)
        })
        .collect()
}

/// The setting a message of [`Config`] is about: "feeds: `limit` must be…".
fn named_in(message: &str) -> Vec<String> {
    let Some(name) = message.split('`').nth(1) else {
        return Vec::new();
    };
    let section = message.split_once(": ").map(|(section, _)| section);
    let section = section.filter(|it| it.chars().all(|c| c.is_ascii_lowercase()));
    section
        .into_iter()
        .chain(name.trim_matches(['[', ']']).split('.'))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: &str = "schema_version = 1\ntitle = \"T\"\nbase_url = \"https://example.com/\"\n";

    fn problems(text: &str) -> Vec<(String, Option<usize>)> {
        check(Path::new("/none"), text, &LoadOptions::default())
            .into_iter()
            .map(|it| (it.path.join("."), it.line))
            .collect()
    }

    /// Every default the form shows is the one the build uses.
    #[test]
    fn the_form_has_the_defaults_of_the_build() {
        let mut value = read_toml(SITE).unwrap();
        let checked = known().check(
            value.as_object().unwrap_or(&Map::new()),
            &Context {
                allow_unknown: true,
                ..Context::default()
            },
        );
        let mut written = Json::Object(checked.value);
        fn without_nulls(value: &mut Json) {
            if let Json::Object(fields) = value {
                fields.retain(|_, value| !value.is_null());
                fields.values_mut().for_each(without_nulls);
            }
        }
        without_nulls(&mut written);
        value["build"] = written["build"].clone();
        assert_eq!(value["build"]["related"]["limit"], 3);
        for name in ["images", "feeds", "scripts", "hooks", "default_lang"] {
            value[name] = written[name].clone();
        }
        let text = toml::to_string(&value).unwrap();
        let parse = |text: &str| Config::parse(text, &LoadOptions::default()).unwrap();
        assert_eq!(parse(&text), parse(SITE));
    }

    #[test]
    fn a_problem_names_its_setting_and_line() {
        assert_eq!(problems(SITE), []);
        let with = |more: &str| problems(&format!("{SITE}{more}"));
        assert_eq!(
            with("[images]\nquality = 300\n"),
            [("images.quality".to_owned(), Some(5))]
        );
        assert_eq!(
            with("[build]\nrelated = { by = [\"x\"] }\n"),
            [("build.related.by".to_owned(), Some(5))]
        );
        assert_eq!(with("[build]\nmnify = 1\n")[0].1, Some(5));
        assert_eq!(with("x = [\n")[0].0, "");
        assert_eq!(with("theme = \"no\"\n"), [("theme".to_owned(), Some(4))]);
        assert_eq!(
            with("[build]\nreading_speed = { en = 230 }\n[scripts.env]\nA = 1\n"),
            []
        );
        assert_eq!(with("[hooks]\npre_build = [[\"a\", \"b\"], \"c\"]\n"), []);
    }

    #[test]
    fn the_form_follows_the_site() {
        let text = "languages = [\"tr\", \"en\"]\n[build]\nreading_speed = { tr = 180 }\n\
                    [hooks]\npre_build = [[\"a\", \"b\"]]\n[extra]\nphone = \"1\"\n";
        let fields = serde_json::to_value(fields(&read_toml(text).unwrap())).unwrap();
        let field = |path: &[&str]| {
            let mut at = &fields;
            for name in path {
                let mut all = at.as_array().unwrap().iter();
                let found = all.find(|it| it["name"] == *name).unwrap();
                at = found.get("fields").unwrap_or(found);
            }
            at.clone()
        };
        assert_eq!(field(&["build", "reading_speed"])[1]["name"], "en");
        assert_eq!(field(&["hooks", "pre_build"])["items"]["type"], "other");
        assert_eq!(field(&["hooks", "post_build"])["items"]["type"], "string");
        assert_eq!(field(&["lang", "en"])[0]["name"], "title");
        assert_eq!(field(&["extra", "phone"])["type"], "string");
        assert_eq!(field(&["taxonomies"])["type"], "map");
    }
}
