//! The Rust port of `airos_tui/device/services.py`.
//!
//! This file holds only the 33 recorded exports, thin over the modules below: `rust-anything
//! refresh` binds every `pub fn` here (AD-24). Each group of the Services page has its own:
//! discovery, CDP and LLDP in `port/discovery.rs`, the management ports that the DMZ keeps in
//! `port/dmz.rs`, UISP in `port/uisp.rs`, the ping watchdog in `port/watchdog.rs`, SNMP, the web
//! server, SSH, Telnet and the system log in `port/access.rs`, and SSH's keys in `port/ssh_keys.rs`.
//! What Python makes of a page's fields is in `port/value.rs`.
//!
//! `network_back`, `plan_discovery` and `plan_ssh_keys`, which give, copy or change a `Config`, stay
//! in Python behind the bindings, and `tests/services.rs` compares them with the Python's (AD-37), and
//! the constants. A configuration, a board and a page's settings cross as plain dicts (AD-36).

#![forbid(unsafe_code)]

pub mod access;
pub mod discovery;
pub mod dmz;
pub mod ssh_keys;
pub mod uisp;
pub mod value;
pub mod watchdog;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_device_network::port::bridge::{self, tuple};
use serde_json::{Value, json};
use value::dicts;

/// Port of `services_offered` (`airos_tui/device/services.py`).
pub fn services_offered(flavor: Option<String>, board: Value) -> Result<bool, String> {
    discovery::services_offered(flavor.as_deref(), dict(&board)?)
}

/// Port of `discovery_settings` (`airos_tui/device/services.py`), a tuple of the bridge.
pub fn discovery_settings(cfg: Value, flavor: Option<String>) -> Result<Value, String> {
    let cfg = Config::from_value(&cfg)?;
    let (discovery, cdp) = discovery::discovery_settings(&cfg, flavor.as_deref());
    Ok(tuple(json!([discovery, cdp])))
}

/// Port of `dmz_mgmt_exceptions` (`airos_tui/device/services.py`).
pub fn dmz_mgmt_exceptions(cfg: Value, flavor: Option<String>) -> Result<Value, String> {
    let cfg = Config::from_value(&cfg)?;
    let updates = dmz::dmz_mgmt_exceptions(&cfg, flavor.as_deref())?;
    Ok(bridge::dict(updates))
}

/// Port of `lldp_offered` (`airos_tui/device/services.py`).
pub fn lldp_offered(flavor: Option<String>, fw: String, cfg: Value) -> Result<bool, String> {
    let cfg = Config::from_value(&cfg)?;
    discovery::lldp_offered(flavor.as_deref(), &fw, &cfg)
}

/// Port of `lldp_enabled` (`airos_tui/device/services.py`).
pub fn lldp_enabled(cfg: Value) -> Result<bool, String> {
    Ok(discovery::lldp_enabled(&Config::from_value(&cfg)?))
}

/// Port of `unms_key` (`airos_tui/device/services.py`).
pub fn unms_key(cfg: Value) -> Result<String, String> {
    Ok(uisp::unms_key(&Config::from_value(&cfg)?).to_owned())
}

/// Port of `unms_on` (`airos_tui/device/services.py`).
pub fn unms_on(cfg: Value) -> Result<bool, String> {
    Ok(uisp::unms_on(&Config::from_value(&cfg)?))
}

/// Port of `unms_key_shown` (`airos_tui/device/services.py`).
pub fn unms_key_shown(key: String) -> Result<String, String> {
    uisp::unms_key_shown(&key)
}

/// Port of `unms_key_problem` (`airos_tui/device/services.py`).
pub fn unms_key_problem(key: String) -> Result<Option<String>, String> {
    Ok(uisp::unms_key_problem(&key))
}

/// Port of `unms_state` (`airos_tui/device/services.py`).
pub fn unms_state(status: Value) -> Result<String, String> {
    uisp::unms_state(dict(&status)?)
}

/// Port of `watchdog_settings` (`airos_tui/device/services.py`).
pub fn watchdog_settings(cfg: Value) -> Result<Value, String> {
    watchdog::watchdog_settings(&Config::from_value(&cfg)?)
}

/// Port of `watchdog_problem` (`airos_tui/device/services.py`).
pub fn watchdog_problem(field: String, value: Value) -> Result<Option<String>, String> {
    watchdog::watchdog_problem(&field, &value)
}

/// Port of `plan_watchdog` (`airos_tui/device/services.py`).
pub fn plan_watchdog(ws: Value) -> Result<Value, String> {
    Ok(bridge::dict(watchdog::plan_watchdog(dict(&ws)?)?))
}

/// Port of `access_offered` (`airos_tui/device/services.py`).
pub fn access_offered(flavor: Option<String>, board: Value) -> Result<Value, String> {
    access::access_offered(flavor.as_deref(), dict(&board)?)
}

