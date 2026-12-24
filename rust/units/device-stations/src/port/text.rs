//! A station's rows, in groups, and their text: the columns of the web's table and the panel of its
//! main page for that end, in blocks: the device, Wireless and Ethernet.

use airos_tui_core_i18n::port::catalog::{n_, tr};
use airos_tui_device_status::port::distance::fmt_distance;
use airos_tui_device_status::port::rows::{Group, GroupName, Row, RowName, row};

use super::formats::{fmt_bps, fmt_elapsed};
use super::stations::Station;

/// A row of the panel that is one of the station's own by its name; with no name, by its label.
fn is_same(own: &Row, of_panel: &Row) -> bool {
    match of_panel.name {
        Some(_) => own.name == of_panel.name,
        None => own.label == of_panel.label,
    }
}

/// The groups of a station: the device, with no heading, its wireless and, with some port, its
/// Ethernet. What the panel says again is only once.
pub fn station_groups(station: &Station) -> Result<Vec<Group>, String> {
    let or_none = |text: &str| if text.is_empty() { "-" } else { text }.to_owned();
    let with_unit = |value: Option<i64>, unit: &str| {
        value.map_or("-".to_owned(), |value| format!("{value} {unit}"))
    };
    let ip = match station.ip.as_str() {
        "" | "0.0.0.0" => tr("unknown", &[]),
        ip => ip.to_owned(),
    };
    let mut device = vec![
        row(RowName::Name, n_("Device Name"), or_none(&station.name)),
        row(RowName::Model, n_("Device Model"), or_none(&station.model)),
        row(
            RowName::Firmware,
            n_("Firmware"),
            or_none(&station.firmware),
        ),
        row(RowName::Mac, n_("Station MAC"), station.mac.clone()),
        row(RowName::LastIp, n_("Last IP"), ip),
    ];
    let distance = fmt_distance(&station.distance.into())?;
    let distance = distance.unwrap_or_else(|| "-".to_owned());
    let [rx, tx] = station.throughput.map(fmt_bps);
    let connected = fmt_elapsed(&station.uptime.into())?;
    let dbm = |value| with_unit(value, "dBm");
    let lines = [
        (RowName::Signal, n_("Signal"), dbm(station.signal)),
        (
            RowName::RemoteSignal,
            n_("Remote Signal"),
            dbm(station.remote_signal),
        ),
        (RowName::Noise, n_("Noise"), dbm(station.noise)),
        (
            RowName::Latency,
            n_("Latency"),
            with_unit(station.latency, "ms"),
        ),
        (RowName::Distance, n_("Distance"), distance),
        (
            RowName::DownlinkCapacity,
            n_("Downlink Capacity"),
            station.downlink.clone(),
        ),
        (
            RowName::UplinkCapacity,
            n_("Uplink Capacity"),
            station.uplink.clone(),
        ),
        (
            RowName::AirtimeTx,
            n_("Airtime TX"),
            station.airtime_tx.clone(),
        ),
        (
            RowName::AirtimeRx,
            n_("Airtime RX"),
            station.airtime_rx.clone(),
        ),
        (RowName::ThroughputRx, n_("Throughput RX"), rx?),
        (RowName::ThroughputTx, n_("Throughput TX"), tx?),
        (
            RowName::LinkPotential,
            n_("Link Potential"),
            station.potential.clone(),
        ),
        (RowName::ConnectionTime, n_("Connection Time"), connected),
    ];
    let lines = lines.map(|(name, label, value)| row(name, label, value));
    // (the panel's name of the firmware, and its first row, as in the web)
    let version = row(RowName::Firmware, n_("Version"), "");
    let mode = row(RowName::Mode, n_("Wireless Mode"), "");
    let own: Vec<&Row> = device.iter().chain(&lines).chain([&version]).collect();
    let left = |rows: &[Row]| -> Vec<Row> {
        let new = |row: &&Row| !own.iter().any(|own| is_same(own, row));
        rows.iter().filter(new).cloned().collect()
    };
    let more = left(&station.panel.main);
    let (first, last): (Vec<Row>, Vec<Row>) = left(&station.panel.wireless)
        .into_iter()
        .partition(|row| is_same(&mode, row));
    device.extend(more);
    let wireless = first.into_iter().chain(lines).chain(last).collect();
    let mut groups = vec![
        Group::new(GroupName::Device, String::new(), device),
        Group::new(GroupName::Wireless, tr("── Wireless ──", &[]), wireless),
    ];
    if !station.panel.ethernet.is_empty() {
        let (heading, ports) = (tr("── Ethernet ──", &[]), station.panel.ethernet.clone());
        groups.push(Group::new(GroupName::Ethernet, heading, ports));
    }
    Ok(groups)
}

/// The text of a station.
pub fn station_text(station: &Station) -> Result<String, String> {
    let groups = station_groups(station)?;
    let rows = groups.iter().flat_map(|group| &group.rows);
    let width = rows.map(|row| row.label.chars().count()).max().unwrap_or(0);
    let mut out = Vec::new();
    for group in &groups {
        if group.name != GroupName::Device {
            out.extend([String::new(), group.heading.clone()]);
        }
        let rows = group.rows.iter();
        out.extend(rows.map(|row| format!("{:<width$}  {}", row.label, row.text())));
    }
    Ok(out.join("\n"))
}
