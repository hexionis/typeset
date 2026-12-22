//! Writes new values into a data file or `site.toml` without touching the
//! rest of the text: comments, order, indentation and quotes stay where
//! nothing changed.
//!
//! The new contents are JSON, in full. Two marks in it say what JSON cannot:
//!
//! - `{"$date": "2026-12-24"}` is a date, where the format has them.
//! - `"$from": 2` in an item of a list says which item it was, so that it
//!   takes its comments along when it moves; `null` that it is a new one.
//!
//! TOML, JSON and CSV can be written. YAML cannot: nothing here could keep
//! its comments.

use serde_json::{Map, Value as Json};
use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, RawString, Table, Value};

/// The mark of a date.
pub const DATE: &str = "$date";

/// The mark of the item an item was.
pub const FROM: &str = "$from";

/// The formats that can be written, by extension.
pub const WRITABLE: [&str; 3] = ["toml", "json", "csv"];

/// `text`, a file with this extension, with `new` as its contents.
pub fn rewrite(extension: &str, text: &str, new: &Json) -> Result<String, String> {
    let written = write(extension, text, new)?;
    // Whatever was missed above, no wrong value gets into a file.
    let read = match extension {
        "toml" => read_toml(&written),
        "json" => serde_json::from_str(&written).ok(),
        _ => return Ok(written),
    };
    if read.is_some_and(|read| same(&read, new)) {
        Ok(written)
    } else {
        Err("the new values cannot be written into the file".into())
    }
}

fn write(extension: &str, text: &str, new: &Json) -> Result<String, String> {
    match extension {
        "toml" => rewrite_toml(text, &[], new),
        "json" => {
            let old = text.trim();
            let new = json_text(old, new, &indentation(text))?;
            let start = offset(text, old);
            let (before, after) = (&text[..start], &text[start + old.len()..]);
            Ok(format!("{before}{new}{after}"))
        }
        "csv" => csv_text(text, new),
        other => Err(format!(
            "a `.{other}` file cannot be written value by value"
        )),
    }
}

/// `text`, TOML, with `new` as the value at `path`. Tables on the way are
/// made if they are missing.
pub fn rewrite_toml(text: &str, path: &[&str], new: &Json) -> Result<String, String> {
    let mut document: DocumentMut = text
        .parse()
        .map_err(|err: toml_edit::TomlError| err.message().to_owned())?;
    let head = match path {
        [] => document
            .as_table()
            .iter()
            .find_map(|(name, item)| item.is_array_of_tables().then(|| name.to_owned())),
        _ => None,
    };
    let head = head.and_then(|name| take_head(&mut document, &name));
    let Some((name, folders)) = path.split_last() else {
        let new = new.as_object().ok_or("the file is a table")?;
        let is_table = |document: &DocumentMut, name: &str| {
            document.get(name).is_some_and(Item::is_table_like)
        };
        let added: Vec<&String> = new
            .keys()
            .filter(|name| !is_table(&document, name))
            .collect();
        update_table(document.as_table_mut(), new, false);
        for name in added {
            // A new section gets a header of its own.
            if is_table(&document, name)
                && let Some(item) = document.as_table_mut().remove(name)
                && let Ok(mut table) = item.into_table()
            {
                table.decor_mut().set_prefix("\n");
                document.insert(name, Item::Table(table));
            }
        }
        if let Some(head) = head {
            put_head(&mut document, &head);
        }
        return Ok(document.to_string());
    };
    let mut at: &mut dyn toml_edit::TableLike = document.as_table_mut();
    let mut in_line = false;
    for folder in folders {
        if !at.contains_key(folder) {
            let mut table = Table::new();
            table.set_implicit(true);
            at.insert(folder, Item::Table(table));
        }
        let item = at.get_mut(folder);
        in_line = item.as_ref().is_some_and(|item| item.is_inline_table());
        at = item
            .and_then(Item::as_table_like_mut)
            .ok_or_else(|| format!("`{folder}` is not a table"))?;
    }
    let mut one = Map::new();
    one.insert((*name).to_owned(), new.clone());
    let end = in_line.then(|| last_end(at));
    set_fields(at, &one, in_line);
    if let Some(end) = end {
        close(at, &end);
    }
    Ok(document.to_string())
}

/// The comment at the top of a file that starts with `[[name]]`, which is
/// about the file, not its first item: what is before the last empty line.
fn take_head(document: &mut DocumentMut, name: &str) -> Option<String> {
    let has_fields = document.iter().any(|(_, item)| item.is_value());
    let place = document.get(name)?.as_array_of_tables()?.get(0)?.position();
    let is_first = document.iter().all(|(_, item)| match item {
        Item::Table(table) => table.is_implicit() || table.position() >= place,
        Item::ArrayOfTables(tables) => tables.iter().all(|table| table.position() >= place),
        _ => true,
    });
    if has_fields || !is_first {
        return None;
    }
    let first = document
        .get_mut(name)?
        .as_array_of_tables_mut()?
        .get_mut(0)?;
    let before = raw(first.decor().prefix());
    let end = before.rfind("\n\n")? + 2;
    first.decor_mut().set_prefix(before[end..].to_owned());
    Some(before[..end].to_owned())
}

