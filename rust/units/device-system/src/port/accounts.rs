//! The System Accounts of the System page (airOS 8), and the user names that the first login of
//! airOS 6.3 and airOS 8's first setup take. The accounts are the Python's dict (`accounts` makes
//! it, and the page's form changes it), so that one with a key missing gives the Python's error.

use airos_tui_core_config::port::config::{Config, model_bool};
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Map, Value, json};

use super::text::{item, js_len, or_none};

/// A user's name, whole.
pub static USERNAME_RE: Pattern = Pattern::new(r"\A[A-Za-z0-9_][A-Za-z0-9_.-]*\z");
pub const USERNAME_MAX: usize = 64;
/// Its model's default.
pub const ADMIN_USER: &str = "ubnt";
/// The maxlength of the user's name in airOS 6.3's login page.
pub const V6_USERNAME_MAX: usize = 31;
/// The maxlength of the user and password fields of airOS 8's first setup.
pub const SETUP_FIELD_MAX: usize = 64;

/// The administrator's name and the read-only account (on, its name, and whether it has a password:
/// its roPassPresent).
pub fn accounts(cfg: &Config) -> Value {
    let name = |key: &str| cfg.get(key).filter(|name| !name.is_empty());
    json!({
        "admin": name("users.1.name").unwrap_or(ADMIN_USER),
        "ro": model_bool(cfg, "users.2.status", false),
        "ro_name": name("users.2.name").unwrap_or_default(),
        "ro_password": cfg.contains("users.2.password"),
    })
}

/// The message of a name past its field's length.
fn too_long(name: &str, longest: usize) -> Option<String> {
    let max = [("max", Arg::Num(longest.to_string()))];
    (js_len(name) > longest).then(|| tr("At most {max} characters.", &max))
}

/// The name in airOS 6.3's login page: not empty (its server; its page, trimmed) and 31 characters at
/// most (its field).
pub fn v6_username_problem(name: &str) -> Option<String> {
    if py::py_strip(name).is_empty() {
        return Some(tr("Username is required", &[]));
    }
    too_long(name, V6_USERNAME_MAX)
}

/// The name in airOS 8's first setup (LoginModelDefault): required, and its pattern.
pub fn setup_username_problem(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(tr("Username is required", &[]));
    }
    too_long(name, SETUP_FIELD_MAX).or_else(|| invalid(name))
}

/// The message of a name that its web's pattern does not take.
fn invalid(name: &str) -> Option<String> {
    (!USERNAME_RE.is_match(name)).then(|| tr("Invalid username.", &[]))
}

/// The message of a name that is empty, or not between 1 and 64 characters.
fn length_problem(name: &str, required: &str, length: &str) -> Option<String> {
    if py::py_strip(name).is_empty() {
        return Some(tr(required, &[]));
    }
    let ends = [
        ("low", Arg::Num("1".into())),
        ("high", Arg::Num(USERNAME_MAX.to_string())),
    ];
    (js_len(name) > USERNAME_MAX).then(|| tr(length, &ends))
}

/// The message of two accounts with one name.
fn same_name() -> Option<String> {
    Some(tr(
        "Read-Only and Administrator Account usernames should differ.",
        &[],
    ))
}

/// Its rules for the administrator's name (and, with the read-only account on, that both names
/// differ, which its web says on the read-only one).
pub fn admin_name_problem(name: &str, acc: &Map<String, Value>) -> Result<Option<String>, String> {
    let required = n_("Administrator Username is required");
    let length = n_(concat!(
        "Administrator Username must be between {low} and {high} ",
        "characters"
    ));
    let problem = length_problem(name, required, length).or_else(|| invalid(name));
    if problem.is_none() && py::truthy(item(acc, "ro")?) && item(acc, "ro_name")? == name {
        return Ok(same_name());
    }
    Ok(problem)
}

/// Its rules for the read-only account's name, while it is on (its label for it is the field's name:
/// "Read only user name").
pub fn ro_name_problem(name: &str, acc: &Map<String, Value>) -> Result<Option<String>, String> {
    let required = n_("Read only user name is required");
    let length = n_("Read only user name must be between {low} and {high} characters");
    let problem = length_problem(name, required, length);
    if problem.is_some() {
        return Ok(problem);
    }
    if item(acc, "admin")? == name {
        return Ok(same_name());
    }
    if !py::truthy(item(acc, "ro_password")?) {
        return Ok(Some(tr("Read-Only Account Password required.", &[])));
    }
    Ok(invalid(name))
}

/// What its model writes: both names, the read-only account's state and, always, its shell and ids.
pub fn plan_accounts(acc: &Map<String, Value>) -> Result<Value, String> {
    let (admin, ro_name) = (item(acc, "admin")?, or_none(item(acc, "ro_name")?));
    let on = py::truthy(item(acc, "ro")?);
    Ok(json!({
        "users.1.name": admin,
        "users.2.name": ro_name,
        "users.2.shell": "/bin/false",
        "users.2.gid": "100",
        "users.2.uid": "100",
        "users.2.status": if on { "enabled" } else { "disabled" },
    }))
}
