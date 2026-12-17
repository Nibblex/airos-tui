//! The Rust port of `airos_tui/device/network.py`.
//!
//! This file holds only the 27 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). The network page's model is in `port/network.rs`,
//! `net_problems` in `port/problems.rs`, the one type of a network, `Network`, in `port/ipv4.rs`
//! (C15), and `port/bridge.rs` writes what the exports give back as the bridge carries it. `_network`, which returns an `IPv4Network`, stays in Python behind the
//! bindings, and `tests/network.rs` proves its port, `ipv4::network` (AD-37).
//!
//! A configuration crosses as a plain dict (AD-36), and so does an interface, which is an
//! `Interface` here: with the Python's keys, in its order.

#![forbid(unsafe_code)]

pub mod bridge;
pub mod ipv4;
pub mod network;
pub mod problems;

use airos_tui_core_config::port::config::Config;
use airos_tui_core_validation::port::validation::{Level, Problem};
use bridge::{dict, interfaces, tuple};
use network::{Interface, Pppoe};
use serde_json::{Value, json};

/// Port of `netmode_label` (`airos_tui/device/network.py`).
pub fn netmode_label(mode: Option<String>) -> Result<Option<String>, String> {
    Ok(network::netmode_label(mode.as_deref()))
}

/// Port of `net_mode` (`airos_tui/device/network.py`).
pub fn net_mode(cfg: Value) -> Result<String, String> {
    Ok(network::net_mode(&Config::from_value(&cfg)?))
}

/// Port of `net_iface` (`airos_tui/device/network.py`).
pub fn net_iface(cfg: Value, n: i64) -> Result<Value, String> {
    Ok(network::net_iface(&Config::from_value(&cfg)?, n).to_value())
}

/// Port of `net_ifaces` (`airos_tui/device/network.py`).
pub fn net_ifaces(cfg: Value) -> Result<Vec<Value>, String> {
    Ok(interfaces(network::net_ifaces(&Config::from_value(&cfg)?)?))
}

/// Port of `main_role` (`airos_tui/device/network.py`).
pub fn main_role(cfg: Value) -> Result<String, String> {
    Ok(network::main_role(&Config::from_value(&cfg)?).to_owned())
}

/// Port of `main_iface` (`airos_tui/device/network.py`).
///
/// `flavor` defaults to `None` in the source.
pub fn main_iface(cfg: Value, flavor: Option<String>) -> Result<Option<Value>, String> {
    let cfg = Config::from_value(&cfg)?;
    let found = network::main_iface(&cfg, flavor.as_deref())?;
    Ok(found.as_ref().map(Interface::to_value))
}

/// Port of `_role_fix` (`airos_tui/device/network.py`).
pub fn _role_fix(ifc: Value, role: String) -> Result<Value, String> {
    Ok(dict(network::role_fix(
        &Interface::from_value(&ifc)?,
        &role,
    )))
}

/// Port of `lan_ifaces` (`airos_tui/device/network.py`).
pub fn lan_ifaces(cfg: Value) -> Result<Vec<Value>, String> {
    Ok(interfaces(network::lan_ifaces(&Config::from_value(&cfg)?)?))
}

/// Port of `ip_mode` (`airos_tui/device/network.py`).
pub fn ip_mode(cfg: Value, devname: String) -> Result<String, String> {
    let mode = network::ip_mode(&Config::from_value(&cfg)?, &devname)?;
    Ok(mode.to_owned())
}

/// Port of `default_route` (`airos_tui/device/network.py`).
pub fn default_route(cfg: Value) -> Result<Value, String> {
    let (n, gateway) = network::default_route(&Config::from_value(&cfg)?)?;
    Ok(tuple(json!([n, gateway])))
}

/// Port of `dns_servers` (`airos_tui/device/network.py`).
pub fn dns_servers(cfg: Value) -> Result<Vec<String>, String> {
    Ok(network::dns_servers(&Config::from_value(&cfg)?).to_vec())
}

/// Port of `dhcp_fallback` (`airos_tui/device/network.py`).
pub fn dhcp_fallback(cfg: Value, devname: String) -> Result<Value, String> {
    let (ip, mask) = network::dhcp_fallback(&Config::from_value(&cfg)?, &devname)?;
    Ok(tuple(json!([ip, mask])))
}

/// Port of `dhcp_server` (`airos_tui/device/network.py`).
pub fn dhcp_server(cfg: Value, devname: String) -> Result<Option<Value>, String> {
    let found = network::dhcp_server(&Config::from_value(&cfg)?, &devname)?;
    Ok(found.map(|server| server.to_value()))
}

