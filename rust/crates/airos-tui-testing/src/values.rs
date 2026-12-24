//! JSON values as the bridge writes them, a field of every kind, and configurations as JSON.

use serde_json::{Map, Value, json};

/// A float as the bridge writes it.
pub fn number(x: f64) -> Value {
    match x {
        _ if x.is_nan() => json!({"$num": "NaN"}),
        f64::INFINITY => json!({"$num": "Infinity"}),
        f64::NEG_INFINITY => json!({"$num": "-Infinity"}),
        _ if x == 0.0 && x.is_sign_negative() => json!({"$num": "-0"}),
        _ => x.into(),
    }
}

/// The entries of a configuration, or the changes of a plan, as pairs in their order; a deletion has
/// no text.
pub fn pairs<'a>(entries: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Value {
    let entries = entries.into_iter();
    entries.map(|(key, value)| json!([key, value])).collect()
}

/// `cfg`, a dict, with some keys changed, or deleted (`null`).
pub fn with(cfg: &Value, changes: Value) -> Value {
    let mut cfg = cfg.as_object().expect("a configuration").clone();
    for (key, value) in changes.as_object().expect("changes") {
        if value.is_null() {
            cfg.shift_remove(key);
        } else {
            cfg.insert(key.clone(), value.clone());
        }
    }
    Value::Object(cfg)
}

/// What a field may hold instead of what it should (E03-REQ-24.3), empty ones too, and the numbers
/// that Python's `json` also reads. `texts`, `numbers` and `field`, a dict's, are those that the
/// module under test looks for.
pub fn kinds(texts: &[&str], numbers: Value, field: &str) -> Vec<Value> {
    let mut kinds: Vec<Value> = [json!(null), json!(false), json!(true)].into();
    let texts = ["", "7", " 7.5 ", "x"].iter().chain(texts);
    kinds.extend(texts.map(|&text| Value::from(text)));
    kinds.extend(numbers.as_array().expect("numbers").iter().cloned());
    let rest = json!([
        [], [7], ["x"], [[7]], [{}], {}, {"x": 7}, { field: 7 }, {"$num": "NaN"},
        {"$num": "Infinity"}, {"$num": "-Infinity"}, {"$num": "-0"},
        {"$int": "123456789012345678901234567890"}, "nan", "inf",
    ]);
    kinds.extend(rest.as_array().expect("values").iter().cloned());
    kinds
}

/// `kinds`, and a list of several of them, for a module whose port has the nearest number of 64 bits
/// where Python keeps every digit (`docs/design.md`): without the one past them.
pub fn kinds_within_64_bits(texts: &[&str], numbers: Value, field: &str) -> Vec<Value> {
    let mut kinds = kinds(texts, numbers, field);
    kinds.push(json!([1, 2, "3", null]));
    kinds.retain(|kind| kind.get("$int").is_none());
    kinds
}

/// Every place inside `value`, as a JSON pointer.
fn places(value: &Value) -> Vec<String> {
    let inner: Vec<(String, &Value)> = match value {
        Value::Array(items) => {
            let items = items.iter().enumerate();
            items.map(|(i, v)| (i.to_string(), v)).collect()
        }
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), v)).collect(),
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for (key, value) in inner {
        out.extend(places(value).iter().map(|place| format!("/{key}{place}")));
        out.push(format!("/{key}"));
    }
    out
}

/// `value` with each of its fields, alone, as each of `kinds` and missing: beside the field, by its
/// JSON pointer.
pub fn changed(value: &Value, kinds: &[Value]) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for place in places(value) {
        for kind in kinds {
            let mut other = value.clone();
            *other.pointer_mut(&place).expect("its field") = kind.clone();
            out.push((place.clone(), other));
        }
        let (parent, key) = place.rsplit_once('/').expect("a JSON pointer");
        let mut other = value.clone();
        let map: Option<&mut Map<_, _>> = other.pointer_mut(parent).and_then(Value::as_object_mut);
        if let Some(map) = map {
            map.shift_remove(key);
            out.push((place, other));
        }
    }
    out
}

/// `changed`, without the places.
pub fn every(value: &Value, kinds: &[Value]) -> Vec<Value> {
    let changes = changed(value, kinds).into_iter();
    changes.map(|(_, value)| value).collect()
}
