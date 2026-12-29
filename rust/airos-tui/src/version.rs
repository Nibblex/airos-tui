//! What the program says that it is.

/// Its version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Its name and its version.
pub const PROGRAM: &str = concat!("airos-tui ", env!("CARGO_PKG_VERSION"));

/// What it says to a web (AD-7).
pub const USER_AGENT: &str = concat!("airos-tui/", env!("CARGO_PKG_VERSION"));
