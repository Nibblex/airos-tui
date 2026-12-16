//! `SIM_PASSWORDS`: each hash that `sim_hash` made, with its password, so that a backup of another
//! simulated device, once applied, logs in with that device's password (`Device.apply_backup`).
//! The simulator shares it between processes with `--sim-passwords`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

/// The hashes and their passwords: a lookup map, in no order (`rust/RULES.md`, Dicts).
static SIM_PASSWORDS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Mutex::default);

/// `SIM_PASSWORDS[hash] = password`. A poisoned lock still holds a whole map: it is used as is.
pub fn remember(hash: &str, password: &str) {
    let mut passwords = SIM_PASSWORDS.lock().unwrap_or_else(PoisonError::into_inner);
    passwords.insert(hash.to_owned(), password.to_owned());
}

/// `SIM_PASSWORDS.get(hash)`: the password behind a hash, or `None` for a hash no `sim_hash` made.
pub fn password_of(hash: &str) -> Option<String> {
    let passwords = SIM_PASSWORDS.lock().unwrap_or_else(PoisonError::into_inner);
    passwords.get(hash).cloned()
}
