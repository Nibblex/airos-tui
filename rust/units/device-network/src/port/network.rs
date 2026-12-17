//! Network: reading and changes with the same keys the web writes (`airos_tui/device/network.py`).
//!
//! Both webs (airOS 6: ubnt.net.js · airOS 8: Mlan/Wan/StaticIp/Dhcpc models) work on the
//! interface with the "mlan" role (bridge) or the "wan" role (router/SOHO):
//!   · static: netconf.N.ip/netmask, the default route (netmask 0) and resolv.nameserver.1/2; the
//!     DHCP client of that interface is disabled.
//!   · DHCP: dhcpc.status and a dhcpc.M entry with devname, fallback and fallback_netmask; the
//!     interface IP becomes 0.0.0.0.
//!
//! Those keys are edited in place here, without regenerating the rest of the network. What the
//! `plan_…` functions give is `Updates`, ready for `merge`. A function that looks for the number of
//! a key fails as `core-config`'s `indices` does, for one past 64 bits.

use airos_tui_core_config::port::config::{
    Config, Updates, find, indices, int, is_digits, next_index, on,
};
use airos_tui_core_config::port::py::{self, Pattern};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_core_validation::port::validation::is_netmask;
use serde_json::{Map, Value, json};

use super::ipv4::Network;

/// A hardware interface's name (eth0, ath0, wlan0…), not a VLAN's, a bridge's or a tunnel's, as
/// its callers use it: whole.
pub static HW_DEVNAME: Pattern = Pattern::new(r"\A(?:eth|ath|wlan)[0-9]+\z");

/// Each network mode, with its name (a msgid).
pub const NET_MODES: [(&str, &str); 3] = [
    ("bridge", n_("Bridge")),
    ("router", n_("Router")),
    ("soho", n_("SOHO router")),
];

pub const PPPOE_DEFAULTS: [(&str, &str); 4] = [
    ("fallback", "192.168.10.1"),
    ("fallback_netmask", "255.255.255.0"),
    ("mtu", "1492"),
    ("mru", "1492"),
];

/// An interface of `netconf`, as `net_iface` reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Interface {
    pub n: i64,
    pub devname: String,
    pub role: String,
    pub ip: String,
    pub netmask: String,
    pub enabled: bool,
    pub autoip: bool,
    pub mtu: String,
    /// The main one, found as the web finds it in a configuration with no role: saved, it gets
    /// that role (`role_fix`).
    pub guessed: bool,
}

/// A key's value, or `""` if it has none.
fn text(cfg: &Config, key: &str) -> String {
    cfg.get(key).unwrap_or_default().to_owned()
}

/// A key's value, or `default` if it is empty or has none.
fn or(cfg: &Config, key: &str, default: &str) -> String {
    let value = cfg.get(key).filter(|value| !value.is_empty());
    value.unwrap_or(default).to_owned()
}

/// What `n` is in a key, `None` included.
pub fn name(n: Option<i64>) -> String {
    n.map_or("None".to_owned(), |n| n.to_string())
}

/// `{key: value}` pairs as `Updates`.
fn updates<const N: usize>(pairs: [(String, &str); N]) -> Updates {
    let pairs = pairs.into_iter();
    pairs
        .map(|(key, value)| (key, Some(value.to_owned())))
        .collect()
}

/// The name of a network mode in the current language (the raw value if it is unknown).
pub fn netmode_label(mode: Option<&str>) -> Option<String> {
    let known = NET_MODES.iter().find(|(name, _)| Some(*name) == mode);
    known
        .map(|(_, label)| tr(label, &[]))
        .or(mode.map(str::to_owned))
}

pub fn net_mode(cfg: &Config) -> String {
    or(cfg, "netmode", "bridge").to_lowercase()
}