/// Puts it back above whatever is first now.
fn put_head(document: &mut DocumentMut, head: &str) {
    fn first<'a>(table: &'a mut Table, found: &mut Option<&'a mut Table>) {
        for (_, item) in table.iter_mut() {
            match item {
                Item::Table(table) => {
                    if !table.is_implicit() || !table.is_empty() {
                        keep(table, found);
                    }
                }
                Item::ArrayOfTables(tables) => {
                    if let Some(table) = tables.get_mut(0) {
                        keep(table, found);
                    }
                }
                _ => {}
            }
        }
    }
    fn keep<'a>(table: &'a mut Table, found: &mut Option<&'a mut Table>) {
        let place = |table: &Table| table.position().unwrap_or(isize::MAX);
        if found.as_deref().is_none_or(|it| place(table) < place(it)) {
            *found = Some(table);
        }
    }
    let field = document.iter().find(|(_, item)| item.is_value());
    if let Some(name) = field.map(|(name, _)| name.to_owned()) {
        if let Some(mut key) = document.key_mut(&name) {
            key.leaf_decor_mut().set_prefix(head);
        }
        return;
    }
    let mut found = None;
    first(document.as_table_mut(), &mut found);
    match found {
        Some(table) => {
            let own = raw(table.decor().prefix());
            let own = own.trim_start_matches('\n').to_owned();
            table.decor_mut().set_prefix(format!("{head}{own}"));
        }
        // Nothing is left but the comment.
        None => document.set_trailing(head.trim_end().to_owned() + "\n"),
    }
}

