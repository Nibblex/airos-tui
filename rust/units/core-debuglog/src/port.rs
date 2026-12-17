//! The Rust port of `airos_tui/core/debuglog.py`.
//!
//! This file holds only the 3 recorded exports, thin over `port/debuglog.rs`, and `port/bridge.rs`
//! reads what the bridge gives them: `rust-anything refresh` binds every `pub fn` here (AD-24). `start_debug`, `stop_debug`, `debugging` and
//! `debug_request`, which open and write `debug.log`, are `airos-tui-io`'s to port (AD-44).

#![forbid(unsafe_code)]

pub mod bridge;
pub mod debuglog;

use airos_tui_core_config::port::py;
use serde_json::Value;

/// Port of `hide_secrets` (`airos_tui/core/debuglog.py`).
pub fn hide_secrets(text: String) -> Result<String, String> {
    Ok(debuglog::hide_secrets(&text))
}

/// Port of `_headers` (`airos_tui/core/debuglog.py`): pairs, tuples or lists.
pub fn _headers(items: Value) -> Result<Vec<String>, String> {
    let Some(items) = items.as_array() else {
        let kind = py::py_type(&items);
        return Err(format!("TypeError: '{kind}' object is not iterable"));
    };
    let pairs = items
        .iter()
        .map(bridge::pair)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(debuglog::headers(pairs))
}

/// Port of `_body` (`airos_tui/core/debuglog.py`): a text, the bridge's mark of some bytes, or
/// nothing.
pub fn _body(data: Value, content_type: String) -> Result<String, String> {
    let bytes = match (&data, data.get("$bytes")) {
        (_, Some(Value::Array(bytes))) => {
            let byte = |b: &Value| b.as_u64().and_then(|b| u8::try_from(b).ok());
            let bytes: Option<Vec<u8>> = bytes.iter().map(byte).collect();
            bytes.ok_or("ValueError: bytes must be in range(0, 256)")?
        }
        (Value::String(text), _) => text.clone().into_bytes(),
        _ if !py::truthy(&data) => Vec::new(),
        _ => {
            let kind = py::py_type(&data);
            return Err(format!(
                "AttributeError: '{kind}' object has no attribute 'decode'"
            ));
        }
    };
    Ok(debuglog::body(&bytes, &content_type))
}
