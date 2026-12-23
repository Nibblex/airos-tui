//! What Python does with a value of any kind that an antenna may answer: `d[key]`, `d.get(key) or …`,
//! `for x in value`, `float()`, and the whole numbers that a user types.

use std::borrow::Cow;

use airos_tui_core_config::port::config::dict;
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value};

static NONE: Value = Value::Null;

/// The dicts of a list.
pub fn dicts(items: &[Value]) -> Result<Vec<&Map<String, Value>>, String> {
    items.iter().map(dict).collect()
}

/// A dict that the Python changes.
pub fn changed(v: &mut Value) -> Result<&mut Map<String, Value>, String> {
    let error = "TypeError: a dict was expected";
    v.as_object_mut().ok_or_else(|| error.to_owned())
}

/// `map[key]`, or Python's `KeyError`.
pub fn item<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    map.get(key).ok_or_else(|| format!("KeyError: '{key}'"))
}

/// `map.get(key)`: null where it is missing.
pub fn get<'a>(map: &'a Map<String, Value>, key: &str) -> &'a Value {
    map.get(key).unwrap_or(&NONE)
}

/// `map.get(key)`, if it is truthy.
pub fn some<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key).filter(|v| py::truthy(v))
}

/// `(map.get(key) or {})`, whose `get` the Python calls: none for an empty one.
pub fn part<'a>(
    map: &'a Map<String, Value>,
    key: &str,
) -> Result<Option<&'a Map<String, Value>>, String> {
    some(map, key).map(dict).transpose()
}

/// `str(map.get(key) or "")`.
pub fn text(map: &Map<String, Value>, key: &str) -> String {
    some(map, key).map(py::py_str).unwrap_or_default()
}

/// `map[key].lower()`.
pub fn lower(map: &Map<String, Value>, key: &str) -> Result<String, String> {
    let value = item(map, key)?;
    let error = || {
        let kind = py::py_type(value);
        format!("AttributeError: '{kind}' object has no attribute 'lower'")
    };
    value.as_str().map(str::to_lowercase).ok_or_else(error)
}

/// What a `for` goes over in `map.get(key) or []`: a text gives its characters, and a dict its keys.
pub fn each<'a>(map: &'a Map<String, Value>, key: &str) -> Result<Cow<'a, [Value]>, String> {
    let Some(value) = some(map, key) else {
        return Ok(Cow::Borrowed(&[]));
    };
    Ok(match py::kind(value) {
        Kind::List(items) => Cow::Borrowed(items),
        Kind::Str(text) => text.chars().map(|c| c.to_string().into()).collect(),
        Kind::Dict(map) => map.keys().map(|key| key.as_str().into()).collect(),
        _ => {
            let kind = py::py_type(value);
            return Err(format!("TypeError: '{kind}' object is not iterable"));
        }
    })
}

/// `float(v)`, with Python's errors.
pub fn float(v: &Value) -> Result<f64, String> {
    match py::kind(v) {
        Kind::Bool(on) => Ok(f64::from(u8::from(on))),
        Kind::Int(digits) => (digits.parse().ok().filter(|x: &f64| x.is_finite()))
            .ok_or_else(|| "OverflowError: int too large to convert to float".to_owned()),
        Kind::Float(x) => Ok(x),
        Kind::Str(text) => py::py_float(text).ok_or_else(|| {
            let text = repr(text);
            format!("ValueError: could not convert string to float: {text}")
        }),
        Kind::None | Kind::List(_) | Kind::Dict(_) => Err(format!(
            "TypeError: float() argument must be a string or a real number, not '{}'",
            py::py_type(v)
        )),
    }
}

/// `v` as a float, if it is a number, a bool among them: what Python counts with.
pub fn number(v: &Value) -> Result<Option<f64>, String> {
    match py::kind(v) {
        Kind::Bool(_) | Kind::Int(_) | Kind::Float(_) => float(v).map(Some),
        _ => Ok(None),
    }
}

/// `_whole_number`: the number that a text of the digits 0 to 9 writes. An error for more than 4,300
/// of them, as `int()`'s.
pub fn whole_number(text: &str) -> Result<Option<i64>, String> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(None);
    }
    py::py_int(text).map(Some)
}

/// `str(value).strip()`, what the user typed.
pub fn typed(value: &Value) -> String {
    py::py_strip(&py::py_str(value)).to_owned()
}
