//! The device discovery from the antenna: what it finds, as the airOS 8 web's DiscoveryView shows it.

use airos_tui_core_config::port::config::{dict, fmt_countdown, int};
use airos_tui_core_config::port::py::{self, Kind, Pattern};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_discovery::port::plans::ip_key;
use airos_tui_device_firmware::port::web_fw_version;
use serde_json::{Map, Value};

use super::value::{get, some, text};

/// The scans its web makes as it opens: (seconds before it, how long the antenna listens in ms).
/// While it stays open it repeats the last one every 20 s.
pub const ANTENNA_DISCOVERY_SCANS: [(i64, i64); 3] = [(0, 500), (0, 1000), (1, 5000)];

static IPV4_TEXT: Pattern = Pattern::new(r"\A(?:[0-9]{1,3}\.){3}[0-9]{1,3}\z");

/// The web's Mode column: STA, AP or -.
pub fn found_mode(wmode: &Value) -> Result<&'static str, String> {
    Ok(match int(wmode)? {
        Some(2) => "STA",
        Some(3) => "AP",
        _ => "-",
    })
}

/// Its IPv4 addresses: ipv4 and those in "addresses", whatever form they come in.
pub fn found_addresses(d: &Map<String, Value>) -> Vec<&str> {
    fn walk<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
        match py::kind(value) {
            Kind::Str(text) if IPV4_TEXT.is_match(text) && !out.contains(&text) => out.push(text),
            Kind::Dict(map) => map.values().for_each(|v| walk(v, out)),
            Kind::List(items) => items.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(get(d, "ipv4"), &mut out);
    walk(get(d, "addresses"), &mut out);
    out
}

/// Into its web's table: one row per device (by its MAC, hwaddr), with the newest data.
pub fn merge_found(found: &mut Map<String, Value>, devices: &[Value]) -> Result<(), String> {
    for device in devices {
        let d = dict(device)?;
        let mac = text(d, "hwaddr").replace(':', "").to_lowercase();
        let key = if mac.is_empty() { text(d, "ipv4") } else { mac };
        found.insert(key, device.clone());
    }
    Ok(())
}

/// The devices by their addresses.
pub fn found_list(found: &Map<String, Value>) -> Result<Vec<&Value>, String> {
    let key = |device| Ok::<_, String>((ip_key(&text(dict(device)?, "ipv4")), device));
    let mut list = found.values().map(key).collect::<Result<Vec<_>, _>>()?;
    list.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(list.into_iter().map(|(_, device)| device).collect())
}

/// Its version as the web writes it, or as it came.
fn firmware(d: &Map<String, Value>) -> Result<Value, String> {
    let version = get(d, "fwversion");
    let shown = web_fw_version(version.clone())?;
    Ok(if shown.is_empty() {
        version.clone()
    } else {
        shown.into()
    })
}

/// One line per device for the list: its IP first, as the discovery from the PC.
pub fn found_line(d: &Map<String, Value>) -> Result<String, String> {
    let or = |key, other: String| some(d, key).cloned().unwrap_or(other.into());
    let mut parts = vec![
        or("hostname", tr("(no name)", &[])),
        or("product", "?".to_owned()),
    ];
    let (mode, version) = (found_mode(get(d, "wmode"))?, firmware(d)?);
    if mode != "-" {
        parts.push(mode.into());
    }
    if py::truthy(&version) {
        parts.push(py::py_str(&version).into());
    }
    let text = |(i, part): (usize, &Value)| {
        let kind = py::py_type(part);
        let error = format!("TypeError: sequence item {i}: expected str instance, {kind} found");
        part.as_str().map(str::to_owned).ok_or(error)
    };
    let parts = parts.iter().enumerate().map(text);
    let parts: Vec<String> = parts.collect::<Result<_, _>>()?;
    let ip = py::py_str(&or("ipv4", "-".to_owned()));
    Ok(format!("{ip:<15} {}", parts.join(" · ")))
}

/// The columns of its web's table, in its order, and the uptime it also gives.
pub fn format_found(d: &Map<String, Value>) -> Result<String, String> {
    let value = |key| get(d, key).clone();
    let mut rows = vec![
        (tr("MAC Address", &[]), value("hwaddr")),
        (tr("Device Name", &[]), value("hostname")),
        (tr("Mode", &[]), found_mode(get(d, "wmode"))?.into()),
        ("SSID".to_owned(), value("essid")),
        (tr("Product", &[]), value("product")),
        (tr("Firmware", &[]), firmware(d)?),
        (tr("IP Address", &[]), value("ipv4")),
    ];
    if let Some(uptime) = int(get(d, "uptime"))?.filter(|&uptime| uptime != 0) {
        rows.push((tr("Up for", &[]), fmt_countdown(&uptime.into())?.into()));
    }
    let mut others = found_addresses(d);
    others.retain(|ip| get(d, "ipv4") != ip);
    if !others.is_empty() {
        rows.push((tr("Addresses", &[]), others.join(", ").into()));
    }
    rows.retain(|(_, value)| !value.is_null() && value != "");
    let width = rows.iter().map(|(label, _)| label.chars().count()).max();
    let width = width.unwrap_or_default();
    let row = |(label, value): &(String, Value)| format!("{label:<width$}  {}", py::py_str(value));
    Ok(rows.iter().map(row).collect::<Vec<_>>().join("\n"))
}
