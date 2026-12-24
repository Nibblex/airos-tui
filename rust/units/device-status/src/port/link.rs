//! The wireless link's group of Status, as each web's main page shows it.

use airos_tui_core_config::port::config::{Config, dict, int};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{n_, tr};
use serde_json::Value;

use super::device::wlan_disabled;
use super::distance::distance_rows;
use super::formats::{
    bytes, cinr, freq, service_uptime, tdd_framing, txpower_text, whole, wireless_mode_label,
};
use super::num::{fixed, over, thousands};
use super::rows::{Row, RowName, row, shown};
use super::value::{Fields, each, get, part, some, text};

/// `f"{fields[key]} {unit}"`, if it is truthy.
fn with_unit(fields: &Fields, key: &str, unit: &str) -> Option<String> {
    some(fields, key).map(|value| format!("{} {unit}", py::py_str(value)))
}

/// Both capacities, in Mbps, if there is one.
pub fn capacities(fields: &Fields) -> Result<Option<[String; 2]>, String> {
    let keys = ["dl_capacity", "ul_capacity"];
    if keys.iter().all(|key| some(fields, key).is_none()) {
        return Ok(None);
    }
    let [down, up] = keys.map(|key| thousands(fields, key));
    Ok(Some([down?, up?]))
}

/// `_wireless_rows`.
pub fn wireless_rows(
    st: &Fields,
    flavor: Option<&str>,
    remote: Option<&Fields>,
    cfg: Option<&Config>,
) -> Result<Vec<Row>, String> {
    if wlan_disabled(st)? {
        let off = tr("disabled: its wireless interface (WLAN0) is off", &[]);
        return Ok(vec![
            row(RowName::Mode, n_("Mode"), off),
            row(RowName::Links, n_("Connected links"), 0),
        ]);
    }
    let w = part(st, "wireless")?;
    let ieee = some(w, "ieeemode").unwrap_or(get(w, "opmode")).clone();
    let noise = Some(get(w, "noisef")).filter(|noise| !noise.is_null());
    let noise = noise.map(|noise| format!("{} dBm", py::py_str(noise)));
    let width = with_unit(w, "chanbw", "MHz");
    let mut rows = vec![
        row(
            RowName::Mode,
            n_("Mode"),
            wireless_mode_label(get(w, "mode"))?,
        ),
        row(RowName::Ssid, "SSID", get(w, "essid").clone()),
        row(RowName::Frequency, n_("Frequency"), freq(w)),
        row(RowName::ChannelWidth, n_("Channel width"), width),
        row(RowName::IeeeMode, n_("IEEE mode"), ieee),
        row(
            RowName::Security,
            n_("Security"),
            get(w, "security").clone(),
        ),
        row(RowName::TxPower, n_("TX power"), txpower_text(w)?),
        row(RowName::NoiseFloor, n_("Noise floor"), noise),
    ];
    if flavor == Some("v8") {
        rows.extend(v8_link_rows(st, remote, cfg)?);
    } else {
        let distance = with_unit(w, "distance", "m");
        rows.push(row(RowName::Distance, n_("Distance"), distance));
    }
    if flavor == Some("v6") {
        rows.extend(v6_link_rows(w)?);
    }
    let poll = part(w, "polling")?;
    if let Some([down, up]) = capacities(poll)? {
        let capacity = format!("{down} / {up} Mbps");
        rows.push(row(RowName::Capacity, n_("Capacity ↓/↑"), capacity));
    } else if !get(poll, "quality").is_null() {
        let [quality, capacity] = ["quality", "capacity"].map(|key| py::py_str(get(poll, key)));
        let quality = format!("{quality} % / {capacity} %");
        rows.push(row(
            RowName::AirmaxQuality,
            n_("airMAX quality/cap."),
            quality,
        ));
    }
    let links = get(w, "count").clone();
    rows.push(row(RowName::Links, n_("Connected links"), links));
    Ok(shown(rows))
}

/// What only airOS 6 answers of the link.
fn v6_link_rows(w: &Fields) -> Result<Vec<Row>, String> {
    let signal = with_unit(w, "signal", "dBm");
    let ccq = int(get(w, "ccq"))?.map(|ccq| format!("{} %", fixed(over(ccq.into(), 10), 1)));
    let mut rows = vec![
        row(RowName::Signal, n_("Signal"), signal),
        row(RowName::Ccq, "CCQ", ccq),
    ];
    if some(w, "txrate").or(some(w, "rxrate")).is_some() {
        let rate = |key| w.get(key).map_or("?".to_owned(), py::py_str);
        let rates = format!("{} / {} Mbps", rate("txrate"), rate("rxrate"));
        rows.push(row(RowName::Rates, n_("TX / RX rate"), rates));
    }
    Ok(rows)
}

/// `_v8_link_rows`: what the airOS 8 web shows of the link: distance, bytes, TDD framing, CINR and the
/// service uptime.
fn v8_link_rows(
    st: &Fields,
    remote: Option<&Fields>,
    cfg: Option<&Config>,
) -> Result<Vec<Row>, String> {
    let w = part(st, "wireless")?;
    let mut rows = distance_rows(st, remote, cfg)?;
    for iface in each(st, "interfaces")?.iter() {
        let iface = dict(iface)?;
        let name = text(iface, "ifname");
        if name.starts_with("ath") || name.starts_with("wlan") {
            let bytes = bytes(part(iface, "status")?)?;
            rows.push(row(RowName::Bytes, n_("TX/RX Bytes"), bytes));
            break;
        }
    }
    let framing = match some(w, "polling") {
        Some(polling) => Some(tdd_framing(dict(polling)?)?),
        None => None,
    };
    rows.push(row(RowName::TddFraming, n_("TDD Framing"), framing));
    if let Some(remote) = remote {
        let rx = part(part(remote, "airmax")?, "rx")?;
        rows.push(row(RowName::Cinr, "CINR", cinr(get(rx, "cinr"))?));
    }
    let service = service_uptime(service(w, remote)?)?;
    rows.push(row(RowName::ServiceUptime, n_("Service uptime"), service));
    Ok(rows)
}

/// In PtP, the service of the end that has been in service longer; this end's otherwise.
fn service<'a>(w: &'a Fields, remote: Option<&'a Fields>) -> Result<&'a Value, String> {
    let mine = get(w, "service");
    let theirs = match remote {
        Some(remote) => get(part(remote, "remote")?, "service"),
        None => &Value::Null,
    };
    if let Ok(other) = dict(theirs)
        && text(w, "mode").contains("-ptp")
        && whole(other, "time")? > whole(part(w, "service")?, "time")?
    {
        return Ok(theirs);
    }
    Ok(mine)
}
