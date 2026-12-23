//! The management VLAN of airOS 8, in bridge mode with the simple network configuration.
//!
//! Its web (the network helper's `setMgmtVlanId` and `disableMgmtVlan`) puts the management on a
//! VLAN this way: a VLAN with that ID on each hardware interface, a bridge br1 with them as its
//! ports and the management interface (its role, its address and what goes with it) on br1; br0 goes
//! on bridging the untagged traffic, without an address. Off, the management goes back to br0 and
//! there are no VLANs, nor br1. When saving it writes the network again from its model, so the
//! entries are numbered 1, 2, 3… without gaps, and the bridges' ebtables entries too (ARP-NAT, EAPOL
//! and the VLANs of their ports: with these br0 leaves the management's tagged traffic to the VLANs).

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::{
    Config, Updates, find, gen3, indices, is_digits, merge, next_index,
};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_network::port::network::{HW_DEVNAME, bridge_of, main_iface, name, net_mode};
use serde_json::{Map, Value};

use super::firewall::{bridge_firewall, not_off};
use super::netmode::delete_all;

pub const MGMT_VLAN_RANGE: (i64, i64) = (2, 4094);
/// `_BRIDGE_EBTABLES`.
pub const BRIDGE_EBTABLES: [&str; 3] = [
    "ebtables.sys.arpnat.",
    "ebtables.sys.eap.",
    "ebtables.sys.vlan.",
];
pub const DEFAULT_MTU: &str = "1500";

/// `_mgmt_key`: what its management writes in its interface's `netconf` (its model and its static
/// IP's) moves with it. The rest is the interface's own, or its IP aliases' (saved by the interface's
/// name): it stays.
fn mgmt_key(rest: &str) -> bool {
    ["role", "ip", "netmask", "autoip.status"].contains(&rest) || rest.starts_with("ip6.")
}

/// Where its web has the switch: airOS 8, bridge mode, not a Gen3 board (60 GHz: there it is
/// something else).
pub fn mgmt_vlan_offered(
    cfg: &Config,
    flavor: Option<&str>,
    board: &Map<String, Value>,
) -> Result<bool, String> {
    Ok(flavor == Some("v8") && net_mode(cfg) == "bridge" && !gen3(board)?)
}

/// The web's advanced network configuration (VLANs and bridges by hand): there it does not offer the
/// switch.
pub fn advanced_network(cfg: &Config) -> bool {
    cfg.get("gui.network.advanced.status") == Some("enabled")
}

/// `_ports`: a bridge's enabled ports.
fn ports<'a>(cfg: &'a Config, devname: &str) -> Result<Vec<&'a str>, String> {
    let Some(b) = bridge_of(cfg, devname)? else {
        return Ok(Vec::new());
    };
    let mut found = indices(cfg, &format!("bridge.{b}.port"))?;
    found.retain(|p| not_off(cfg, &format!("bridge.{b}.port.{p}.status")));
    let name = |p| cfg.get(&format!("bridge.{b}.port.{p}.devname"));
    Ok((found.into_iter())
        .map(|p| name(p).unwrap_or_default())
        .collect())
}

/// `_hw_ports`: the hardware interfaces, in the order of br0's ports.
fn hw_ports(cfg: &Config) -> Result<Vec<&str>, String> {
    let mut found = ports(cfg, "br0")?;
    found.retain(|port| HW_DEVNAME.is_match(port));
    Ok(found)
}

/// Its `getMgmtVlanId`: br1 with a port for each hardware interface; the ID of its first.
pub fn mgmt_vlan(cfg: &Config) -> Result<Option<i64>, String> {
    let ports = ports(cfg, "br1")?;
    // (in the Python's order: with no ports there, br0's are not read)
    let Some(first) = ports.first() else {
        return Ok(None);
    };
    if ports.len() != hw_ports(cfg)?.len() {
        return Ok(None);
    }
    let id = first.split_once('.');
    Ok(id.and_then(|(_, id)| py::py_int(id).ok()))
}

