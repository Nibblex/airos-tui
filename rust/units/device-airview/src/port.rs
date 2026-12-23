//! The Rust port of `airos_tui/device/airview.py`.
//!
//! This file holds only the 9 recorded exports, thin over the modules below: `rust-anything refresh`
//! binds every `pub fn` here (AD-24). What a read says and what its web computes with it are in
//! `port/data.rs`, the views in text in `port/views.rs`, its state, its messages and its reading loop
//! in `port/session.rs`, and Python's numbers in `port/num.rs`.
//!
//! `AirviewData`, `AirviewSession` and the five functions that take one of them stay in Python behind
//! the bindings, and `tests/airview.rs` compares them with the Python's (AD-57), and the constants.

#![forbid(unsafe_code)]

pub mod data;
pub mod num;
pub mod session;
pub mod views;

use airos_tui_core_config::port::config::dict;
use airos_tui_core_config::port::py::finite;
use serde_json::Value;

/// Port of `airview_usable` (`airos_tui/device/airview.py`).
pub fn airview_usable(data: Value) -> Result<bool, String> {
    Ok(data::airview_usable(&data))
}

/// Port of `d3_ticks` (`airos_tui/device/airview.py`): ints when its step is one, as the Python's.
///
/// `count` defaults to `10` in the source.
pub fn d3_ticks(lo: f64, hi: f64, count: i64) -> Result<Vec<Value>, String> {
    let ticks = views::d3_ticks(lo.into(), hi.into(), count)?;
    Ok(ticks.into_iter().map(Value::from).collect())
}

/// Port of `power_legend` (`airos_tui/device/airview.py`).
pub fn power_legend() -> Result<String, String> {
    Ok(views::power_legend())
}

/// Port of `airview_state` (`airos_tui/device/airview.py`).
pub fn airview_state(status: Value) -> Result<f64, String> {
    session::airview_state(dict(&status)?)
}

/// Port of `airview_enabled` (`airos_tui/device/airview.py`).
pub fn airview_enabled(status: Value) -> Result<bool, String> {
    session::airview_enabled(dict(&status)?)
}

/// Port of `airview_running` (`airos_tui/device/airview.py`).
pub fn airview_running(status: Value) -> Result<bool, String> {
    session::airview_running(dict(&status)?)
}

/// Port of `seconds_to_hms` (`airos_tui/device/airview.py`).
pub fn seconds_to_hms(seconds: f64) -> Result<String, String> {
    // (`as` drops the decimals, and gives the nearest end past 64 bits)
    Ok(session::seconds_to_hms(finite(seconds)? as i64))
}

/// Port of `management_radio_text` (`airos_tui/device/airview.py`).
pub fn management_radio_text(status: Value) -> Result<String, String> {
    session::management_radio_text(dict(&status)?)
}

/// Port of `airview_off_text` (`airos_tui/device/airview.py`).
pub fn airview_off_text(status: Value) -> Result<String, String> {
    session::airview_off_text(dict(&status)?)
}
