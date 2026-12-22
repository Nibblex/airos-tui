//! The Rust port of `airos_tui/device/firmware.py`.
//!
//! This file holds only the 12 recorded exports, thin over `port/firmware.rs`: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The eight functions that reach the network or a file
//! stay in Python (C15's `stays_in_python`), and so do the module's nine public constants, which only
//! they and the firmware's screens read: E08 ports them. A configuration and a board cross as plain
//! dicts (AD-36).

#![forbid(unsafe_code)]

pub mod firmware;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_core_config::port::py;
use serde_json::Value;

/// Port of `fw_prefix` (`airos_tui/device/firmware.py`).
pub fn fw_prefix(full_version: String) -> Result<String, String> {
    Ok(firmware::fw_prefix(&full_version).to_owned())
}

/// Port of `fw_build` (`airos_tui/device/firmware.py`).
pub fn fw_build(full_version: String) -> Result<Option<String>, String> {
    Ok(firmware::fw_build(&full_version).map(str::to_owned))
}

/// Port of `fw_version` (`airos_tui/device/firmware.py`).
pub fn fw_version(full_version: String, fwversion: String) -> Result<String, String> {
    Ok(firmware::fw_version(&full_version, &fwversion))
}

/// Port of `update_check_on` (`airos_tui/device/firmware.py`).
pub fn update_check_on(cfg: Value) -> Result<bool, String> {
    Ok(firmware::update_check_on(&Config::from_value(&cfg)?))
}

/// Port of `fw_required` (`airos_tui/device/firmware.py`).
pub fn fw_required(board: Value) -> Result<String, String> {
    firmware::fw_required(dict(&board)?)
}

/// Port of `fw_compatible` (`airos_tui/device/firmware.py`).
pub fn fw_compatible(current: String, uploaded: String) -> Result<bool, String> {
    firmware::fw_compatible(&current, &uploaded)
}

/// Port of `fw_uploaded_text` (`airos_tui/device/firmware.py`).
pub fn fw_uploaded_text(
    version: String,
    third_party: bool,
    current: String,
    chanbw: Option<i64>,
) -> Result<String, String> {
    firmware::fw_uploaded_text(&version, third_party, &current, chanbw)
}

/// Port of `fw_error` (`airos_tui/device/firmware.py`).
pub fn fw_error(err: Value, prefix: String, board: Value) -> Result<String, String> {
    firmware::fw_error(&err, &prefix, dict(&board)?)
}

/// Port of `fmt_version` (`airos_tui/device/firmware.py`).
pub fn fmt_version(version: String) -> Result<Option<String>, String> {
    Ok(firmware::fmt_version(&version))
}

/// Port of `web_fw_version` (`airos_tui/device/firmware.py`): of any value, its `str()`, and of a
/// falsy one, none.
pub fn web_fw_version(text: Value) -> Result<String, String> {
    let text = if py::truthy(&text) {
        py::py_str(&text)
    } else {
        String::new()
    };
    Ok(firmware::web_fw_version(&text).to_owned())
}

/// Port of `update_query` (`airos_tui/device/firmware.py`).
pub fn update_query(board: Value, full_version: String, cfg: Value) -> Result<Value, String> {
    firmware::update_query(dict(&board)?, &full_version, &Config::from_value(&cfg)?)
}

/// Port of `has_update` (`airos_tui/device/firmware.py`).
pub fn has_update(info: Value) -> Result<bool, String> {
    Ok(firmware::has_update(dict(&info)?))
}
