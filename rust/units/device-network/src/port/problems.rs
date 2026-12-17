//! Network errors that would leave the device unreachable or out of service (`net_problems` of
//! `airos_tui/device/network.py`).
//!
//! A message that the Python writes in pieces, one a line, is written here with `concat!` in the
//! same pieces: whole, it would be a recorded value that the original never spells out, and gate's
//! `literals` refuses three of those.

use airos_tui_core_config::port::config::{Config, find, int};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_core_validation::port::validation::{Level, Problem};
use serde_json::Value;

use super::ipv4::{address, network};
use super::network::{
    Interface, default_route, dhcp_fallback, dhcp_server, ip_mode, lan_ifaces, main_iface, name,
    net_mode, pppoe_limits, pppoe_settings,
};

fn problem(level: Level, key: impl Into<String>, msg: String) -> Problem {
    Problem {
        level,
        key: key.into(),
        msg,
    }
}

/// The fallback IP of an interface on DHCP or PPPoE (the one it uses while no server answers, or
/// its session is down): its IP, its netmask and its key.
fn fallback(cfg: &Config, ifc: &Interface, mode: &str) -> Result<[String; 3], String> {
    let dev = &ifc.devname;
    if mode == "dhcp" {
        let k = find(cfg, "dhcpc", &[("devname", dev)])?;
        let (ip, mask) = dhcp_fallback(cfg, dev)?;
        return Ok([ip, mask, format!("dhcpc.{}.fallback", name(k))]);
    }
    let s = pppoe_settings(cfg, dev)?;
    let key = format!("ppp.{}.fallback", name(s.k));
    Ok([s.fallback, s.fallback_netmask, key])
}

/// An address that is its own network's or its broadcast (up to a /30): no device can have it,
/// and the interface would be left without access.
fn not_an_ip(ip: &str, netmask: &str, key: &str) -> Option<Problem> {
    let net = network(ip, netmask).filter(|net| net.prefix() <= 30)?;
    let ends = [net.first().to_string(), net.last().to_string()];
    let values = [("ip", Arg::Str(ip)), ("net", Arg::Str(&net.to_string()))];
    let msg = || {
        tr(
            concat!(
                "{ip} is the network or broadcast address of {net}; ",
                "it cannot be used as an IP."
            ),
            &values,
        )
    };
    ends.contains(&ip.to_owned())
        .then(|| problem(Level::Error, key, msg()))
}

/// The WAN fallback IP must not fall in the LAN network: while it is in use, the device would
/// have two interfaces on the same network and the LAN could be left without access.
fn fallback_problems(cfg: &Config, [ip, mask, key]: &[String; 3]) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    let fb = network(ip, mask);
    for lan in lan_ifaces(cfg)? {
        let Some(net) = network(&lan.ip, &lan.netmask) else {
            continue;
        };
        if fb.is_some_and(|fb| fb.overlaps(&net)) {
            let net = net.to_string();
            let values = [
                ("ip", Arg::Str(ip)),
                ("lan", Arg::Str(&lan.devname)),
                ("net", Arg::Str(&net)),
            ];
            let msg = tr(
                concat!(
                    "The WAN fallback IP ({ip}) is on the same network as the LAN ",
                    "{lan} ({net}): while it uses it, the LAN may be left without ",
                    "access."
                ),
                &values,
            );
            out.push(problem(Level::Warning, key, msg));
        }
    }
    Ok(out)
}

/// The PPPoE settings that the web refuses: no user, or an MTU or MRU out of its limits.
fn pppoe_problems(
    cfg: &Config,
    ifc: &Interface,
    flavor: Option<&str>,
) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    let s = pppoe_settings(cfg, &ifc.devname)?;
    let p = format!("ppp.{}", name(s.k));
    if py::py_strip(&s.name).is_empty() {
        let msg = tr(
            concat!(
                "PPPoE without a user: the provider will reject the ",
                "connection."
            ),
            &[],
        );
        out.push(problem(Level::Warning, format!("{p}.name"), msg));
    }
    let (mtu, mru) = pppoe_limits(cfg, ifc, flavor)?;
    for (field, value, hi) in [("mtu", &s.mtu, mtu), ("mru", &s.mru, mru)] {
        let v = int(&Value::from(value.as_str()))?;
        if v.is_none_or(|v| !(64..=hi).contains(&v)) {
            let empty = tr("empty", &[]);
            let shown = if value.is_empty() { &empty } else { value };
            let field_name = field.to_uppercase();
            let values = [
                ("field", Arg::Str(&field_name)),
                ("max", Arg::Num(hi.to_string())),
                ("value", Arg::Str(shown)),
            ];
            let msg = tr(
                concat!(
                    "The PPPoE {field} must be a number from 64 to {max} ",
                    "(now: {value})."
                ),
                &values,
            );
            out.push(problem(Level::Error, format!("{p}.{field}"), msg));
        }
    }
    Ok(out)
}

