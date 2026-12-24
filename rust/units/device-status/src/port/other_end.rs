//! The other end of the link: the airOS 8 web's panel of a station, or of the access point of a
//! station; and the connected devices when they are more than one.

use airos_tui_core_config::port::config::dict;
use airos_tui_core_config::port::js::js_round;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_services::port::uisp::unms_state;
use serde_json::{Value, json};

use super::distance::{fmt_distance, gps_rows};
use super::ethernet::ethernet_rows;
use super::formats::{
    bytes, cinr, fmt_uptime, fmt_version, memory, netmode_label, service_uptime,
    wireless_mode_label,
};
use super::link::capacities;
use super::num::Num;
use super::rows::{Group, GroupName, Row, RowName, row};
use super::value::{Fields, each, get, part, some, text};

/// The web's panel of the other end, in its groups: the device, its wireless and its Ethernet.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub main: Vec<Row>,
    pub wireless: Vec<Row>,
    pub ethernet: Vec<Row>,
}

impl Panel {
    /// A dict of the bridge.
    pub fn to_value(&self) -> Value {
        let rows = |rows: &[Row]| rows.iter().map(Row::to_value).collect::<Value>();
        let [main, wireless, ethernet] = [&self.main, &self.wireless, &self.ethernet];
        json!({"main": rows(main), "wireless": rows(wireless), "ethernet": rows(ethernet)})
    }
}

/// The panel's rows with a value: an empty list or dict stays, unlike in this device's groups.
fn with_value(mut rows: Vec<Row>) -> Vec<Row> {
    rows.retain(|row| !row.value.is_null() && row.value != "");
    rows
}

/// `label(fields.get(key))`, if it is truthy.
fn named(
    fields: &Fields,
    key: &str,
    label: fn(&Value) -> Result<Value, String>,
) -> Result<Option<Value>, String> {
    some(fields, key).map(label).transpose()
}

/// `remote_rows`.
pub fn remote_rows(sta: &Fields, ptmp_ap: bool) -> Result<Panel, String> {
    let r = part(sta, "remote")?;
    let model = get(r, "platform").clone();
    let role = named(r, "netrole", netmode_label)?;
    let uisp = match dict(get(r, "unms")) {
        Ok(_) => Some(unms_state(r)?),
        Err(_) => None,
    };
    let cpu = Num::of(get(r, "cpuload")).map(|load| js_round(load.float()));
    let cpu = cpu.transpose()?.map(|load| format!("{load} %"));
    let memory = memory(get(r, "totalram"), get(r, "freeram"))?;
    let main = vec![
        row(RowName::Model, n_("Device Model"), model),
        row(
            RowName::Firmware,
            n_("Version"),
            fmt_version(get(r, "version")),
        ),
        row(RowName::NetworkRole, n_("Network role"), role),
        row(RowName::Uisp, "UISP", uisp),
        row(RowName::Cpu, "CPU", cpu),
        row(RowName::Memory, n_("Memory"), memory),
        row(RowName::Date, n_("Date"), get(r, "time").clone()),
        row(RowName::Uptime, n_("Uptime"), fmt_uptime(get(r, "uptime"))?),
    ];
    let mode = named(r, "mode", wireless_mode_label)?;
    let distance = fmt_distance(get(r, "distance"))?;
    let bytes = bytes(r)?;
    let connected = fmt_uptime(get(sta, "uptime"))?;
    let airmax = match some(sta, "airmax") {
        Some(airmax) => Some(cinr(get(part(dict(airmax)?, "tx")?, "cinr"))?),
        None => None,
    };
    let noise = some(r, "noisefloor").map(|noise| format!("{} dBm", py::py_str(noise)));
    let mut wireless = vec![
        row(RowName::Mode, n_("Wireless Mode"), mode),
        row(RowName::LastIp, n_("Last IP"), get(sta, "lastip").clone()),
        row(RowName::Distance, n_("Distance"), distance),
        row(RowName::Bytes, n_("TX/RX Bytes"), bytes),
        row(RowName::ConnectionTime, n_("Connection Time"), connected),
        row(RowName::Cinr, "CINR", airmax),
        row(RowName::NoiseFloor, n_("Noise Floor"), noise),
    ];
    if ptmp_ap {
        let service = service_uptime(get(r, "service"))?;
        wireless.push(row(RowName::ServiceUptime, n_("Service uptime"), service));
    }
    Ok(Panel {
        ethernet: with_value(ethernet_rows(&each(r, "ethlist")?)?),
        main: with_value(main),
        wireless: with_value(wireless),
    })
}

