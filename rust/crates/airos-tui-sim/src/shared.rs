//! What every request, timer and responder of one simulator share.

use std::sync::{Mutex, MutexGuard, PoisonError};

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use indexmap::IndexSet;

use crate::device::Device;
use crate::journal::Journal;
use crate::stderr::say;

/// What `/__sim/stop` does once it has answered: the command line ends the process.
pub type Stop = Box<dyn Fn() + Send + Sync>;

/// What the requests share: the device under its lock, the journal, `-v`, the control API and the
/// listeners.
pub struct Shared {
    pub device: Mutex<Device>,
    pub journal: Option<Journal>,
    pub verbose: bool,
    /// The control API's stop; none, and there is no control API.
    pub(crate) control: Option<Stop>,
    /// `Cluster.servers`: every `(ip, port)` with a listener; `None` without a cluster.
    pub(crate) servers: Option<Mutex<IndexSet<(String, i64)>>>,
    /// `Cluster.port`: the port of an address given without one.
    pub(crate) port: i64,
}

impl Shared {
    /// The device, locked; a lock a panic left poisoned still holds a whole device.
    pub fn device(&self) -> MutexGuard<'_, Device> {
        self.device.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The listeners the device has, in the order they opened.
    pub fn listeners(&self) -> Vec<(String, i64)> {
        match &self.servers {
            Some(servers) => {
                let servers = servers.lock().unwrap_or_else(PoisonError::into_inner);
                servers.iter().cloned().collect()
            }
            None => Vec::new(),
        }
    }

    /// Writes an entry in the journal, if there is one; a failure is a line on standard error.
    pub(crate) fn record(&self, write: impl FnOnce(&Journal) -> Result<(), String>) {
        if let Some(journal) = &self.journal
            && let Err(e) = write(journal)
        {
            say(&tr(
                "The journal cannot be written: {error}",
                &[("error", Arg::Str(&e))],
            ));
        }
    }
}
