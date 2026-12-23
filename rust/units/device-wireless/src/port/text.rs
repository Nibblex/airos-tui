//! What Python makes of a text, a number and a dict's field where Rust differs (AD-48), and the
//! fields of a state, read as `wireless.py` reads them.

use airos_tui_core_config::port::config::{Config, int};
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::repr::repr;
use serde_json::{Map, Value};

/// The page's state: a field each, in the Python's order.
pub type State = Map<String, Value>;

/// `text[start:end]`, by characters.
pub fn slice(text: &str, start: usize, end: usize) -> &str {
    let at = |n| (text.char_indices().nth(n)).map_or(text.len(), |(at, _)| at);
    text.get(at(start)..at(end)).unwrap_or_default()
}

/// `text[:-2]`.
pub fn but_two(text: &str) -> &str {
    let mut chars = text.chars();
    chars.next_back();
    chars.next_back();
    chars.as_str()
}

/// `",".join(map(str, items))`.
pub fn join(items: &[Value]) -> String {
    let items: Vec<String> = items.iter().map(py::py_str).collect();
    items.join(",")
}

/// `n / by`: the float nearest to the quotient of two ints, the second one more than 0. A float of `n`
/// first would round twice past 2^53.
pub fn quotient(n: i128, by: i64) -> f64 {
    let (size, by) = (n.unsigned_abs(), u128::from(by.unsigned_abs()));
    // (with all the bits it can have; what is left only says which way a half goes)
    let shift = size.leading_zeros().min(127);
    let (whole, rest) = ((size << shift) / by, (size << shift) % by);
    let bits = whole | u128::from(rest != 0);
    let near = bits as f64 / 2f64.powi(shift as i32); // (127 at most)
    if n < 0 { -near } else { near }
}

/// `_b`.
pub fn switch(on: bool) -> &'static str {
    if on { "enabled" } else { "disabled" }
}

/// `_uesc` of a text: undoes the HTML escaping of the web's forms, one after another.
pub fn uesc(text: &str) -> String {
    let pairs = [
        ("&amp;", "&"),
        ("&#x27;", "'"),
        ("&#x2F;", "/"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
    ];
    (pairs.iter()).fold(text.to_owned(), |text, (from, to)| text.replace(from, to))
}

/// `_uesc`: anything but a text stays as it is.
pub fn uesc_value(value: &Value) -> Value {
    value
        .as_str()
        .map_or_else(|| value.clone(), |text| uesc(text).into())
}

/// `state[key]`, or Python's `KeyError`.
pub fn field<'a>(state: &'a State, key: &str) -> Result<&'a Value, String> {
    (state.get(key)).ok_or_else(|| format!("KeyError: {}", repr(key)))
}

/// The error of a value of a kind that `wireless_state`, or board.info, never gives: the Python's is
/// that of the first thing that it does with it.
fn unlike(key: &str, value: &Value, expected: &str) -> String {
    let kind = py::py_type(value);
    format!("TypeError: {key} must be {expected}, not {kind}")
}

/// `state[key]` as a yes or no: any value is one.
pub fn yes(state: &State, key: &str) -> Result<bool, String> {
    Ok(py::truthy(field(state, key)?))
}

/// `state[key]`, a text.
pub fn text<'a>(state: &'a State, key: &str) -> Result<&'a str, String> {
    let value = field(state, key)?;
    value.as_str().ok_or_else(|| unlike(key, value, "a text"))
}

/// `state[key] or ""`, a text or `None`.
pub fn text_or_none<'a>(state: &'a State, key: &str) -> Result<&'a str, String> {
    match field(state, key)? {
        Value::Null => Ok(""),
        _ => text(state, key),
    }
}

/// `state[key]`, a whole number.
pub fn number(state: &State, key: &str) -> Result<i64, String> {
    let value = field(state, key)?;
    match py::kind(value) {
        Kind::Int(digits) => Ok(py::saturated(&digits)),
        _ => Err(unlike(key, value, "a whole number")),
    }
}

/// `state[key]`, a list.
pub fn list<'a>(state: &'a State, key: &str) -> Result<&'a [Value], String> {
    match field(state, key)? {
        Value::Array(items) => Ok(items),
        value => Err(unlike(key, value, "a list")),
    }
}

/// The rules of `state["acl_rules"]`, each a dict.
pub fn rules<'a>(state: &'a State) -> Result<Vec<&'a State>, String> {
    let rules = list(state, "acl_rules")?.iter();
    let rule = |rule: &'a Value| match rule {
        Value::Object(rule) => Ok(rule),
        _ => Err(unlike("acl_rules", rule, "a list of dicts")),
    };
    rules.map(rule).collect()
}

/// `rule.get(key) or ""`, a text or `None`.
pub fn rule_text<'a>(rule: &'a State, key: &str) -> Result<&'a str, String> {
    rule.get(key).map_or(Ok(""), |_| text_or_none(rule, key))
}

/// `available is None or width in available`, for a value of the bridge: an item of a list, a tuple or
/// a set, or a key of a dict. (A bool is 0 or 1, and no width is.)
pub fn offers(available: Option<&Value>, width: i64) -> Result<bool, String> {
    let same = |item: &Value| match py::kind(item) {
        Kind::Int(digits) => digits == width.to_string(),
        Kind::Float(x) => x.fract() == 0.0 && x as i128 == i128::from(width),
        _ => false,
    };
    let Some(available) = available else {
        return Ok(true);
    };
    let marked = |marker| available.get(marker).and_then(Value::as_array);
    if let Some(items) = marked("$set").or(marked("$tuple")) {
        return Ok(items.iter().any(same));
    }
    if let Some(pairs) = marked("$dict") {
        return Ok(pairs.iter().any(|pair| same(&pair[0])));
    }
    match py::kind(available) {
        Kind::None => Ok(true),
        Kind::List(items) => Ok(items.iter().any(same)),
        Kind::Dict(_) => Ok(false), // (its keys are texts)
        Kind::Str(_) => {
            Err("TypeError: 'in <string>' requires string as left operand, not int".to_owned())
        }
        _ => {
            let kind = py::py_type(available);
            Err(format!(
                "TypeError: argument of type '{kind}' is not a container or iterable"
            ))
        }
    }
}

/// `board.get(key) or ""`: board.info holds texts.
pub fn board_text<'a>(board: &'a State, key: &str) -> Result<&'a str, String> {
    rule_text(board, key)
}

/// `_int(board.get(key))`.
pub fn board_number(board: &State, key: &str) -> Result<Option<i64>, String> {
    board.get(key).map_or(Ok(None), int)
}

/// `_int(cfg.get(key))`: `None` for a text that is no whole number.
pub fn cfg_number(cfg: &Config, key: &str) -> Option<i64> {
    cfg.get(key).and_then(|text| py::py_int(text).ok())
}
