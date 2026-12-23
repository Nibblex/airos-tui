//! The Rust port of `airos_tui/device/tools.py`.
//!
//! This file holds only the 24 recorded exports, thin over the modules below: `rust-anything refresh`
//! binds every `pub fn` here (AD-24). Each tool of the web has its own: the antenna alignment in
//! `port/align.rs`, the site survey in `port/survey.rs`, the device discovery in `port/found.rs`, the
//! network ping and the traceroute in `port/network.rs`, and the speed test in `port/speedtest.rs`.
//! What Python does with a value of any kind is in `port/value.rs`. `tests/tools.rs` compares the
//! constants with the Python's.

#![forbid(unsafe_code)]

pub mod align;
pub mod found;
pub mod network;
pub mod speedtest;
pub mod survey;
pub mod value;

use airos_tui_core_config::port::config::dict;
use serde_json::{Value, json};
use value::{changed, dicts};

/// Port of `align_link` (`airos_tui/device/tools.py`).
///
/// `mac` defaults to `None` in the source.
pub fn align_link(
    status: Value,
    flavor: String,
    mac: Option<String>,
) -> Result<Option<Value>, String> {
    align::align_link(dict(&status)?, &flavor, mac.as_deref())
}

/// Port of `align_text` (`airos_tui/device/tools.py`), which changes `best`.
pub fn align_text(link: Option<Value>, best: &mut Value) -> Result<String, String> {
    let link = link.as_ref().map(dict).transpose()?;
    align::align_text(link, changed(best)?)
}

/// Port of `survey_aps` (`airos_tui/device/tools.py`).
pub fn survey_aps(data: Value) -> Result<Value, String> {
    let (scanning, aps) = survey::survey_aps(&data)?;
    Ok(json!({ "$tuple": [scanning, aps] }))
}

/// Port of `survey_selectable` (`airos_tui/device/tools.py`).
pub fn survey_selectable(
    ap: Value,
    status_chanbw: i64,
    modes: Vec<String>,
) -> Result<bool, String> {
    survey::survey_selectable(dict(&ap)?, status_chanbw, &modes)
}

/// Port of `survey_changes` (`airos_tui/device/tools.py`).
pub fn survey_changes(
    ap: Value,
    st: Value,
    status_chanbw: i64,
    modes: Vec<String>,
    lock: bool,
) -> Result<Value, String> {
    let changes = survey::survey_changes(dict(&ap)?, dict(&st)?, status_chanbw, &modes, lock)?;
    Ok(changes.into())
}

/// Port of `survey_frequency` (`airos_tui/device/tools.py`).
pub fn survey_frequency(ap: Value) -> Result<String, String> {
    survey::survey_frequency(dict(&ap)?)
}

/// Port of `found_mode` (`airos_tui/device/tools.py`).
pub fn found_mode(wmode: Value) -> Result<String, String> {
    Ok(found::found_mode(&wmode)?.to_owned())
}

/// Port of `found_addresses` (`airos_tui/device/tools.py`).
pub fn found_addresses(d: Value) -> Result<Vec<String>, String> {
    let addresses = found::found_addresses(dict(&d)?);
    Ok(addresses.into_iter().map(str::to_owned).collect())
}

/// Port of `merge_found` (`airos_tui/device/tools.py`), which changes `found`.
pub fn merge_found(found: &mut Value, devices: Vec<Value>) -> Result<(), String> {
    found::merge_found(changed(found)?, &devices)
}

/// Port of `found_list` (`airos_tui/device/tools.py`).
pub fn found_list(found: Value) -> Result<Vec<Value>, String> {
    let list = found::found_list(dict(&found)?)?;
    Ok(list.into_iter().cloned().collect())
}

/// Port of `found_line` (`airos_tui/device/tools.py`).
pub fn found_line(d: Value) -> Result<String, String> {
    found::found_line(dict(&d)?)
}

/// Port of `format_found` (`airos_tui/device/tools.py`).
pub fn format_found(d: Value) -> Result<String, String> {
    found::format_found(dict(&d)?)
}

/// Port of `valid_ip` (`airos_tui/device/tools.py`).
pub fn valid_ip(text: String) -> Result<bool, String> {
    Ok(network::valid_ip(&text))
}

/// Port of `ping_problem` (`airos_tui/device/tools.py`).
pub fn ping_problem(field: String, value: Value) -> Result<Option<String>, String> {
    network::ping_problem(&field, &value)
}

/// Port of `ping_stats` (`airos_tui/device/tools.py`).
pub fn ping_stats(results: Vec<Value>) -> Result<Value, String> {
    let s = network::ping_stats(&dicts(&results)?)?;
    Ok(
        json!({"sent": s.sent, "received": s.received, "loss": s.loss, "min": s.min, "max": s.max,
              "avg": s.avg}),
    )
}

/// Port of `ping_text` (`airos_tui/device/tools.py`).
pub fn ping_text(results: Vec<Value>) -> Result<String, String> {
    network::ping_text(&dicts(&results)?)
}

/// Port of `trace_problem` (`airos_tui/device/tools.py`).
pub fn trace_problem(value: Value) -> Result<Option<String>, String> {
    Ok(network::trace_problem(&value))
}

/// Port of `trace_row` (`airos_tui/device/tools.py`).
pub fn trace_row(res: Value) -> Result<Value, String> {
    network::trace_row(dict(&res)?)
}

/// Port of `trace_text` (`airos_tui/device/tools.py`).
///
/// `error` defaults to `None` in the source.
pub fn trace_text(rows: Vec<Value>, error: Option<String>) -> Result<String, String> {
    network::trace_text(&dicts(&rows)?, error.as_deref())
}

/// Port of `speedtest_problem` (`airos_tui/device/tools.py`).
pub fn speedtest_problem(field: String, value: Value) -> Result<Option<String>, String> {
    speedtest::speedtest_problem(&field, &value)
}

/// Port of `speedtest_values` (`airos_tui/device/tools.py`).
pub fn speedtest_values(res: Value, direction: String) -> Result<Value, String> {
    Ok(speedtest::speedtest_values(dict(&res)?, &direction)?.into())
}

/// Port of `speedtest_done` (`airos_tui/device/tools.py`).
pub fn speedtest_done(res: Value, duration: i64) -> Result<bool, String> {
    speedtest::speedtest_done(dict(&res)?, duration)
}

/// Port of `ms_to_time` (`airos_tui/device/tools.py`).
pub fn ms_to_time(ms: f64) -> Result<String, String> {
    speedtest::ms_to_time(ms)
}

/// Port of `speedtest_text` (`airos_tui/device/tools.py`).
pub fn speedtest_text(
    v: Value,
    direction: String,
    ping: Option<f64>,
    stage: String,
    elapsed_ms: f64,
) -> Result<String, String> {
    speedtest::speedtest_text(dict(&v)?, &direction, ping, &stage, elapsed_ms)
}
