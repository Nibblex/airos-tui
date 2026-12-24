//! What Python makes of a field of a status, whatever the antenna answers there (AD-48), with its
//! errors.

use std::borrow::Cow;
use std::sync::LazyLock;

use airos_tui_core_config::port::config::dict;
use airos_tui_core_config::port::py::{self, Kind};
pub use airos_tui_device_services::port::value::{Fields, item};
use serde_json::Value;

static NONE: Value = Value::Null;
static EMPTY: LazyLock<Fields> = LazyLock::new(Fields::new);

/// `fields.get(key)`: null where it is missing.
pub fn get<'a>(fields: &'a Fields, key: &str) -> &'a Value {
    fields.get(key).unwrap_or(&NONE)
}

/// `fields.get(key)`, if it is truthy.
pub fn some<'a>(fields: &'a Fields, key: &str) -> Option<&'a Value> {
    fields.get(key).filter(|value| py::truthy(value))
}

/// `(fields.get(key) or {})`, whose `get` the Python calls.
pub fn part<'a>(fields: &'a Fields, key: &str) -> Result<&'a Fields, String> {
    some(fields, key).map_or(Ok(&*EMPTY), dict)
}

/// `str(fields.get(key) or "")`.
pub fn text(fields: &Fields, key: &str) -> String {
    some(fields, key).map(py::py_str).unwrap_or_default()
}

/// `value.strip()`.
pub fn strip(value: &Value) -> Result<&str, String> {
    value.as_str().map(py::py_strip).ok_or_else(|| {
        let kind = py::py_type(value);
        format!("AttributeError: '{kind}' object has no attribute 'strip'")
    })
}

/// What a `for` goes over in `fields.get(key) or []`: a text gives its characters, and a dict its
/// keys.
pub fn each<'a>(fields: &'a Fields, key: &str) -> Result<Cow<'a, [Value]>, String> {
    let Some(value) = some(fields, key) else {
        return Ok(Cow::Borrowed(&[]));
    };
    Ok(match py::kind(value) {
        Kind::List(items) => Cow::Borrowed(items),
        Kind::Str(text) => text.chars().map(|c| c.to_string().into()).collect(),
        Kind::Dict(fields) => fields.keys().map(|key| key.as_str().into()).collect(),
        _ => {
            let kind = py::py_type(value);
            return Err(format!("TypeError: '{kind}' object is not iterable"));
        }
    })
}

/// `value in a_dict`: Python looks for no list and no dict there.
pub fn hashable(value: &Value) -> Result<&Value, String> {
    match py::kind(value) {
        Kind::List(_) | Kind::Dict(_) => {
            let kind = py::py_type(value);
            Err(format!(
                "TypeError: cannot use '{kind}' as a dict key (unhashable type: '{kind}')"
            ))
        }
        _ => Ok(value),
    }
}
