//! UISP (airOS 8: the UnmsModel of its web and the switch in its header).

use airos_tui_core_config::port::config::{Config, dict, int};
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::html::unescape;
use serde_json::Value;

use super::value::Fields;

pub const UNMS_KEY_MIN: usize = 55;

/// The web's "unmsKey" pattern (wss://controller…), whole; its `\w` is of ASCII.
static UNMS_KEY: Pattern = Pattern::new(concat!(
    r"\A(?:(?:wss?://)[A-Za-z0-9_.-]+(?:\.[A-Za-z0-9_.-]+)+",
    r"[A-Za-z0-9_\-._~:/?#\[\]@!$&'()*+,;=.]+)\z"
));

/// The UISP key the device has (`unms.uri`), or "": "-" means none, as in its web.
pub fn unms_key(cfg: &Config) -> &str {
    let key = cfg.get("unms.uri").unwrap_or_default();
    if key == "-" { "" } else { key }
}

/// UISP management as its web shows it: on only with a key.
pub fn unms_on(cfg: &Config) -> bool {
    !unms_key(cfg).is_empty() && cfg.get("unms.status") == Some("enabled")
}

/// The key as its web shows it: the controller, without what follows "+" (its secret).
pub fn unms_key_shown(key: &str) -> Result<String, String> {
    unescape(key.split('+').next().unwrap_or_default())
}

/// What the web says of a UISP key, or `None`: required, at least 55 characters and the form
/// wss://controller…
pub fn unms_key_problem(key: &str) -> Option<String> {
    if py::py_strip(key).is_empty() {
        return Some(tr("UISP Key is required", &[]));
    }
    // (as JavaScript counts)
    if key.encode_utf16().count() < UNMS_KEY_MIN {
        let count = [("count", Arg::Num(UNMS_KEY_MIN.to_string()))];
        return Some(tr("UISP Key must be at least {count} characters", &count));
    }
    let valid = UNMS_KEY.is_match(key);
    (!valid).then(|| tr("UISP Key is invalid", &[]))
}

/// The connection to UISP, as its web's indicator says it (status.cgi: `unms.status`).
pub fn unms_state(status: &Fields) -> Result<String, String> {
    let unms = status.get("unms").and_then(|unms| dict(unms).ok());
    let field = |key| unms.and_then(|unms| unms.get(key));
    match field("status").map_or(Ok(None), int)? {
        Some(2) => {
            let text = tr("Connected", &[]);
            let stamp = field("timestamp").filter(|stamp| {
                let none = [Value::Null, Value::from(""), Value::from("-")];
                !none.contains(stamp)
            });
            Ok(match stamp.map(py::py_str) {
                Some(stamp) => format!("{text} ({stamp})"),
                None => text,
            })
        }
        Some(1) => Ok(tr("Connecting...", &[])),
        _ => Ok(tr("UISP not configured", &[])),
    }
}
