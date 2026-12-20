//! The Rust port of `airos_tui/device/discovery.py`: everything discovery decides without a socket.
//!
//! This file holds only the 24 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). Ubiquiti discovery's answers and CDP's and LLDP's
//! frames are read in `port/packets.rs`; the devices, the active search's entries and the merges
//! are in `port/device.rs`; targets, ranges, plans and what takes its I/O as a parameter (a
//! resolver, the ARP table's bytes, airOS 6's cookie) in `port/plans.rs`; the lists, the table and
//! the JSON in `port/texts.rs`; and `port/bridge.rs` reads and writes the bridge's tuples and sets.
//! `tests/discovery.rs` compares with CPython what the recording does not reach (AD-37).
//!
//! What stays in Python opens a socket or a file, or calls a callable, and none of this does
//! (E02-REQ-18): `local_ipv4`, `no_address_for`, `discover`, `neighbor_sockets`, `listen_neighbors`
//! and `active_scan` (left out with a message, as are `target_problem`, `scan_ranges`,
//! `_on_loopback`, `read_arp` and `_airos6_mac`, which `port/plans.rs` gives with their I/O as a
//! parameter, `target_range`, `_local_for`, `query_plan`, `_in_range` and `scan_addresses`, which
//! take or give device-network's `Network`, and `_once_per_network`, which `port/plans.rs` gives
//! too); `_read_ipv4`, `_Pacer`, `_Answer`, `_get`, `_identify`, `_probe_port` and `_probe_host`
//! (with none, as no `__all__` names them) are airos-tui-io's in Rust.

#![forbid(unsafe_code)]

pub mod bridge;
pub mod device;
pub mod packets;
pub mod plans;
pub mod texts;

use bridge::tuple;
use device::{device, devices};
use plans::{Interface, interfaces};
use serde_json::{Value, json};

/// Port of `norm_mac` (`airos_tui/device/discovery.py`).
pub fn norm_mac(mac: String) -> Result<String, String> {
    Ok(packets::norm_mac(&mac))
}

/// Port of `_ip_key` (`airos_tui/device/discovery.py`).
pub fn _ip_key(ip: String) -> Result<Value, String> {
    Ok(plans::ip_key(&ip).to_value())
}

/// Port of `airos_version` (`airos_tui/device/discovery.py`).
pub fn airos_version(fw: String) -> Result<String, String> {
    Ok(packets::airos_version(&fw))
}

/// Port of `parse_discovery` (`airos_tui/device/discovery.py`).
pub fn parse_discovery(data: Vec<u8>, src: String) -> Result<Option<Value>, String> {
    Ok(packets::parse_discovery(&data, &src).map(Value::Object))
}

/// Port of `_local_iface_for` (`airos_tui/device/discovery.py`).
pub fn _local_iface_for(ip: String, ifaces: Value) -> Result<String, String> {
    Ok(plans::local_iface_for(&ip, &interfaces(&ifaces)?))
}

/// Port of `probe_plan` (`airos_tui/device/discovery.py`).
pub fn probe_plan(target: String, ifaces: Value) -> Result<Value, String> {
    let (dest, per_iface) = plans::probe_plan(&target, &interfaces(&ifaces)?);
    let per_iface: Vec<Value> = per_iface.iter().map(Interface::to_value).collect();
    Ok(tuple(json!([dest, per_iface])))
}

/// Port of `discovery_host` (`airos_tui/device/discovery.py`).
pub fn discovery_host(text: String) -> Result<Option<String>, String> {
    Ok(plans::discovery_host(&text))
}

/// Port of `parse_lldp` (`airos_tui/device/discovery.py`).
pub fn parse_lldp(data: Vec<u8>, src: Vec<u8>) -> Result<Option<Value>, String> {
    Ok(packets::parse_lldp(&data, &src).map(Value::Object))
}

/// Port of `parse_cdp` (`airos_tui/device/discovery.py`).
pub fn parse_cdp(data: Vec<u8>, src: Vec<u8>) -> Result<Option<Value>, String> {
    Ok(packets::parse_cdp(&data, &src).map(Value::Object))
}

/// Port of `parse_neighbor_frame` (`airos_tui/device/discovery.py`).
pub fn parse_neighbor_frame(frame: Vec<u8>) -> Result<Option<Value>, String> {
    Ok(packets::parse_neighbor_frame(&frame).map(Value::Object))
}

/// Port of `merge_neighbors` (`airos_tui/device/discovery.py`).
pub fn merge_neighbors(found: Vec<Value>, heard: Vec<Value>) -> Result<Vec<Value>, String> {
    let merged = device::merge_neighbors(&devices(found)?, &devices(heard)?)?;
    Ok(merged.into_iter().map(Value::Object).collect())
}

/// Port of `protocols_label` (`airos_tui/device/discovery.py`).
pub fn protocols_label(d: Value) -> Result<String, String> {
    texts::protocols_label(&device(d)?)
}

/// Port of `_setup_warning` (`airos_tui/device/discovery.py`).
pub fn _setup_warning(d: Value) -> Result<String, String> {
    texts::setup_warning(&device(d)?)
}

/// Port of `discovery_line` (`airos_tui/device/discovery.py`).
///
/// `marked` defaults to `False` in the source.
pub fn discovery_line(d: Value, marked: bool) -> Result<String, String> {
    texts::discovery_line(&device(d)?, marked)
}

/// Port of `setup_legend` (`airos_tui/device/discovery.py`).
pub fn setup_legend(found: Vec<Value>) -> Result<String, String> {
    texts::setup_legend(&devices(found)?)
}

/// Port of `format_discovered` (`airos_tui/device/discovery.py`).
pub fn format_discovered(d: Value) -> Result<String, String> {
    texts::format_discovered(&device(d)?)
}

/// Port of `discovery_json` (`airos_tui/device/discovery.py`).
pub fn discovery_json(d: Value) -> Result<Value, String> {
    texts::discovery_json(&device(d)?)
}

/// Port of `discovery_table` (`airos_tui/device/discovery.py`).
pub fn discovery_table(found: Vec<Value>) -> Result<String, String> {
    texts::discovery_table(&devices(found)?)
}

/// Port of `is_airos` (`airos_tui/device/discovery.py`).
pub fn is_airos(d: Value) -> Result<bool, String> {
    device::is_airos(&device(d)?)
}

/// Port of `airos_only` (`airos_tui/device/discovery.py`).
pub fn airos_only(found: Vec<Value>) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for d in devices(found)? {
        if device::is_airos(&d)? {
            out.push(Value::Object(d));
        }
    }
    Ok(out)
}

/// Port of `parse_ports` (`airos_tui/device/discovery.py`).
pub fn parse_ports(text: String) -> Result<Vec<i64>, String> {
    plans::parse_ports(&text)
}

/// Port of `_https_port` (`airos_tui/device/discovery.py`).
pub fn _https_port(ip: String, status: i64, location: String) -> Result<Option<i64>, String> {
    Ok(plans::https_port(&ip, status, &location))
}

/// Port of `_active_entry` (`airos_tui/device/discovery.py`).
pub fn _active_entry(
    ip: String,
    iface: String,
    web: Value,
    arp_mac: String,
) -> Result<Value, String> {
    Ok(Value::Object(device::active_entry(
        &ip, &iface, &web, &arp_mac,
    )?))
}

/// Port of `merge_active` (`airos_tui/device/discovery.py`).
pub fn merge_active(found: Vec<Value>, active: Vec<Value>) -> Result<Vec<Value>, String> {
    let merged = device::merge_active(&devices(found)?, &devices(active)?)?;
    Ok(merged.into_iter().map(Value::Object).collect())
}