pub fn net_iface(cfg: &Config, n: i64) -> Interface {
    let key = |field: &str| format!("netconf.{n}.{field}");
    let ip = or(cfg, &key("ip"), "0.0.0.0");
    let (enabled, autoip) = (on(cfg, &key("status")), on(cfg, &key("autoip.status")));
    let (devname, role) = (text(cfg, &key("devname")), text(cfg, &key("role")));
    let (netmask, mtu) = (text(cfg, &key("netmask")), text(cfg, &key("mtu")));
    let guessed = false;
    Interface {
        n,
        devname,
        role,
        ip,
        netmask,
        enabled,
        autoip,
        mtu,
        guessed,
    }
}

pub fn net_ifaces(cfg: &Config) -> Result<Vec<Interface>, String> {
    let found = indices(cfg, "netconf")?.into_iter();
    Ok(found.map(|n| net_iface(cfg, n)).collect())
}

pub fn main_role(cfg: &Config) -> &'static str {
    if net_mode(cfg) == "bridge" {
        "mlan"
    } else {
        "wan"
    }
}

/// The interface with the main IP: management (bridge) or WAN (router and SOHO).
///
/// If none has the role (configurations from old firmwares), it is worked out like the web does:
/// in bridge, br0; in router or SOHO, airOS 8 takes eth0 if the antenna is an access point and
/// br0 if it is a station (`_checkNetconfRoles`), and airOS 6 takes eth0. That interface comes
/// `guessed`: when saving, it is given the role, as the web does.
pub fn main_iface(cfg: &Config, flavor: Option<&str>) -> Result<Option<Interface>, String> {
    let role = main_role(cfg);
    let mut ifs = net_ifaces(cfg)?;
    ifs.retain(|i| i.enabled);
    if let Some(found) = ifs.iter().find(|i| i.role == role) {
        return Ok(Some(found.clone()));
    }
    let is_ap = text(cfg, "radio.1.mode").to_lowercase() == "master";
    let guess = match (role, flavor) {
        ("mlan", _) => "br0",
        (_, Some("v8")) if !is_ap => "br0",
        _ => "eth0",
    };
    let found = ifs
        .into_iter()
        .find(|i| i.devname == guess && i.role.is_empty());
    Ok(found.map(|found| Interface {
        guessed: true,
        ..found
    }))
}

/// The web saves the role of the main interface if it was missing.
pub fn role_fix(ifc: &Interface, role: &str) -> Updates {
    let fix = [(format!("netconf.{}.role", ifc.n), role)];
    if ifc.guessed {
        updates(fix)
    } else {
        Updates::new()
    }
}

pub fn lan_ifaces(cfg: &Config) -> Result<Vec<Interface>, String> {
    if net_mode(cfg) == "bridge" {
        return Ok(Vec::new());
    }
    let mut found = net_ifaces(cfg)?;
    found.retain(|i| i.enabled && i.role == "lan");
    Ok(found)
}

/// `dhcp`, `pppoe` or `static`, just like the web's `getIpMode()`.
pub fn ip_mode(cfg: &Config, devname: &str) -> Result<&'static str, String> {
    for (prefix, mode) in [("dhcpc", "dhcp"), ("ppp", "pppoe")] {
        if on(cfg, &format!("{prefix}.status")) {
            let n = find(cfg, prefix, &[("devname", devname)])?;
            if n.is_some_and(|n| on(cfg, &format!("{prefix}.{n}.status"))) {
                return Ok(mode);
            }
        }
    }
    Ok("static")
}

/// (index, gateway) of the default route: the one with netmask 0, as in the web.
pub fn default_route(cfg: &Config) -> Result<(Option<i64>, String), String> {
    for n in indices(cfg, "route")? {
        let key = |field: &str| format!("route.{n}.{field}");
        let netmask = text(cfg, &key("netmask"));
        if ["0", "0.0.0.0"].contains(&netmask.as_str())
            && or(cfg, &key("ip"), "0.0.0.0") == "0.0.0.0"
        {
            let on = on(cfg, &key("status"));
            let gateway = if on {
                text(cfg, &key("gateway"))
            } else {
                String::new()
            };
            return Ok((Some(n), gateway));
        }
    }
    Ok((None, String::new()))
}

