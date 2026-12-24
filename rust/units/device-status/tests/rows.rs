//! Status's rows as data: joined here, from the recorded statuses and a real one, they are the text of
//! `format_status` (E03-REQ-15.15), and each has a name that is the same in English and in Spanish,
//! none twice in its group (E03-REQ-15.16), which is the one of what it says. The language is the
//! process's, so this binary has only one test.

use std::collections::BTreeSet;

use airos_tui_core_config::port::config::{Config, dict};
use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_device_status::port::rows::{Group, GroupName, Row, RowName};
use airos_tui_device_status::port::status::{format_status, status_groups};
use airos_tui_testing::{catalog, real_status, recorded};
use serde_json::{Value, json};

/// The arguments of `format_status`, as they were recorded.
struct Case {
    args: Vec<Value>,
    cfg: Option<Config>,
}

impl Case {
    fn new(args: &Value) -> Self {
        let args = args.as_array().expect("arguments").clone();
        let cfg = Some(&args[4]).filter(|cfg| !cfg.is_null());
        let cfg = cfg.map(|cfg| Config::from_value(cfg).expect("a configuration"));
        Self { args, cfg }
    }

    fn groups(&self) -> Vec<Group> {
        let [st, flavor, version, ntp, _, board] = &self.args[..] else {
            panic!("six arguments");
        };
        let (st, version) = (dict(st).expect("a status"), version.as_str().unwrap());
        let (cfg, board) = (self.cfg.as_ref(), dict(board).ok());
        let ntp = ntp.as_bool();
        let text = format_status(st, flavor.as_str(), version, ntp, cfg, board);
        let groups = status_groups(st, flavor.as_str(), version, ntp, cfg, board);
        let groups = groups.expect("the groups");
        assert_eq!(joined(&groups), text.expect("the text"));
        groups
    }
}

fn joined(groups: &[Group]) -> String {
    let mut lines = Vec::new();
    for group in groups {
        if !group.heading.is_empty() {
            lines.push(String::new());
            lines.push(group.heading.clone());
        }
        for row in &group.rows {
            let (label, value) = (&row.label, row.text());
            lines.push(match group.name {
                GroupName::Device | GroupName::Wireless | GroupName::Gps => {
                    format!("{label:<21} {value}")
                }
                GroupName::Addresses => format!("{label:<8}{value}"),
                GroupName::Stations if value.is_empty() => label.clone(),
                GroupName::Stations => format!("{label}\n    {value}"),
                _ => format!("{label:<22}{value}"),
            });
        }
    }
    lines.join("\n")
}

type Labels = &'static [(RowName, &'static str)];

/// Each group with its heading, and each name that its rows may have with its label, in English: of the
/// date, how it starts, as it may also say whether the clock is synchronized; of the Ethernet ports'
/// speed, how it ends, after their names; and of a warning, which has no label, how its text starts.
const LABELS: [(GroupName, &str, Labels); 10] = [
    (
        GroupName::Device,
        "",
        &[
            (RowName::Name, "Name"),
            (RowName::Model, "Model"),
            (RowName::Firmware, "Firmware"),
            (RowName::NetworkRole, "Network role"),
            (RowName::Date, "Date"),
            (RowName::Ntp, "NTP"),
            (RowName::Uptime, "Running for"),
            (RowName::Cpu, "CPU"),
            (RowName::Memory, "Memory used"),
            (RowName::Uisp, "UISP"),
        ],
    ),
    (
        GroupName::Wireless,
        "── Wireless ──",
        &[
            (RowName::Mode, "Mode"),
            (RowName::Ssid, "SSID"),
            (RowName::Frequency, "Frequency"),
            (RowName::ChannelWidth, "Channel width"),
            (RowName::IeeeMode, "IEEE mode"),
            (RowName::Security, "Security"),
            (RowName::TxPower, "TX power"),
            (RowName::NoiseFloor, "Noise floor"),
            (RowName::Distance, "Distance"),
            (RowName::CoordinateDistance, "Distance (coord.)"),
            (RowName::DistanceMismatch, "⚠ Coordinate-based and "),
            (RowName::DistanceLimit, "⚠ In PtMP with "),
            (RowName::Bytes, "TX/RX Bytes"),
            (RowName::TddFraming, "TDD Framing"),
            (RowName::Cinr, "CINR"),
            (RowName::ServiceUptime, "Service uptime"),
            (RowName::Signal, "Signal"),
            (RowName::Ccq, "CCQ"),
            (RowName::Rates, "TX / RX rate"),
            (RowName::Capacity, "Capacity ↓/↑"),
            (RowName::AirmaxQuality, "airMAX quality/cap."),
            (RowName::Links, "Connected links"),
        ],
    ),
    (GroupName::Ethernet, "── Ethernet ──", &ETHERNET),
    (GroupName::Gps, "── GPS ──", &GPS),
    (
        GroupName::OtherEnd,
        "── The other end: ",
        &[
            (RowName::Model, "Device Model"),
            (RowName::Firmware, "Version"),
            (RowName::NetworkRole, "Network role"),
            (RowName::Uisp, "UISP"),
            (RowName::Cpu, "CPU"),
            (RowName::Memory, "Memory"),
            (RowName::Date, "Date"),
            (RowName::Uptime, "Uptime"),
        ],
    ),
    (
        GroupName::OtherWireless,
        "── Wireless (the other end) ──",
        &[
            (RowName::Mode, "Wireless Mode"),
            (RowName::LastIp, "Last IP"),
            (RowName::Distance, "Distance"),
            (RowName::Bytes, "TX/RX Bytes"),
            (RowName::ConnectionTime, "Connection Time"),
            (RowName::Cinr, "CINR"),
            (RowName::NoiseFloor, "Noise Floor"),
            (RowName::ServiceUptime, "Service uptime"),
        ],
    ),
    (
        GroupName::OtherEthernet,
        "── Ethernet (the other end) ──",
        &ETHERNET,
    ),
    (GroupName::OtherGps, "── GPS (the other end) ──", &GPS),
    // (no name: each row is a device, or an interface)
    (GroupName::Stations, "── Connected devices ──", &[]),
    (GroupName::Addresses, "── IP addresses ──", &[]),
];
const ETHERNET: [(RowName, &str); 3] = [
    (RowName::EthernetSpeed, " Speed"),
    (RowName::CableLength, "Cable Length"),
    (RowName::CableSnr, "Cable SNR"),
];
const GPS: [(RowName, &str); 4] = [
    (RowName::Satellites, "Satellites tracked"),
    (RowName::GpsSignal, "GPS Signal"),
    (RowName::Location, "Location"),
    (RowName::Altitude, "Altitude"),
];