/// Port of `bridge_of` (`airos_tui/device/network.py`).
pub fn bridge_of(cfg: Value, devname: String) -> Result<Option<i64>, String> {
    network::bridge_of(&Config::from_value(&cfg)?, &devname)
}

/// Port of `prefix_len` (`airos_tui/device/network.py`).
pub fn prefix_len(netmask: String) -> Result<Option<i64>, String> {
    Ok(network::prefix_len(&netmask).map(i64::from))
}

/// Port of `parse_mask` (`airos_tui/device/network.py`).
pub fn parse_mask(text: String) -> Result<Option<String>, String> {
    network::parse_mask(&text)
}

/// Port of `ppp_index` (`airos_tui/device/network.py`).
pub fn ppp_index(cfg: Value, devname: String) -> Result<Option<i64>, String> {
    network::ppp_index(&Config::from_value(&cfg)?, &devname)
}

/// Port of `pppoe_settings` (`airos_tui/device/network.py`).
pub fn pppoe_settings(cfg: Value, devname: String) -> Result<Value, String> {
    let settings = network::pppoe_settings(&Config::from_value(&cfg)?, &devname)?;
    Ok(settings.to_value())
}

/// Port of `pppoe_limits` (`airos_tui/device/network.py`).
pub fn pppoe_limits(cfg: Value, ifc: Value, flavor: Option<String>) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    let (mtu, mru) = network::pppoe_limits(&cfg, &ifc, flavor.as_deref())?;
    Ok(tuple(json!([mtu, mru])))
}

/// Port of `describe_ip` (`airos_tui/device/network.py`).
pub fn describe_ip(cfg: Value, ifc: Value) -> Result<String, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    network::describe_ip(&cfg, &ifc)
}

/// Port of `plan_dns` (`airos_tui/device/network.py`).
pub fn plan_dns(cfg: Value, dns1: String, dns2: String) -> Result<Value, String> {
    let cfg = Config::from_value(&cfg)?;
    Ok(dict(network::plan_dns(&cfg, &dns1, &dns2)))
}

/// Port of `plan_static` (`airos_tui/device/network.py`).
pub fn plan_static(
    cfg: Value,
    ifc: Value,
    ip: String,
    netmask: String,
    gateway: String,
    dns1: String,
    dns2: String,
) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    let up = network::plan_static(&cfg, &ifc, &ip, &netmask, &gateway, &dns1, &dns2)?;
    Ok(dict(up))
}

/// Port of `plan_dhcp` (`airos_tui/device/network.py`).
pub fn plan_dhcp(
    cfg: Value,
    ifc: Value,
    fallback_ip: String,
    fallback_mask: String,
) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    Ok(dict(network::plan_dhcp(
        &cfg,
        &ifc,
        &fallback_ip,
        &fallback_mask,
    )?))
}

/// Port of `plan_pppoe` (`airos_tui/device/network.py`).
pub fn plan_pppoe(cfg: Value, ifc: Value, s: Value) -> Result<Value, String> {
    let (cfg, ifc) = (Config::from_value(&cfg)?, Interface::from_value(&ifc)?);
    Ok(dict(network::plan_pppoe(
        &cfg,
        &ifc,
        &Pppoe::from_value(&s)?,
    )?))
}

/// Port of `plan_lan` (`airos_tui/device/network.py`).
///
/// `start` and `end` default to `""` in the source, and `lease` to `"600"`.
#[allow(clippy::too_many_arguments)]
pub fn plan_lan(
    cfg: Value,
    lan: Value,
    ip: String,
    netmask: String,
    dhcp_on: bool,
    start: String,
    end: String,
    lease: String,
) -> Result<Value, String> {
    let (cfg, lan) = (Config::from_value(&cfg)?, Interface::from_value(&lan)?);
    let dhcp = dhcp_on.then_some([start.as_str(), &end, &lease]);
    Ok(dict(network::plan_lan(&cfg, &lan, &ip, &netmask, dhcp)?))
}

/// Port of `shift_into` (`airos_tui/device/network.py`).
pub fn shift_into(addr: String, old_net: String, new_net: String) -> Result<String, String> {
    Ok(network::shift_into(&addr, &old_net, &new_net))
}

/// Port of `net_problems` (`airos_tui/device/network.py`): each `Problem` as the bridge's tuple.
///
/// `flavor` defaults to `None` in the source.
pub fn net_problems(cfg: Value, flavor: Option<String>) -> Result<Vec<Value>, String> {
    let found = problems::net_problems(&Config::from_value(&cfg)?, flavor.as_deref())?;
    let tuple = |Problem { level, key, msg }| {
        let level = if level == Level::Error {
            "error"
        } else {
            "warning"
        };
        tuple(json!([level, key, msg]))
    };
    Ok(found.into_iter().map(tuple).collect())
}
