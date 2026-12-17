//! The message catalog of `airos-tui` and of its simulator (C13; AD-35): `locales/es.json`, which
//! each binary installs in `airos-tui-core-i18n` as it starts. No unit depends on this crate: gate
//! refuses one that embeds texts of its own recording.

#![forbid(unsafe_code)]

/// The text of `locales/es.json`: the Spanish of each English msgid.
pub const ES: &str = include_str!("../locales/es.json");
