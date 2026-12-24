//! Status, group by group, and its text; the short one, and what the radio did of the power that was
//! asked for.

use airos_tui_core_config::port::config::{Change, Config, dict, int};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::Value;

use super::device::{device_rows, wlan_disabled};
use super::distance::gps_rows;
use super::ethernet::ethernet_rows;
use super::formats::{atpc, freq, txpower_text};
use super::link::wireless_rows;
use super::other_end::{connected_rows, other_end_groups};
use super::rows::{Group, GroupName, Row, joined, row};
use super::value::{Fields, each, get, part, some, text};

/// What Status shows, group by group: the device, its link (on airOS 8, with what its web's main page
/// shows of both ends), its Ethernet, the connected devices and its addresses. `ntp`: whether the NTP
/// client is on (airOS 8: then the date says whether it is synchronized); `cfg`, the configuration
/// (its Location), and `board`, its board.info (whether it has GPS). A group with no rows is not
/// there, but the first two, and the other end's when only its other groups have some.
pub fn status_groups(
    st: &Fields,
    flavor: Option<&str>,
    full_version: &str,
    ntp: Option<bool>,
    cfg: Option<&Config>,
    board: Option<&Fields>,
) -> Result<Vec<Group>, String> {
    let w = part(st, "wireless")?;
    let all = each(w, "sta")?;
    let stations: Vec<&Fields> = all.iter().filter_map(|sta| dict(sta).ok()).collect();
    // (the web's other end)
    let remote = match stations[..] {
        [remote] if !remote.is_empty() => Some(remote),
        _ => None,
    };
    let v8 = flavor == Some("v8");
    let gps = match board.filter(|_| v8) {
        Some(board) => int(get(board, "feature.gps"))? == Some(1),
        None => false,
    };
    let device = device_rows(st, flavor, full_version, ntp)?;
    let link = wireless_rows(st, flavor, remote, cfg)?;
    let ethernet = ethernet_rows(&each(st, "interfaces")?)?;
    let mut groups = vec![
        Group::new(GroupName::Device, String::new(), device),
        Group::new(GroupName::Wireless, tr("── Wireless ──", &[]), link),
        Group::new(GroupName::Ethernet, tr("── Ethernet ──", &[]), ethernet),
    ];
    if gps {
        let rows = gps_rows(part(st, "gps")?)?.map(|(name, label, value)| row(name, label, value));
        let heading = tr("── GPS ──", &[]);
        groups.push(Group::new(GroupName::Gps, heading, rows.into()));
    }
    if let Some(remote) = remote.filter(|_| v8) {
        groups.extend(other_end_groups(remote, &text(w, "mode"), gps)?);
    } else {
        let heading = tr("── Connected devices ──", &[]);
        let rows = connected_rows(&stations)?;
        groups.push(Group::new(GroupName::Stations, heading, rows));
    }
    let heading = tr("── IP addresses ──", &[]);
    groups.push(Group::new(GroupName::Addresses, heading, address_rows(st)?));
    let always = [GroupName::Device, GroupName::Wireless, GroupName::OtherEnd];
    groups.retain(|group| always.contains(&group.name) || !group.rows.is_empty());
    Ok(groups)
}

/// `_ip_lines`: each interface with its address.
fn address_rows(st: &Fields) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for iface in each(st, "interfaces")?.iter() {
        let iface = dict(iface)?;
        let ip = some(part(iface, "status")?, "ipaddr");
        if let Some(ip) = ip.filter(|ip| *ip != "0.0.0.0") {
            rows.push(Row {
                name: None,
                label: some(iface, "ifname").map_or("?".to_owned(), py::py_str),
                value: ip.clone(),
            });
        }
    }
    Ok(rows)
}

/// The status screen, as text.
pub fn format_status(
    st: &Fields,
    flavor: Option<&str>,
    full_version: &str,
    ntp: Option<bool>,
    cfg: Option<&Config>,
    board: Option<&Fields>,
) -> Result<String, String> {
    let groups = status_groups(st, flavor, full_version, ntp, cfg, board)?;
    Ok(joined(&groups))
}

pub fn short_status(st: &Fields) -> Result<String, String> {
    if wlan_disabled(st)? {
        let off = n_("Wireless disabled: its wireless interface (WLAN0) is off.");
        return Ok(tr(off, &[]));
    }
    let w = part(st, "wireless")?;
    let of = |message, name, value: &str| tr(message, &[(name, Arg::Str(value))]);
    let ssid = w.get("essid").map_or("?".to_owned(), py::py_str);
    let mut parts = vec![format!("SSID: {ssid}")];
    if let Some(freq) = freq(w) {
        parts.push(of(n_("frequency: {freq}"), "freq", &freq));
    }
    if let Some(power) = txpower_text(w)? {
        parts.push(of(n_("TX power: {power}"), "power", &power));
    }
    if let Some(signal) = some(w, "signal").map(py::py_str) {
        parts.push(of(n_("signal: {signal} dBm"), "signal", &signal));
    }
    let count = get(w, "count");
    if !count.is_null() {
        parts.push(of(
            n_("connected links: {count}"),
            "count",
            &py::py_str(count),
        ));
    }
    Ok(parts.join("\n"))
}

/// `Config.diff`'s changes, a list of tuples of the bridge.
pub fn changes_of(changes: &Value) -> Result<Vec<Change<'_>>, String> {
    let changes = changes.as_array().map(|all| all.iter().map(change_of));
    (changes.and_then(Iterator::collect))
        .ok_or_else(|| "TypeError: a list of changes was expected".to_owned())
}

fn change_of(change: &Value) -> Option<Change<'_>> {
    let change = change.get("$tuple").unwrap_or(change).as_array()?;
    match change.as_slice() {
        [key, before, after] => Some((key.as_str()?, before.as_str(), after.as_str())),
        _ => None,
    }
}

/// Compares the power asked for with the one that the radio reports after applying `changes`.
pub fn power_report(changes: &[Change], st: &Fields) -> Result<String, String> {
    let asked = changes.iter().find(|(key, ..)| *key == "radio.1.txpower");
    let asked = asked.map_or(Ok(None), |(_, _, after)| int(&Value::from(*after)))?;
    let w = part(st, "wireless")?;
    let real = int(get(w, "txpower"))?;
    let (Some(asked), Some(real)) = (asked, real) else {
        return Ok(String::new());
    };
    let power = |name, dbm: i64| (name, Arg::Num(dbm.to_string()));
    if real == asked {
        let message = n_("Power: the radio reports {real} dBm, the one you asked for.");
        return Ok(tr(message, &[power("real", real)]));
    }
    let message = n_("⚠ You asked for {asked} dBm and the radio reports {real} dBm.");
    let mut said = tr(message, &[power("asked", asked), power("real", real)]);
    if let Some(state) = atpc(w)? {
        let message = n_("The automatic power control (ATPC: {state}) adjusts it by itself.");
        said = format!("{said} {}", tr(message, &[("state", Arg::Str(&state))]));
    } else if real < asked {
        said = format!("{said} {}", tr("The device limited it.", &[]));
    }
    Ok(said)
}