/// Port of `snmp_settings` (`airos_tui/device/services.py`).
pub fn snmp_settings(cfg: Value) -> Result<Value, String> {
    Ok(access::snmp_settings(&Config::from_value(&cfg)?))
}

/// Port of `snmp_problem` (`airos_tui/device/services.py`).
pub fn snmp_problem(field: String, value: Value) -> Result<Option<String>, String> {
    Ok(access::snmp_problem(&field, &value))
}

/// Port of `plan_snmp` (`airos_tui/device/services.py`).
pub fn plan_snmp(s: Value) -> Result<Value, String> {
    Ok(bridge::dict(access::plan_snmp(dict(&s)?)?))
}

/// Port of `web_settings` (`airos_tui/device/services.py`).
pub fn web_settings(cfg: Value) -> Result<Value, String> {
    access::web_settings(&Config::from_value(&cfg)?)
}

/// Port of `plan_web` (`airos_tui/device/services.py`).
pub fn plan_web(ws: Value) -> Result<Value, String> {
    Ok(bridge::dict(access::plan_web(dict(&ws)?)?))
}

/// Port of `web_endpoint` (`airos_tui/device/services.py`), a tuple of the bridge.
pub fn web_endpoint(ws: Value) -> Result<Value, String> {
    let (scheme, port) = access::web_endpoint(dict(&ws)?)?;
    Ok(tuple(json!([scheme, port])))
}

/// Port of `ssh_settings` (`airos_tui/device/services.py`).
pub fn ssh_settings(cfg: Value) -> Result<Value, String> {
    access::ssh_settings(&Config::from_value(&cfg)?)
}

/// Port of `plan_ssh` (`airos_tui/device/services.py`).
pub fn plan_ssh(s: Value) -> Result<Value, String> {
    Ok(bridge::dict(access::plan_ssh(dict(&s)?)?))
}

/// Port of `ssh_keys` (`airos_tui/device/services.py`).
pub fn ssh_keys(cfg: Value) -> Result<Vec<Value>, String> {
    Ok(ssh_keys::ssh_keys(&Config::from_value(&cfg)?))
}

/// Port of `parse_ssh_keys` (`airos_tui/device/services.py`).
pub fn parse_ssh_keys(text: String) -> Result<Option<Vec<Value>>, String> {
    Ok(ssh_keys::parse_ssh_keys(&text))
}

/// Port of `add_ssh_keys` (`airos_tui/device/services.py`).
pub fn add_ssh_keys(keys: Vec<Value>, new: Vec<Value>) -> Result<Vec<Value>, String> {
    let keys = ssh_keys::add_ssh_keys(&dicts(&keys)?, &dicts(&new)?)?;
    Ok(keys.into_iter().map(Value::Object).collect())
}

/// Port of `ssh_key_shown` (`airos_tui/device/services.py`).
pub fn ssh_key_shown(key: Value) -> Result<String, String> {
    ssh_keys::ssh_key_shown(dict(&key)?)
}

/// Port of `telnet_settings` (`airos_tui/device/services.py`).
pub fn telnet_settings(cfg: Value) -> Result<Value, String> {
    access::telnet_settings(&Config::from_value(&cfg)?)
}

/// Port of `plan_telnet` (`airos_tui/device/services.py`).
pub fn plan_telnet(s: Value) -> Result<Value, String> {
    Ok(bridge::dict(access::plan_telnet(dict(&s)?)?))
}

/// Port of `syslog_settings` (`airos_tui/device/services.py`).
pub fn syslog_settings(cfg: Value) -> Result<Value, String> {
    access::syslog_settings(&Config::from_value(&cfg)?)
}

/// Port of `syslog_problem` (`airos_tui/device/services.py`).
pub fn syslog_problem(field: String, value: Value) -> Result<Option<String>, String> {
    access::syslog_problem(&field, &value)
}

/// Port of `plan_syslog` (`airos_tui/device/services.py`).
pub fn plan_syslog(s: Value) -> Result<Value, String> {
    Ok(bridge::dict(access::plan_syslog(dict(&s)?)?))
}

/// Port of `service_port` (`airos_tui/device/services.py`): "None" for a text that starts with no
/// number.
pub fn service_port(text: String) -> Result<String, String> {
    let port = access::service_port(&text)?;
    Ok(port.map_or("None".to_owned(), |port| port.to_string()))
}

/// Port of `service_port_problem` (`airos_tui/device/services.py`).
pub fn service_port_problem(
    service: String,
    field: String,
    value: Value,
    cfg: Value,
) -> Result<Option<String>, String> {
    access::service_port_problem(&service, &field, &value, &Config::from_value(&cfg)?)
}
