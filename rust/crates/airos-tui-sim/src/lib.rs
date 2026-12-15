//! airos-tui-sim: the airOS antenna simulator of airos-tui's tests, in Rust (E01; AD-19,
//! AD-22). It answers as `airos_simulator/` does, so that a journal of what airos-tui sends
//! compares between the two (INV-1).
//!
//! `cli` is the command line (C1), with `argparse`'s layout and rules; `server` the listeners,
//! one thread per connection and the device under one lock; `http` a request and its answer as
//! Python's `http.server` reads and writes them; `device` the simulated device, `tools` its
//! network tools and live data, `listings` its firewall, port forwarding and DHCP listings;
//! `support` its support file (a `.tar.gz`); `web8` airOS 8's paths and what both webs share of a
//! request; `web6` airOS 6's paths; `discovery` the Ubiquiti discovery responder and `announce` the
//! CDP and LLDP announcements, each on its own thread; `journal` the request journal (C2);
//! `control` the control API of the tests (C3), and `passwords` what simulators of one test process
//! share of their password hashes.
//! `clock` and `pyfloat` hold the wall clock and Python's floats (`float()`, `round`, `sum`),
//! which the units' helpers lack.

#![forbid(unsafe_code)]

pub mod announce;
pub mod argparse;
pub mod cli;
pub mod clock;
pub mod control;
pub mod device;
pub mod discovery;
pub mod http;
pub mod journal;
pub mod listings;
pub mod passwords;
pub mod pyfloat;
pub mod server;
pub mod support;
pub mod tools;
pub mod web6;
pub mod web8;
