//! The Rust port of `airos_tui/device/limits.py`.
//!
//! This file holds only the 6 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The limits and the checks are in `port/limits.rs`,
//! the channels in `port/regdomain.rs`, and `port/bridge.rs` writes what the exports give back as
//! the bridge carries it. What stays in Python behind the bindings, `Channel`, `DeviceLimits`,
//! `parse_regdomain_v8` and `parse_regdomain_v6`, `tests/limits.rs` compares with the Python's
//! (AD-37), and so `check_config` and `new_problems` with limits.
//!
//! A configuration and a board cross as plain dicts (AD-36); `check_config` and `new_problems`
//! are recorded with no limits.

#![forbid(unsafe_code)]

pub mod bridge;
pub mod limits;
pub mod regdomain;

use airos_tui_core_config::port::config::{Config, dict};
use bridge::{antenna, no_limits, problems, tuple};
use serde_json::{Value, json};

/// Port of `parse_kv` (`airos_tui/device/limits.py`).
pub fn parse_kv(text: String) -> Result<Value, String> {
    Ok(Value::Object(limits::parse_kv(&text)))
}

/// Port of `_sample` (`airos_tui/device/limits.py`).
///
/// `n` defaults to `6` in the source.
pub fn _sample(values: Vec<i64>, n: i64) -> Result<String, String> {
    limits::sample(&values, n)
}

/// Port of `board_antennas` (`airos_tui/device/limits.py`).
pub fn board_antennas(board: Value) -> Result<Vec<Value>, String> {
    let found = limits::board_antennas(dict(&board)?)?;
    Ok(found.into_iter().map(antenna).collect())
}

/// Port of `v6_active_antenna` (`airos_tui/device/limits.py`).
pub fn v6_active_antenna(cfg: Value, board: Value) -> Result<Value, String> {
    // (the Python reads the board first)
    let board = dict(&board)?;
    let (id, gain) = limits::v6_active_antenna(&Config::from_value(&cfg)?, board)?;
    Ok(tuple(json!([id, gain])))
}

/// Port of `check_config` (`airos_tui/device/limits.py`), with the recording's limits: none.
pub fn check_config(cfg: Value, limits: Option<Value>) -> Result<Vec<Value>, String> {
    let cfg = Config::from_value(&cfg)?;
    no_limits(&cfg, limits.as_ref())?;
    Ok(problems(limits::check_config(&cfg, None)?))
}

/// Port of `new_problems` (`airos_tui/device/limits.py`), with the recording's limits: none.
pub fn new_problems(base: Value, cand: Value, limits: Option<Value>) -> Result<Vec<Value>, String> {
    let base = Config::from_value(&base)?;
    no_limits(&base, limits.as_ref())?;
    let cand = Config::from_value(&cand)?;
    Ok(problems(limits::new_problems(&base, &cand, None)?))
}
