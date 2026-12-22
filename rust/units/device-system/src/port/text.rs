//! A text as JavaScript sees it, one character per UTF-16 code unit (`_js` and `_js_len` of
//! `airos_tui/device/system.py`), and what the page reads of the bridge's dicts.

use airos_tui_core_config::port::{js, py};
use serde_json::{Map, Value};

/// `_js_len`: the length that JavaScript counts.
pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}

/// `map[key]`, or Python's `KeyError`.
pub fn item<'a>(map: &'a Map<String, Value>, key: &str) -> Result<&'a Value, String> {
    map.get(key).ok_or_else(|| format!("KeyError: '{key}'"))
}

/// `value or None`.
pub fn or_none(value: &Value) -> Value {
    Some(value)
        .filter(|value| py::truthy(value))
        .cloned()
        .unwrap_or_default()
}

/// A text, whose `method` the Python calls, or its error for a value of another kind.
pub fn text<'a>(value: &'a Value, method: &str) -> Result<&'a str, String> {
    value.as_str().ok_or_else(|| {
        let kind = py::py_type(value);
        format!("AttributeError: '{kind}' object has no attribute '{method}'")
    })
}

/// `_board_flag`: whether the board says 1 of `key`, as the web's `parseInt` reads it.
pub fn board_flag(board: &Map<String, Value>, key: &str) -> Result<bool, String> {
    let value = board.get(key).map(py::py_str).unwrap_or_default();
    Ok(js::js_parse_int(&value)? == Some(1))
}
