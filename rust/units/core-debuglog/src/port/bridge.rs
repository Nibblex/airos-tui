//! What the bridge gives `port.rs`'s exports, as their Python reads it.

use serde_json::Value;

/// `for k, value in …`: a header's name and its value.
pub fn pair(item: &Value) -> Result<(&str, &str), String> {
    let pair = item.get("$tuple").unwrap_or(item);
    match pair.as_array().map(Vec::as_slice).unwrap_or_default() {
        [Value::String(name), Value::String(value)] => Ok((name, value)),
        [_, _] => Err("TypeError: a header is two texts".to_owned()),
        other => Err(format!(
            "ValueError: {} values to unpack (expected 2, got {})",
            if other.len() < 2 {
                "not enough"
            } else {
                "too many"
            },
            other.len()
        )),
    }
}