/// Its rules for the VLAN ID: required, a whole number, from 2 to 4094. An error only for a number of
/// more than 4,300 digits, which `int()` refuses.
pub fn mgmt_vlan_problem(value: &Value) -> Result<Option<String>, String> {
    let text = py::py_str(value);
    let text = py::py_strip(&text);
    if text.is_empty() {
        return Ok(Some(tr("VLAN ID required.", &[])));
    }
    if !is_digits(text) {
        return Ok(Some(tr("VLAN ID is invalid", &[])));
    }
    let (low, high) = MGMT_VLAN_RANGE;
    if (low..=high).contains(&py::py_int(text)?) {
        return Ok(None);
    }
    let range = [low, high].map(|end| Arg::Num(end.to_string()));
    let [min, max] = range;
    Ok(Some(tr(
        "VLAN ID must be between {min} and {max}",
        &[("min", min), ("max", max)],
    )))
}

/// `_renumber`: `prefix.N.*` numbered 1, 2, 3… again, in their order.
pub fn renumber(cfg: &mut Config, prefix: &str) -> Result<(), String> {
    let found = indices(cfg, prefix)?;
    let to = |digits: &str| {
        let old = py::py_int(digits).ok()?;
        let at = found.binary_search(&old).ok()? + 1;
        (i64::try_from(at) != Ok(old)).then_some(at)
    };
    // (a key of another shape stays: with no digits there, or a line end inside)
    let moved = |key: &str| {
        let (digits, rest) = (key.strip_prefix(prefix)?.strip_prefix('.')?).split_once('.')?;
        let rest = rest.strip_suffix('\n').unwrap_or(rest);
        let known = digits.chars().all(|c| py::py_decimal(c).is_some()) && !rest.contains('\n');
        Some(format!("{prefix}.{}.{rest}", to(digits).filter(|_| known)?))
    };
    let keys = cfg.keys().map(|key| (key.to_owned(), moved(key)));
    let keys: Vec<(String, Option<String>)> = keys.collect();
    let mut entries = Vec::new();
    for (old, new) in keys {
        if let Some(new) = new {
            entries.push((new, cfg.get(&old).unwrap_or_default().to_owned()));
            cfg.delete(&old);
        }
    }
    for (key, value) in entries {
        cfg.set(&key, &value);
    }
    Ok(())
}

/// `_merge` of an entry's fields, each with its value.
fn add(cfg: &mut Config, entry: &str, fields: &[(&str, &str)]) {
    for (field, value) in fields {
        cfg.set(&format!("{entry}.{field}"), value);
    }
}

/// `_add_netconf`: its `createNetconf` and `saveMtu` for a VLAN or a bridge.
fn add_netconf(cfg: &mut Config, devname: &str) -> Result<(), String> {
    let n = next_index(cfg, "netconf")?;
    let fields = [
        ("status", "enabled"),
        ("devname", devname),
        ("autoip.status", "disabled"),
        ("mtu", DEFAULT_MTU),
    ];
    add(cfg, &format!("netconf.{n}"), &fields);
    Ok(())
}