/// What is wrong with the main interface on a static IP: no address, its own network's or
/// broadcast address, a gateway that is not on its network, a LAN on the same network.
fn static_problems(cfg: &Config, ifc: &Interface) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    let (key, ip) = (format!("netconf.{}.ip", ifc.n), ifc.ip.as_str());
    let net = network(ip, &ifc.netmask);
    if ["", "0.0.0.0"].contains(&ip) {
        let values = [("iface", Arg::Str(&ifc.devname))];
        let msg = tr(
            concat!(
                "{iface} is on a static IP but has no address: you could not ",
                "get back in."
            ),
            &values,
        );
        out.push(problem(Level::Error, key, msg));
        return Ok(out);
    }
    let Some(net) = net else {
        return Ok(out);
    };
    out.extend(not_an_ip(ip, &ifc.netmask, &key));
    let (r, gw) = default_route(cfg)?;
    let gw_key = format!("route.{}.gateway", name(r));
    let gw_addr = Some(&gw).filter(|gw| !gw.is_empty()).map(|gw| address(gw));
    if gw_addr == Some(None) {
        let msg = tr(
            "The gateway {gateway} is not an IPv4 address.",
            &[("gateway", Arg::Str(&gw))],
        );
        out.push(problem(Level::Error, &gw_key, msg));
    }
    match gw_addr.flatten() {
        Some(_) if gw == ip => {
            let msg = tr("The gateway cannot be the device's own IP.", &[]);
            out.push(problem(Level::Error, gw_key, msg));
        }
        Some(gw_addr) if !net.contains(gw_addr) => {
            let net = net.to_string();
            let values = [("gateway", Arg::Str(&gw)), ("net", Arg::Str(&net))];
            let msg = tr(
                concat!(
                    "The gateway {gateway} is not on the network {net}: ",
                    "the device will not be able to reach it."
                ),
                &values,
            );
            out.push(problem(Level::Warning, gw_key, msg));
        }
        Some(_) => {}
        None => {
            let msg = tr(
                concat!(
                    "Without a gateway, the device will only be reachable ",
                    "from its own network."
                ),
                &[],
            );
            out.push(problem(Level::Warning, &key, msg));
        }
    }
    for lan in lan_ifaces(cfg)? {
        let lan_net = network(&lan.ip, &lan.netmask).filter(|lan_net| net.overlaps(lan_net));
        if let Some(lan_net) = lan_net {
            let (wan, lan_net) = (net.to_string(), lan_net.to_string());
            let values = [
                ("wan", Arg::Str(&wan)),
                ("lan", Arg::Str(&lan.devname)),
                ("lan_net", Arg::Str(&lan_net)),
            ];
            let msg = tr(
                concat!(
                    "The WAN ({wan}) and the LAN {lan} ({lan_net}) are on ",
                    "the same network: the router would not know where to ",
                    "send the traffic."
                ),
                &values,
            );
            out.push(problem(Level::Error, format!("netconf.{}.ip", lan.n), msg));
        }
    }
    Ok(out)
}

/// What is wrong with the DHCP server of a LAN: its range, out of the LAN's network or upside
/// down, or the LAN's own IP inside it.
fn dhcp_problem(cfg: &Config, lan: &Interface) -> Result<Option<Problem>, String> {
    let srv = dhcp_server(cfg, &lan.devname)?;
    let (Some(srv), Some(net)) = (srv.filter(|srv| srv.on), network(&lan.ip, &lan.netmask)) else {
        return Ok(None);
    };
    let key = format!("dhcpd.{}.start", srv.k);
    let (Some(start), Some(end)) = (address(&srv.start), address(&srv.end)) else {
        let msg = tr("The DHCP server range is not valid.", &[]);
        return Ok(Some(problem(Level::Error, key, msg)));
    };
    let (shown_start, shown_end, shown_net) = (start.to_string(), end.to_string(), net.to_string());
    let (start_arg, end_arg) = (Arg::Str(&shown_start), Arg::Str(&shown_end));
    let msg = if !net.contains(start) || !net.contains(end) {
        let values = [
            ("start", start_arg),
            ("end", end_arg),
            ("net", Arg::Str(&shown_net)),
        ];
        let text = tr(
            concat!(
                "The DHCP range {start}–{end} is not inside the LAN network ",
                "({net})."
            ),
            &values,
        );
        (Level::Error, text)
    } else if start > end {
        let values = [("start", start_arg), ("end", end_arg)];
        (
            Level::Error,
            tr(
                "The DHCP range starts ({start}) after it ends ({end}).",
                &values,
            ),
        )
    } else if address(&lan.ip).is_some_and(|ip| (start..=end).contains(&ip)) {
        let values = [("ip", Arg::Str(&lan.ip))];
        let text = tr(
            concat!(
                "The LAN IP ({ip}) is inside the DHCP range: it could be ",
                "handed out to another device."
            ),
            &values,
        );
        (Level::Warning, text)
    } else {
        return Ok(None);
    };
    Ok(Some(problem(msg.0, key, msg.1)))
}

/// Network errors that would leave the device unreachable or out of service.
pub fn net_problems(cfg: &Config, flavor: Option<&str>) -> Result<Vec<Problem>, String> {
    let mut out = Vec::new();
    let ifc = main_iface(cfg, flavor)?;
    let mode = match &ifc {
        Some(ifc) => ip_mode(cfg, &ifc.devname)?,
        None => "",
    };
    if let Some(ifc) = &ifc {
        if mode == "pppoe" {
            out.extend(pppoe_problems(cfg, ifc, flavor)?);
        }
        if ["dhcp", "pppoe"].contains(&mode) {
            let fallback = fallback(cfg, ifc, mode)?;
            out.extend(not_an_ip(&fallback[0], &fallback[1], &fallback[2]));
            if net_mode(cfg) != "bridge" {
                out.extend(fallback_problems(cfg, &fallback)?);
            }
        }
    }
    for lan in lan_ifaces(cfg)? {
        out.extend(not_an_ip(
            &lan.ip,
            &lan.netmask,
            &format!("netconf.{}.ip", lan.n),
        ));
    }
    if let Some(ifc) = ifc.as_ref().filter(|_| mode == "static") {
        out.extend(static_problems(cfg, ifc)?);
    }
    for lan in lan_ifaces(cfg)? {
        out.extend(dhcp_problem(cfg, &lan)?);
    }
    Ok(out)
}
