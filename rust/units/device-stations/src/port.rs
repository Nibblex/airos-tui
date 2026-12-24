//! The Rust port of `airos_tui/device/stations.py`.
//!
//! This file holds only the 5 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). `port/stations.rs` gives each station as data, with its
//! panel, and `port/text.rs` its rows in groups, with the names of `device-status`, which
//! `station_text` joins; the web's formats are in `port/formats.rs`. `tests/stations.rs` compares the
//! constant with the Python's, and `tests/rows.rs` the rows with the text.

#![forbid(unsafe_code)]

pub mod formats;
pub mod stations;
pub mod text;

use airos_tui_core_config::port::config::dict;
use serde_json::Value;
use stations::Station;

/// Port of `fmt_bps` (`airos_tui/device/stations.py`).
pub fn fmt_bps(bps: Option<f64>) -> Result<String, String> {
    formats::fmt_bps(bps)
}

/// Port of `fmt_elapsed` (`airos_tui/device/stations.py`).
pub fn fmt_elapsed(seconds: Value) -> Result<String, String> {
    formats::fmt_elapsed(&seconds)
}

/// Port of `link_potential` (`airos_tui/device/stations.py`).
pub fn link_potential(sta: Value) -> Result<String, String> {
    formats::link_potential(dict(&sta)?)
}

/// Port of `station_rows` (`airos_tui/device/stations.py`).
///
/// `before` and `seconds` default to `None` in the source.
pub fn station_rows(
    status: Value,
    before: Option<Value>,
    seconds: Option<f64>,
) -> Result<Vec<Value>, String> {
    let before = before.as_ref().map(dict).transpose()?;
    let before = before.map(stations::earlier).unwrap_or_default();
    let rows = stations::stations(dict(&status)?, &before, seconds)?;
    Ok(rows.iter().map(Station::to_value).collect())
}

/// Port of `station_text` (`airos_tui/device/stations.py`), of a row of `station_rows`.
pub fn station_text(row: Value) -> Result<String, String> {
    text::station_text(&Station::from_value(dict(&row)?)?)
}