pub fn dns_servers(cfg: &Config) -> [String; 2] {
    [1, 2].map(|i| {
        let key = format!("resolv.nameserver.{i}");
        let on = on(cfg, &format!("{key}.status"));
        if on {
            text(cfg, &format!("{key}.ip"))
        } else {
            String::new()
        }
    })
}

pub fn dhcp_fallback(cfg: &Config, devname: &str) -> Result<(String, String), String> {
    let bridge = net_mode(cfg) == "bridge";
    let default = if bridge {
        "192.168.1.20"
    } else {
        "192.168.10.1"
    };
    let mask = "255.255.255.0";
    Ok(match find(cfg, "dhcpc", &[("devname", devname)])? {
        None => (default.to_owned(), mask.to_owned()),
        Some(n) => (
            or(cfg, &format!("dhcpc.{n}.fallback"), default),
            or(cfg, &format!("dhcpc.{n}.fallback_netmask"), mask),
        ),
    })
}

/// A DHCP server of `dhcpd`, as `dhcp_server` reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DhcpServer {
    pub k: i64,
    pub on: bool,
    pub start: String,
    pub end: String,
    pub lease: String,
}

pub fn dhcp_server(cfg: &Config, devname: &str) -> Result<Option<DhcpServer>, String> {
    let Some(k) = find(cfg, "dhcpd", &[("devname", devname)])? else {
        return Ok(None);
    };
    let key = |field: &str| format!("dhcpd.{k}.{field}");
    let on = on(cfg, "dhcpd.status") && on(cfg, &key("status"));
    let (start, end) = (text(cfg, &key("start")), text(cfg, &key("end")));
    let lease = or(cfg, &key("lease_time"), "600");
    Ok(Some(DhcpServer {
        k,
        on,
        start,
        end,
        lease,
    }))
}

pub fn bridge_of(cfg: &Config, devname: &str) -> Result<Option<i64>, String> {
    find(cfg, "bridge", &[("devname", devname)])
}

/// The prefix length of a netmask (or of a prefix length, or a host mask).
pub fn prefix_len(netmask: &str) -> Option<u8> {
    Network::parse(&format!("0.0.0.0/{netmask}")).map(|net| net.prefix())
}

/// `24`, `/24` or `255.255.255.0` -> `255.255.255.0`. An error only for a number of more than
/// 4,300 digits, which `int()` refuses.
pub fn parse_mask(text: &str) -> Result<Option<String>, String> {
    let t = py::py_strip(text).trim_start_matches('/');
    if is_digits(t) && py::py_int(t)? <= 32 {
        let net = Network::parse(&format!("0.0.0.0/{t}"));
        return Ok(net.map(|net| net.netmask().to_string()));
    }
    Ok(is_netmask(t).then(|| t.to_owned()))
}

/// The WAN's ppp.N entry; like the web, it reuses the first one if it belongs to another
/// interface.
pub fn ppp_index(cfg: &Config, devname: &str) -> Result<Option<i64>, String> {
    match find(cfg, "ppp", &[("devname", devname)])? {
        None => Ok(indices(cfg, "ppp")?.first().copied()),
        found => Ok(found),
    }
}

/// What the PPPoE form shows and saves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pppoe {
    pub k: Option<i64>,
    pub name: String,
    pub password: String,
    pub service: String,
    pub fallback: String,
    pub fallback_netmask: String,
    pub mtu: String,
    pub mru: String,
    pub mppe: bool,
}

pub fn pppoe_settings(cfg: &Config, devname: &str) -> Result<Pppoe, String> {
    let k = ppp_index(cfg, devname)?;
    let p = k.map_or("ppp.0".to_owned(), |k| format!("ppp.{k}"));
    let get = |field: &str| {
        let default = PPPOE_DEFAULTS.iter().find(|(name, _)| *name == field);
        or(
            cfg,
            &format!("{p}.{field}"),
            default.map_or("", |(_, value)| value),
        )
    };
    let (name, password) = (get("name"), get("password"));
    let (service, mppe) = (
        get("pppoe_service"),
        on(cfg, &format!("{p}.require.mppe128")),
    );
    let (fallback, fallback_netmask) = (get("fallback"), get("fallback_netmask"));
    let (mtu, mru) = (get("mtu"), get("mru"));
    Ok(Pppoe {
        k,
        name,
        password,
        service,
        fallback,
        fallback_netmask,
        mtu,
        mru,
        mppe,
    })
}

