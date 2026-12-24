//! The ping watchdog (airOS 8: the PingWatchdogModel of its Services page).

use airos_tui_core_config::port::config::{
    Config, INT_RE, Updates, WEB_IPV4_RE, is_digits, model_bool,
};
use airos_tui_core_config::port::js::js_parse_int;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::{Value, json};

use super::value::{Fields, item, switch, typed, updates};

pub const PWDOG_SUPPORT: &str =
    "/bin/support /tmp/emerg /etc/persistent/emerg.supp emerg 0; reboot -f";
/// Startup Delay, seconds.
pub const PWDOG_DELAY: (i64, i64) = (20, 65535);
/// Failure Count To Reboot.
pub const PWDOG_FAILURES: (i64, i64) = (3, 15);

/// The watchdog as its web reads it (its model's load): a missing key keeps the model's default (off,
/// no address, 300 s, 300 s and 3 failures, without the support info).
pub fn watchdog_settings(cfg: &Config) -> Result<Value, String> {
    // (what is not a number stays as it is, to be seen)
    let number = |key, default: i64| match cfg.get(key) {
        None => Ok::<_, String>(json!(default)),
        Some(value) => Ok(js_parse_int(value)?.map_or(json!(value), |n| json!(n))),
    };
    Ok(json!({
        "on": model_bool(cfg, "pwdog.status", false),
        "host": cfg.get("pwdog.host").unwrap_or_default(),
        "interval": number("pwdog.period", 300)?,
        "delay": number("pwdog.delay", 300)?,
        "failures": number("pwdog.retry", 3)?,
        "support": cfg.get("pwdog.command").is_some_and(|command| !command.is_empty()),
    }))
}

/// `_whole`: whether `text` is a whole number between those two.
pub fn whole(text: &str, (low, high): (i64, i64)) -> Result<bool, String> {
    Ok(INT_RE.is_match(text) && (low..=high).contains(&py::py_int(text)?))
}

/// A message with the ends of a range.
pub fn between(message: &str, (low, high): (i64, i64)) -> String {
    let ends = [
        ("low", Arg::Num(low.to_string())),
        ("high", Arg::Num(high.to_string())),
    ];
    tr(message, &ends)
}

/// What the web says of a value of the watchdog, or `None`. Its rules only apply while it is on.
pub fn watchdog_problem(field: &str, value: &Value) -> Result<Option<String>, String> {
    let text = typed(value);
    let problem = match field {
        "host" if text.is_empty() => tr("IP Address to Ping is required", &[]),
        "host" if WEB_IPV4_RE.is_match(&text) => return Ok(None),
        "host" => tr("IP Address to Ping is invalid", &[]),
        // (its own message, for all its rules)
        "interval" if is_digits(&text) && py::py_int(&text)? >= 1 => return Ok(None),
        "interval" => tr("Ping Interval must be an integer greater than 0", &[]),
        "delay" if text.is_empty() => tr("Startup Delay is required", &[]),
        "delay" if whole(&text, PWDOG_DELAY)? => return Ok(None),
        "delay" => between(
            n_("Startup Delay must be between {low} and {high}"),
            PWDOG_DELAY,
        ),
        _ if text.is_empty() => tr("Failure Count To Reboot is required", &[]),
        _ if whole(&text, PWDOG_FAILURES)? => return Ok(None),
        _ => between(
            n_("Failure Count To Reboot must be between {low} and {high}"),
            PWDOG_FAILURES,
        ),
    };
    Ok(Some(problem))
}

/// The keys its web saves for the watchdog: all of them, the command only with "Save Support Info"
/// and, as its configuration leaves empty values out, the address only when there is one.
pub fn plan_watchdog(ws: &Fields) -> Result<Updates, String> {
    let kept = |key| {
        let value = item(ws, key)?;
        let none = value.is_null() || value == "";
        Ok::<_, String>((!none).then(|| py::py_str(value)))
    };
    let (on, host, interval) = (switch(ws, "on")?, kept("host")?, kept("interval")?);
    let (delay, failures) = (kept("delay")?, kept("failures")?);
    let support = py::truthy(item(ws, "support")?);
    Ok(updates([
        ("pwdog.status", on),
        ("pwdog.host", host),
        ("pwdog.period", interval),
        ("pwdog.delay", delay),
        ("pwdog.retry", failures),
        ("pwdog.command", support.then(|| PWDOG_SUPPORT.to_owned())),
    ]))
}