fn raw(text: Option<&RawString>) -> String {
    text.and_then(RawString::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The contents of a TOML file as JSON, in its order, with its dates marked.
pub fn read_toml(text: &str) -> Option<Json> {
    let document: DocumentMut = text.parse().ok()?;
    Some(json_of(document.as_item()))
}

fn json_of(item: &Item) -> Json {
    match item {
        Item::None => Json::Null,
        Item::Value(value) => json_of_value(value),
        Item::Table(table) => table
            .iter()
            .map(|(name, item)| (name.to_owned(), json_of(item)))
            .collect::<Map<_, _>>()
            .into(),
        Item::ArrayOfTables(tables) => tables
            .iter()
            .map(|table| {
                let fields = table.iter();
                let fields = fields.map(|(name, item)| (name.to_owned(), json_of(item)));
                Json::Object(fields.collect())
            })
            .collect(),
    }
}

fn json_of_value(value: &Value) -> Json {
    match value {
        Value::String(text) => text.value().as_str().into(),
        Value::Integer(number) => (*number.value()).into(),
        Value::Float(number) => {
            serde_json::Number::from_f64(*number.value()).map_or(Json::Null, Json::Number)
        }
        Value::Boolean(value) => (*value.value()).into(),
        Value::Datetime(date) => serde_json::json!({ DATE: date.value().to_string() }),
        Value::Array(items) => items.iter().map(json_of_value).collect(),
        Value::InlineTable(table) => table
            .iter()
            .map(|(name, value)| (name.to_owned(), json_of_value(value)))
            .collect::<Map<_, _>>()
            .into(),
    }
}

/// The text of a marked date.
fn date_of(value: &Json) -> Option<&str> {
    let fields = value.as_object().filter(|fields| fields.len() == 1)?;
    fields.get(DATE)?.as_str()
}

/// Whether two values say the same, whatever their marks. A form's time has
/// no seconds and its numbers no kinds.
fn same(old: &Json, new: &Json) -> bool {
    if date_of(old).is_some() || date_of(new).is_some() {
        let text = |value: &Json| date_of(value).or(value.as_str()).map(str::to_owned);
        return match (text(old), text(new)) {
            (Some(old), Some(new)) => {
                let old = old.replacen(' ', "T", 1);
                old == new || new.len() == 16 && old.starts_with(&new)
            }
            _ => false,
        };
    }
    match (old, new) {
        (Json::Number(old), Json::Number(new)) => old == new || old.as_f64() == new.as_f64(),
        (Json::Array(old), Json::Array(new)) => {
            old.len() == new.len() && old.iter().zip(new).all(|(old, new)| same(old, new))
        }
        (Json::Object(old), Json::Object(new)) => {
            let is_there = |(name, value): &(&String, &Json)| *name != FROM && !value.is_null();
            let count = |fields: &Map<String, Json>| fields.iter().filter(is_there).count();
            count(old) == count(new)
                && new
                    .iter()
                    .filter(is_there)
                    .all(|(name, new)| old.get(name).is_some_and(|old| same(old, new)))
        }
        _ => old == new,
    }
}

/// Which old item each new one was; every old one at most once.
fn origins(old: &[Json], new: &[Json]) -> Vec<Option<usize>> {
    let mut left: Vec<bool> = vec![true; old.len()];
    let mut take = |i: usize| left.get_mut(i).is_some_and(std::mem::take);
    let marked = |item: &Json| item.get(FROM).cloned();
    let mut found: Vec<Option<usize>> = new
        .iter()
        .map(|item| {
            let from = usize::try_from(marked(item)?.as_u64()?).ok()?;
            take(from).then_some(from)
        })
        .collect();
    if new.iter().any(|item| marked(item).is_some()) {
        return found;
    }
    // The same value, or what was in its place.
    for (found, item) in found.iter_mut().zip(new) {
        *found = (0..old.len()).find(|&i| same(&old[i], item) && take(i));
    }
    for (i, found) in found.iter_mut().enumerate() {
        if found.is_none() && take(i) {
            *found = Some(i);
        }
    }
    found
}

/// `in_line`: the table is, so what is new in it is too.
fn update_table(table: &mut dyn toml_edit::TableLike, new: &Map<String, Json>, in_line: bool) {
    let gone: Vec<String> = table
        .iter()
        .map(|(name, _)| name.to_owned())
        .filter(|name| new.get(name).is_none_or(Json::is_null))
        .collect();
    for name in gone {
        table.remove(&name);
    }
    set_fields(table, new, in_line);
}

fn set_fields(table: &mut dyn toml_edit::TableLike, new: &Map<String, Json>, in_line: bool) {
    for (name, new) in new {
        if name == FROM || new.is_null() {
            continue;
        }
        match table.get_mut(name) {
            Some(item) if !item.is_none() => {
                let was_tables = item.is_array_of_tables();
                update_item(item, new);
                if was_tables
                    && item.is_value()
                    && let Some(mut key) = table.key_mut(name)
                {
                    // `[[name]]` has nothing behind its name.
                    key.leaf_decor_mut().set_suffix(" ");
                }
            }
            _ => {
                if let Some(value) = toml_value(new, !in_line) {
                    table.insert(name, Item::Value(value));
                }
            }
        }
    }
}

/// What is between the last value of a table in one line and its `}`.
fn last_end(table: &dyn toml_edit::TableLike) -> String {
    let last = table.iter().last();
    let last = last.and_then(|(_, item)| item.as_value());
    last.map_or_else(|| " ".to_owned(), |last| raw(last.decor().suffix()))
}

/// Puts it behind the value that is the last one now.
fn close(table: &mut dyn toml_edit::TableLike, end: &str) {
    let count = table.iter().count();
    for (i, (_, item)) in table.iter_mut().enumerate() {
        if let Some(value) = item.as_value_mut() {
            if i + 1 == count {
                value.decor_mut().set_suffix(end);
            } else if raw(value.decor().suffix()) == end {
                value.decor_mut().set_suffix("");
            }
        }
    }
}

fn update_item(item: &mut Item, new: &Json) {
    if same(&json_of(item), new) {
        return;
    }
    match (&mut *item, new) {
        (Item::Table(table), Json::Object(fields)) if date_of(new).is_none() => {
            update_table(table, fields, false);
        }
        // Without a table, the list itself would be gone.
        (Item::ArrayOfTables(_), Json::Array(items)) if items.is_empty() => {
            *item = Item::Value(Array::new().into());
        }
        (Item::ArrayOfTables(tables), Json::Array(items)) => update_tables(tables, items),
        (Item::Value(value), _) => update_value(value, new),
        (item, _) => {
            if let Some(value) = toml_value(new, true) {
                *item = Item::Value(value);
            }
        }
    }
}

fn update_value(value: &mut Value, new: &Json) {
    if same(&json_of_value(value), new) {
        return;
    }
    match (&mut *value, new) {
        (Value::InlineTable(table), Json::Object(fields)) if date_of(new).is_none() => {
            let end = last_end(table);
            update_table(table, fields, true);
            return close(table, &end);
        }
        (Value::Array(array), Json::Array(items)) => return update_array(array, items),
        _ => {}
    }
    let Some(mut made) = toml_value(new, false) else {
        return;
    };
    match (&*value, date_of(new), new.as_f64()) {
        // It was written as a text, and stays one.
        (Value::String(_), Some(date), _) => made = date.into(),
        (Value::Float(_), _, Some(number)) => made = number.into(),
        _ => {}
    }
    *made.decor_mut() = value.decor().clone();
    *value = made;
}

/// The items of an array with what is written around them. A comment behind
/// an item's comma is in what comes before the next one.
fn update_array(array: &mut Array, new: &[Json]) {
    let old: Vec<Json> = array.iter().map(json_of_value).collect();
    let mut values: Vec<Value> = array.iter().cloned().collect();
    let count = values.len();
    let mut before: Vec<String> = Vec::with_capacity(count);
    let mut after = vec![String::new(); count];
    let split = |text: String| match text.find('\n') {
        Some(end) => (text[..end].to_owned(), text[end..].to_owned()),
        None => (String::new(), text),
    };
    for (i, value) in values.iter_mut().enumerate() {
        let (behind, own) = split(raw(value.decor().prefix()));
        if i > 0 {
            after[i - 1] = behind;
            before.push(own);
        } else {
            before.push(behind + &own);
        }
    }
    let had_comma = array.trailing_comma();
    let mut end = raw(Some(array.trailing()));
    if let Some(last) = values.last_mut() {
        if had_comma {
            let (behind, own) = split(end);
            after[count - 1] = behind;
            end = own;
        } else {
            let (behind, own) = split(raw(last.decor().suffix()));
            if own.contains('\n') {
                last.decor_mut().set_suffix("");
                after[count - 1] = behind;
                end = own + &end;
            }
        }
    }
    let in_lines = if count == 0 {
        new.iter()
            .any(|item| item.is_object() && date_of(item).is_none())
    } else {
        before.iter().any(|text| text.contains('\n'))
    };
    // What a new line starts with.
    let line = before
        .iter()
        .find_map(|text| Some(text[text.rfind('\n')?..].to_owned()))
        .unwrap_or_else(|| "\n  ".to_owned());
    if count == 0 && in_lines {
        "\n".clone_into(&mut end);
    }

    array.clear();
    let mut behind = String::new();
    for (i, (item, from)) in new.iter().zip(origins(&old, new)).enumerate() {
        let (mut value, own, next) = match from {
            Some(from) => {
                let mut value = values[from].clone();
                update_value(&mut value, item);
                (value, before[from].clone(), after[from].clone())
            }
            None => match toml_value(item, false) {
                Some(value) => (value, String::new(), String::new()),
                None => continue,
            },
        };
        let own = match (in_lines, i) {
            (true, _) if own.contains('\n') => own,
            (true, _) => format!("{line}{}", own.trim_start()),
            (false, 0) => before.first().cloned().unwrap_or_default(),
            (false, _) => " ".to_owned(),
        };
        value.decor_mut().set_prefix(behind + &own);
        if !in_lines {
            value.decor_mut().set_suffix("");
        }
        behind = next;
        array.push_formatted(value);
    }
    let is_empty = array.is_empty();
    // A comment behind the last item needs the comma.
    array.set_trailing_comma(
        !is_empty && (had_comma || in_lines && (count == 0 || !behind.is_empty())),
    );
    if !in_lines && count > 0 {
        end = end.trim_start().to_owned();
        if !had_comma {
            let suffix = values.last().map(|last| raw(last.decor().suffix()));
            if let (Some(suffix), Some(last)) = (suffix, array.iter_mut().last()) {
                last.decor_mut().set_suffix(suffix);
            }
        }
    }
    array.set_trailing(if is_empty {
        String::new()
    } else {
        behind + &end
    });
}

/// `[[name]]` tables: each keeps its comments; they stay together in the file.
fn update_tables(tables: &mut ArrayOfTables, new: &[Json]) {
    let old: Vec<Json> = json_of(&Item::ArrayOfTables(tables.clone()))
        .as_array()
        .cloned()
        .unwrap_or_default();
    let before: Vec<Table> = tables.iter().cloned().collect();
    let base = before.first().and_then(Table::position);
    tables.clear();
    for (item, from) in new.iter().zip(origins(&old, new)) {
        let Some(fields) = item.as_object() else {
            continue;
        };
        let mut table = match from {
            Some(from) => before[from].clone(),
            None => {
                let mut table = Table::new();
                table.decor_mut().set_prefix("\n");
                table
            }
        };
        update_table(&mut table, fields, false);
        // At one place, tables are written in the order of the list.
        place(&mut table, base);
        tables.push(table);
    }
    let is_apart = |table: &Table| raw(table.decor().prefix()).starts_with('\n');
    // An empty line between them, as there was above the ones that moved.
    for i in 1..tables.len() {
        if let Some(table) = tables.get_mut(i)
            && !is_apart(table)
        {
            let own = raw(table.decor().prefix());
            table.decor_mut().set_prefix(format!("\n{own}"));
        }
    }
    let was_close = before.first().is_some_and(|table| !is_apart(table));
    if was_close && let Some(table) = tables.get_mut(0) {
        let own = raw(table.decor().prefix());
        let own = own.trim_start_matches('\n').to_owned();
        table.decor_mut().set_prefix(own);
    }
}

/// Puts `table` and those in it at one place of the file.
fn place(table: &mut Table, at: Option<isize>) {
    table.set_position(at);
    for (_, item) in table.iter_mut() {
        match item {
            Item::Table(table) => place(table, at),
            Item::ArrayOfTables(tables) => tables.iter_mut().for_each(|table| place(table, at)),
            _ => {}
        }
    }
}

/// A new value; `None` for `null`, which TOML does not have. A list of tables
/// is written over several lines if there is room (`wide`).
fn toml_value(new: &Json, wide: bool) -> Option<Value> {
    if let Some(date) = date_of(new) {
        let full = if date.len() == 16 {
            format!("{date}:00")
        } else {
            date.to_owned()
        };
        return Some(match full.parse::<toml_edit::Datetime>() {
            Ok(date) => date.into(),
            Err(_) => date.into(),
        });
    }
    Some(match new {
        Json::Null => return None,
        Json::Bool(value) => (*value).into(),
        Json::Number(number) => match number.as_i64() {
            Some(number) => number.into(),
            None => number.as_f64()?.into(),
        },
        Json::String(text) => text.as_str().into(),
        Json::Array(items) => {
            let mut array = Array::new();
            if wide {
                update_array(&mut array, items);
            } else {
                array.extend(items.iter().filter_map(|item| toml_value(item, false)));
            }
            Value::Array(array)
        }
        Json::Object(fields) => {
            let mut table = InlineTable::new();
            for (name, value) in fields {
                if name != FROM
                    && let Some(value) = toml_value(value, false)
                {
                    table.insert(name, value);
                }
            }
            Value::InlineTable(table)
        }
    })
}

/// What a line below another is indented by.
fn indentation(text: &str) -> String {
    let line = text.lines().find(|line| line.starts_with([' ', '\t']));
    match line {
        Some(line) => line[..line.len() - line.trim_start().len()].to_owned(),
        None => "  ".to_owned(),
    }
}

/// Without the marks: as JSON has it.
fn plain(value: &Json) -> Json {
    if let Some(date) = date_of(value) {
        return date.into();
    }
    match value {
        Json::Array(items) => items.iter().map(plain).collect(),
        Json::Object(fields) => fields
            .iter()
            .filter(|(name, value)| *name != FROM && !value.is_null())
            .map(|(name, value)| (name.clone(), plain(value)))
            .collect::<Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

/// The value written as `old`, with `new` in it.
fn json_text(old: &str, new: &Json, step: &str) -> Result<String, String> {
    let value: Json = serde_json::from_str(old).map_err(|err| err.to_string())?;
    if same(&value, new) || value.is_null() && new.is_null() {
        return Ok(old.to_owned());
    }
    let new_text = |new: &Json, like: Option<&str>, around: &str| {
        let is_wide = like.map_or(old.contains('\n'), |like| like.contains('\n'));
        pretty(&plain(new), is_wide, around, step)
    };
    let parts: Vec<(Option<String>, &str)>;
    let made: Vec<(Option<String>, String)> = match (&value, new) {
        (Json::Array(items), Json::Array(new)) => {
            parts = json_parts(old);
            let around = line_start(old, &parts, step);
            new.iter()
                .zip(origins(items, new))
                .map(|(new, from)| {
                    Ok((
                        None,
                        match from {
                            Some(from) => json_text(parts[from].1, new, step)?,
                            None => new_text(new, parts.first().map(|part| part.1), &around),
                        },
                    ))
                })
                .collect::<Result<_, String>>()?
        }
        (Json::Object(fields), Json::Object(new_fields)) if date_of(new).is_none() => {
            parts = json_parts(old);
            let around = line_start(old, &parts, step);
            let is_there = |name: &str| {
                let was_null = fields.get(name).is_some_and(Json::is_null);
                let value = new_fields.get(name);
                value.is_some_and(|value| was_null || !value.is_null())
            };
            let kept = parts.iter().filter_map(|(name, raw)| {
                let name = name.as_ref().filter(|name| is_there(name))?;
                let text = json_text(raw, &new_fields[name], step);
                Some(text.map(|text| (Some(name.clone()), text)))
            });
            let added = new_fields
                .iter()
                .filter(|(name, value)| {
                    *name != FROM && !value.is_null() && !fields.contains_key(*name)
                })
                .map(|(name, value)| {
                    let text = new_text(value, Some(""), &around);
                    Ok((Some(name.clone()), text))
                });
            kept.chain(added).collect::<Result<_, String>>()?
        }
        _ => return Ok(plain(new).to_string()),
    };
    Ok(join(old, &parts, &made, step))
}

/// The entries of an object or a list as they are written. `text` is JSON
/// that was read already.
fn json_parts(text: &str) -> Vec<(Option<String>, &str)> {
    let mut parts = Vec::new();
    let mut name = None;
    let (mut depth, mut start) = (0, 1);
    let (mut in_text, mut escaped) = (false, false);
    for (i, byte) in text.bytes().enumerate() {
        if in_text {
            in_text = escaped || byte != b'"';
            escaped = !escaped && byte == b'\\';
            continue;
        }
        let ends = depth == 1 && matches!(byte, b',' | b']' | b'}');
        match byte {
            b'"' => in_text = true,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => depth -= 1,
            b':' if depth == 1 => {
                name = serde_json::from_str(text[start..i].trim()).ok();
                start = i + 1;
            }
            _ => {}
        }
        if ends {
            let part = text[start..i].trim();
            if !part.is_empty() {
                parts.push((name.take(), part));
            }
            start = i + 1;
        }
    }
    parts
}

/// Where the raw value `part`, a slice of `old`, starts in it.
fn offset(old: &str, part: &str) -> usize {
    part.as_ptr() as usize - old.as_ptr() as usize
}

/// What is between the opening bracket and the first entry.
fn opening<'a>(old: &'a str, parts: &[(Option<String>, &str)]) -> &'a str {
    let end = parts.first().map_or(1, |part| offset(old, part.1));
    let inside = &old[1..end];
    &inside[..inside.len() - inside.trim_start().len()]
}

/// The start of the lines the entries are on; `""` if they are on one.
fn line_start(old: &str, parts: &[(Option<String>, &str)], step: &str) -> String {
    let opening = opening(old, parts);
    match opening.rfind('\n') {
        Some(at) => opening[at + 1..].to_owned(),
        None if parts.is_empty() => step.to_owned(),
        None => String::new(),
    }
}

/// The entries `made` in the brackets of `old`, set apart as its own were.
fn join(
    old: &str,
    parts: &[(Option<String>, &str)],
    made: &[(Option<String>, String)],
    step: &str,
) -> String {
    let (open, close) = (&old[..1], &old[old.len() - 1..]);
    if made.is_empty() {
        return format!("{open}{close}");
    }
    let (before, end, between) = match (parts.first(), parts.last()) {
        (Some(_), Some(last)) => {
            let before = opening(old, parts);
            let end = &old[offset(old, last.1) + last.1.len()..old.len() - 1];
            let between = if before.is_empty() { " " } else { before };
            // `{ "a": 1, "b": 2 }`: one space, as inside the brackets.
            (before.to_owned(), end.to_owned(), between.to_owned())
        }
        _ => {
            let line = format!("\n{step}");
            (line.clone(), "\n".to_owned(), line)
        }
    };
    let entries: Vec<String> = made
        .iter()
        .map(|(name, value)| match name {
            Some(name) => format!("{}: {value}", Json::from(name.as_str())),
            None => value.clone(),
        })
        .collect();
    let between = format!(",{between}");
    format!("{open}{before}{}{end}{close}", entries.join(&between))
}

/// `value` over several lines, those after the first starting with `around`,
/// or on one.
fn pretty(value: &Json, wide: bool, around: &str, step: &str) -> String {
    let inside = format!("{around}{step}");
    let entries: Vec<String> = match value {
        Json::Array(items) => items
            .iter()
            .map(|item| pretty(item, wide && item.is_object(), &inside, step))
            .collect(),
        Json::Object(fields) => fields
            .iter()
            .map(|(name, value)| {
                let value = pretty(value, false, &inside, step);
                format!("{}: {value}", Json::from(name.as_str()))
            })
            .collect(),
        other => return other.to_string(),
    };
    let is_list = value.is_array();
    let (open, close) = if is_list { ("[", "]") } else { ("{", "}") };
    if entries.is_empty() {
        format!("{open}{close}")
    } else if wide {
        let entries = entries.join(&format!(",\n{inside}"));
        format!("{open}\n{inside}{entries}\n{around}{close}")
    } else if is_list {
        format!("[{}]", entries.join(", "))
    } else {
        format!("{{ {} }}", entries.join(", "))
    }
}

/// A CSV file with other rows. Rows that did not change stay as they are
/// written; columns cannot be added.
fn csv_text(text: &str, new: &Json) -> Result<String, String> {
    let new = new.as_array().ok_or("the file is a list of rows")?;
    let failed = |err: csv::Error| err.to_string();
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let names = reader.headers().map_err(failed)?.clone();
    let mut rows = Vec::new();
    let mut starts = Vec::new();
    for row in reader.records() {
        let row = row.map_err(failed)?;
        let at = row.position().map_or(0, csv::Position::byte);
        starts.push(usize::try_from(at).map_err(|err| err.to_string())?);
        rows.push(row);
    }
    // The reader is still at the end of the line before.
    let is_break = |at: &usize| matches!(text.as_bytes().get(*at), Some(b'\r' | b'\n'));
    let start = |i: usize| {
        let at = starts.get(i).copied().unwrap_or(text.len());
        at + (at..text.len()).take_while(is_break).count()
    };
    let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = text[..start(0)].to_owned();
    for item in new {
        if !out.ends_with('\n') {
            out += ending;
        }
        let from = item.get(FROM).and_then(Json::as_u64);
        let from = from.and_then(|from| usize::try_from(from).ok());
        let old = from.and_then(|from| Some((from, rows.get(from)?)));
        let mut changed = old.is_none();
        let cells: Vec<String> = names
            .iter()
            .enumerate()
            .map(|(column, name)| {
                let cell = cell_text(item.get(name).unwrap_or(&Json::Null));
                let was = old.and_then(|(_, row)| row.get(column));
                match was {
                    Some(was) if same_cell(was, &cell) => was.to_owned(),
                    _ => {
                        changed = true;
                        cell
                    }
                }
            })
            .collect();
        match old {
            Some((from, _)) if !changed => out += &text[start(from)..start(from + 1)],
            _ => {
                let mut writer = csv::WriterBuilder::new()
                    .terminator(csv::Terminator::Any(b'\n'))
                    .from_writer(Vec::new());
                writer.write_record(&cells).map_err(failed)?;
                let row = writer.into_inner().map_err(|err| err.to_string())?;
                let row = String::from_utf8(row).map_err(|err| err.to_string())?;
                out += row.strip_suffix('\n').unwrap_or(&row);
                out += ending;
            }
        }
    }
    Ok(out)
}

fn cell_text(value: &Json) -> String {
    match plain(value) {
        Json::Null => String::new(),
        Json::String(text) => text,
        other => other.to_string(),
    }
}

/// Whether a cell says the same: ` 05 ` is the number 5.
fn same_cell(was: &str, now: &str) -> bool {
    let number = |text: &str| text.trim().parse::<f64>().ok();
    let is_canonical = number(now).is_some_and(|it| it.to_string() == now);
    was == now
        || was.trim() == now && (is_canonical || matches!(now, "" | "true" | "false"))
        || is_canonical && number(was) == number(now)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const TEAM: &str = "\
# The team.
# Each has a page.

[[members]]
code = \"ada\" # the first
role = { tr = \"Yazar\", en = \"Writer\" }
joined = 2025-03-01

# He knows scripts.
[[members]]
code = 'can'
stars = 2.0
joined = 2026-01-10

[other]
x = 1
";

    #[test]
    fn new_sections_have_headers() {
        let text = "a = 1 # one\ntheme = \"x\"\n\n[b]\nc = 1\n";
        let new = json!({
            "a": 1, "b": { "c": 1 }, "d": { "e": 2 },
            "theme": { "name": "x", "options": { "f": true } },
        });
        assert_eq!(
            rewrite_toml(text, &[], &new).unwrap(),
            "a = 1 # one\n\n[b]\nc = 1\n\n[d]\ne = 2\n\n[theme]\nname = \"x\"\noptions = { f = true }\n"
        );
    }

    #[test]
    fn only_what_changed_is_written() {
        let same = read_toml(TEAM).unwrap();
        assert_eq!(rewrite("toml", TEAM, &same).unwrap(), TEAM);
        let mut new = same;
        new["members"][0]["role"]["en"] = "Author".into();
        new["members"][0]["joined"] = json!({ "$date": "2025-03-02" });
        new["members"][1]["stars"] = json!(3);
        let text = TEAM
            .replace("Writer", "Author")
            .replace("2025-03-01", "2025-03-02")
            .replace("2.0", "3.0");
        assert_eq!(rewrite("toml", TEAM, &new).unwrap(), text);
    }

    #[test]
    fn tables_move_with_their_comments() {
        let new = json!({
            "members": [
                { "$from": 1, "code": "can", "stars": 2, "joined": "2026-01-10" },
                { "$from": null, "code": "eda", "joined": { "$date": "2026-12-22" } },
                { "$from": 0, "code": "ada", "role": { "tr": "Yazar", "en": "Writer" },
                  "joined": "2025-03-01" },
            ],
            "other": { "x": 1 },
        });
        assert_eq!(
            rewrite("toml", TEAM, &new).unwrap(),
            "\
# The team.
# Each has a page.

# He knows scripts.
[[members]]
code = 'can'
stars = 2.0
joined = 2026-01-10

[[members]]
code = \"eda\"
joined = 2026-12-22

[[members]]
code = \"ada\" # the first
role = { tr = \"Yazar\", en = \"Writer\" }
joined = 2025-03-01

[other]
x = 1
"
        );
        let new = json!({ "members": [], "other": { "x": 1 } });
        let text = rewrite("toml", TEAM, &new).unwrap();
        assert_eq!(
            text,
            "# The team.\n# Each has a page.\n\nmembers = []\n\n[other]\nx = 1\n"
        );
    }

    #[test]
    fn arrays_move_with_their_comments() {
        let text = "\
[menu] # menus
main = [
  { title = \"A\", url = \"/a/\" }, # first
  # about b
  { title = \"B\", url = \"/b/\", children = [{ title = \"C\", url = \"/c/\" }] },
]
footer = [{ title = \"F\", url = \"/f/\" }]
";
        let item = |from: Option<usize>, title: &str, url: &str| json!({ "$from": from, "title": title, "url": url });
        let mut b = item(Some(1), "B", "/b/");
        b["children"] = json!([item(Some(0), "C", "/c/"), item(None, "D", "/d/")]);
        let new = json!([b, item(Some(0), "A", "/a/"), item(None, "E", "/e/")]);
        assert_eq!(
            rewrite_toml(text, &["menu", "main"], &new).unwrap(),
            "\
[menu] # menus
main = [
  # about b
  { title = \"B\", url = \"/b/\", children = [{ title = \"C\", url = \"/c/\" }, { title = \"D\", url = \"/d/\" }] },
  { title = \"A\", url = \"/a/\" }, # first
  { title = \"E\", url = \"/e/\" },
]
footer = [{ title = \"F\", url = \"/f/\" }]
"
        );
        let mut a = item(Some(0), "A", "/a/");
        a["children"] = json!([item(None, "D", "/d/")]);
        let written = rewrite_toml(text, &["menu", "main"], &json!([a])).unwrap();
        assert!(
            written.contains(
                "url = \"/a/\", children = [{ title = \"D\", url = \"/d/\" }] }, # first\n]"
            ),
            "{written}"
        );
        let new = json!([item(Some(0), "F", "/f/"), item(None, "G", "/g/")]);
        assert!(
            rewrite_toml(text, &["menu", "footer"], &new)
                .unwrap()
                .ends_with(
                    "footer = [{ title = \"F\", url = \"/f/\" }, { title = \"G\", url = \"/g/\" }]\n"
                )
        );
    }

    #[test]
    fn missing_tables_are_made() {
        let new = json!([{ "title": "A", "url": "/a/" }]);
        let text = rewrite_toml("title = \"T\"\n", &["lang", "en", "menu", "main"], &new).unwrap();
        assert_eq!(
            text,
            "title = \"T\"\n\n[lang.en.menu]\nmain = [\n  { title = \"A\", url = \"/a/\" },\n]\n"
        );
        let text = rewrite_toml(
            "[lang.en]\ntitle = \"T\"\n",
            &["lang", "en", "x"],
            &json!(1),
        );
        assert_eq!(text.unwrap(), "[lang.en]\ntitle = \"T\"\nx = 1\n");
    }

    #[test]
    fn json_keeps_its_shape() {
        let text = "{\n    \"list\": [\n        { \"a\": 1, \"b\": null },\n        { \"a\": 2.50 }\n    ],\n    \"n\": [1,2]\n}\n";
        let same: Json = serde_json::from_str(text).unwrap();
        assert_eq!(rewrite("json", text, &same).unwrap(), text);
        let new = json!({
            "list": [
                { "$from": 1, "a": 2.5 },
                { "$from": null, "a": 3, "at": { "$date": "2026-12-22" } },
                { "$from": 0, "a": 4, "b": null },
            ],
            "n": [1, 2, 3],
            "more": "x",
        });
        assert_eq!(
            rewrite("json", text, &new).unwrap(),
            "{\n    \"list\": [\n        { \"a\": 2.50 },\n        { \"a\": 3, \"at\": \"2026-12-22\" },\n        { \"a\": 4, \"b\": null }\n    ],\n    \"n\": [1, 2, 3],\n    \"more\": \"x\"\n}\n"
        );
        let text = "[\n  {\n    \"a\": 1\n  }\n]\n";
        let new = json!([{ "$from": 0, "a": 1 }, { "$from": null, "a": 2 }]);
        assert_eq!(
            rewrite("json", text, &new).unwrap(),
            "[\n  {\n    \"a\": 1\n  },\n  {\n    \"a\": 2\n  }\n]\n"
        );
        assert_eq!(
            rewrite("json", "[]\n", &json!([{ "$from": null, "a": 1 }])).unwrap(),
            "[\n  { \"a\": 1 }\n]\n"
        );
    }

    #[test]
    fn csv_rows_stay_as_written() {
        let text = "name,n\r\n\"Ada\",05\r\n\"a, b\",2\r\nlast,3";
        let new = json!([
            { "$from": 2, "name": "last", "n": 3 },
            { "$from": 0, "name": "Ada", "n": 5 },
            { "$from": 1, "name": "a, \"c\"", "n": 2 },
            { "$from": null, "name": "new", "n": null },
        ]);
        assert_eq!(
            rewrite("csv", text, &new).unwrap(),
            "name,n\r\nlast,3\r\n\"Ada\",05\r\n\"a, \"\"c\"\"\",2\r\nnew,\r\n"
        );
    }
}
