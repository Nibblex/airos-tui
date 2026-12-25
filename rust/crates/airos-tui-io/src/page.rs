//! What the page of an antenna holds: its JSON, as the Python's `_json` reads it, and a pattern
//! searched in its bytes.

use std::sync::OnceLock;

use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_device_client::port::json;
use regex::bytes::{Captures, Regex};
use serde_json::{Map, Value};

use crate::error::Error;
use crate::http::Answer;

/// `_json`: what a body holds, or none if it is no JSON.
pub fn json_of(body: &[u8]) -> Result<Option<Value>, Error> {
    json::decode(body).map_err(|error| Error::from_unit(&error))
}

/// The object that an answer holds, or none if it holds anything else.
pub fn object_of(answer: &Answer) -> Result<Option<Map<String, Value>>, Error> {
    Ok(json_of(&answer.body)?.and_then(dict))
}

/// A dict that `json_of` gives, out of the marker around one that reads like a marker; none for any
/// other value.
pub fn dict(value: Value) -> Option<Map<String, Value>> {
    if !matches!(py::kind(&value), Kind::Dict(_)) {
        return None;
    }
    let Value::Object(mut map) = value else {
        return None;
    };
    if map.len() == 1
        && let Some(Value::Object(inner)) = map.get_mut("$object")
    {
        return Some(std::mem::take(inner));
    }
    Some(map)
}

/// A pattern of Python's `re` on bytes, compiled at its first use: its `\d` and `\s` are ASCII's.
pub struct BytesPattern {
    text: &'static str,
    regex: OnceLock<Option<Regex>>,
}

impl BytesPattern {
    pub const fn new(text: &'static str) -> Self {
        let regex = OnceLock::new();
        Self { text, regex }
    }

    /// The groups of the first match.
    pub fn captures<'b>(&self, bytes: &'b [u8]) -> Option<Captures<'b>> {
        let compile = || {
            let regex = Regex::new(&format!("(?-u){}", self.text));
            debug_assert!(regex.is_ok(), "{regex:?}");
            regex.ok()
        };
        self.regex.get_or_init(compile).as_ref()?.captures(bytes)
    }
}
