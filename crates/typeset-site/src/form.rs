//! The frontmatter of a page as a form: which fields it can have and what
//! goes in them, for an editor.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use typeset_typst::FrontmatterKind;

use crate::collections;
use crate::schema::{Field, Kind, Schema, Target, Text};
use crate::site::Site;

/// The fields every page can have, in the order a form shows them. `menu` is
/// about the site, `lang` is decided by the file's place.
const COMMON: [&str; 16] = [
    "title",
    "date",
    "draft",
    "summary",
    "image",
    "updated",
    "author",
    "slug",
    "aliases",
    "weight",
    "series_order",
    "noindex",
    "canonical",
    "template",
    "translation_key",
    "pdf",
];

/// A field of a form.
#[derive(Debug, Serialize)]
pub struct FormField {
    pub name: String,
    /// What it is called and what it is for, by language; under `""` if they
    /// are written in one only.
    pub label: BTreeMap<String, String>,
    pub description: BTreeMap<String, String>,
    #[serde(flatten)]
    pub input: Input,
    pub required: bool,
    pub default: Option<Value>,
    pub deprecated: Option<String>,
    /// From the schema of the page's collection, not a field every page has.
    pub own: bool,
}

/// What goes in a field.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Input {
    String {
        min: Option<usize>,
        max: Option<usize>,
        pattern: Option<String>,
    },
    Int {
        min: Option<i64>,
        max: Option<i64>,
    },
    Float {
        min: Option<f64>,
        max: Option<f64>,
    },
    Bool,
    Color,
    Url,
    Date,
    Datetime,
    Enum {
        options: Vec<String>,
    },
    Image,
    Markup,
    Page,
    /// A page of the collection.
    Collected {
        collection: String,
    },
    /// The name of an item of a data file.
    Item {
        options: Vec<String>,
    },
    List {
        items: Box<Input>,
        min: Option<usize>,
        max: Option<usize>,
    },
    Object {
        fields: Vec<FormField>,
    },
    /// Something a form has no control for.
    Other,
}

impl Site {
    /// The form of the page of the source file `path` (relative to the root);
    /// `None` if the site has no such page.
    pub fn form(&self, path: &Path) -> Option<Vec<FormField>> {
        let mut pages = self.content.pages.iter();
        let source = pages.find(|source| source.item.is_none() && source.path == path)?;
        let schema = collections::schema_of(&self.collection_defs, source);
        let mut own = schema.map_or_else(Vec::new, |(_, it)| self.fields(&it.schema));
        let taxonomies = self.config.taxonomies.keys().map(String::as_str);
        let mut form = Vec::new();
        for name in COMMON.into_iter().chain(taxonomies) {
            // The schema knows more about a field than typeset does.
            if let Some(i) = own.iter().position(|field| field.name == name) {
                form.push(own.remove(i));
                continue;
            }
            let text = || Input::String {
                min: None,
                max: None,
                pattern: None,
            };
            let input = match typeset_typst::frontmatter_kind(name) {
                Some(FrontmatterKind::Text) if name == "image" => Input::Image,
                Some(FrontmatterKind::Text) => text(),
                Some(FrontmatterKind::Date) => Input::Date,
                Some(FrontmatterKind::Bool) => Input::Bool,
                Some(FrontmatterKind::Int) => Input::Int {
                    min: None,
                    max: None,
                },
                Some(FrontmatterKind::TextList) | None => Input::List {
                    items: Box::new(text()),
                    min: None,
                    max: None,
                },
                Some(FrontmatterKind::Menu) => continue,
            };
            form.push(FormField {
                name: name.to_owned(),
                label: BTreeMap::new(),
                description: BTreeMap::new(),
                input,
                required: false,
                default: None,
                deprecated: None,
                own: false,
            });
        }
        form.append(&mut own);
        Some(form)
    }

    pub(crate) fn fields(&self, schema: &Schema) -> Vec<FormField> {
        let field = |(name, field): &(String, Field)| FormField {
            name: name.clone(),
            label: by_language(field.label.as_ref()),
            description: by_language(field.description.as_ref()),
            input: self.input(&field.kind),
            required: field.required,
            default: field.default.clone(),
            deprecated: field.deprecated.clone(),
            own: true,
        };
        schema.fields.iter().map(field).collect()
    }

    fn input(&self, kind: &Kind) -> Input {
        match kind {
            Kind::String { pattern, min, max } => Input::String {
                min: *min,
                max: *max,
                pattern: pattern.as_ref().map(|pattern| pattern.as_str().to_owned()),
            },
            Kind::Int { min, max } => Input::Int {
                min: *min,
                max: *max,
            },
            Kind::Float { min, max } => Input::Float {
                min: *min,
                max: *max,
            },
            Kind::Bool => Input::Bool,
            Kind::Color => Input::Color,
            Kind::Url => Input::Url,
            Kind::Date => Input::Date,
            Kind::Datetime => Input::Datetime,
            Kind::Enum(options) => Input::Enum {
                options: options.clone(),
            },
            Kind::Image => Input::Image,
            Kind::Markup => Input::Markup,
            Kind::Ref(Target::Page) => Input::Page,
            Kind::Ref(Target::Collection(name)) => Input::Collected {
                collection: name.clone(),
            },
            Kind::Ref(Target::Data { path, key }) => Input::Item {
                options: {
                    let names = self.data_files.names(path, key).unwrap_or_default();
                    let mut names: Vec<String> = names.into_iter().collect();
                    names.sort();
                    names
                },
            },
            Kind::List { items, min, max } => Input::List {
                items: Box::new(self.input(items)),
                min: *min,
                max: *max,
            },
            Kind::Object(schema) => Input::Object {
                fields: self.fields(schema),
            },
        }
    }
}

fn by_language(text: Option<&Text>) -> BTreeMap<String, String> {
    match text {
        None => BTreeMap::new(),
        Some(Text::One(text)) => BTreeMap::from([(String::new(), text.clone())]),
        Some(Text::PerLang(texts)) => texts.clone(),
    }
}