/// What its web saves when the management VLAN is turned on with `vlan_id`, or off (`None`): the
/// VLANs, br1 and their `netconf`, the management settings moved, the routes and DHCP clients of the
/// management with it, and the bridges' ebtables entries again (`None` = delete).
pub fn plan_mgmt_vlan(cfg: &Config, vlan_id: Option<i64>) -> Result<Updates, String> {
    let mut new = cfg.copy();
    let Some(ifc) = main_iface(&new, Some("v8"))? else {
        return Ok(Updates::new());
    };
    // Its management's settings, by what follows `netconf.N.`.
    let entry = format!("netconf.{}.", ifc.n);
    let mut moved = Updates::new();
    for key in cfg.keys() {
        if let Some(rest) = key.strip_prefix(&entry).filter(|rest| mgmt_key(rest)) {
            moved.insert(rest.to_owned(), cfg.get(key).map(str::to_owned));
            new.delete(key);
        }
    }
    if ifc.guessed {
        // (as its web saves it: the role, which it lacked)
        let role = moved.entry("role".to_owned());
        role.or_insert_with(|| Some("mlan".to_owned()));
    }
    let aliases = disable(&mut new)?;
    let mut target = "br0";
    if let Some(id) = vlan_id.filter(|&id| id != 0) {
        enable(&mut new, id)?;
        target = "br1";
    }
    let t = name(find(&new, "netconf", &[("devname", target)])?);
    for (rest, value) in &moved {
        new.set(
            &format!("netconf.{t}.{rest}"),
            value.as_deref().unwrap_or_default(),
        );
    }
    for (devname, rest, value) in aliases {
        if let Some(n) = find(&new, "netconf", &[("devname", &devname)])? {
            new.set(&format!("netconf.{n}.{rest}"), &value);
        }
    }
    for section in ["route", "route6", "dhcpc", "dhcp6c"] {
        for n in indices(&new, section)? {
            let key = format!("{section}.{n}.devname");
            if new.get(&key) == Some(&ifc.devname) {
                new.set(&key, target);
            }
        }
    }
    for prefix in ["netconf", "bridge", "vlan"] {
        renumber(&mut new, prefix)?;
    }
    for start in BRIDGE_EBTABLES {
        delete_all(&mut new, start);
    }
    let updates = bridge_firewall(&new, Some("v8"))?;
    merge(&mut new, &updates);
    let changes = cfg.diff(&new).into_iter();
    Ok(changes
        .map(|(key, _, after)| (key.to_owned(), after.map(str::to_owned)))
        .collect())
}

/// `disableMgmtVlan`: no VLANs (with their `netconf`) and no br1. It gives the IP aliases that go,
/// which are saved by their interface's name: that name, the key after `netconf.N.` and its value.
/// br1's stay if there is a br1 again.
fn disable(new: &mut Config) -> Result<Vec<(String, String, String)>, String> {
    let mut gone = BTreeSet::from(["br1".to_owned()]);
    for n in indices(new, "vlan")? {
        let field = |field| new.get(&format!("vlan.{n}.{field}")).unwrap_or("None");
        gone.insert(format!("{}.{}", field("devname"), field("id")));
    }
    let mut drop = vec!["vlan.".to_owned()];
    drop.extend(bridge_of(new, "br1")?.map(|b| format!("bridge.{b}.")));
    let mut aliases = Vec::new();
    for n in indices(new, "netconf")? {
        let entry = format!("netconf.{n}.");
        let devname = new.get(&format!("{entry}devname")).unwrap_or_default();
        if gone.contains(devname) {
            for key in new.keys() {
                let rest = key.strip_prefix(&entry).unwrap_or_default();
                if rest.starts_with("alias.") {
                    let value = new.get(key).unwrap_or_default();
                    aliases.push((devname.to_owned(), rest.to_owned(), value.to_owned()));
                }
            }
            drop.push(entry);
        }
    }
    for start in drop {
        delete_all(new, &start);
    }
    Ok(aliases)
}

/// `setMgmtVlanId`.
fn enable(new: &mut Config, id: i64) -> Result<(), String> {
    let hardware: Vec<String> = hw_ports(new)?.into_iter().map(str::to_owned).collect();
    let mut ports = Vec::new();
    for hw in hardware {
        let n = next_index(new, "vlan")?;
        new.set("vlan.status", "enabled");
        let fields = [
            ("status", "enabled"),
            ("id", &id.to_string()),
            ("devname", &hw),
        ];
        add(new, &format!("vlan.{n}"), &fields);
        let port = format!("{hw}.{id}");
        add_netconf(new, &port)?;
        ports.push(port);
    }
    let bridge = format!("bridge.{}", next_index(new, "bridge")?);
    let fields = [
        ("status", "enabled"),
        ("stp.status", "disabled"),
        ("devname", "br1"),
    ];
    add(new, &bridge, &fields);
    for (p, port) in (1..).zip(&ports) {
        let fields = [("status", "enabled"), ("devname", port.as_str())];
        add(new, &format!("{bridge}.port.{p}"), &fields);
    }
    add_netconf(new, "br1")?;
    if let Some(n) = find(new, "netconf", &[("devname", "br0")])? {
        // (a bridge's own: no automatic IP)
        new.set(&format!("netconf.{n}.autoip.status"), "disabled");
    }
    Ok(())
}
