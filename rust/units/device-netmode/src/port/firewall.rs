//! What a bridge and a WAN let through, with the keys that each web writes: ARP-NAT, EAPOL and the
//! VLANs of a bridge's ports; NAT and the blocking of the management from the WAN.

use airos_tui_core_config::port::config::{Config, Updates, find, has, indices, next_index, on};
use airos_tui_core_config::port::py;
use airos_tui_device_network::port::network::{Interface, ip_mode};

use super::netmode::{is_ap, is_wireless, port_names};

/// `up[key] = value`.
fn put(up: &mut Updates, key: String, value: &str) {
    up.insert(key, Some(value.to_owned()));
}

/// The sections turned on, each by its `.status`.
fn enable(up: &mut Updates, sections: &[&str]) {
    for section in sections {
        put(up, format!("{section}.status"), "enabled");
    }
}

fn switch(on: bool) -> &'static str {
    if on { "enabled" } else { "disabled" }
}

/// `(cfg.get(key) or "enabled") == "enabled"`.
pub fn not_off(cfg: &Config, key: &str) -> bool {
    ["", "enabled"].contains(&cfg.get(key).unwrap_or_default())
}

/// Is WPA in use? It decides whether the bridge lets EAPOL through (`ebtables.sys.eap`), like the
/// web.
pub fn wpa_in_use(cfg: &Config, flavor: Option<&str>) -> bool {
    let v6 = flavor == Some("v6");
    if is_ap(cfg) {
        let mode = cfg.get("aaa.1.wpa.mode");
        return on(cfg, "aaa.status")
            && if v6 {
                on(cfg, "aaa.1.status") && has(cfg, "aaa.1.wpa") && mode != Some("0")
            } else {
                let mode = mode.and_then(|mode| py::py_int(mode).ok());
                not_off(cfg, "aaa.1.status") && mode.is_some_and(|mode| mode > 0)
            };
    }
    let status = "wpasupplicant.device.1.status";
    on(cfg, "wpasupplicant.status")
        && if v6 {
            let proto = "wpasupplicant.profile.1.network.1.proto.1";
            let mode = cfg.get(&format!("{proto}.mode"));
            on(cfg, status) && has(cfg, proto) && mode != Some("0")
        } else {
            let key = |i| format!("wpasupplicant.profile.1.network.{i}.key_mgmt.1.name");
            let used = |i| !["", "NONE"].contains(&cfg.get(&key(i)).unwrap_or_default());
            not_off(cfg, status) && [1, 2].into_iter().any(used)
        }
}

/// ARP-NAT (station without WDS), EAPOL pass-through (with WPA) and the VLANs of their ports on the
/// bridges, as when saving.
///
/// airOS 6 (`updateStatuses`) enables or disables the sections that the template brings; airOS 8
/// (`_saveEbtablesArpnat`, `_saveEbtablesEap`, `_saveEbtablesVlan`) writes one entry per wireless
/// port and one per VLAN of a bridge's port (with it the bridge leaves that VLAN's tagged traffic to
/// it).
pub fn bridge_firewall(cfg: &Config, flavor: Option<&str>) -> Result<Updates, String> {
    let mut up = Updates::new();
    let (mut bridges, mut ports) = (false, Vec::new());
    for b in indices(cfg, "bridge")? {
        if (cfg.get(&format!("bridge.{b}.devname"))).is_some_and(|name| !name.is_empty()) {
            bridges = true;
            ports.extend(port_names(cfg, b)?);
        }
    }
    let arpnat = !is_ap(cfg) && !on(cfg, "wireless.1.wds.status");
    let wpa = wpa_in_use(cfg, flavor);
    let mut vlans = indices(cfg, "vlan")?;
    vlans.retain(|n| (cfg.get(&format!("vlan.{n}.devname"))).is_some_and(|d| ports.contains(&d)));
    if flavor == Some("v6") {
        for section in ["bridge", "ebtables", "ebtables.sys"] {
            if has(cfg, section) {
                put(&mut up, format!("{section}.status"), switch(bridges));
            }
        }
        if bridges && has(cfg, "ebtables.sys") {
            let arpnat = arpnat && cfg.get("wireless.1.macclone") != Some("enabled");
            for (name, on) in [("arpnat", arpnat), ("eap", wpa)] {
                let section = format!("ebtables.sys.{name}");
                if has(cfg, &section) {
                    put(&mut up, format!("{section}.status"), switch(on));
                }
            }
        }
        // recreateEbtableSysVlan()
        for (j, n) in (1..).zip(&vlans) {
            let entry = format!("vlan.{n}.");
            for key in cfg.keys() {
                if let Some(rest) = key.strip_prefix(&entry) {
                    let value = cfg.get(key).unwrap_or_default();
                    put(&mut up, format!("ebtables.sys.vlan.{j}.{rest}"), value);
                }
            }
        }
        if !vlans.is_empty() {
            enable(&mut up, &["ebtables.sys.vlan"]);
        }
        return Ok(up);
    }
    let wireless = ports.iter().filter(|port| is_wireless(port));
    let wireless: Vec<&str> = wireless.copied().collect();
    let mut whole = wireless.clone();
    whole.retain(|port| !port.contains('.'));
    for (name, wanted, devs) in [("arpnat", arpnat, wireless), ("eap", wpa, whole)] {
        if wanted && !devs.is_empty() {
            let section = format!("ebtables.sys.{name}");
            enable(&mut up, &["ebtables", "ebtables.sys", &section]);
            for (j, dev) in (1..).zip(devs) {
                put(&mut up, format!("{section}.{j}.status"), "enabled");
                put(&mut up, format!("{section}.{j}.devname"), dev);
            }
        }
    }
    if !vlans.is_empty() {
        enable(&mut up, &["ebtables", "ebtables.sys", "ebtables.sys.vlan"]);
        // (an entry for each enabled one)
        vlans.retain(|n| not_off(cfg, &format!("vlan.{n}.status")));
        for (j, n) in (1..).zip(vlans) {
            put(&mut up, format!("ebtables.sys.vlan.{j}.status"), "enabled");
            for field in ["id", "devname"] {
                let value = cfg.get(&format!("vlan.{n}.{field}")).unwrap_or_default();
                put(&mut up, format!("ebtables.sys.vlan.{j}.{field}"), value);
            }
        }
    }
    Ok(up)
}

