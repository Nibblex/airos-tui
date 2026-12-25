//! airos-tui-io: what `airos-tui` reads and writes outside itself (E02; AD-38 to AD-44).
//!
//! - `data`, the Data folder and its private files (INV-4, INV-5); on it, `recent`, the devices
//!   connected to lately (`recent.json`), `settings`, the user's choices (`settings.json`), `debug`,
//!   what `--debug` saves (`debug.log`), and `panic`, the report of a panic (`last-error.txt`).
//! - `error`, the one error type and how a unit's error becomes one (C10).
//! - `clock`, the clock and the stop flag of what takes time, and the wait for a socket (C11).
//! - `http`, one request to a web (C8), with `wire`, its connection and how long that waits, `tls`,
//!   the TLS toward an antenna, `failure`, why there was no answer, and `idna`, the name of a host as
//!   the network takes it. `address` writes a web's address, and `exchange` sends a request and
//!   writes it in the debug log; on them, `airos`, the client of an antenna (C9), whose forms and
//!   queries `form` writes, and whose answers `page` reads.
//! - The three searches (AD-41): `discovery`, Ubiquiti's; `neighbors`, the raw sockets that hear CDP
//!   and LLDP (AD-40); and `active`, the antennas' webs, address by address, through `exchange`
//!   (AD-38). Each puts what it finds in a `found`; `interfaces` has this computer's, and `resolver`
//!   the address of a name.
//!
//! No two modules import each other, nor more of them in a circle: `airos-tui`'s `tests/modules.rs`
//! checks it.

#![forbid(unsafe_code)]
#![deny(clippy::too_many_lines)]

pub mod active;
mod address;
pub mod airos;
pub mod clock;
pub mod data;
pub mod debug;
pub mod discovery;
pub mod error;
mod exchange;
mod failure;
mod form;
pub mod found;
pub mod http;
pub mod idna;
pub mod interfaces;
pub mod neighbors;
mod page;
pub mod panic;
pub mod recent;
pub mod resolver;
pub mod settings;
mod tls;
mod wire;
