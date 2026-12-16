//! Where the device answers, more of `device.py`'s `Device`: the addresses of its interfaces, those
//! that its management is reached at, by its VLAN too, and its web's port.

use airos_tui_sim_data::port::py;

use crate::config::{get, get_or, numbered};
use crate::device::Device;
use crate::pyint::Int;

impl Device {
    fn dhcp_on(&self, dev: &str) -> bool {
        let c = &self.running;
        get(c, "dhcpc.status") == Some("enabled")
            && (1..9).any(|m| {
                get(c, &format!("dhcpc.{m}.devname")) == Some(dev)
                    && get(c, &format!("dhcpc.{m}.status")) == Some("enabled")
            })
    }

    fn mgmt_blocked(&self, dev: &str) -> bool {
        let c = &self.running;
        get(c, "iptables.sys.mgmt.status") == Some("enabled")
            && (1..9).any(|m| {
                matches!(get(c, &format!("iptables.sys.mgmt.{m}.devname")), Some(d) if d == dev || d == "ppp+")
                    && get(c, &format!("iptables.sys.mgmt.{m}.status")) == Some("enabled")
            })
    }

    /// `iface_ip(n)`: the IP of `netconf.n`, the one DHCP gives when it is on.
    pub fn iface_ip(&self, n: &str) -> String {
        let c = &self.running;
        if self.dhcp_on(get_or(c, &format!("netconf.{n}.devname"), "")) {
            return self.dhcp_ip.clone();
        }
        get_or(c, &format!("netconf.{n}.ip"), "0.0.0.0").to_owned()
    }

    /// `Device.reachable_ips()`.
    pub fn reachable_ips(&self) -> Vec<String> {
        let c = &self.running;
        let router = matches!(get(c, "netmode"), Some("router" | "soho"));
        let (mut first, mut then) = (Vec::new(), Vec::new());
        let mut items: Vec<(&String, &String)> = c.iter().collect();
        items.sort();
        for (key, role) in items {
            let Some(n) = numbered(key, "netconf.", ".role") else {
                continue;
            };
            if get(c, &format!("netconf.{n}.status")) != Some("enabled") {
                continue;
            }
            let dev = get_or(c, &format!("netconf.{n}.devname"), "");
            if (router && role == "lan") || (!router && role == "mlan") {
                if !router && !self.vlan_ports(dev).is_empty() && !self.on_its_vlan(dev) {
                    continue;
                }
                first.push(self.iface_ip(n));
            } else if router && role == "wan" && !self.mgmt_blocked(dev) {
                then.push(self.iface_ip(n));
            }
        }
        first
            .into_iter()
            .chain(then)
            .filter(|ip| !ip.is_empty() && ip != "0.0.0.0")
            .collect()
    }

    /// `endpoints()`: where its web answers. A port past `i64` stays past any real one.
    pub fn endpoints(&self) -> Result<Vec<(String, i64)>, String> {
        let (ip, mut port) = (self.at.0.clone(), self.at.1);
        if self.web_follow {
            let text = get(&self.running, "httpd.port").unwrap_or("");
            let digits: String = text
                .chars()
                .take_while(|&c| py::py_decimal(c).is_some())
                .collect();
            if !digits.is_empty() {
                port = match Int::parse(&digits)? {
                    Int::Small(value) => value,
                    Int::Big(_) => i64::MAX,
                };
            }
        }
        let ips = if self.ip_follow {
            self.reachable_ips()
        } else {
            vec![ip]
        };
        Ok(ips.into_iter().map(|ip| (ip, port)).collect())
    }

    /// `_vlan_ports(dev)`: the ports of bridge `dev` when it is made only of VLANs.
    fn vlan_ports(&self, dev: &str) -> Vec<String> {
        let c = &self.running;
        let bridge = c.iter().find_map(|(k, v)| {
            (v == dev)
                .then(|| numbered(k, "bridge.", ".devname"))
                .flatten()
        });
        let Some(b) = bridge else {
            return Vec::new();
        };
        let prefix = format!("bridge.{b}.port.");
        let ports: Vec<String> = c
            .iter()
            .filter(|(k, _)| numbered(k, &prefix, ".devname").is_some())
            .map(|(_, v)| v.clone())
            .collect();
        if !ports.is_empty() && ports.iter().all(|p| p.contains('.')) {
            ports
        } else {
            Vec::new()
        }
    }

    /// `_on_its_vlan(dev)`: this computer reaches the management on its VLAN.
    fn on_its_vlan(&self, dev: &str) -> bool {
        let c = &self.running;
        let on = [
            "ebtables.status",
            "ebtables.sys.status",
            "ebtables.sys.vlan.status",
        ]
        .iter()
        .all(|k| get(c, k) == Some("enabled"));
        if !self.on_vlan || !on {
            return false;
        }
        let rules: Vec<(Option<&str>, Option<&str>)> = c
            .iter()
            .filter_map(|(k, v)| {
                let n = numbered(k, "ebtables.sys.vlan.", ".status")?;
                (v == "enabled").then(|| {
                    (
                        get(c, &format!("ebtables.sys.vlan.{n}.devname")),
                        get(c, &format!("ebtables.sys.vlan.{n}.id")),
                    )
                })
            })
            .collect();
        self.vlan_ports(dev)
            .iter()
            .filter(|p| p.starts_with("eth"))
            .any(|p| match p.split_once('.') {
                Some((d, id)) => rules.contains(&(Some(d), Some(id))),
                None => false,
            })
    }
}
