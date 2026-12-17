//! The Rust port of `airos_tui/core/validation.py`.
//!
//! This file holds only the 4 recorded exports, thin over `port/validation.rs`: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). `Problem` and `QuickSetting` stay in Python behind
//! the bindings: `tests/quick.rs` proves the port of the quick settings (AD-37), and
//! `device-network`'s recording has the problems.

#![forbid(unsafe_code)]

pub mod validation;

/// Port of `_v_hostname` (`airos_tui/core/validation.py`).
pub fn _v_hostname(v: String) -> Result<Option<String>, String> {
    Ok(validation::v_hostname(&v))
}

/// Port of `_v_ssid` (`airos_tui/core/validation.py`).
pub fn _v_ssid(v: String) -> Result<Option<String>, String> {
    Ok(validation::v_ssid(&v))
}

/// Port of `_is_netmask` (`airos_tui/core/validation.py`).
pub fn _is_netmask(value: String) -> Result<bool, String> {
    Ok(validation::is_netmask(&value))
}

/// Port of `validate_value` (`airos_tui/core/validation.py`).
///
/// `orig` defaults to `None` in the source.
pub fn validate_value(
    key: String,
    value: String,
    orig: Option<String>,
) -> Result<Option<String>, String> {
    validation::validate_value(&key, &value, orig.as_deref())
}
