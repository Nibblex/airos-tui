//! What `port.rs`'s exports give back, as the bridge carries the Python's.

use serde_json::{Value, json};

/// A tuple of the bridge.
pub fn tuple(items: Value) -> Value {
    json!({ "$tuple": items })
}
