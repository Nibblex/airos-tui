//! airos-tui-sim: the airOS antenna simulator of airos-tui's tests, in Rust (E01; AD-19,
//! AD-22). It answers as `airos_simulator/` does, so that a journal of what airos-tui sends
//! compares between the two (INV-1).
//!
//! Each module imports only from those named before it (`airos-tui`'s `tests/modules.rs` checks that
//! there is no circle):
//!
//! - `clock`, the wall clock and `time.sleep`; `stderr`, the lines for whoever runs it; `loopback`,
//!   the addresses it may listen at; and what the units' helpers lack of Python: `pytext` (its
//!   texts), `pyfloat` and `pyint` (its numbers).
//! - `http`, a request and its answer as Python's `http.server` reads and writes them; `passwords`,
//!   what the simulators of one test process share of their password hashes; `config`, a device's
//!   configuration; `journal`, the request journal (C2); `support`, the support file (a `.tar.gz`).
//! - `device`, the simulated device: its state, its restarts and its test mode. More `impl Device`
//!   blocks: `addresses`, where it answers; `status`, what `status.cgi` tells; `advertise`, its
//!   answer to Ubiquiti discovery and its CDP and LLDP frames; `maintenance`, its backups,
//!   firmware, first setup and passwords; `tools`, its network tools and live data; `listings`, its
//!   firewall, port forwarding and DHCP listings.
//! - `shared`, the device under its lock and what else the requests of one simulator share; `web8`,
//!   airOS 8's paths and what both webs share of a request; `web6`, airOS 6's paths.
//! - `discovery`, the Ubiquiti discovery responder, and `announce`, the CDP and LLDP announcements,
//!   each on its own thread; `control`, the control API of the tests (C3); `server`, the listeners
//!   and one thread per connection.
//! - `argparse`, the layout and the rules of Python's, which needs only the helpers; and `cli`, the
//!   command line (C1).

#![forbid(unsafe_code)]

pub mod addresses;
pub mod advertise;
pub mod announce;
pub mod argparse;
pub mod cli;
pub mod clock;
pub mod config;
pub mod control;
pub mod device;
pub mod discovery;
pub mod http;
pub mod journal;
pub mod listings;
pub mod loopback;
pub mod maintenance;
pub mod passwords;
pub mod pyfloat;
pub mod pyint;
pub mod pytext;
pub mod server;
pub mod shared;
pub mod status;
pub mod stderr;
pub mod support;
pub mod tools;
pub mod web6;
pub mod web8;
