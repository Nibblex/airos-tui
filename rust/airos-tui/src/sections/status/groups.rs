//! What Status shows of a status (EXPERIENCE.md, Status; E03-REQ-122 to 122.8, 122.17, 122.19): every
//! row of the Python's `format_status`, once, in groups of its own. The link goes first: both signals
//! with their meters, and the rows of its quality, which leave the Python's groups. A row is found by
//! its name, never by its label, which is in the language in use.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_status::port::rows::{self, GroupName, RowName};
use airos_tui_flows::look::{Link, Side, Sight};

use crate::ui::sheet::{Group, Row, Value};

/// The rows of "── Wireless ──" that go with the link of airOS 8, before its latency.
const LINK_V8: [RowName; 7] = [
    RowName::Cinr,
    RowName::NoiseFloor,
    RowName::Capacity,
    RowName::Distance,
    RowName::CoordinateDistance,
    RowName::DistanceMismatch,
    RowName::DistanceLimit,
];
/// And those of airOS 6.
const LINK_V6: [RowName; 6] = [
    RowName::Signal,
    RowName::Ccq,
    RowName::Rates,
    RowName::AirmaxQuality,
    RowName::Capacity,
    RowName::Distance,
];

/// What is shown in place of a value that is not known yet.
pub const UNKNOWN: &str = "…";

/// The groups of a status.
pub fn groups(sight: &Sight) -> Vec<Group> {
    let mut theirs = sight.groups.clone();
    let link = link(&sight.link, &mut theirs);
    let mut take = |name| {
        let at = theirs.iter().position(|group| group.name == name);
        at.map(|at| shown(&theirs.remove(at)))
    };
    let first = [
        take(GroupName::Stations),
        take(GroupName::Wireless),
        take(GroupName::Device),
    ];
    let mut out: Vec<Group> = link.into_iter().collect();
    out.extend(first.into_iter().flatten());
    out.extend(theirs.iter().map(shown));
    out
}

/// What both webs have, before the first status (E03-REQ-116.2).
pub fn unknown() -> Vec<Group> {
    let group = |title: String, labels: &[String]| Group {
        title,
        rows: labels
            .iter()
            .map(|label| Row::new(label, UNKNOWN))
            .collect(),
    };
    vec![
        group(tr("Link", &[]), &[tr("Distance", &[])]),
        group(
            titled(&tr("── Wireless ──", &[])),
            &[tr("Mode", &[]), "SSID".to_owned(), tr("Frequency", &[])],
        ),
        group(
            tr("Device", &[]),
            &[
                tr("Name", &[]),
                tr("Model", &[]),
                "Firmware".to_owned(),
                tr("Running for", &[]),
            ],
        ),
    ]
}

/// What the bar says of the signal: the local one, or how many stations there are (E03-REQ-137.1).
pub fn signal(link: &Link) -> Option<String> {
    let stations = |count: String| tr("{count} stations", &[("count", Arg::Str(&count))]);
    match link {
        Link::Off | Link::Down => None,
        Link::Several(count) => Some(stations(count.to_string())),
        Link::Own {
            count: Some(count @ 2..),
            ..
        } => Some(stations(count.to_string())),
        Link::One { local, .. } | Link::Own { local, .. } => local.signal.map(dbm),
    }
}

/// `── {text} ──`, as the system's headings have it (E03-REQ-141.1).
pub fn titled(heading: &str) -> String {
    let bare = heading.strip_prefix("── ").unwrap_or(heading);
    bare.strip_suffix(" ──").unwrap_or(bare).to_owned()
}

fn dbm(signal: i64) -> String {
    format!("{signal} dBm")
}

