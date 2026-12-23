//! The Rust port of `airos_tui/device/wireless.py`.
//!
//! This file holds only the 18 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). What both webs share, with a change's keys, is in
//! `port/page.rs`, each web's page in `port/v8.rs` and `port/v6.rs`, the radio in `port/radio.rs`,
//! the checks in `port/checks.rs`, the tables in `port/tables.rs`, and `port/text.rs` has Python's
//! texts and the fields of a state.
//!
//! `wireless_save` and `plan_wireless`, which give a `Config` or what changes one, stay in Python
//! behind the bindings, and `tests/wireless.rs` compares them with the Python's (AD-37), and the
//! public constants. A configuration, a board and a state cross as plain dicts (AD-36).

#![forbid(unsafe_code)]

pub mod checks;
pub mod page;
pub mod radio;
pub mod tables;
pub mod text;
pub mod v6;
pub mod v8;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_device_limits::port::bridge::{antenna, tuple};
use serde_json::{Value, json};

/// Port of `wireless_supported` (`airos_tui/device/wireless.py`).
pub fn wireless_supported(flavor: Option<String>, board: Value) -> Result<bool, String> {
    radio::wireless_supported(flavor.as_deref(), dict(&board)?)
}

/// Port of `v8_bands` (`airos_tui/device/wireless.py`), a tuple of the bridge.
pub fn v8_bands(board: Value) -> Result<Value, String> {
    Ok(tuple(json!(radio::v8_bands(dict(&board)?)?)))
}

/// Port of `v8_modes` (`airos_tui/device/wireless.py`).
pub fn v8_modes(board: Value) -> Result<Vec<String>, String> {
    let modes = radio::v8_modes(dict(&board)?).into_iter();
    Ok(modes.map(str::to_owned).collect())
}

/// Port of `v8_antenna_choices` (`airos_tui/device/wireless.py`).
pub fn v8_antenna_choices(board: Value, ieee: String) -> Result<Vec<Value>, String> {
    let choices = radio::v8_antenna_choices(dict(&board)?, &ieee)?;
    Ok(choices.into_iter().map(antenna).collect())
}

/// Port of `v8_ieee_mode` (`airos_tui/device/wireless.py`).
pub fn v8_ieee_mode(st: Value, board: Value) -> Result<String, String> {
    radio::v8_ieee_mode(dict(&st)?, dict(&board)?)
}

/// Port of `v6_band_a` (`airos_tui/device/wireless.py`).
pub fn v6_band_a(cfg: Value, board: Value) -> Result<bool, String> {
    Ok(radio::v6_band_a(&Config::from_value(&cfg)?, dict(&board)?))
}

/// Port of `_v6_country` (`airos_tui/device/wireless.py`).
pub fn _v6_country(cfg: Value, board: Value) -> Result<i64, String> {
    radio::v6_country(&Config::from_value(&cfg)?, dict(&board)?)
}

/// Port of `v6_ack_timings` (`airos_tui/device/wireless.py`), a tuple of the bridge.
pub fn v6_ack_timings(mode: String, chanbw: i64, fast_clock: bool) -> Result<Value, String> {
    let timings = radio::v6_ack_timings(&mode, chanbw, fast_clock);
    Ok(tuple(json!(timings)))
}

/// Port of `v6_max_distance` (`airos_tui/device/wireless.py`).
pub fn v6_max_distance(st: Value, board: Value) -> Result<i64, String> {
    radio::v6_max_distance(dict(&st)?, dict(&board)?)
}

/// Port of `wireless_state` (`airos_tui/device/wireless.py`).
pub fn wireless_state(cfg: Value, flavor: Option<String>, board: Value) -> Result<Value, String> {
    let cfg = Config::from_value(&cfg)?;
    let st = page::wireless_state(&cfg, flavor.as_deref(), dict(&board)?)?;
    Ok(Value::Object(st))
}

/// Port of `_v6_page` (`airos_tui/device/wireless.py`).
pub fn _v6_page(key: String) -> Result<String, String> {
    Ok(page::v6_page(&key).to_owned())
}

/// Port of `ssid_problem` (`airos_tui/device/wireless.py`).
pub fn ssid_problem(value: String, flavor: Option<String>) -> Result<Option<String>, String> {
    Ok(page::ssid_problem(&value, flavor.as_deref()))
}

/// Port of `width_number` (`airos_tui/device/wireless.py`).
pub fn width_number(chanbw: i64) -> Result<String, String> {
    Ok(radio::width_number(chanbw))
}

/// Port of `_v_wpa_psk` (`airos_tui/device/wireless.py`).
pub fn _v_wpa_psk(value: String) -> Result<Option<String>, String> {
    Ok(checks::v_wpa_psk(&value.into()))
}

/// Port of `wireless_errors` (`airos_tui/device/wireless.py`).
pub fn wireless_errors(st: Value, board: Value) -> Result<Vec<String>, String> {
    checks::wireless_errors(dict(&st)?, dict(&board)?)
}

/// Port of `v8_widths` (`airos_tui/device/wireless.py`); `available` is a set of the bridge, or
/// whatever Python looks for a width in.
pub fn v8_widths(st: Value, board: Value, available: Option<Value>) -> Result<Vec<i64>, String> {
    let offers = |width| text::offers(available.as_ref(), width);
    radio::v8_widths(dict(&st)?, dict(&board)?, offers)
}

/// Port of `v8_station_widths` (`airos_tui/device/wireless.py`), with `v8_widths`' `available`.
pub fn v8_station_widths(
    st: Value,
    board: Value,
    available: Option<Value>,
) -> Result<Vec<i64>, String> {
    let offers = |width| text::offers(available.as_ref(), width);
    radio::v8_station_widths(dict(&st)?, dict(&board)?, offers)
}

/// Port of `v8_tdd_ratios` (`airos_tui/device/wireless.py`).
pub fn v8_tdd_ratios(duration: i64, width: i64) -> Result<Vec<i64>, String> {
    Ok(radio::v8_tdd_ratios(duration, width).to_vec())
}
