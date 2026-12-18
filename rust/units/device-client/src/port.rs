//! The Rust port of `airos_tui/device/client.py`: what its client reads of an antenna's answers.
//!
//! This file holds only the 8 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The client's readers are in `port/client.rs`,
//! `json.loads` in `port/json.rs`, `urlsplit` in `port/url.rs`, `html.unescape` in `port/html.rs`
//! with HTML5's names in `port/entities.rs`, and `port/bridge.rs` writes what the exports give back
//! as the bridge carries it. `tests/client.rs` compares them with CPython where the recording does
//! not reach (AD-37).
//!
//! What stays in Python opens a connection, and none of this does (E02-REQ-18): `AirOS` and
//! `reachable` (left out with a message), `_tls_context` and `_multipart` (with none, as no
//! `__all__` names them). `AirOS` is airos-tui-io's in Rust.

#![forbid(unsafe_code)]

pub mod bridge;
pub mod client;
pub mod entities;
pub mod html;
pub mod json;
pub mod url;

use bridge::tuple;
use serde_json::{Value, json};

/// Port of `_json` (`airos_tui/device/client.py`).
pub fn _json(data: Vec<u8>) -> Result<Value, String> {
    Ok(json::decode(&data)?.unwrap_or(Value::Null))
}

/// Port of `_bracket_ipv6` (`airos_tui/device/client.py`).
pub fn _bracket_ipv6(target: String) -> Result<String, String> {
    Ok(client::bracket_ipv6(&target))
}

/// Port of `_elsewhere` (`airos_tui/device/client.py`).
pub fn _elsewhere(location: Value, scheme: String, port: i64) -> Result<bool, String> {
    client::elsewhere(&location, &scheme, port)
}

/// Port of `_short` (`airos_tui/device/client.py`).
///
/// `n` defaults to `160` in the source.
pub fn _short(data: Vec<u8>, n: i64) -> Result<String, String> {
    Ok(client::short(&data, n))
}

/// Port of `_v6_username_changeable` (`airos_tui/device/client.py`).
pub fn _v6_username_changeable(page: String) -> Result<bool, String> {
    client::v6_username_changeable(&page)
}

/// Port of `parse_pppoe_v8` (`airos_tui/device/client.py`).
pub fn parse_pppoe_v8(info: Value) -> Result<Value, String> {
    Ok(Value::Object(client::parse_pppoe_v8(&info)?))
}

/// Port of `parse_pppoe_v6` (`airos_tui/device/client.py`).
pub fn parse_pppoe_v6(page: String) -> Result<Value, String> {
    Ok(Value::Object(client::parse_pppoe_v6(&page)?))
}

/// Port of `setup_steps` (`airos_tui/device/client.py`).
pub fn setup_steps(info: Option<Value>) -> Result<Value, String> {
    let (first, password) = client::setup_steps(info.as_ref());
    Ok(tuple(json!([first, password])))
}