/// Highest PPPoE (MTU, MRU) the web accepts (the minimum is 64 on both).
///
/// airOS 8: 1518. airOS 6: the WAN MTU − 8, and 1500 for the MRU if MRU negotiation is off.
/// Without knowing the version, the most permissive cap.
pub fn pppoe_limits(
    cfg: &Config,
    ifc: &Interface,
    flavor: Option<&str>,
) -> Result<(i64, i64), String> {
    if flavor != Some("v6") {
        return Ok((1518, 1518));
    }
    let mtu = int(&Value::from(ifc.mtu.as_str()))?.filter(|&mtu| mtu != 0);
    let top = mtu.unwrap_or(1500).saturating_sub(8);
    let k = name(ppp_index(cfg, &ifc.devname)?);
    let off = cfg.get(&format!("ppp.{k}.mru_negotiation")) == Some("disabled");
    Ok((top, if off { 1500 } else { top }))
}

/// What `{prefix}` shows: a prefix length, or the netmask if it has none or it is 0 (the Python's
/// `or`).
fn prefix_of(mask: &str) -> Arg<'_> {
    match prefix_len(mask).filter(|&prefix| prefix != 0) {
        Some(prefix) => Arg::Num(prefix.to_string()),
        None => Arg::Str(mask),
    }
}

pub fn describe_ip(cfg: &Config, ifc: &Interface) -> Result<String, String> {
    match ip_mode(cfg, &ifc.devname)? {
        "dhcp" => {
            let (ip, mask) = dhcp_fallback(cfg, &ifc.devname)?;
            let values = [("ip", Arg::Str(&ip)), ("prefix", prefix_of(&mask))];
            Ok(tr("DHCP (fallback {ip}/{prefix})", &values))
        }
        "pppoe" => {
            let name = pppoe_settings(cfg, &ifc.devname)?.name;
            let name = if name.is_empty() { "—" } else { &name };
            Ok(tr("PPPoE (user {name})", &[("name", Arg::Str(name))]))
        }
        _ => {
            let (_, gateway) = default_route(cfg)?;
            let mut values = vec![
                ("ip", Arg::Str(&ifc.ip)),
                ("prefix", prefix_of(&ifc.netmask)),
            ];
            if gateway.is_empty() {
                return Ok(tr("static {ip}/{prefix}, no gateway", &values));
            }
            values.push(("gateway", Arg::Str(&gateway)));
            Ok(tr("static {ip}/{prefix}, gateway {gateway}", &values))
        }
    }
}

/// NAT, DMZ, management blocking and DHCPv6 follow the WAN ("ppp+" with PPPoE), like the web's
/// `updateNatDevname()`.
fn rename_nat(cfg: &Config, old: &[&str], new: &str) -> Result<Updates, String> {
    let mut up = Updates::new();
    let prefixes = ["iptables.sys.masq", "iptables.sys.dmz", "iptables.sys.mgmt"];
    for prefix in prefixes.into_iter().chain(["ip6tables.sys.mgmt", "dhcp6c"]) {
        for n in indices(cfg, prefix)? {
            let key = format!("{prefix}.{n}.devname");
            if cfg.get(&key).is_some_and(|dev| old.contains(&dev)) {
                up.insert(key, Some(new.to_owned()));
            }
        }
    }
    Ok(up)
}

fn disable_dhcpc(cfg: &Config, dev: &str) -> Result<Updates, String> {
    let mut up = Updates::new();
    let status = |n: i64| format!("dhcpc.{n}.status");
    let Some(k) = find(cfg, "dhcpc", &[("devname", dev)])? else {
        return Ok(up);
    };
    if on(cfg, &status(k)) {
        up.extend(updates([(status(k), "disabled")]));
        let others = indices(cfg, "dhcpc")?.into_iter().filter(|&j| j != k);
        if on(cfg, "dhcpc.status") && !others.into_iter().any(|j| on(cfg, &status(j))) {
            up.extend(updates([("dhcpc.status".to_owned(), "disabled")]));
        }
    }
    Ok(up)
}

