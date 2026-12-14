//! The Rust port of `airos_tui/core/i18n.py`.
//!
//! This file holds only the recorded exports, as thin wrappers over the catalog API (C6):
//! `rust-anything refresh` binds every `pub fn` here (AD-24). The catalog, `tr()` and the
//! language live in `port/catalog.rs`; Python's `repr()` of a text, in `port/repr.rs`. `tr`,
//! `detect_language` and `set_language` stay in Python behind the bindings (`**kwargs`, the
//! environment, `global`): the cargo tests prove their ports, and `diff` proves these two.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod repr;

/// Port of `N_` (`airos_tui/core/i18n.py:18`).
pub fn n_(message: String) -> Result<String, String> {
    Ok(catalog::n_(&message).to_owned())
}

/// Port of `current_language` (`airos_tui/core/i18n.py:29`).
///
/// It answers the Rust side's language, which Python's `set_language` (kept in Python) never
/// writes: with `enable`, it would answer `en` after `set_language("es")`. AD-23 keeps this unit
/// off, so only `diff` and `gate` call it, from a fresh process in English.
pub fn current_language() -> Result<String, String> {
    Ok(catalog::current_language().to_owned())
}
