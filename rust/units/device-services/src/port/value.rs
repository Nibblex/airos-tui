//! What Python makes of a page's fields and of what a user types (AD-48), and what the pages write
//! alike.

use airos_tui_core_config::port::config::{Updates, dict};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value};

/// What a page shows, or saves: a field each, in the Python's order.
pub type Fields = Map<String, Value>;

/// The dicts of a list.
pub fn dicts(items: &[Value]) -> Result<Vec<&Fields>, String> {
    items.iter().map(dict).collect()
}

/// `fields[key]`, or Python's `KeyError`.
pub fn item<'a>(fields: &'a Fields, key: &str) -> Result<&'a Value, String> {
    (fields.get(key)).ok_or_else(|| format!("KeyError: {}", repr(key)))
}

/// `"enabled" if fields[key] else "disabled"`.
pub fn switch(fields: &Fields, key: &str) -> Result<Option<String>, String> {
    let on = py::truthy(item(fields, key)?);
    Ok(Some(enabled(on).to_owned()))
}

/// How both webs write a yes or a no.
pub fn enabled(on: bool) -> &'static str {
    if on { "enabled" } else { "disabled" }
}

/// `fields[key]`, as a key of the configuration is saved: a text, or `None`, which deletes it.
pub fn saved(fields: &Fields, key: &str) -> Result<Option<String>, String> {
    let value = item(fields, key)?;
    let error = || {
        let kind = py::py_type(value);
        format!("TypeError: a configuration holds texts, and {key} is {kind}")
    };
    match value {
        Value::Null => Ok(None),
        _ => value
            .as_str()
            .map(|text| Some(text.to_owned()))
            .ok_or_else(error),
    }
}

/// `fields[key] or None`: an empty text is not saved either.
pub fn saved_or_none(fields: &Fields, key: &str) -> Result<Option<String>, String> {
    if py::truthy(item(fields, key)?) {
        saved(fields, key)
    } else {
        Ok(None)
    }
}

/// The changes of a plan, in order.
pub fn updates<const N: usize>(changes: [(&str, Option<String>); N]) -> Updates {
    let changes = changes.into_iter();
    changes
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

/// `str(value).strip()`, what the user typed.
pub fn typed(value: &Value) -> String {
    py::py_strip(&py::py_str(value)).to_owned()
}