/// When leaving PPPoE the web turns off the ppp section and the MSS clamping (tcpmss).
fn leave_pppoe(cfg: &Config, dev: &str) -> Result<Updates, String> {
    let k = find(cfg, "ppp", &[("devname", dev)])?;
    let Some(k) = k.filter(|k| on(cfg, &format!("ppp.{k}.status"))) else {
        return Ok(Updates::new());
    };
    let off = "disabled";
    let mut up = updates([
        (format!("ppp.{k}.status"), off),
        ("ppp.status".to_owned(), off),
    ]);
    if on(cfg, "iptables.sys.tcpmss.status") {
        up.extend(updates([("iptables.sys.tcpmss.status".to_owned(), off)]));
    }
    up.extend(rename_nat(cfg, &["ppp+"], dev)?);
    Ok(up)
}

/// With DHCP or PPPoE the web disables the fixed default route and the fixed DNS.
fn drop_static_route_dns(cfg: &Config) -> Result<Updates, String> {
    let mut up = Updates::new();
    let (r, _) = default_route(cfg)?;
    let statuses = r.map(|r| format!("route.{r}.status")).into_iter();
    let dns = [1, 2].map(|i| format!("resolv.nameserver.{i}.status"));
    for status in statuses.chain(dns).filter(|status| on(cfg, status)) {
        up.insert(status, Some("disabled".to_owned()));
    }
    Ok(up)
}

pub fn plan_dns(cfg: &Config, dns1: &str, dns2: &str) -> Updates {
    let mut up = Updates::new();
    let on = "enabled";
    if (!dns1.is_empty() || !dns2.is_empty())
        && cfg.get("resolv.nameserver.status") == Some("disabled")
    {
        up.extend(updates([("resolv.nameserver.status".to_owned(), on)]));
    }
    for (i, v) in [(1, dns1), (2, dns2)] {
        let (ip, status) = (
            format!("resolv.nameserver.{i}.ip"),
            format!("resolv.nameserver.{i}.status"),
        );
        if !v.is_empty() {
            up.extend(updates([(ip, v), (status, on)]));
        } else if cfg.contains(&ip) || cfg.contains(&status) {
            // emptied: it is disabled
            up.extend(updates([(ip, ""), (status, "disabled")]));
        }
    }
    up
}

pub fn plan_static(
    cfg: &Config,
    ifc: &Interface,
    ip: &str,
    netmask: &str,
    gateway: &str,
    dns1: &str,
    dns2: &str,
) -> Result<Updates, String> {
    let (dev, n) = (ifc.devname.as_str(), ifc.n);
    let mut up = disable_dhcpc(cfg, dev)?;
    up.extend(leave_pppoe(cfg, dev)?);
    up.extend(updates([
        (format!("netconf.{n}.ip"), ip),
        (format!("netconf.{n}.netmask"), netmask),
    ]));
    let (r, _) = default_route(cfg)?;
    if !gateway.is_empty() {
        let r = match r {
            Some(r) => r,
            None => next_index(cfg, "route")?,
        };
        let key = |field: &str| format!("route.{r}.{field}");
        up.extend(updates([
            ("route.status".to_owned(), "enabled"),
            (key("status"), "enabled"),
            (key("devname"), dev),
            (key("ip"), "0.0.0.0"),
            (key("netmask"), "0"),
            (key("gateway"), gateway),
        ]));
    } else if let Some(r) = r {
        up.extend(updates([(format!("route.{r}.status"), "disabled")]));
    }
    up.extend(plan_dns(cfg, dns1, dns2));
    Ok(up)
}

