//! The network modes (bridge, router or SOHO), as the web changes them: the modes of a board, the
//! template that each one loads, the change from one to another and back, and what is lost with it.
//!
//! A function that looks for the number of a key fails as `core-config`'s `indices` does, for one
//! past 64 bits.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use airos_tui_core_config::port::config::{Config, Flavor, Updates, indices, int, merge, on};
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::{n_, tr};
use airos_tui_device_network::port::ipv4::{address, network};
use airos_tui_device_network::port::network::{
    bridge_of, default_route, dhcp_fallback, main_iface, net_ifaces, net_mode, plan_dhcp,
};
use airos_tui_device_templates::port::templates::{mode_sections, mode_template};
use serde_json::{Map, Value};

use super::firewall::{bridge_firewall, plan_block_mgmt, plan_nat};

/// What `iface_side` answers, as the user reads it (msgids).
pub const SIDE_TEXT: [(&str, &str); 3] = [
    ("wired", n_("the cable (Ethernet)")),
    ("wireless", n_("the wireless link")),
    ("both", n_("the cable and the wireless link")),
];

/// Each mode that a board may have, with its bit in `board.netmodes`.
const MODE_BITS: [(&str, i64); 3] = [("bridge", 1), ("router", 2), ("soho", 4)];

/// The most bridges, one inside another, that `iface_side` goes into: as many as Python's limit of
/// calls (`sys.getrecursionlimit()`). Python raises some bridges before, as it counts every call on
/// the way, its caller's too (`docs/design.md`).
pub const RECURSION_LIMIT: usize = 1000;

/// What a new mode may lose: a section, and its name (a msgid).
const LOSSES: [(&str, &str); 14] = [
    ("iptables.sys.masq", "NAT"),
    ("iptables.sys.portfw", n_("port forwarding")),
    ("iptables.sys.fw", n_("firewall rules")),
    ("ebtables.sys.fw", n_("firewall rules")),
    ("iptables.sys.dmz", "DMZ"),
    ("vlan", "VLAN"),
    ("tshaper", n_("traffic shaping")),
    ("ppp", "PPPoE"),
    ("dhcpd", n_("DHCP server")),
    ("dhcprelay", n_("DHCP relay")),
    ("dhcp6d", n_("DHCPv6 server")),
    ("route6", n_("IPv6 routes")),
    ("igmpproxy", n_("multicast (IGMP)")),
    ("upnpd", "UPnP"),
];

/// Which web's sections and templates: airOS 6's, or airOS 8's for any other.
fn web(flavor: Option<&str>) -> &'static str {
    if flavor == Some("v6") { "v6" } else { "v8" }
}

/// `_int(board.get(key))`.
fn number(board: &Map<String, Value>, key: &str) -> Result<Option<i64>, String> {
    board.get(key).map_or(Ok(None), int)
}

/// `_in_sections`: whether a key is one of the sections, or inside one.
pub fn in_sections(key: &str, sections: &[&str]) -> bool {
    let inside = |rest: &str| rest.is_empty() || rest.starts_with('.');
    (sections.iter()).any(|section| key.strip_prefix(section).is_some_and(inside))
}

/// What a `for` of Python takes out of a value of the bridge: the items of a list, a tuple or a set
/// (in the bridge's order), a dict's keys and a text's characters.
pub fn iterated(value: &Value) -> Result<Vec<Value>, String> {
    let marked = |marker| value.get(marker).and_then(Value::as_array);
    if let Some(items) = marked("$tuple").or(marked("$set")) {
        return Ok(items.clone());
    }
    if let Some(pairs) = marked("$dict") {
        return Ok(pairs.iter().map(|pair| pair[0].clone()).collect());
    }
    match py::kind(value) {
        Kind::List(items) => Ok(items.to_vec()),
        Kind::Dict(map) => Ok(map.keys().map(|key| key.as_str().into()).collect()),
        Kind::Str(text) => Ok(text.chars().map(|c| c.to_string().into()).collect()),
        _ => {
            let kind = py::py_type(value);
            Err(format!("TypeError: '{kind}' object is not iterable"))
        }
    }
}

/// A section, or Python's error of `section + "."` for what is no text.
pub fn section(item: &Value) -> Result<&str, String> {
    let kind = match item {
        Value::Array(_) => "list",
        _ if item.get("$tuple").is_some() => "tuple",
        _ => {
            let kind = py::py_type(item);
            let error = format!("TypeError: unsupported operand type(s) for +: '{kind}' and 'str'");
            return item.as_str().ok_or(error);
        }
    };
    Err(format!(
        "TypeError: can only concatenate {kind} (not \"str\") to {kind}"
    ))
}

/// Modes the board supports (`board.netmodes`: 1 bridge, 2 router, 4 SOHO). Without that value, only
/// bridge, as airOS 8 does.
pub fn board_netmodes(board: &Map<String, Value>) -> Result<Vec<&'static str>, String> {
    let mask = number(board, "board.netmodes")?.unwrap_or(1);
    let modes = MODE_BITS.iter().filter(|(_, bit)| mask & bit != 0);
    Ok(modes.map(|(mode, _)| *mode).collect())
}