/// NAT, DMZ and management blocking go to `ppp+` if the WAN uses PPPoE.
pub fn nat_devname<'a>(cfg: &Config, ifc: &'a Interface) -> Result<&'a str, String> {
    let pppoe = ip_mode(cfg, &ifc.devname)? == "pppoe";
    Ok(if pppoe { "ppp+" } else { &ifc.devname })
}

/// `_ipt_toggle`: the web's `natEnabled()` and `blockMgmtIpv()`, the WAN's entry in
/// `<table>.sys.<something>`.
fn ipt_toggle(
    cfg: &Config,
    section: &str,
    table: &str,
    dev: &str,
    enabled: bool,
) -> Result<Updates, String> {
    let mut up = Updates::new();
    let k = match find(cfg, section, &[("devname", dev)])? {
        Some(k) => k,
        None if !enabled => return Ok(up),
        None => {
            let k = next_index(cfg, section)?;
            put(&mut up, format!("{section}.{k}.devname"), dev);
            k
        }
    };
    put(&mut up, format!("{section}.{k}.status"), switch(enabled));
    if enabled {
        enable(&mut up, &[table, &format!("{table}.sys"), section]);
        return Ok(up);
    }
    let mut others = indices(cfg, section)?.into_iter().filter(|&j| j != k);
    if !others.any(|j| on(cfg, &format!("{section}.{j}.status"))) {
        put(&mut up, format!("{section}.status"), "disabled");
    }
    Ok(up)
}

/// `_ipt_on`.
fn ipt_on(cfg: &Config, section: &str, dev: &str) -> Result<bool, String> {
    let k = find(cfg, section, &[("devname", dev)])?;
    let entry = k.is_some_and(|k| on(cfg, &format!("{section}.{k}.status")));
    Ok(entry && on(cfg, &format!("{section}.status")))
}

pub fn nat_on(cfg: &Config, ifc: &Interface) -> Result<bool, String> {
    ipt_on(cfg, "iptables.sys.masq", nat_devname(cfg, ifc)?)
}

pub fn mgmt_blocked(cfg: &Config, ifc: &Interface) -> Result<bool, String> {
    ipt_on(cfg, "iptables.sys.mgmt", nat_devname(cfg, ifc)?)
}

pub fn plan_nat(cfg: &Config, ifc: &Interface, on: bool) -> Result<Updates, String> {
    let dev = nat_devname(cfg, ifc)?;
    ipt_toggle(cfg, "iptables.sys.masq", "iptables", dev, on)
}

pub fn plan_block_mgmt(cfg: &Config, ifc: &Interface, on: bool) -> Result<Updates, String> {
    let dev = nat_devname(cfg, ifc)?;
    let mut up = ipt_toggle(cfg, "iptables.sys.mgmt", "iptables", dev, on)?;
    up.extend(ipt_toggle(cfg, "ip6tables.sys.mgmt", "ip6tables", dev, on)?);
    Ok(up)
}
