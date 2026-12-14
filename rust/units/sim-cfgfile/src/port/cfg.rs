//! system.cfg's map: what `parse_cfg` reads, and `cfg_text`'s items in Python's order. How the
//! bridge writes the map is `sim-data`'s `py::escaped` (AD-25).

use std::cmp::Ordering;

use airos_tui_sim_data::port::py;
use serde_json::{Map, Value};

/// `parse_cfg`'s dict: each line holding `=` (after dropping every `\r`), split at its first `=`,
/// the key stripped as `str.strip` does (`py_isspace`, U+001C to U+001F included), the value kept
/// whole. A key keeps its first place and takes its last value, as a Python dict's does. A line
/// holding `=` is never blank to `str.strip`, so the source's second test never fails.
pub fn parse(text: &str) -> Map<String, Value> {
    let mut cfg = Map::new();
    for line in text.replace('\r', "").split('\n') {
        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim_matches(py::py_isspace).to_owned();
            cfg.insert(key, Value::String(value.to_owned()));
        }
    }
    cfg
}

/// `cfg.items()`: a dict's keys and values, its text keys as `Value::String` and a `$dict`'s keys
/// as they come; anything but a dict (`py_type`) raises Python's `AttributeError`.
pub fn items(cfg: Value) -> Result<Vec<(Value, Value)>, String> {
    let kind = py::py_type(&cfg);
    if kind != "dict" {
        return Err(format!(
            "AttributeError: '{kind}' object has no attribute 'items'"
        ));
    }
    let texts = |map: Map<String, Value>| map.into_iter().map(|(k, v)| (Value::String(k), v));
    Ok(match cfg {
        Value::Object(map) if map.len() == 1 => match map.into_iter().next() {
            Some((key, Value::Array(pairs))) if key == "$dict" => pairs
                .into_iter()
                .filter_map(|pair| match pair {
                    Value::Array(pair) => <[Value; 2]>::try_from(pair).ok(),
                    _ => None,
                })
                .map(|[k, v]| (k, v))
                .collect(),
            Some((key, Value::Object(map))) if key == "$object" => texts(map).collect(),
            entry => entry
                .map(|(k, v)| (Value::String(k), v))
                .into_iter()
                .collect(),
        },
        Value::Object(map) => texts(map).collect(),
        _ => Vec::new(),
    })
}

/// Python's `<` between two keys, for the keys a caller sends: texts by code point (the order of
/// Rust's `str`), and ints within `i64`, bools (0 and 1) and floats by value. Everything else is
/// out of scope, as no caller sends it, and differs from Python:
/// - keys of mixed kinds, where Python's sort raises a `TypeError` at a pair that Timsort's
///   order picks, sort here as floats (a text as Rust reads it as one, else NaN);
/// - NaN keys, which Python's sort leaves where its comparisons happen to;
/// - tuple and bytes keys, which Python compares item by item, read as NaN here, so they tie
///   and keep their insertion order;
/// - an int beyond `i64` and an int against a float past 2^53 compare as `f64`, losing
///   precision where Python compares exactly.
pub fn order(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.cmp(b),
        _ => match (a.as_i64(), b.as_i64()) {
            (Some(a), Some(b)) => a.cmp(&b),
            _ => number(a).total_cmp(&number(b)),
        },
    }
}

/// A number key's value as a float: its `str()` read back (`$int` and `$num` included); NaN for
/// a key that does not read as one (a tuple's or a bytes' `str()`), see `order`.
fn number(key: &Value) -> f64 {
    key.as_bool()
        .map_or_else(|| py::py_str(key).parse().unwrap_or(f64::NAN), f64::from)
}
