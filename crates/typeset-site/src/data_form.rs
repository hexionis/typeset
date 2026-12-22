//! A data file as a form, for an editor: what is in it, what may be, and
//! what is wrong with a text it is to become. ([`crate::rewrite`] writes it.)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value as Json;

use crate::content_schema::image_exists;
use crate::data_files::{self, DATA_DIR, Found};
use crate::form::{FormField, Input};
use crate::rewrite::{DATE, read_toml};
use crate::schema::Context;
use crate::site::Site;
use crate::theme::Theme;

/// A data file of the site itself, not of its theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataSource {
    /// What the site calls it: `team`, `org/units`.
    pub name: String,
    pub extension: String,
    /// Relative to the site root.
    pub path: PathBuf,
}

impl DataSource {
    /// Every data file of the site at `root`, by name.
    pub fn all(root: &Path) -> Vec<Self> {
        let mut found = Found::default();
        data_files::find(root, Path::new(DATA_DIR), "", &mut found, &mut Vec::new());
        found
            .files
            .into_iter()
            .map(|(name, (extension, path))| Self {
                name,
                extension,
                path,
            })
            .collect()
    }

    /// What is in the file: with its dates marked ([`DATE`]), and the cells
    /// of a CSV file as the schema has them.
    pub fn read(&self, site: Option<&Site>, text: &str) -> Option<Json> {
        if self.extension == "toml" {
            return read_toml(text);
        }
        let (mut value, _) = data_files::parse(&self.extension, text.as_bytes()).ok()?;
        if let (Some(schema), "csv") = (self.schema(site), self.extension.as_str()) {
            data_files::convert_cells(&mut value, &schema.schema);
        }
        Some(value)
    }

    /// What can be in the file: what its schema says, or what is there.
    pub fn input(&self, site: &Site, value: &Json) -> Input {
        let Some(schema) = self.schema(Some(site)) else {
            return infer(&[value]);
        };
        let table = Input::Object {
            fields: site.fields(&schema.schema),
        };
        if value.is_array() {
            Input::List {
                items: Box::new(table),
                min: None,
                max: None,
            }
        } else {
            table
        }
    }

    fn schema<'a>(
        &self,
        site: Option<&'a Site>,
    ) -> Option<&'a crate::content_schema::ContentSchema> {
        site?.data_files.get(&self.name)?.schema.as_deref()
    }

    /// What is wrong with `text` as the file. What it refers to is checked
    /// by the build.
    pub fn check(&self, site: Option<&Site>, text: &str) -> Vec<DataProblem> {
        let mut value = match data_files::parse(&self.extension, text.as_bytes()) {
            Ok((value, _)) => value,
            Err(problem) => {
                return vec![DataProblem {
                    path: Vec::new(),
                    message: problem.message,
                    line: problem.at.map(|at| at.0),
                }];
            }
        };
        let (Some(site), Some(schema)) = (site, self.schema(site)) else {
            return Vec::new();
        };
        if self.extension == "csv" {
            data_files::convert_cells(&mut value, &schema.schema);
        }
        let themes = site.theme.as_ref().map(Theme::dirs).unwrap_or_default();
        let images = |image: &str| image_exists(&site.root, &themes, None, image);
        let context = || Context {
            image_exists: Some(&images),
            ..Context::default()
        };
        data_files::check(schema, &value, &context)
            .errors
            .into_iter()
            .map(|issue| DataProblem {
                line: data_files::place(&self.extension, text, &issue.path).map(|at| at.0),
                path: issue.path,
                message: issue.message,
            })
            .collect()
    }
}

/// Something wrong in a data file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DataProblem {
    /// The names and numbers on the way to the value.
    pub path: Vec<String>,
    pub message: String,
    pub line: Option<usize>,
}

/// What goes where all of `values` are.
pub(crate) fn infer(values: &[&Json]) -> Input {
    let values: Vec<&Json> = values.iter().copied().filter(|it| !it.is_null()).collect();
    let all = |is: fn(&Json) -> bool| values.iter().all(|value| is(value));
    let date = |value: &Json| Some(value.get(DATE)?.as_str()?.to_owned());
    if all(Json::is_string) {
        return Input::String {
            min: None,
            max: None,
            pattern: None,
        };
    }
    let dates: Vec<String> = values.iter().filter_map(|value| date(value)).collect();
    if !dates.is_empty() {
        let has_day = dates.iter().all(|date| date.get(4..5) == Some("-"));
        return match dates.iter().filter(|date| date.len() > 10).count() {
            _ if dates.len() < values.len() || !has_day => Input::Other,
            0 => Input::Date,
            times if times == dates.len() => Input::Datetime,
            _ => Input::Other,
        };
    }
    if all(Json::is_boolean) {
        Input::Bool
    } else if all(|value| value.is_i64()) {
        Input::Int {
            min: None,
            max: None,
        }
    } else if all(Json::is_number) {
        Input::Float {
            min: None,
            max: None,
        }
    } else if all(Json::is_array) {
        let items: Vec<&Json> = values
            .iter()
            .filter_map(|it| it.as_array())
            .flatten()
            .collect();
        Input::List {
            items: Box::new(infer(&items)),
            min: None,
            max: None,
        }
    } else if all(Json::is_object) {
        let mut names: Vec<&String> = Vec::new();
        for name in values
            .iter()
            .filter_map(|it| it.as_object())
            .flat_map(|it| it.keys())
        {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        let field = |name: &String| FormField {
            name: name.clone(),
            label: BTreeMap::new(),
            description: BTreeMap::new(),
            input: infer(
                &values
                    .iter()
                    .filter_map(|it| it.get(name))
                    .collect::<Vec<_>>(),
            ),
            required: false,
            default: None,
            deprecated: None,
            own: true,
        };
        Input::Object {
            fields: names.into_iter().map(field).collect(),
        }
    } else {
        Input::Other
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn kind(values: &Json) -> Json {
        let input = serde_json::to_value(infer(&[values])).unwrap();
        input["items"]["type"].clone()
    }

    #[test]
    fn what_is_there_says_what_can_be() {
        assert_eq!(kind(&json!(["a", null])), "string");
        assert_eq!(kind(&json!([1, 2])), "int");
        assert_eq!(kind(&json!([1, 2.5])), "float");
        assert_eq!(kind(&json!([true])), "bool");
        assert_eq!(kind(&json!([{ "$date": "2026-12-22" }])), "date");
        assert_eq!(
            kind(&json!([{ "$date": "2026-12-22T09:30:00" }])),
            "datetime"
        );
        assert_eq!(kind(&json!([{ "$date": "09:30:00" }])), "other");
        assert_eq!(kind(&json!([1, "a"])), "other");
        assert_eq!(kind(&json!([])), "string");
        let rows = json!([{ "a": 1 }, { "b": [["x"]], "a": 2 }]);
        let input = serde_json::to_value(infer(&[&rows])).unwrap();
        let fields = &input["items"]["fields"];
        assert_eq!(fields[0]["name"], "a");
        assert_eq!(fields[1]["items"]["type"], "list");
    }
}