pub fn two_ports(board: &Map<String, Value>) -> Result<bool, String> {
    Ok(number(board, "board.phycount")?.is_some_and(|count| count > 1))
}

pub fn is_ap(cfg: &Config) -> bool {
    let mode = cfg.get("radio.1.mode").unwrap_or_default();
    mode.to_lowercase() == "master"
}

/// Whether it is the name of a radio's interface, or of a VLAN on it.
pub fn is_wireless(devname: &str) -> bool {
    devname.starts_with("ath") || devname.starts_with("wlan")
}

/// The names of the ports of `bridge.b`, `""` for one with none.
pub fn port_names(cfg: &Config, b: i64) -> Result<Vec<&str>, String> {
    let ports = indices(cfg, &format!("bridge.{b}.port"))?.into_iter();
    let name = |p| cfg.get(&format!("bridge.{b}.port.{p}.devname"));
    Ok(ports.map(|p| name(p).unwrap_or_default()).collect())
}

/// `wired`, `wireless` or `both` (a bridge with ports of both kinds).
pub fn iface_side(cfg: &Config, devname: &str) -> Result<&'static str, String> {
    side_inside(cfg, devname, &mut Vec::new())
}

/// `iface_side`, with the bridges on the way to this one: Python calls itself for each port, and one
/// that has itself inside ends in its `RecursionError`. Here that would end the program, so the error
/// comes at once, and past `RECURSION_LIMIT` bridges, some more than Python goes into.
///
/// `pub` for the tests: that many bridges, one inside another, take minutes without optimizations.
pub fn side_inside<'a>(
    cfg: &'a Config,
    devname: &'a str,
    way: &mut Vec<&'a str>,
) -> Result<&'static str, String> {
    if is_wireless(devname) {
        return Ok("wireless");
    }
    let Some(b) = bridge_of(cfg, devname)? else {
        return Ok("wired");
    };
    if way.contains(&devname) || way.len() >= RECURSION_LIMIT {
        return Err("RecursionError: maximum recursion depth exceeded".to_owned());
    }
    way.push(devname);
    let mut kinds = BTreeSet::new();
    for port in port_names(cfg, b)? {
        if !port.is_empty() {
            kinds.insert(side_inside(cfg, port, way)?);
        }
    }
    way.pop();
    let only = kinds.pop_first().unwrap_or("wired");
    Ok(if kinds.is_empty() { only } else { "both" })
}

/// Deletes the keys that start with `start`.
pub fn delete_all(cfg: &mut Config, start: &str) {
    let keys = cfg.keys().filter(|key| key.starts_with(start));
    let keys: Vec<String> = keys.map(str::to_owned).collect();
    for key in keys {
        cfg.delete(&key);
    }
}

/// `_drop_iface`: takes an interface out, and out of the bridges.
fn drop_iface(cfg: &mut Config, dev: &str) -> Result<(), String> {
    for n in indices(cfg, "netconf")? {
        if cfg.get(&format!("netconf.{n}.devname")) == Some(dev) {
            delete_all(cfg, &format!("netconf.{n}."));
        }
    }
    for b in indices(cfg, "bridge")? {
        for p in indices(cfg, &format!("bridge.{b}.port"))? {
            let port = format!("bridge.{b}.port.{p}.");
            if cfg.get(&format!("{port}devname")) == Some(dev) {
                delete_all(cfg, &port);
            }
        }
    }
    Ok(())
}

/// The default configuration that the web loads when the mode is chosen.
pub fn netmode_template(
    flavor: Option<&str>,
    target: &str,
    ap: bool,
    eth1: bool,
) -> Result<Config, String> {
    let text = if target == "router" {
        // (airOS 6: getNetworkConfig() in ubnt.net.js; airOS 8: i.a.get() in its web)
        let (wireless, wired) = match (flavor, eth1) {
            (Some("v6"), true) => ("ath0", "br0"),
            (Some("v6"), false) => ("ath0", "eth0"),
            (_, true) => ("br0", "br1"),
            (_, false) => ("br0", "eth0"),
        };
        let (lan, wan) = if ap {
            (wireless, wired)
        } else {
            (wired, wireless)
        };
        let name = if eth1 {
            "router_with_bridge"
        } else {
            "router_no_bridge"
        };
        let text = mode_template(web(flavor), name)?;
        text.replace("LAN", lan).replace("WAN", wan)
    } else {
        mode_template(web(flavor), target)?.to_owned()
    };
    let mut cfg = Config::new(&text, Flavor::V8);
    cfg.set("netmode", target);
    if !eth1 {
        // single-port boards: the web removes eth1
        drop_iface(&mut cfg, "eth1")?;
    }
    Ok(cfg)
}

/// `cfg` without the keys of those sections.
fn without(cfg: &Config, sections: &[&str]) -> Config {
    let mut new = cfg.copy();
    for key in cfg.keys().filter(|key| in_sections(key, sections)) {
        new.delete(key);
    }
    new
}