/// Whether the wireless mode is that of an access point in PtMP.
pub fn is_ptmp_ap(mode: &str) -> bool {
    mode.starts_with("ap") && !mode.contains("-ptp")
}

/// `_other_end_lines`: the panel of the other end, and its GPS group when this device has GPS (`gps`).
pub fn other_end_groups(remote: &Fields, mode: &str, gps: bool) -> Result<Vec<Group>, String> {
    let r = part(remote, "remote")?;
    let name = some(r, "hostname").or(some(remote, "mac"));
    let name = name.map_or("?".to_owned(), py::py_str);
    let panel = remote_rows(remote, is_ptmp_ap(mode))?;
    let mut place = Vec::new();
    if gps {
        let rows = gps_rows(part(r, "gps")?)?;
        place.extend(rows.map(|(name, label, value)| row(name, label, value)));
    }
    let named = [("name", Arg::Str(&name))];
    let heading = tr("── The other end: {name} ──", &named);
    let mut groups = vec![
        Group::new(GroupName::OtherEnd, heading, panel.main),
        Group::new(
            GroupName::OtherWireless,
            tr("── Wireless (the other end) ──", &[]),
            panel.wireless,
        ),
        Group::new(
            GroupName::OtherEthernet,
            tr("── Ethernet (the other end) ──", &[]),
            panel.ethernet,
        ),
        Group::new(
            GroupName::OtherGps,
            tr("── GPS (the other end) ──", &[]),
            place,
        ),
    ];
    // (the first one says which end the others are of, also with no rows of its own)
    if groups.iter().all(|group| group.rows.is_empty()) {
        groups.clear();
    }
    Ok(groups)
}

/// `_station_lines`: the connected devices, each with its data.
pub fn connected_rows(stations: &[&Fields]) -> Result<Vec<Row>, String> {
    let row = |s: &&Fields| {
        let mac = s.get("mac").map_or("?".to_owned(), py::py_str);
        let label = format!("{mac}  {}", text(part(s, "remote")?, "hostname"));
        Ok(Row {
            name: None,
            label: label.trim_end_matches(py::py_isspace).to_owned(),
            value: connected_data(s)?.join(", ").into(),
        })
    };
    stations.iter().take(40).map(row).collect()
}

fn connected_data(s: &Fields) -> Result<Vec<String>, String> {
    let of = |message, name, value: &Value| tr(message, &[(name, Arg::Str(&py::py_str(value)))]);
    let mut data = Vec::new();
    let signal = get(s, "signal");
    if !signal.is_null() {
        data.push(of(n_("signal {signal} dBm"), "signal", signal));
    }
    let signal = get(part(s, "remote")?, "signal");
    if !signal.is_null() {
        data.push(of(n_("remote {signal} dBm"), "signal", signal));
    }
    if let Some([down, up]) = capacities(part(s, "airmax")?)? {
        let values = [("down", Arg::Str(&down)), ("up", Arg::Str(&up))];
        data.push(tr("cap. {down}/{up} Mbps", &values));
    }
    if let Some(distance) = some(s, "distance") {
        data.push(format!("{} m", py::py_str(distance)));
    }
    if let Some(ip) = some(s, "lastip") {
        data.push(format!("IP {}", py::py_str(ip)));
    }
    if let Some(uptime) = some(s, "uptime") {
        let time = fmt_uptime(uptime)?;
        let time = time.map_or(Value::Null, Value::from);
        data.push(of(n_("connected {time}"), "time", &time));
    }
    Ok(data)
}
