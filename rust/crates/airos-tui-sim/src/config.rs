//! A device's configuration: the `key=value` lines of its `system.cfg`, read and written by
//! `sim-cfgfile`, how its keys are looked up, and its passwords, which its web masks and keeps.
//!
//! It is an `IndexMap`, as a Python dict: a key set again keeps its place, a new key goes last.

use std::sync::LazyLock;

use airos_tui_sim_cfgfile::port::cfg;
use airos_tui_sim_data::port::py;
use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value};

use crate::pytext::compiled;

/// A configuration: `key=value`, in the dict's order.
pub type Cfg = IndexMap<String, String>;

/// `parse_cfg(text)`, through `sim-cfgfile`.
pub fn parse_cfg(text: &str) -> Cfg {
    cfg::parse(text)
        .into_iter()
        .map(|(key, value)| {
            let value = match value {
                Value::String(text) => text,
                other => other.to_string(),
            };
            (key, value)
        })
        .collect()
}

/// `cfg_text(c)`, through `sim-cfgfile` (the map escaped as the bridge writes a dict).
pub fn cfg_text(c: &Cfg) -> Result<String, String> {
    let map: Map<String, Value> = c
        .iter()
        .map(|(key, value)| (key.clone(), Value::String(value.clone())))
        .collect();
    airos_tui_sim_cfgfile::port::cfg_text(py::escaped(map))
}

/// `PASSWORD_RE` (`data.py`, `^(users\.\d+\.password|mac-telnetd\.users\.\d+\.password)$`):
/// `re.match` from `\A`, `\d` Unicode's decimal digits, `$` also before one final newline.
static PASSWORD_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    compiled(r"\A(?:users\.\d+\.password|mac-telnetd\.users\.\d+\.password)\n?\z")
});

/// `PASSWORD_RE.match(key)`: `users.N.password` or `mac-telnetd.users.N.password`.
pub fn is_password_key(key: &str) -> bool {
    PASSWORD_RE.as_ref().is_some_and(|re| re.is_match(key))
}

/// `{k: ("-" if PASSWORD_RE.match(k) else v) for k, v in c.items()}`: its passwords masked.
pub fn masked(c: &Cfg) -> Cfg {
    c.iter()
        .map(|(k, v)| {
            let v = if is_password_key(k) { "-" } else { v };
            (k.clone(), v.to_owned())
        })
        .collect()
}

/// A password of `old` that `new` lacks is kept, as the web does.
pub(crate) fn keep_passwords(new: &mut Cfg, old: &Cfg) {
    for (k, v) in old {
        if is_password_key(k) && !new.contains_key(k) {
            new.insert(k.clone(), v.clone());
        }
    }
}

/// `re.fullmatch(rf"{prefix}(\d+){suffix}", key)`'s group: the Unicode decimal digits between.
pub(crate) fn numbered<'a>(key: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    let digits = key.strip_prefix(prefix)?.strip_suffix(suffix)?;
    let decimal = !digits.is_empty() && digits.chars().all(|c| py::py_decimal(c).is_some());
    decimal.then_some(digits)
}

/// `next(m for m in range(1, 9) if …)`-style lookups read `c.get(f"…{m}…")`.
pub(crate) fn get<'a>(c: &'a Cfg, key: &str) -> Option<&'a str> {
    c.get(key).map(String::as_str)
}

/// `c.get(key) or default`: the value when it is not empty.
pub(crate) fn get_or<'a>(c: &'a Cfg, key: &str, default: &'a str) -> &'a str {
    get(c, key).filter(|v| !v.is_empty()).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_compiles() {
        assert!(PASSWORD_RE.is_some());
    }

    #[test]
    fn password_keys_as_the_regex_matches_them() {
        for key in [
            "users.1.password",
            "mac-telnetd.users.12.password",
            "users.\u{661}.password",
        ] {
            assert!(is_password_key(key), "{key}");
        }
        assert!(is_password_key("users.1.password\n"));
        for key in [
            "users.password",
            "users.1.password\n\n",
            "xusers.1.password",
            "users.1.name",
        ] {
            assert!(!is_password_key(key), "{key}");
        }
    }
}
