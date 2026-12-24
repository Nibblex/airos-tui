//! SSH's authorized keys, as its dialog and its model take them (airOS 8).

use airos_tui_core_config::port::config::{Config, Updates};
use airos_tui_core_config::port::py::{self, Pattern};
use serde_json::{Value, json};

use super::value::{Fields, enabled, item};

/// Its `max_sshd_auth_keys`.
pub const MAX_SSH_KEYS: usize = 10;
/// Its key dialog's `_keyMaxSize`.
pub const SSH_KEY_FILE_MAX: usize = 1_048_576;

/// Its `_keyPattern`.
static SSH_KEY: Pattern = Pattern::new(r"\A(ssh-(?:rsa|dsa))\s+([A-Za-z0-9+/=]+)\s*([^\s]*)\n?\z");

/// Its authorized keys, `sshd.auth.key.1` to 10, the ones with a value (its model reads up to the 9th
/// only, so its web would lose a 10th one when saving: here it is kept).
pub fn ssh_keys(cfg: &Config) -> Vec<Value> {
    let key = |n: usize| {
        let some = |field| {
            let value = cfg.get(&format!("sshd.auth.key.{n}.{field}"));
            value.filter(|value| !value.is_empty())
        };
        some("value").map(|value| {
            json!({
                "value": value,
                "type": some("type").unwrap_or_default(),
                "comment": some("comment").unwrap_or_default(),
                "on": some("status").is_none_or(|status| status == "enabled"),
            })
        })
    };
    (1..=MAX_SSH_KEYS).filter_map(key).collect()
}

/// `re.split(r"\s*\n\s*", text)`, without the empty ones: the white space before the first line and
/// after the last one stays.
pub fn lines(text: &str) -> Vec<&str> {
    let last = text.matches('\n').count();
    let lines = text.split('\n').enumerate().map(|(i, line)| {
        let line = if i > 0 {
            line.trim_start_matches(py::py_isspace)
        } else {
            line
        };
        if i < last {
            line.trim_end_matches(py::py_isspace)
        } else {
            line
        }
    });
    lines.filter(|line| !line.is_empty()).collect()
}

/// The public keys of a file, as its dialog reads them: one per line, ssh-rsa (or ssh-dsa), the key
/// and a comment without spaces; `None` if a line is not one.
pub fn parse_ssh_keys(text: &str) -> Option<Vec<Value>> {
    let key = |line| {
        let found = SSH_KEY.captures(line)?;
        Some(json!({"type": found[1], "value": found[2], "comment": found[3], "on": true}))
    };
    lines(text).into_iter().map(key).collect()
}

/// Its dialog's `addUploadedKeys`: the new ones, but not those already there.
pub fn add_ssh_keys(keys: &[&Fields], new: &[&Fields]) -> Result<Vec<Fields>, String> {
    let mut out: Vec<Fields> = keys.iter().map(|&key| key.clone()).collect();
    for &key in new {
        let mut there = false;
        for old in &out {
            if item(old, "value")? == item(key, "value")? {
                there = true;
                break;
            }
        }
        if !there {
            out.push(key.clone());
        }
    }
    Ok(out)
}

/// A key as its dialog lists it: RSA or DSA, its start and end, its comment.
pub fn ssh_key_shown(key: &Fields) -> Result<String, String> {
    let value = item(key, "value")?;
    let Some(value) = value.as_str() else {
        let kind = py::py_type(value);
        return Err(format!("TypeError: object of type '{kind}' has no len()"));
    };
    let count = value.chars().count();
    let short = if count > 32 {
        let start: String = value.chars().take(16).collect();
        let end: String = value.chars().skip(count - 16).collect();
        format!("{start} … {end}")
    } else {
        value.to_owned()
    };
    let dss = key.get("type").is_some_and(|name| name == "ssh-dss");
    let kind = if dss { "DSA" } else { "RSA" };
    let comment = key.get("comment").filter(|comment| py::truthy(comment));
    let comment = comment.map(|comment| format!("  {}", py::py_str(comment)));
    Ok(format!("{kind}  {short}{}", comment.unwrap_or_default()))
}

/// What its model writes: the keys 1, 2, 3… (value, type, comment, status) and no other.
pub fn plan_ssh_keys(cfg: &Config, keys: &[&Fields]) -> Result<Updates, String> {
    let mut new = cfg.copy();
    let mine = |key: &&str| key.starts_with("sshd.auth.key.");
    for key in cfg.keys().filter(mine) {
        new.delete(key);
    }
    for (n, key) in (1..).zip(keys) {
        let on = key.get("on").is_none_or(py::truthy);
        let status = Value::from(enabled(on));
        let fields = [
            ("value", Some(item(key, "value")?)),
            ("type", key.get("type")),
            ("comment", key.get("comment")),
            ("status", Some(&status)),
        ];
        for (field, value) in fields {
            if let Some(value) = value.filter(|value| py::truthy(value)) {
                new.set(&format!("sshd.auth.key.{n}.{field}"), &py::py_str(value));
            }
        }
    }
    let changes = cfg.diff(&new).into_iter();
    let updates = changes.map(|(key, _, after)| (key.to_owned(), after.map(str::to_owned)));
    Ok(updates.collect())
}