/// Whether a row, in English, is the one that `label` says.
fn says(row: &Row, label: &str) -> bool {
    match row.name {
        Some(RowName::Date) => row.label.starts_with(label),
        Some(RowName::EthernetSpeed) => row.label.ends_with(label),
        Some(RowName::DistanceMismatch | RowName::DistanceLimit) => {
            row.label.is_empty() && row.text().starts_with(label)
        }
        _ => row.label == label,
    }
}

type Names = Vec<(GroupName, Vec<Option<RowName>>)>;

fn names(groups: &[Group]) -> Names {
    let names = |rows: &[Row]| rows.iter().map(|row| row.name).collect();
    let groups = groups.iter();
    groups
        .map(|group| (group.name, names(&group.rows)))
        .collect()
}

#[test]
fn the_rows_are_the_text_and_their_names_are_the_same_in_both_languages() {
    let mut cases = Vec::new();
    for case in recorded(env!("CARGO_MANIFEST_DIR")) {
        // (an error has no rows)
        if case["fn"] == "format_status" && case.get("ok").is_some() {
            cases.push((
                Case::new(&case["args"]),
                case["ok"].as_str().map(str::to_owned),
            ));
        }
    }
    assert!(cases.len() > 400, "{} statuses", cases.len());
    let real = real_status();
    for (web, gps) in [("v8", "1"), ("v8", "0"), ("v6", "0")] {
        let board = json!({ "feature.gps": gps });
        cases.push((Case::new(&json!([real, web, "", true, {}, board])), None));
    }
    let mut english: Vec<Vec<Group>> = Vec::new();
    for (case, recorded) in &cases {
        let groups = case.groups();
        if let Some(recorded) = recorded {
            assert_eq!(joined(&groups), *recorded, "the Python's text");
        }
        english.push(groups);
    }

    let (mut seen, mut both) = (BTreeSet::new(), 0);
    for group in english.iter().flatten() {
        let (_, heading, labels) = (LABELS.iter())
            .find(|(name, ..)| *name == group.name)
            .expect("a group of the table");
        let is_heading = match group.name {
            GroupName::OtherEnd => group.heading.starts_with(heading),
            _ => group.heading == *heading,
        };
        assert!(is_heading, "{:?}: {}", group.name, group.heading);
        seen.insert((group.name, None));
        let mut once = BTreeSet::new();
        for row in &group.rows {
            assert_eq!(row.name.is_none(), labels.is_empty(), "{row:?}");
            let Some(name) = row.name else { continue };
            assert!(once.insert(name), "{:?}: {name:?} twice", group.name);
            let label = labels.iter().find(|(of, _)| *of == name);
            let (_, label) = label.expect("a row of the table");
            assert!(
                says(row, label),
                "{:?}: {row:?} is not {label:?}",
                group.name
            );
            seen.insert((group.name, Some(name)));
        }
        let warnings = [RowName::DistanceMismatch, RowName::DistanceLimit];
        both += usize::from(warnings.iter().all(|name| once.contains(name)));
    }
    assert!(both > 2, "{both} with both warnings of the distance");
    // (and the statuses have all of the table)
    let table = LABELS.iter().flat_map(|(group, _, labels)| {
        let names = labels.iter().map(|(name, _)| Some(*name));
        names.chain([None]).map(|name| (*group, name))
    });
    assert_eq!(seen, table.collect());

    assert!(install(&catalog()));
    assert_eq!(set_language("es"), "es");
    for ((case, _), english) in cases.iter().zip(&english) {
        let groups = case.groups();
        assert_eq!(names(&groups), names(english));
        // (and it is another language)
        assert!(joined(&groups).contains("── Inalámbrico ──"));
    }
}
