//! What a search has found: one list that its thread fills and who waits for it reads. The three
//! searches have one each.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use airos_tui_device_discovery::port::device::Device;
use airos_tui_device_discovery::port::plans::ip_key;
use indexmap::IndexMap;

/// What a search has found so far. It puts there each device as it finds it, and who waits for the
/// search takes them when it wants (AD-41). Its clones share one list.
#[derive(Clone, Debug, Default)]
pub struct Found(Arc<Mutex<IndexMap<String, Device>>>);

impl Found {
    pub fn new() -> Self {
        Self::default()
    }

    /// `found[key] = device`: one that was there keeps its place.
    pub fn put(&self, key: &str, device: Device) {
        self.lock().insert(key.to_owned(), device);
    }

    /// Leaves none.
    pub fn clear(&self) {
        self.lock().clear();
    }

    /// The devices in the order in which each one came first.
    pub fn devices(&self) -> Vec<Device> {
        self.lock().values().cloned().collect()
    }

    /// The devices by their address and their MAC, as `discover` gives them.
    pub fn by_address(&self) -> Vec<Device> {
        let text = |d: &Device, key: &str| {
            let value = d.get(key).and_then(|value| value.as_str());
            value.unwrap_or_default().to_owned()
        };
        let mut devices = self.devices();
        devices.sort_by_cached_key(|d| (ip_key(&text(d, "ip")), text(d, "mac")));
        devices
    }

    /// The list. A thread that panicked while it had it leaves it as it was.
    fn lock(&self) -> MutexGuard<'_, IndexMap<String, Device>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
