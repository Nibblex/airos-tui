//! What airOS 8's main page lists in its device details (`device.py:583-716`): the firewall's
//! rules as `ebtables -L` (bridge) or `iptables -L -v -n` (router) print them, port forwarding's
//! NAT rules, and the DHCP server's leases.
//!
//! As in the Python: a rule's indexes are rebuilt from `int(n)` (so `t.01.cmd` alone is a
//! `KeyError`), its words are split on Python's whitespace, a router rule without `--protocol`
//! raises (the Python's eagerly evaluated default), and a missing LAN address prints `None`.
//! Each raise is an `Err`: the request gets no answer.

use std::collections::BTreeSet;

use airos_tui_core_i18n::port::repr::repr;
use airos_tui_sim_data::port::py::py_isspace;
use airos_tui_sim_data::port::tables;
use indexmap::IndexMap;
use serde_json::{Value, json};

use crate::device::{Device, Int, get, get_or, numbered};

/// `table.get(key)` of one of `sim-data`'s pairs.
fn lookup(table: &[(&'static str, &'static str)], key: &str) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// `cmd.split()`: the words between runs of Python's whitespace.
fn words(cmd: &str) -> impl Iterator<Item = &str> {
    cmd.split(py_isspace).filter(|w| !w.is_empty())
}

/// `_rule_fields(cmd)`: `{option: (value, negated)}`, with `!` before the option or after it.
fn rule_fields(cmd: &str) -> IndexMap<&str, (&str, bool)> {
    let (mut out, mut neg, mut opt) = (IndexMap::new(), false, None);
    for word in words(cmd) {
        if word == "!" {
            neg = true;
        } else if word.starts_with('-') && opt.is_none() {
            opt = Some(word);
        } else if let Some(option) = opt.take() {
            out.insert(option, (word, neg));
            neg = false;
        }
    }
    out
}

/// `_ipt_row`'s `addr(a)`: `!` in front if negated, without `/32`, to 20 chars.
fn ipt_addr(a: &str) -> String {
    let neg = a.starts_with('!');
    let a = a.trim_start_matches('!');
    let a = if a.is_empty() { "0.0.0.0/0" } else { a };
    let a = a.strip_suffix("/32").unwrap_or(a);
    format!("{}{a:<20}", if neg { "!" } else { " " })
}

fn or_star(iface: &str) -> &str {
    if iface.is_empty() { "*" } else { iface }
}

/// `_ipt_row(...)`: a rule as `iptables -L -v -n` lists it, with a real 8.7.14's columns.
fn ipt_row(
    target: &str,
    proto: &str,
    (iface_in, iface_out): (&str, &str),
    src: &str,
    dst: &str,
    matched: &str,
) -> String {
    let row = format!(
        "{:>5} {:>5} {target:<11}{proto:<5}--  {:<7}{:<7}{}{}",
        0,
        0,
        or_star(iface_in),
        or_star(iface_out),
        ipt_addr(src),
        ipt_addr(dst)
    );
    if matched.is_empty() {
        row
    } else {
        format!("{row} {matched}")
    }
}

/// `_ipt_ports(proto, sport, dport)`: `tcp spt:67 dpt:68`, `dpts:1000:2000`, `dpt:!53`.
fn ipt_ports(proto: &str, sport: (&str, bool), dport: (&str, bool)) -> String {
    let parts: Vec<String> = [("spt", sport), ("dpt", dport)]
        .iter()
        .filter(|(_, (value, _))| !value.is_empty())
        .map(|(name, (value, neg))| {
            let many = if value.contains(':') { "s" } else { "" };
            let not = if *neg { "!" } else { "" };
            format!("{name}{many}:{not}{value}")
        })
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("{proto} {}", parts.join(" "))
    }
}

/// `_ebtables_listed(cmd)`: a rule as `ebtables -L` lists it (as a real 8.7.14 does): `-p` by
/// name, the interfaces, the addresses, the protocol by name, then the ports.
fn ebtables_listed(cmd: &str) -> String {
    let f = rule_fields(cmd);
    let ether = f.get("-p").map_or("", |(value, _)| *value);
    let pre = if ether == "0x86dd" { "--ip6-" } else { "--ip-" };
    let field = |name: &str| {
        let (value, neg) = f.get(format!("{pre}{name}").as_str())?;
        Some(format!(
            "{pre}{name} {}{value}",
            if *neg { "! " } else { "" }
        ))
    };
    let mut out = vec![format!(
        "-p {}",
        lookup(tables::EB_PROTOS, ether).unwrap_or(ether)
    )];
    for flag in ["-i", "-o"] {
        if let Some((value, _)) = f.get(flag) {
            out.push(format!("{flag} {value}"));
        }
    }
    out.extend(["src", "dst"].iter().filter_map(|n| field(n)));
    if let Some((value, _)) = f.get(format!("{pre}protocol").as_str()) {
        let name = lookup(tables::IP_PROTOS, value).unwrap_or(value);
        out.push(format!("{pre}proto {name}"));
    }
    out.extend(["sport", "dport"].iter().filter_map(|n| field(n)));
    let target = f.get("-j").map_or("DROP", |(value, _)| *value);
    out.push(format!("-j {target}"));
    out.join(" ")
}

