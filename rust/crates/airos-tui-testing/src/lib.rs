//! airos-tui-testing: what the tests of the units and of the product crates share (E02-REQ-81,
//! E03-REQ-27.1): the repository's Python and a test binary run again without it (`python`), the
//! cases that both programs answer, with the lines of the module that they run (`live`), what a
//! unit's recording holds (`recording`), the values that the bridge writes and a field of every kind
//! (`values`), the repository's fixtures, whole configurations and catalog, and a made-up status
//! (`fixtures`), a seeded generator (`rng`) and a scratch folder (`scratch`). A crate takes it as a
//! dev-dependency and no program links it: `airos-tui`'s `tests/modules.rs` checks it.
//!
//! It has only what a unit needs, or two crates: a change in any file of it has the units that take
//! it gated again (rust/RULES.md, Gated again). It depends on no unit, so what is a unit's own, a
//! `Config` or the catalog that is installed, comes and goes as texts and JSON.

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    reason = "these are parts of tests, where clippy.toml allows it: a failed one fails its test"
)]

mod fixtures;
mod live;
mod python;
mod recording;
mod rng;
mod scratch;
mod values;

pub use fixtures::{Whole, catalog, made_station, made_status, real_status, whole_configurations};
pub use live::{Live, every_line_runs};
pub use python::{as_worded, attempt, attempted, command, left_out, python, run, without_python};
pub use recording::{beside_empty, recorded};
pub use rng::Rng;
pub use scratch::Scratch;
pub use values::{changed, every, kinds, kinds_within_64_bits, number, pairs, with};
