//! The Rust port of `airos_tui/core/config.py`.
//!
//! This file holds only the 22 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). system.cfg is in `port/config.rs`, JavaScript's
//! numbers in `port/js.rs` and Python's semantics in `port/py.rs`, for the program's other units
//! too (AD-34). `Config`, `_find` and `_merge` stay in Python behind the bindings, and
//! `tests/config.rs` proves their ports (AD-37). A configuration crosses as a plain dict (AD-36).

#![forbid(unsafe_code)]

pub mod config;
pub mod js;
pub mod py;

use config::Config;
use serde_json::{Value, json};

/// Port of `web_ipv6_ok` (`airos_tui/core/config.py`).
pub fn web_ipv6_ok(text: String) -> Result<bool, String> {
    Ok(config::web_ipv6_ok(&text))
}

/// Port of `looks_like_cfg` (`airos_tui/core/config.py`).
pub fn looks_like_cfg(text: String) -> Result<bool, String> {
    Ok(config::looks_like_cfg(&text))
}

/// Port of `_int` (`airos_tui/core/config.py`).
pub fn _int(value: Value) -> Result<Value, String> {
    Ok(json!(config::int(&value)?))
}

/// Port of `_fmt_countdown` (`airos_tui/core/config.py`).
pub fn _fmt_countdown(seconds: Value) -> Result<String, String> {
    config::fmt_countdown(&seconds)
}

/// Port of `_on` (`airos_tui/core/config.py`).
pub fn _on(cfg: Value, key: String) -> Result<bool, String> {
    Ok(config::on(&Config::from_value(&cfg)?, &key))
}

/// Port of `_indices` (`airos_tui/core/config.py`).
pub fn _indices(cfg: Value, prefix: String) -> Result<Vec<i64>, String> {
    config::indices(&Config::from_value(&cfg)?, &prefix)
}

/// Port of `_next_index` (`airos_tui/core/config.py`).
pub fn _next_index(cfg: Value, prefix: String) -> Result<i64, String> {
    config::next_index(&Config::from_value(&cfg)?, &prefix)
}

/// Port of `_has` (`airos_tui/core/config.py`).
pub fn _has(cfg: Value, prefix: String) -> Result<bool, String> {
    Ok(config::has(&Config::from_value(&cfg)?, &prefix))
}

/// Port of `_v8_on` (`airos_tui/core/config.py`).
pub fn _v8_on(cfg: Value, key: String) -> Result<bool, String> {
    Ok(config::v8_on(&Config::from_value(&cfg)?, &key))
}

/// Port of `_cfg_def` (`airos_tui/core/config.py`).
pub fn _cfg_def(cfg: Value, key: String, default: String) -> Result<String, String> {
    let cfg = Config::from_value(&cfg)?;
    Ok(config::cfg_def(&cfg, &key, &default).to_owned())
}

/// Port of `gen3` (`airos_tui/core/config.py`).
pub fn gen3(board: Value) -> Result<bool, String> {
    config::gen3(config::dict(&board)?)
}

/// Port of `_freqs` (`airos_tui/core/config.py`).
pub fn _freqs(text: Option<String>) -> Result<Vec<i64>, String> {
    Ok(config::freqs(text.as_deref()))
}

/// Port of `_model_bool` (`airos_tui/core/config.py`).
pub fn _model_bool(cfg: Value, key: String, default: bool) -> Result<bool, String> {
    let cfg = Config::from_value(&cfg)?;
    Ok(config::model_bool(&cfg, &key, default))
}

/// Port of `is_digits` (`airos_tui/core/config.py`): any value that is not a text is not.
pub fn is_digits(text: Value) -> Result<bool, String> {
    Ok(text.as_str().is_some_and(config::is_digits))
}

/// Port of `js_round` (`airos_tui/core/config.py`).
pub fn js_round(value: f64) -> Result<i64, String> {
    js::js_round(value)
}

/// Port of `js_to_fixed` (`airos_tui/core/config.py`), whose format refuses negative `digits`.
pub fn js_to_fixed(value: f64, digits: i64) -> Result<String, String> {
    let digits = usize::try_from(digits)
        .map_err(|_| "ValueError: Format specifier missing precision".to_owned())?;
    js::js_to_fixed(value, digits)
}

/// Port of `js_parse_int` (`airos_tui/core/config.py`).
pub fn js_parse_int(value: Value) -> Result<Option<i64>, String> {
    js::js_parse_int(&py::py_str(&value))
}

/// Port of `js_number` (`airos_tui/core/config.py`).
pub fn js_number(text: String) -> Result<f64, String> {
    js::js_number(&text)
}

/// Port of `js_int_like` (`airos_tui/core/config.py`).
pub fn js_int_like(text: String) -> Result<Option<i64>, String> {
    js::js_int_like(&text)
}

/// Port of `port_kind` (`airos_tui/core/config.py`).
pub fn port_kind(value: Value) -> Result<Option<String>, String> {
    Ok(js::port_kind(&py::py_str(&value))?.map(str::to_owned))
}

/// Port of `js_parse_float` (`airos_tui/core/config.py`).
pub fn js_parse_float(value: Value) -> Result<Option<f64>, String> {
    Ok(js::js_parse_float(&py::py_str(&value)))
}

/// Port of `js_str` (`airos_tui/core/config.py`).
pub fn js_str(value: Value) -> Result<String, String> {
    Ok(js::js_str(&value))
}