/// `sorted({int(n) for k in c if re.fullmatch(rf"{prefix}(\d+){suffix}", k)})`.
fn indexes(c: &crate::device::Cfg, prefix: &str, suffix: &str) -> Result<BTreeSet<Int>, String> {
    let mut out = BTreeSet::new();
    for key in c.keys() {
        if let Some(n) = numbered(key, prefix, suffix) {
            out.insert(Int::parse(n)?);
        }
    }
    Ok(out)
}

impl Device {
    /// `_rules(table)`: the commands of the table's rules that are not disabled, by number.
    fn rules(&self, table: &str) -> Result<Vec<&str>, String> {
        let c = &self.running;
        let mut out = Vec::new();
        for n in indexes(c, &format!("{table}."), ".cmd")? {
            let n = n.text();
            if get(c, &format!("{table}.{n}.status")) == Some("disabled") {
                continue;
            }
            let key = format!("{table}.{n}.cmd");
            let cmd = get(c, &key).ok_or_else(|| format!("KeyError: {}", repr(&key)))?;
            out.push(cmd);
        }
        Ok(out)
    }

    /// `firewall_listing()` (`device.py:622-651`): `/api/firewall/user-rules`, as a real 8.7.14
    /// and 8.7.25 list it: in bridge mode the ebtables chain FIREWALL (the jump to FIREWALL6
    /// first if the IPv6 firewall is on), in router mode the iptables chain FIREWALL; P2P rules
    /// are left out, as the device does not apply them.
    pub fn firewall_listing(&self) -> Result<String, String> {
        let c = &self.running;
        let bridge = get_or(c, "netmode", "bridge") == "bridge";
        let status = if bridge {
            "ebtables.sys.fw.status"
        } else {
            "iptables.sys.fw.status"
        };
        let fw = get(c, status) == Some("enabled");
        if bridge {
            let rules = if fw {
                self.rules("ebtables")?
            } else {
                Vec::new()
            };
            let mut entries = Vec::new();
            if get(c, "ebtables.sys.fw6.status") == Some("enabled") {
                entries.push("-p IPv6 -j FIREWALL6, pcnt = 0 -- bcnt = 0".to_owned());
            }
            entries.extend(
                rules
                    .iter()
                    .filter(|r| !r.contains("FIREWALL6") && !words(r).any(|w| w == "p2p"))
                    .map(|r| format!("{} , pcnt = 0 -- bcnt = 0", ebtables_listed(r))),
            );
            let mut lines = vec![
                "Bridge table: filter".to_owned(),
                String::new(),
                format!(
                    "Bridge chain: FIREWALL, entries: {}, policy: RETURN",
                    entries.len()
                ),
            ];
            lines.extend(entries);
            return Ok(lines.join("\n") + "\n");
        }
        let mut lines = vec![
            "Chain FIREWALL (2 references)".to_owned(),
            tables::IPT_HEADER.to_owned(),
        ];
        let rules = if fw {
            self.rules("iptables")?
        } else {
            Vec::new()
        };
        for cmd in rules {
            if cmd.contains("FIREWALL6") || cmd.contains("ipp2p") {
                continue;
            }
            let f = rule_fields(cmd);
            let Some(&(protocol, _)) = f.get("--protocol") else {
                return Err("TypeError: 'NoneType' object is not subscriptable".into());
            };
            let proto = lookup(tables::IPT_PROTOS, protocol).unwrap_or(protocol);
            let value = |option: &str, default: &'static str| {
                f.get(option).map_or(default, |(value, _)| *value)
            };
            let negated = |option: &str| {
                let (value, neg) = f.get(option).copied().unwrap_or(("", false));
                format!("{}{value}", if neg { "!" } else { "" })
            };
            let ports = if matches!(proto, "tcp" | "udp") {
                let port = |option: &str| f.get(option).copied().unwrap_or(("", false));
                ipt_ports(proto, port("--sport"), port("--dport"))
            } else {
                String::new()
            };
            lines.push(ipt_row(
                value("-j", "DROP"),
                proto,
                (value("-i", ""), value("-o", "")),
                &negated("--src"),
                &negated("--dst"),
                &ports,
            ));
        }
        Ok(lines.join("\n") + "\n")
    }

    /// `portfw_listing()` (`device.py:671-698`): `/api/firewall/port-forward`, its notice while
    /// port forwarding is off (in the web's language); on, its NAT rules as a real 8.7.14 lists
    /// them: a DNAT for each rule and, for those open to any source, a SNAT to the LAN's
    /// address.
    pub fn portfw_listing(&self) -> Result<String, String> {
        let c = &self.running;
        if get(c, "iptables.sys.portfw.status") != Some("enabled") {
            let notice = lookup(tables::PORTFW_OFF, &self.ui_lang)
                .or_else(|| lookup(tables::PORTFW_OFF, "en"))
                .unwrap_or("");
            return Ok(notice.to_owned());
        }
        // `next((c.get(f"netconf.{n}.ip") for … role == "lan"), "")`: `None` prints as `None`
        let mut items: Vec<(&String, &String)> = c.iter().collect();
        items.sort();
        let lan_ip = items
            .iter()
            .find_map(|(k, v)| {
                let n = numbered(k, "netconf.", ".role").filter(|_| *v == "lan")?;
                Some(get(c, &format!("netconf.{n}.ip")).unwrap_or("None"))
            })
            .unwrap_or("");
        let mut dnat = vec![
            "Chain PREROUTING (1 references)".to_owned(),
            tables::IPT_HEADER.to_owned(),
        ];
        let mut snat = vec![
            "Chain POSTROUTING (1 references)".to_owned(),
            tables::IPT_HEADER.to_owned(),
        ];
        for n in indexes(c, "iptables.sys.portfw.", ".host")? {
            let p = format!("iptables.sys.portfw.{}.", n.text());
            let key = |name: &str| format!("{p}{name}");
            if get(c, &key("status")) == Some("disabled") {
                continue;
            }
            let proto = get_or(c, &key("proto"), "tcp");
            let host = get(c, &key("host")).unwrap_or("");
            let port = get(c, &key("port")).filter(|p| !p.is_empty());
            let src = get_or(c, &key("src"), "0.0.0.0/0");
            let dev = get(c, &key("devname")).unwrap_or("");
            let dst = get_or(c, &key("dst"), "0.0.0.0/0");
            let dport = get(c, &key("dport")).unwrap_or("");
            let to_port = port.map_or(String::new(), |port| format!(":{port}"));
            let matched = format!(
                "{} to:{host}{to_port}",
                ipt_ports(proto, ("", false), (dport, false))
            );
            dnat.push(ipt_row("DNAT", proto, (dev, ""), src, dst, &matched));
            if src == "0.0.0.0/0" {
                let ports = port.map_or(String::new(), |port| {
                    ipt_ports(proto, ("", false), (port, false))
                });
                let ports = if ports.is_empty() {
                    ports
                } else {
                    format!("{ports} ")
                };
                let matched = format!("{ports}to:{lan_ip}");
                snat.push(ipt_row("SNAT", proto, ("", dev), "", host, &matched));
            }
        }
        Ok(dnat.join("\n") + "\n\n\n" + &snat.join("\n") + "\n")
    }

    /// `leases()` (`device.py:707-716`): `/api/dhcp-server/leases`, `{"ok": true}` with no DHCP
    /// server (as a real 8.7.25 in bridge mode); with one, `LEASES` in its range.
    pub fn leases(&self) -> Value {
        let entries = self.dhcpd_entries();
        let Some(first) = entries.first() else {
            return json!({"ok": true});
        };
        if get_or(&self.running, "netmode", "bridge") == "bridge" {
            return json!({"ok": true});
        }
        let start = get_or(
            &self.running,
            &format!("dhcpd.{first}.start"),
            "192.168.1.2",
        );
        let net = start.rsplit_once('.').map_or(start, |(net, _)| net);
        let leases: Vec<Value> = tables::LEASES
            .iter()
            .map(|(mac, host, left, name)| json!([mac, format!("{net}.{host}"), left, name]))
            .collect();
        json!({"ok": true, "aaData": leases})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_fields_take_negations_before_and_after() {
        let f = rule_fields("-i eth0 ! --src 10.0.0.1 --dst ! 10.0.0.2 -j\u{1f}ACCEPT -x");
        assert_eq!(f.get("-i"), Some(&("eth0", false)));
        assert_eq!(f.get("--src"), Some(&("10.0.0.1", true)));
        assert_eq!(f.get("--dst"), Some(&("10.0.0.2", true)));
        assert_eq!(f.get("-j"), Some(&("ACCEPT", false)));
        assert_eq!(f.get("-x"), None);
    }

    #[test]
    fn rows_as_iptables_lists_them() {
        assert_eq!(
            ipt_row("DROP", "all", ("", "eth0"), "!10.0.0.1/32", "", ""),
            "    0     0 DROP       all  --  *      eth0   !10.0.0.1             0.0.0.0/0           "
        );
        assert_eq!(
            ipt_ports("tcp", ("1000:2000", false), ("53", true)),
            "tcp spts:1000:2000 dpt:!53"
        );
    }
}