pub fn plan_dhcp(
    cfg: &Config,
    ifc: &Interface,
    fallback_ip: &str,
    fallback_mask: &str,
) -> Result<Updates, String> {
    let (dev, n) = (ifc.devname.as_str(), ifc.n);
    let k = match find(cfg, "dhcpc", &[("devname", dev)])? {
        Some(k) => k,
        None => next_index(cfg, "dhcpc")?,
    };
    let mut up = leave_pppoe(cfg, dev)?;
    up.extend(drop_static_route_dns(cfg)?);
    let key = |field: &str| format!("dhcpc.{k}.{field}");
    up.extend(updates([
        ("dhcpc.status".to_owned(), "enabled"),
        (key("status"), "enabled"),
        (key("devname"), dev),
        (key("fallback"), fallback_ip),
        (key("fallback_netmask"), fallback_mask),
        (format!("netconf.{n}.ip"), "0.0.0.0"),
    ]));
    Ok(up)
}

/// WAN over PPPoE with the same keys the web writes (`setIpMode` + `setPppoe`).
pub fn plan_pppoe(cfg: &Config, ifc: &Interface, s: &Pppoe) -> Result<Updates, String> {
    let (dev, n) = (ifc.devname.as_str(), ifc.n);
    let k = ppp_index(cfg, dev)?.unwrap_or(1);
    let key = |field: &str| format!("ppp.{k}.{field}");
    let mut up = disable_dhcpc(cfg, dev)?;
    up.extend(drop_static_route_dns(cfg)?);
    let mppe = if s.mppe { "enabled" } else { "disabled" };
    up.extend(updates([
        ("ppp.status".to_owned(), "enabled"),
        (key("status"), "enabled"),
        (key("devname"), dev),
        (key("name"), &s.name),
        (key("password"), &s.password),
        (key("pppoe_service"), &s.service),
        (key("fallback"), &s.fallback),
        (key("fallback_netmask"), &s.fallback_netmask),
        (key("mtu"), &s.mtu),
        (key("mru"), &s.mru),
        (key("require.mppe128"), mppe),
        ("iptables.status".to_owned(), "enabled"),
        ("iptables.sys.status".to_owned(), "enabled"),
        ("iptables.sys.tcpmss.status".to_owned(), "enabled"),
        (format!("netconf.{n}.ip"), "0.0.0.0"),
        (format!("netconf.{n}.netmask"), "255.255.255.255"),
    ]));
    // Both webs enable IPv6 on the PPPoE session if the WAN has IPv6.
    let ip6 = on(cfg, &format!("netconf.{n}.ip6.status"));
    if ip6 || on(cfg, &key("ipv6.status")) {
        let ipv6 = if ip6 { "enabled" } else { "disabled" };
        up.extend(updates([(key("ipv6.status"), ipv6)]));
    }
    up.extend(rename_nat(cfg, &[dev], "ppp+")?);
    Ok(up)
}

/// A LAN's address, and its DHCP server: on with its range and lease, or off.
pub fn plan_lan(
    cfg: &Config,
    lan: &Interface,
    ip: &str,
    netmask: &str,
    dhcp: Option<[&str; 3]>,
) -> Result<Updates, String> {
    let (dev, n) = (lan.devname.as_str(), lan.n);
    let mut up = updates([
        (format!("netconf.{n}.ip"), ip),
        (format!("netconf.{n}.netmask"), netmask),
    ]);
    let k = find(cfg, "dhcpd", &[("devname", dev)])?;
    if let Some([start, end, lease]) = dhcp {
        let k = match k {
            Some(k) => k,
            None => {
                let k = next_index(cfg, "dhcpd")?;
                let key = |field: &str| format!("dhcpd.{k}.{field}");
                up.extend(updates([
                    (key("devname"), dev),
                    (key("dnsproxy"), "enabled"),
                ]));
                k
            }
        };
        let key = |field: &str| format!("dhcpd.{k}.{field}");
        up.extend(updates([
            ("dhcpd.status".to_owned(), "enabled"),
            (key("status"), "enabled"),
            (key("start"), start),
            (key("end"), end),
            (key("netmask"), netmask),
            (key("lease_time"), lease),
        ]));
    } else if let Some(k) = k {
        up.extend(updates([(format!("dhcpd.{k}.status"), "disabled")]));
    }
    Ok(up)
}

