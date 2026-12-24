//! The web's Ethernet group, of this device and of the other end.

use std::borrow::Cow;

use airos_tui_core_config::port::config::{dict, int};
use airos_tui_core_config::port::js::js_round;
use airos_tui_core_config::port::py::{self, Kind};
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use serde_json::Value;

use super::formats::whole;
use super::num::{Num, over};
use super::rows::{Row, RowName, row};
use super::value::{Fields, get, some};

/// The characters that Python's `isdigit` takes and `isdecimal` does not, as Unicode 17.0 has them:
/// superscripts, subscripts, circled digits and others. The first and the last of each run.
const OTHER_DIGITS: [u32; 40] = [
    0xb2, 0xb3, 0xb9, 0xb9, 0x1369, 0x1371, 0x19da, 0x19da, 0x2070, 0x2070, 0x2074, 0x2079, 0x2080,
    0x2089, 0x2460, 0x2468, 0x2474, 0x247c, 0x2488, 0x2490, 0x24ea, 0x24ea, 0x24f5, 0x24fd, 0x24ff,
    0x24ff, 0x2776, 0x277e, 0x2780, 0x2788, 0x278a, 0x2792, 0x10a40, 0x10a43, 0x10e60, 0x10e68,
    0x11052, 0x1105a, 0x1f100, 0x1f10a,
];

/// `text.isdigit()`.
pub fn py_isdigit(text: &str) -> bool {
    let digit = |c: char| {
        let other = |run: &[u32]| (run[0]..=run[1]).contains(&u32::from(c));
        py::py_decimal(c).is_some() || OTHER_DIGITS.chunks(2).any(other)
    };
    !text.is_empty() && text.chars().all(digit)
}

/// The web's `devname2uidevname`: eth0 is LAN0.
fn eth_name(ifname: &str) -> String {
    [
        ("ath", "WLAN"),
        ("eth", "LAN"),
        ("br", "BRIDGE"),
        ("ppp+", "TUNNEL0"),
        ("ppp", "TUNNEL"),
    ]
    .iter()
    .fold(ifname.to_owned(), |name, (from, to)| name.replace(from, to))
}

/// The web's `get_eth_str`: 1000 Mbps-Full.
fn eth_speed(st: &Fields) -> Result<String, String> {
    if some(st, "plugged").is_none() {
        return Ok("-".to_owned());
    }
    let speed = whole(st, "speed")?;
    if speed <= 0 {
        return Ok(tr("Plugged", &[]));
    }
    // (true or 1, false or 0)
    let duplex = match Num::of(get(st, "duplex")).map(Num::float) {
        Some(1.0) => format!("-{}", tr("Full", &[])),
        Some(0.0) => format!("-{}", tr("Half", &[])),
        _ => String::new(),
    };
    Ok(format!("{speed} Mbps{duplex}"))
}

/// The length of a port's cable, as its web shows it.
fn cable_length(st: &Fields) -> Result<String, String> {
    let length = match some(st, "plugged") {
        Some(_) => int(get(st, "cable_len"))?,
        None => None,
    };
    Ok(match length {
        Some(length @ 20..) => format!("{length} m"),
        Some(0..20) => "< 20 m".to_owned(),
        _ => "-".to_owned(),
    })
}

/// The mean of a port's four SNR, without those that are not above 0.
fn cable_snr(st: &Fields) -> Result<String, String> {
    let snr = some(st, "snr").map_or(Ok(Cow::Borrowed(&[][..])), items)?;
    let mut pairs = Vec::new();
    for value in snr.iter().take(4) {
        pairs.extend(int(value)?.filter(|&n| n > 0));
    }
    let mut mean = 0;
    if snr.len() == 4 && !pairs.is_empty() {
        let sum = pairs.iter().map(|&n| i128::from(n)).sum();
        mean = js_round(over(sum, pairs.len() as i64))?;
    }
    Ok(match mean {
        0 => "-".to_owned(),
        _ => format!("+{mean} {}", tr("dB", &[])),
    })
}

/// What `value[:4]` cuts: a list, or a text's characters. Python's errors for what has no parts.
fn items(value: &Value) -> Result<Cow<'_, [Value]>, String> {
    match py::kind(value) {
        Kind::List(items) => Ok(Cow::Borrowed(items)),
        Kind::Str(text) => Ok(text.chars().map(|c| c.to_string().into()).collect()),
        Kind::Dict(_) => Err("KeyError: slice(None, 4, None)".to_owned()),
        _ => {
            let kind = py::py_type(value);
            Err(format!("TypeError: '{kind}' object is not subscriptable"))
        }
    }
}

/// The LAN ports' speed, cable length and cable SNR (status.cgi interfaces eth*, or
/// `remote.ethlist`).
pub fn ethernet_rows(ifaces: &[Value]) -> Result<Vec<Row>, String> {
    let port = |iface| {
        let iface: &Fields = dict(iface).ok()?;
        let name = get(iface, "ifname").as_str()?;
        let number = name.strip_prefix("eth")?;
        let status = dict(get(iface, "status")).unwrap_or(iface);
        py_isdigit(number).then(|| (eth_name(name), status))
    };
    let (names, ports): (Vec<String>, Vec<&Fields>) = ifaces.iter().filter_map(port).unzip();
    let label = match names.as_slice() {
        [] => return Ok(Vec::new()),
        [name] => name.replace('0', ""),
        names => names.join(" / "),
    };
    let each = |of: fn(&Fields) -> Result<String, String>| {
        let shown = ports.iter().map(|port| of(port));
        Ok::<_, String>(shown.collect::<Result<Vec<_>, _>>()?.join(" / "))
    };
    let label = tr("{port} Speed", &[("port", Arg::Str(&label))]);
    let mut rows = vec![Row {
        name: Some(RowName::EthernetSpeed),
        label,
        value: each(eth_speed)?.into(),
    }];
    let cable = |port: &&Fields| port.contains_key("cable_len") || port.contains_key("snr");
    if ports.iter().any(cable) {
        // (both of a port, and then the next one's: the first that fails is the Python's)
        let mut cables = (Vec::new(), Vec::new());
        for port in &ports {
            cables.0.push(cable_length(port)?);
            cables.1.push(cable_snr(port)?);
        }
        let (lengths, snrs) = (cables.0.join(" / "), cables.1.join(" / "));
        rows.push(row(RowName::CableLength, n_("Cable Length"), lengths));
        rows.push(row(RowName::CableSnr, n_("Cable SNR"), snrs));
    }
    Ok(rows)
}
