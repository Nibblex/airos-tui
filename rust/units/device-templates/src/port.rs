//! The Rust port of `airos_tui/device/templates.py`.
//!
//! This file holds only the 2 recorded exports, thin over `port/templates.rs`: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The two tables, which are data and `bridge` leaves
//! out, cross whole through them: the recording has every section list and every template
//! (`tests/templates.rs`).

#![forbid(unsafe_code)]

pub mod templates;

use serde_json::{Value, json};

/// Port of `mode_sections` (`airos_tui/device/templates.py`), a tuple of the bridge.
pub fn mode_sections(web: String) -> Result<Value, String> {
    Ok(json!({ "$tuple": templates::mode_sections(&web)? }))
}

/// Port of `mode_template` (`airos_tui/device/templates.py`).
pub fn mode_template(web: String, mode: String) -> Result<String, String> {
    Ok(templates::mode_template(&web, &mode)?.to_owned())
}