/// The configuration that the web saves when the mode is changed and what it proposes is accepted.
pub fn switch_netmode(
    cfg: &Config,
    flavor: Option<&str>,
    target: &str,
    board: &Map<String, Value>,
) -> Result<Config, String> {
    let v6 = flavor == Some("v6");
    let flavor = Some(web(flavor));
    let mut new = without(cfg, mode_sections(web(flavor))?);
    let template = netmode_template(flavor, target, is_ap(cfg), two_ports(board)?)?;
    for key in template.keys() {
        new.set(key, template.get(key).unwrap_or_default());
    }
    if v6 {
        // airOS 6 keeps the MTU of the interfaces that remain (the last one's of a name)
        let before = net_ifaces(cfg)?;
        for ifc in net_ifaces(&new)? {
            let mut same = before.iter().rev().filter(|i| i.devname == ifc.devname);
            if let Some(old) = same.find(|i| !i.mtu.is_empty()) {
                new.set(&format!("netconf.{}.mtu", ifc.n), &old.mtu);
            }
        }
    }
    let wan = if target == "bridge" {
        None
    } else {
        main_iface(&new, flavor)?
    };
    if let Some(wan) = wan {
        let (fallback, mask) = dhcp_fallback(&new, &wan.devname)?;
        let updates = plan_dhcp(&new, &wan, &fallback, &mask)?; // what the WAN form saves
        merge(&mut new, &updates);
        if !v6 && target == "router" {
            // net:netmode:changed: NAT enabled
            let updates = plan_nat(&new, &wan, true)?;
            merge(&mut new, &updates);
        }
        if v6 {
            if net_mode(cfg) != target {
                // oldNetMode: management blocked
                let updates = plan_block_mgmt(&new, &wan, true)?;
                merge(&mut new, &updates);
            }
            new.set("route.status", "enabled");
        }
    }
    let updates = bridge_firewall(&new, flavor)?;
    merge(&mut new, &updates);
    Ok(new)
}

/// Go back to the mode the device has: its network as it is (the web keeps a copy).
pub fn restore_network(
    cfg: &Config,
    original: &Config,
    flavor: Option<&str>,
) -> Result<Config, String> {
    let sections = mode_sections(web(flavor))?;
    let mut new = without(cfg, sections);
    let kept = original.keys().filter(|key| in_sections(key, sections));
    let mut back: Updates = kept
        .map(|key| (key.to_owned(), original.get(key).map(str::to_owned)))
        .collect();
    let mode = original.get("netmode").map(str::to_owned);
    back.insert("netmode".to_owned(), mode);
    merge(&mut new, &back);
    Ok(new)
}

/// What the current network has configured and is lost when it is rebuilt (the sections that the
/// flavor's web deletes: `mode_sections`; airOS 6 keeps its VLANs and UPnP).
pub fn network_losses(cfg: &Config, flavor: Option<&str>) -> Result<Vec<String>, String> {
    let sections = mode_sections(web(flavor))?;
    let mut out: Vec<&str> = Vec::new();
    for (prefix, label) in LOSSES {
        if !in_sections(prefix, sections) {
            continue;
        }
        let (section, entries) = (cfg.get(&format!("{prefix}.status")), indices(cfg, prefix)?);
        if section == Some("disabled") || out.contains(&label) {
            continue;
        }
        let used = if entries.is_empty() {
            section == Some("enabled")
        } else {
            (entries.iter()).any(|n| on(cfg, &format!("{prefix}.{n}.status")))
        };
        if used {
            out.push(label);
        }
    }
    let (default, _) = default_route(cfg)?;
    let mut routes = indices(cfg, "route")?.into_iter();
    if routes.any(|n| Some(n) != default && on(cfg, &format!("route.{n}.status"))) {
        out.push(n_("static routes"));
    }
    for n in indices(cfg, "netconf")? {
        let aliases = format!("netconf.{n}.alias");
        let ip = |a| cfg.get(&format!("{aliases}.{a}.ip"));
        if (indices(cfg, &aliases)?.into_iter()).any(|a| ip(a).is_some_and(|ip| !ip.is_empty())) {
            out.push(n_("additional IPs (aliases)"));
            break;
        }
    }
    Ok(out.into_iter().map(|label| tr(label, &[])).collect())
}

/// DHCP range for a LAN: the part of its network after the device's IP (before it, if it is the last
/// one); two empty texts for a network too small.
pub fn lan_range(ip: &str, netmask: &str) -> (String, String) {
    let net = network(ip, netmask).filter(|net| net.size() >= 4);
    let Some((net, me)) = net.zip(address(ip).map(u32::from)) else {
        return Default::default();
    };
    let (first, last) = (u32::from(net.first()) + 1, u32::from(net.last()) - 1);
    let (low, high) = if me < last {
        (me + 1, last)
    } else {
        (first, me - 1)
    };
    (
        Ipv4Addr::from(low).to_string(),
        Ipv4Addr::from(high).to_string(),
    )
}
