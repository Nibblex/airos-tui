//! The Rust port of `airos_simulator/cfgfile.py`: system.cfg as each web reads and writes it, and
//! this simulator's password hashes, with the password behind each.
//!
//! This file holds only the three recorded exports: `rust-anything refresh` binds every `pub fn`
//! here (AD-24). The map's reading and order live in `port/cfg.rs`, `SIM_PASSWORDS` in
//! `port/passwords.rs`; Python's `str()`, whitespace and the bridge's escape of a dict come from
//! `sim-data` (AD-25).

#![forbid(unsafe_code)]

pub mod cfg;
pub mod passwords;

use airos_tui_sim_data::port::py;
use md5::{Digest, Md5};
use serde_json::Value;

/// Port of `parse_cfg` (`airos_simulator/cfgfile.py:8`): `cfg::parse`'s map, as the bridge writes
/// a dict (`py::escaped`). A native caller takes `cfg::parse`'s map itself.
pub fn parse_cfg(text: String) -> Result<Value, String> {
    Ok(py::escaped(cfg::parse(&text)))
}

/// Port of `cfg_text` (`airos_simulator/cfgfile.py:17`): a `key=value` line per item, sorted by
/// key (`cfg::order`), each side written as Python's `str()` writes it; anything but a dict
/// raises Python's `AttributeError`.
pub fn cfg_text(cfg: Value) -> Result<String, String> {
    let mut items = cfg::items(cfg)?;
    items.sort_by(|(a, _), (b, _)| cfg::order(a, b));
    Ok(items
        .iter()
        .map(|(key, value)| format!("{}={}\n", py::py_str(key), py::py_str(value)))
        .collect())
}

/// Port of `sim_hash` (`airos_simulator/cfgfile.py:23`): this simulator's password hash, as an
/// MD5-crypt one looks (`$1$`, with no salt): the first 22 hex digits of the password's MD5. As
/// the source writes `SIM_PASSWORDS`, it remembers whose hash it is (`passwords::remember`).
pub fn sim_hash(password: String) -> Result<String, String> {
    let digest = Md5::digest(password.as_bytes());
    let hex: String = digest.iter().take(11).map(|b| format!("{b:02x}")).collect();
    let hash = format!("$1$simulated${hex}");
    passwords::remember(&hash, &password);
    Ok(hash)
}
