//! The Python values that discovery's dicts hold as the bridge carries them: tuples and sets as
//! `{"$tuple": […]}` and `{"$set": […]}`, and what Python does with them (`bool()`, `list()`,
//! unpacking), with its errors.

use std::collections::BTreeSet;

use airos_tui_core_config::port::py::{self, Kind};
use serde_json::{Value, json};

/// A tuple of the bridge.
pub fn tuple(items: Value) -> Value {
    json!({ "$tuple": items })
}

/// A set of texts of the bridge, sorted.
pub fn set(items: BTreeSet<String>) -> Value {
    json!({ "$set": items.into_iter().collect::<Vec<_>>() })
}

/// The marker of a tuple or a set of the bridge, and its items.
fn marked(v: &Value) -> Option<(&'static str, &[Value])> {
    let Value::Object(map) = v else {
        return None;
    };
    match map.iter().next() {
        Some((key, Value::Array(items))) if map.len() == 1 && key == "$tuple" => {
            Some(("tuple", items.as_slice()))
        }
        Some((key, Value::Array(items))) if map.len() == 1 && key == "$set" => {
            Some(("set", items.as_slice()))
        }
        _ => None,
    }
}

/// The items of a list, a tuple or a set.
pub fn items(v: &Value) -> Option<&[Value]> {
    match v {
        Value::Array(items) => Some(items.as_slice()),
        _ => marked(v).map(|(_, items)| items),
    }
}

/// `type(v).__name__`.
pub fn type_name(v: &Value) -> &'static str {
    marked(v).map_or_else(|| py::py_type(v), |(name, _)| name)
}

/// `bool(v)`.
pub fn truthy(v: &Value) -> bool {
    items(v).map_or_else(|| py::truthy(v), |items| !items.is_empty())
}

/// `list(v)`: the items of a list, a tuple or a set, the chars of a text, the keys of a dict.
pub fn list(v: &Value) -> Result<Vec<Value>, String> {
    if let Some(items) = items(v) {
        return Ok(items.to_vec());
    }
    match py::kind(v) {
        Kind::Str(text) => Ok(text.chars().map(|c| c.to_string().into()).collect()),
        Kind::Dict(map) => Ok(map.keys().map(|key| key.as_str().into()).collect()),
        _ => Err(format!(
            "TypeError: '{}' object is not iterable",
            type_name(v)
        )),
    }
}

/// The `ValueError` of unpacking `got` values into `expected` names.
pub fn unpack_error(expected: usize, got: usize) -> String {
    let how = if got > expected {
        "too many"
    } else {
        "not enough"
    };
    format!("ValueError: {how} values to unpack (expected {expected}, got {got})")
}

/// `a, b, … = v`, for a list, a tuple or a set; another kind of value is an error of the port's
/// own, but for those that Python cannot unpack either.
pub fn unpack<const N: usize>(v: &Value) -> Result<[&Value; N], String> {
    let Some(items) = items(v) else {
        return Err(format!(
            "TypeError: cannot unpack non-iterable {} object",
            type_name(v)
        ));
    };
    match <&[Value; N]>::try_from(items) {
        Ok(items) => Ok(items.each_ref()),
        Err(_) => Err(unpack_error(N, items.len())),
    }
}

/// A set of texts (a device's MACs); another kind of value is an error of the port's own.
pub fn texts(v: &Value) -> Result<BTreeSet<String>, String> {
    let kind_error = |v: &Value| format!("TypeError: a set of texts, not {}", type_name(v));
    match marked(v) {
        Some(("set", items)) => (items.iter())
            .map(|item| {
                item.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| kind_error(item))
            })
            .collect(),
        _ => Err(kind_error(v)),
    }
}
