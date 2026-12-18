//! What `port.rs`'s exports give back, as the bridge carries the Python's: a tuple, an antenna's
//! dict and the `Problem`s; and the `limits` that the recording gives.

use airos_tui_core_config::port::config::{Config, INT_RE};
use airos_tui_core_config::port::py;
use airos_tui_core_validation::port::validation::{Level, Problem};
use serde_json::{Value, json};

use super::limits::Antenna;

/// A tuple of the bridge.
pub fn tuple(items: Value) -> Value {
    json!({ "$tuple": items })
}

/// An antenna, with `board_antennas`' keys in its order.
pub fn antenna(a: Antenna) -> Value {
    json!({"id": a.id, "name": a.name, "gain": a.gain, "builtin": a.builtin, "band": a.band})
}

/// Each `Problem` as the bridge's tuple.
pub fn problems(found: Vec<Problem>) -> Vec<Value> {
    let tuple = |Problem { level, key, msg }| {
        let level = if level == Level::Error {
            "error"
        } else {
            "warning"
        };
        tuple(json!([level, key, msg]))
    };
    found.into_iter().map(tuple).collect()
}

/// The recording's `limits`: none where it is falsy; for anything else, Python's error at the
/// first method that `check_config` calls on it, which no `DeviceLimits` is here. `int()` of the
/// power comes before it, and its error first.
pub fn no_limits(cfg: &Config, limits: Option<&Value>) -> Result<(), String> {
    let Some(limits) = limits.filter(|limits| py::truthy(limits)) else {
        return Ok(());
    };
    let power = cfg.get("radio.1.txpower").filter(|raw| !raw.is_empty());
    if let Some(raw) = power.filter(|raw| INT_RE.is_match(raw)) {
        py::int_str(raw)?;
    }
    let method = if power.is_some() {
        "power_limit"
    } else {
        "freq_problems"
    };
    let kind = py::py_type(limits);
    Err(format!(
        "AttributeError: '{kind}' object has no attribute '{method}'"
    ))
}
