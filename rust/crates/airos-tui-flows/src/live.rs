//! What a reading that repeats gives (C18): the live sections, and a decision that reads while it is
//! open. Each has the `Clock`'s time when it was asked, as `Clock::monotonic` gives it: `now` can go
//! back. The loop of the live sections comes with them.

use std::sync::Arc;

use airos_tui_device_status::port::value::Fields;
use airos_tui_io::error::Error;

/// What was read. Each section adds its own.
#[derive(Clone)]
pub enum Data {
    /// `status.cgi`'s.
    Status(Arc<Fields>),
}

pub struct Reading {
    pub data: Data,
    pub when: f64,
}

/// A read that failed.
pub struct Failure {
    pub error: Error,
    pub when: f64,
    /// Whether it ends the readings.
    pub ends: bool,
}
