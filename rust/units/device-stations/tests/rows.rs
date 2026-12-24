//! A station's rows as data: joined here, from the recorded statuses, a whole one and a real one, they
//! are the text of `station_text` (E03-REQ-15.15), and each has a name that is the same in English and
//! in Spanish, none twice in its group (E03-REQ-15.16), which is the one of what it says. The language
//! is the process's, so this binary has only one test.

use std::collections::{BTreeMap, BTreeSet};

use airos_tui_core_config::port::config::dict;
use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_stations::port;
use airos_tui_device_stations::port::stations::stations;
use airos_tui_device_stations::port::text::station_groups;
use airos_tui_device_status::port::rows::{Group, GroupName, Row, RowName};
use airos_tui_testing::{catalog, made_station, made_status, real_status, recorded};
use serde_json::{Value, json};

fn joined(groups: &[Group]) -> String {
    let length = |row: &Row| row.label.chars().count();
    let rows = groups.iter().flat_map(|group| &group.rows);
    let width = rows.map(length).max().expect("a row");
    let mut lines = Vec::new();
    for group in groups {
        if !group.heading.is_empty() {
            lines.push(String::new());
            lines.push(group.heading.clone());
        }
        for row in &group.rows {
            let spaces = " ".repeat(width - length(row) + 2);
            lines.push(format!("{}{spaces}{}", row.label, row.text()));
        }
    }
    lines.join("\n")
}

/// The groups of each station of a status, read in the language in use.
fn groups(status: &Value) -> Vec<Vec<Group>> {
    let all = stations(dict(status).unwrap(), &BTreeMap::new(), None).expect("the stations");
    let groups = |station| {
        let groups = station_groups(station).expect("the groups");
        // (`station_text` is given the rows with their labels, and no name)
        let text = port::station_text(station.to_value()).expect("the text");
        assert_eq!(joined(&groups), text);
        groups
    };
    all.iter().map(groups).collect()
}

type Labels = &'static [(RowName, &'static str)];

/// Each group with its heading, and each name that its rows have with its label, in English: of the
/// Ethernet ports' speed, how it ends, after their names.
const LABELS: [(GroupName, &str, Labels); 3] = [
    (
        GroupName::Device,
        "",
        &[
            (RowName::Name, "Device Name"),
            (RowName::Model, "Device Model"),
            (RowName::Firmware, "Firmware"),
            (RowName::Mac, "Station MAC"),
            (RowName::LastIp, "Last IP"),
            (RowName::NetworkRole, "Network role"),
            (RowName::Uisp, "UISP"),
            (RowName::Cpu, "CPU"),
            (RowName::Memory, "Memory"),
            (RowName::Date, "Date"),
            (RowName::Uptime, "Uptime"),
        ],
    ),
    (
        GroupName::Wireless,
        "── Wireless ──",
        &[
            (RowName::Mode, "Wireless Mode"),
            (RowName::Signal, "Signal"),
            (RowName::RemoteSignal, "Remote Signal"),
            (RowName::Noise, "Noise"),
            (RowName::Latency, "Latency"),
            (RowName::Distance, "Distance"),
            (RowName::DownlinkCapacity, "Downlink Capacity"),
            (RowName::UplinkCapacity, "Uplink Capacity"),
            (RowName::AirtimeTx, "Airtime TX"),
            (RowName::AirtimeRx, "Airtime RX"),
            (RowName::ThroughputRx, "Throughput RX"),
            (RowName::ThroughputTx, "Throughput TX"),
            (RowName::LinkPotential, "Link Potential"),
            (RowName::ConnectionTime, "Connection Time"),
            (RowName::Bytes, "TX/RX Bytes"),
            (RowName::Cinr, "CINR"),
            (RowName::NoiseFloor, "Noise Floor"),
            (RowName::ServiceUptime, "Service uptime"),
        ],
    ),
    (
        GroupName::Ethernet,
        "── Ethernet ──",
        &[
            (RowName::EthernetSpeed, " Speed"),
            (RowName::CableLength, "Cable Length"),
            (RowName::CableSnr, "Cable SNR"),
        ],
    ),
];

type Names = Vec<(GroupName, Vec<RowName>)>;

fn names(stations: &[Vec<Group>]) -> Names {
    let name = |row: &Row| row.name.expect("a name");
    let groups = stations.iter().flatten();
    let names = groups.map(|group| (group.name, group.rows.iter().map(name).collect()));
    names.collect()
}

#[test]
fn the_rows_are_the_text_and_their_names_are_the_same_in_both_languages() {
    let mut statuses = vec![
        real_status(),
        made_status("ap-ptmp", &[made_station()]),
        made_status("ap-ptp", &[made_station(), json!({})]),
    ];
    for case in recorded(env!("CARGO_MANIFEST_DIR")) {
        // (an error has no rows)
        if case["fn"] == "station_rows" && case.get("ok").is_some() {
            statuses.push(case["args"][0].clone());
        }
    }
    assert!(statuses.len() > 400, "{} statuses", statuses.len());
    let english: Vec<Vec<Vec<Group>>> = statuses.iter().map(groups).collect();

    let mut seen = BTreeSet::new();
    for group in english.iter().flatten().flatten() {
        let (_, heading, labels) = (LABELS.iter())
            .find(|(name, ..)| *name == group.name)
            .expect("a group of the table");
        assert_eq!(group.heading, *heading);
        let mut once = BTreeSet::new();
        for row in &group.rows {
            let name = row.name.expect("a name");
            assert!(once.insert(name), "{:?}: {name:?} twice", group.name);
            let label = labels.iter().find(|(of, _)| *of == name);
            let (_, label) = label.expect("a row of the table");
            let says = match name {
                RowName::EthernetSpeed => row.label.ends_with(label),
                _ => row.label == *label,
            };
            assert!(says, "{:?}: {row:?} is not {label:?}", group.name);
            seen.insert((group.name, name));
        }
    }
    // (and the statuses have all of the table)
    let table = LABELS.iter().flat_map(|(group, _, labels)| {
        let names = labels.iter().map(|(name, _)| *name);
        names.map(|name| (*group, name))
    });
    assert_eq!(seen, table.collect());

    assert!(install(&catalog()));
    assert_eq!(set_language("es"), "es");
    let mut translated = 0;
    for (status, english) in statuses.iter().zip(&english) {
        let spanish = groups(status);
        assert_eq!(names(&spanish), names(english));
        // (and it is another language)
        let is = |group: &Group| group.heading == "── Inalámbrico ──";
        translated += spanish.iter().filter(|all| all.iter().any(is)).count();
    }
    assert!(translated > 400, "{translated} stations");
}
