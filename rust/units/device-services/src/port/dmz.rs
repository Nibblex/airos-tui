//! The device's management ports that the DMZ does not forward, regenerated as each web does when it
//! saves the Services page.

use airos_tui_core_config::port::config::{Config, Updates, cfg_def, find, merge, v8_on};
use airos_tui_core_config::port::py;
use airos_tui_device_netmode::port::firewall::nat_devname;
use airos_tui_device_netmode::port::netmode::restore_network;
use airos_tui_device_network::port::network::{main_iface, net_mode};

/// The services whose ports, and whether they are on, are in the DMZ's management list.
pub const DMZ_SERVICES: [&str; 6] = ["httpd", "sshd", "telnetd", "snmp", "discovery", "airview"];

/// A port of the device, and its protocol.
type Port<'a> = (&'a str, &'a str);

/// The ports that the DMZ does not forward (UDP 10001 only with discovery on). Nothing when there is
/// no DMZ or it forwards those ports too.
pub fn dmz_mgmt_exceptions(cfg: &Config, flavor: Option<&str>) -> Result<Updates, String> {
    if flavor == Some("v6") {
        Ok(dmz_mgmt_v6(cfg))
    } else {
        dmz_mgmt_v8(cfg)
    }
}

/// `cfg_update_dmz_mgmt()` in lib/link.inc.
fn dmz_mgmt_v6(cfg: &Config) -> Updates {
    let on = |key: &str, default| cfg_def(cfg, key, default) == "enabled";
    let dmz = [
        "iptables.status",
        "iptables.sys.status",
        "iptables.sys.dmz.status",
        "iptables.sys.dmz.1.except.status",
    ];
    let mut up = Updates::new();
    if net_mode(cfg) == "bridge" || !dmz.iter().all(|key| on(key, "disabled")) {
        return up;
    }
    let mut ports = vec![
        (cfg_def(cfg, "httpd.port", "80"), "TCP"),
        (cfg_def(cfg, "airview.tcp_port", "18888"), "TCP"),
        ("8", "ICMP"),
        ("9", "UDP"),
    ];
    for (status, default, key, port) in [
        ("sshd.status", "enabled", "sshd.port", "22"),
        ("httpd.https.status", "disabled", "httpd.https.port", "443"),
        ("telnetd.status", "disabled", "telnetd.port", "23"),
    ] {
        if on(status, default) {
            ports.push((cfg_def(cfg, key, port), "TCP"));
        }
    }
    if on("snmp.status", "disabled") {
        ports.push(("161", "UDP"));
    }
    if on("discovery.status", "enabled") {
        ports.push(("10001", "UDP"));
    }
    let list = "iptables.sys.dmz.1.except";
    write(&mut up, list, &ports, ["port", "proto", "status"]);
    // (the rest of the list, up to 8, off)
    for i in ports.len() + 1..9 {
        let status = format!("{list}.{i}.status");
        if on(&status, "disabled") {
            up.insert(status, Some("disabled".to_owned()));
        }
    }
    up
}

/// The WAN's DMZ exception list as airOS 8 rebuilds it (`iptSysLoad` and the WAN model's save): the
/// old entries go away and the new ones are numbered from 1.
fn dmz_mgmt_v8(cfg: &Config) -> Result<Updates, String> {
    let mut up = Updates::new();
    if net_mode(cfg) == "bridge" {
        return Ok(up);
    }
    let Some(wan) = main_iface(cfg, Some("v8"))? else {
        return Ok(up);
    };
    if !v8_on(cfg, "iptables.sys.dmz.status") {
        return Ok(up);
    }
    let devname = nat_devname(cfg, &wan)?;
    let Some(k) = find(cfg, "iptables.sys.dmz", &[("devname", devname)])? else {
        return Ok(up);
    };
    let list = format!("iptables.sys.dmz.{k}.except");
    if !v8_on(cfg, &format!("iptables.sys.dmz.{k}.status"))
        || !v8_on(cfg, &format!("{list}.status"))
    {
        return Ok(up);
    }
    let mut ports = vec![("8", "ICMP"), ("9", "UDP")];
    for (section, key, port) in [
        ("httpd", "httpd.port", "80"),
        ("sshd", "sshd.port", "22"),
        ("httpd.https", "httpd.https.port", "443"),
        ("telnetd", "telnetd.port", "23"),
    ] {
        if v8_on(cfg, &format!("{section}.status")) {
            let own = cfg.get(key).filter(|port| !port.is_empty());
            ports.push((own.unwrap_or(port), "TCP"));
        }
    }
    if v8_on(cfg, "snmp.status") {
        ports.push(("161", "UDP"));
    }
    if v8_on(cfg, "discovery.status") {
        ports.push(("10001", "UDP"));
    }
    let old = cfg.keys().filter(|key| of_entry(key, &list));
    up.extend(old.map(|key| (key.to_owned(), None)));
    write(&mut up, &list, &ports, ["status", "port", "proto"]);
    Ok(up)
}

/// Writes `list`'s entries, numbered from 1, each one's fields in that order.
fn write(up: &mut Updates, list: &str, ports: &[Port], fields: [&str; 3]) {
    for (i, (port, proto)) in (1..).zip(ports) {
        for field in fields {
            let value = match field {
                "port" => port,
                "proto" => proto,
                _ => "enabled",
            };
            up.insert(format!("{list}.{i}.{field}"), Some(value.to_owned()));
        }
    }
}

/// `re.match(rf"^{re.escape(list)}\.\d+\.", key)`: whether a key is of a numbered entry of `list`.
pub fn of_entry(key: &str, list: &str) -> bool {
    let rest = key
        .strip_prefix(list)
        .and_then(|rest| rest.strip_prefix('.'));
    rest.and_then(|rest| rest.split_once('.'))
        .is_some_and(|(n, _)| !n.is_empty() && n.chars().all(|c| py::py_decimal(c).is_some()))
}

/// `restore_network`, with the DMZ's management ports following the services as they are prepared
/// (when they changed: the device's list is the one of its own services).
pub fn network_back(
    cfg: &Config,
    original: &Config,
    flavor: Option<&str>,
) -> Result<Config, String> {
    let mut new = restore_network(cfg, original, flavor)?;
    let section = |key: &str| key.split('.').next().unwrap_or_default().to_owned();
    let changes = original.diff(cfg);
    let mut changed = changes.iter().map(|(key, ..)| section(key));
    if changed.any(|section| DMZ_SERVICES.contains(&section.as_str())) {
        let exceptions = dmz_mgmt_exceptions(&new, flavor)?;
        merge(&mut new, &exceptions);
    }
    Ok(new)
}
