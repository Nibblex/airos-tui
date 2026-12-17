//! What `port.rs`'s exports give back, as the bridge carries the Python's.

use airos_tui_core_config::port::config::Updates;
use serde_json::{Map, Value, json};

use super::network::Interface;

/// The bridge's dict of some updates, all of them values.
pub fn dict(updates: Updates) -> Value {
    let values = updates.into_iter().map(|(key, value)| (key, json!(value)));
    Value::Object(values.collect::<Map<_, _>>())
}

/// A tuple of the bridge.
pub fn tuple(items: Value) -> Value {
    json!({ "$tuple": items })
}

/// A list of interfaces.
pub fn interfaces(found: Vec<Interface>) -> Vec<Value> {
    found.iter().map(Interface::to_value).collect()
}