/// The first group: the link, with the rows that it takes from `theirs`. With the radio off there is
/// none, as "── Wireless ──" says so; nor on an airOS 6 whose status has none of its rows.
fn link(link: &Link, theirs: &mut Vec<rows::Group>) -> Option<Group> {
    let plain = || tr("Link", &[]);
    let (title, rows) = match link {
        Link::Off => return None,
        Link::Down => {
            let none = tr(
                concat!(
                    "No link: the device is not connected (to an access point, or no station is ",
                    "connected to it). The signal shows up as soon as there is one."
                ),
                &[],
            );
            (plain(), vec![Row::alone(Value::Says(none))])
        }
        Link::Several(count) => {
            let count = count.to_string();
            let said = tr(
                "{count} stations connected: their list is in Stations.",
                &[("count", Arg::Str(&count))],
            );
            (plain(), vec![Row::alone(Value::Says(said))])
        }
        Link::One {
            name,
            local,
            remote,
            latency,
        } => {
            let title = if name.is_empty() {
                plain()
            } else {
                tr("Link with {name}", &[("name", Arg::Str(name))])
            };
            let mut rows = vec![
                metered(tr("Local signal", &[]), local),
                metered(tr("Remote signal", &[]), remote),
            ];
            rows.extend(taken(theirs, GroupName::Wireless, &LINK_V8).iter().map(row));
            if let Some(latency) = latency {
                rows.push(Row::new(tr("Latency", &[]), format!("{latency} ms")));
            }
            let since = taken(theirs, GroupName::OtherWireless, &[RowName::ConnectionTime]);
            rows.extend(since.iter().map(row));
            (title, rows)
        }
        Link::Own { local, .. } => {
            let rows = taken(theirs, GroupName::Wireless, &LINK_V6);
            if rows.is_empty() {
                return None;
            }
            let row = |theirs: &rows::Row| match theirs.name {
                Some(RowName::Signal) => Row {
                    label: theirs.label.clone(),
                    value: Value::Meter(theirs.text(), local.percent),
                },
                _ => row(theirs),
            };
            (plain(), rows.iter().map(row).collect())
        }
    };
    Some(Group { title, rows })
}

/// A side's signal, with its meter; "-" for none, as the Python's alignment says it.
fn metered(label: String, side: &Side) -> Row {
    let signal = side.signal.map_or_else(|| "-".to_owned(), dbm);
    Row {
        label,
        value: Value::Meter(signal, side.percent),
    }
}

/// Takes the rows `names` out of the group `from`, in the order of `names`; and the group too, if it is
/// left with none.
fn taken(theirs: &mut Vec<rows::Group>, from: GroupName, names: &[RowName]) -> Vec<rows::Row> {
    let Some(at) = theirs.iter().position(|group| group.name == from) else {
        return Vec::new();
    };
    let group = &mut theirs[at];
    let of = |row: &rows::Row| row.name.is_some_and(|name| names.contains(&name));
    let (mut out, left): (Vec<_>, Vec<_>) = group.rows.drain(..).partition(of);
    if left.is_empty() && !out.is_empty() {
        theirs.remove(at);
    } else {
        group.rows = left;
    }
    out.sort_by_key(|row| names.iter().position(|name| row.name == Some(*name)));
    out
}

/// One of the Python's groups, with its heading: the device's, which has none there, is "Device".
pub fn shown(group: &rows::Group) -> Group {
    let title = match group.name {
        GroupName::Device => tr("Device", &[]),
        _ => titled(&group.heading),
    };
    let rows = match group.name {
        // (a connected device: its MAC and its name, and its data under them)
        GroupName::Stations => (group.rows.iter())
            .map(|row| Row {
                label: row.label.clone(),
                value: Value::Under(row.text()),
            })
            .collect(),
        _ => group.rows.iter().map(row).collect(),
    };
    Group { title, rows }
}

fn row(theirs: &rows::Row) -> Row {
    match theirs.name {
        Some(RowName::DistanceMismatch | RowName::DistanceLimit) => {
            Row::alone(Value::Warns(theirs.text()))
        }
        _ => Row::new(theirs.label.as_str(), theirs.text()),
    }
}