/// Move an IP from one network to another keeping its host part (for DHCP ranges).
pub fn shift_into(addr: &str, old_net: &str, new_net: &str) -> String {
    let shifted = || {
        let (old, new) = (Network::parse(old_net)?, Network::parse(new_net)?);
        let address = u32::from(super::ipv4::address(addr)?);
        let host = i64::from(address) - i64::from(u32::from(old.first()));
        let host = u32::try_from(host)
            .ok()
            .filter(|&host| u64::from(host) < new.size())?;
        Some(std::net::Ipv4Addr::from(u32::from(new.first()) + host).to_string())
    };
    shifted().unwrap_or_else(|| addr.to_owned())
}

impl Interface {
    /// The bridge's dict, with the Python's keys in its order; `guessed` only when it is true.
    pub fn to_value(&self) -> Value {
        let mut out = json!({
            "n": self.n, "devname": self.devname, "role": self.role, "ip": self.ip,
            "netmask": self.netmask, "enabled": self.enabled, "autoip": self.autoip, "mtu": self.mtu,
        });
        if self.guessed {
            out["guessed"] = Value::Bool(true);
        }
        out
    }

    /// An interface from the bridge's dict: a missing key is the Python's `KeyError`, and one of
    /// another kind an error of its own.
    pub fn from_value(value: &Value) -> Result<Self, String> {
        let map = dict(value)?;
        let n = map.get("n").ok_or("KeyError: 'n'")?;
        let n = n.as_i64().ok_or_else(|| kind_error("n", n))?;
        let flag = |key| map.get(key).is_some_and(py::truthy);
        let text = |key| text_of(map, key);
        Ok(Self {
            n,
            devname: text("devname")?,
            role: text("role")?,
            ip: text("ip")?,
            netmask: text("netmask")?,
            enabled: flag("enabled"),
            autoip: flag("autoip"),
            mtu: text("mtu")?,
            guessed: flag("guessed"),
        })
    }
}

impl DhcpServer {
    pub fn to_value(&self) -> Value {
        json!({"k": self.k, "on": self.on, "start": self.start, "end": self.end, "lease": self.lease})
    }
}

impl Pppoe {
    pub fn to_value(&self) -> Value {
        json!({
            "k": self.k, "name": self.name, "password": self.password, "service": self.service,
            "fallback": self.fallback, "fallback_netmask": self.fallback_netmask, "mtu": self.mtu,
            "mru": self.mru, "mppe": self.mppe,
        })
    }

    /// The PPPoE form's values from the bridge's dict, its MTU and MRU as `str()` writes them.
    pub fn from_value(value: &Value) -> Result<Self, String> {
        let map = dict(value)?;
        let text = |key| text_of(map, key);
        let number = |key| {
            map.get(key)
                .map(py::py_str)
                .ok_or(format!("KeyError: '{key}'"))
        };
        let mppe = map.get("mppe").ok_or("KeyError: 'mppe'")?;
        Ok(Self {
            k: map.get("k").and_then(Value::as_i64),
            name: text("name")?,
            password: text("password")?,
            service: text("service")?,
            fallback: text("fallback")?,
            fallback_netmask: text("fallback_netmask")?,
            mtu: number("mtu")?,
            mru: number("mru")?,
            mppe: py::truthy(mppe),
        })
    }
}

/// A dict of the bridge, or Python's error for indexing anything else.
fn dict(value: &Value) -> Result<&Map<String, Value>, String> {
    value.as_object().ok_or_else(|| {
        let kind = py::py_type(value);
        format!("TypeError: '{kind}' object is not subscriptable")
    })
}

fn kind_error(key: &str, value: &Value) -> String {
    format!("TypeError: {key} is {}", py::py_type(value))
}

/// The text of `key`, which has to be there.
fn text_of(map: &Map<String, Value>, key: &str) -> Result<String, String> {
    match map.get(key) {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(other) => Err(kind_error(key, other)),
        None => Err(format!("KeyError: '{key}'")),
    }
}
