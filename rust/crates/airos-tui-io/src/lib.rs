//! airos-tui-io: what `airos-tui` reads and writes outside itself (E02; AD-38 to AD-44).
//!
//! - `data`, the Data folder and its private files (INV-4, INV-5); on it, `recent`, the devices
//!   connected to lately (`recent.json`), `debug`, what `--debug` saves (`debug.log`), and `panic`,
//!   the report of a panic (`last-error.txt`).
//! - `error`, the one error type and how a unit's error becomes one (C10).
//! - `clock`, the clock and the stop flag of what takes time (C11).
//! - `http`, one request to a web (C8), with `tls`, the TLS toward an antenna, and `idna`, the name
//!   of a host as the network takes it; on them, `airos`, the client of an antenna (C9).

#![forbid(unsafe_code)]

pub mod airos;
pub mod clock;
pub mod data;
pub mod debug;
pub mod error;
pub mod http;
pub mod idna;
pub mod panic;
pub mod recent;
mod tls;
