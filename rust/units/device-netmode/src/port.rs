//! The Rust port of `airos_tui/device/netmode.py`.
//!
//! This file holds only the 18 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The modes, their templates and the change from one to
//! another are in `port/netmode.rs`, what a bridge and a WAN let through in `port/firewall.rs`, and
//! the management VLAN in `port/mgmt_vlan.rs`.
//!
//! `netmode_template`, `switch_netmode`, `restore_network`, `_renumber` and `plan_mgmt_vlan`, which
//! give, copy or change a `Config`, stay in Python behind the bindings, and `tests/netmode.rs`
//! compares them with the Python's (AD-37), and the four constants. A configuration, a board and an
//! interface cross as plain dicts (AD-36).

#![forbid(unsafe_code)]

pub mod firewall;
pub mod mgmt_vlan;
pub mod netmode;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_device_network::port::bridge::{self, tuple};
use airos_tui_device_network::port::network::Interface;
use serde_json::{Value, json};

/// Port of `_in_sections` (`airos_tui/device/netmode.py`): `sections` is all that Python iterates.
pub fn _in_sections(key: String, sections: Value) -> Result<bool, String> {
    for section in netmode::iterated(&sections)? {
        if netmode::in_sections(&key, &[netmode::section(&section)?]) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Port of `board_netmodes` (`airos_tui/device/netmode.py`).
pub fn board_netmodes(board: Value) -> Result<Vec<String>, String> {
    let modes = netmode::board_netmodes(dict(&board)?)?;
    Ok(modes.into_iter().map(str::to_owned).collect())
}

/// Port of `two_ports` (`airos_tui/device/netmode.py`).
pub fn two_ports(board: Value) -> Result<bool, String> {
    netmode::two_ports(dict(&board)?)
}

/// Port of `is_ap` (`airos_tui/device/netmode.py`).
pub fn is_ap(cfg: Value) -> Result<bool, String> {
    Ok(netmode::is_ap(&Config::from_value(&cfg)?))
}

/// Port of `iface_side` (`airos_tui/device/netmode.py`).
pub fn iface_side(cfg: Value, devname: String) -> Result<String, String> {
    let side = netmode::iface_side(&Config::from_value(&cfg)?, &devname)?;
    Ok(side.to_owned())
}

/// Port of `wpa_in_use` (`airos_tui/device/netmode.py`).
pub fn wpa_in_use(cfg: Value, flavor: Option<String>) -> Result<bool, String> {
    let cfg = Config::from_value(&cfg)?;
    Ok(firewall::wpa_in_use(&cfg, flavor.as_deref()))
}

/// Port of `bridge_firewall` (`airos_tui/device/netmode.py`).
pub fn bridge_firewall(cfg: Value, flavor: Option<String>) -> Result<Value, String> {
    let cfg = Config::from_value(&cfg)?;
    let updates = firewall::bridge_firewall(&cfg, flavor.as_deref())?;
    Ok(bridge::dict(updates))
}

/// Port of `nat_devname` (`airos_tui/device/netmode.py`).
pub fn nat_devname(cfg: Value, ifc: Value) -> Result<String, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    Ok(firewall::nat_devname(&cfg, &ifc)?.to_owned())
}

/// Port of `nat_on` (`airos_tui/device/netmode.py`).
pub fn nat_on(cfg: Value, ifc: Value) -> Result<bool, String> {
    firewall::nat_on(&Config::from_value(&cfg)?, &Interface::from_value(&ifc)?)
}

/// Port of `mgmt_blocked` (`airos_tui/device/netmode.py`).
pub fn mgmt_blocked(cfg: Value, ifc: Value) -> Result<bool, String> {
    firewall::mgmt_blocked(&Config::from_value(&cfg)?, &Interface::from_value(&ifc)?)
}

/// Port of `plan_nat` (`airos_tui/device/netmode.py`).
pub fn plan_nat(cfg: Value, ifc: Value, on: bool) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    Ok(bridge::dict(firewall::plan_nat(&cfg, &ifc, on)?))
}

/// Port of `plan_block_mgmt` (`airos_tui/device/netmode.py`).
pub fn plan_block_mgmt(cfg: Value, ifc: Value, on: bool) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    Ok(bridge::dict(firewall::plan_block_mgmt(&cfg, &ifc, on)?))
}

/// Port of `network_losses` (`airos_tui/device/netmode.py`).
///
/// `flavor` defaults to `"v8"` in the source.
pub fn network_losses(cfg: Value, flavor: String) -> Result<Vec<String>, String> {
    netmode::network_losses(&Config::from_value(&cfg)?, Some(&flavor))
}

/// Port of `lan_range` (`airos_tui/device/netmode.py`), a tuple of the bridge.
pub fn lan_range(ip: String, netmask: String) -> Result<Value, String> {
    let (first, last) = netmode::lan_range(&ip, &netmask);
    Ok(tuple(json!([first, last])))
}

/// Port of `mgmt_vlan_offered` (`airos_tui/device/netmode.py`).
pub fn mgmt_vlan_offered(cfg: Value, flavor: Option<String>, board: Value) -> Result<bool, String> {
    let cfg = Config::from_value(&cfg)?;
    mgmt_vlan::mgmt_vlan_offered(&cfg, flavor.as_deref(), dict(&board)?)
}

/// Port of `advanced_network` (`airos_tui/device/netmode.py`).
pub fn advanced_network(cfg: Value) -> Result<bool, String> {
    Ok(mgmt_vlan::advanced_network(&Config::from_value(&cfg)?))
}

/// Port of `mgmt_vlan` (`airos_tui/device/netmode.py`).
pub fn mgmt_vlan(cfg: Value) -> Result<Option<i64>, String> {
    mgmt_vlan::mgmt_vlan(&Config::from_value(&cfg)?)
}

/// Port of `mgmt_vlan_problem` (`airos_tui/device/netmode.py`).
pub fn mgmt_vlan_problem(value: Value) -> Result<Option<String>, String> {
    mgmt_vlan::mgmt_vlan_problem(&value)
}
