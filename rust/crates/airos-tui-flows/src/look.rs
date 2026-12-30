//! What the units give of a status, for who shows it (AD-48): the groups of the Python's Status, and
//! the link that Status starts with; the stations, each with its data; and the graphs, line by line. The
//! session's thread looks at what it read before it gives it, and the interface as it draws it, with the
//! same inputs: what the first one lets pass is drawn.

use std::collections::BTreeMap;

use airos_tui_core_config::port::config::{Flavor, dict, int};
use airos_tui_core_config::port::py;
use airos_tui_device_graphs::port::graphs::{ChartData, chart_lines};
pub use airos_tui_device_graphs::port::graphs::{GRAPH_POINTS, LinkGraphs};
use airos_tui_device_stations::port::stations::{Bytes, stations};
use airos_tui_device_stations::port::text::station_groups;
use airos_tui_device_status::port::device::wlan_disabled;
use airos_tui_device_status::port::rows::Group;
use airos_tui_device_status::port::status::status_groups;
use airos_tui_device_status::port::value::{Fields, each, get, hashable, part, some, text};
use airos_tui_device_system::port::time::date_settings;
use airos_tui_device_tools::port::align::align_link;
use serde_json::Value;

use crate::channel::Snapshot;
use crate::live::{Ends, Listed, Other};

/// A status, as Status shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sight {
    /// The groups of `format_status`, in its order and in the language in use.
    pub groups: Vec<Group>,
    pub link: Link,
}

/// The link of an antenna.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// Its wireless interface is off.
    Off,
    /// It has none.
    Down,
    /// airOS 8 with one station.
    One {
        /// The other end's, as `align_link` names it: it may be empty.
        name: String,
        local: Side,
        remote: Side,
        /// The station's, in ms.
        latency: Option<i64>,
    },
    /// airOS 8 with that many stations.
    Several(usize),
    /// airOS 6, which says only its own side.
    Own {
        local: Side,
        /// How many stations it says that it has.
        count: Option<i64>,
    },
}

/// A side of a link, as `align_link` gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Side {
    /// In dBm.
    pub signal: Option<i64>,
    /// How full its meter is: empty with no signal, as in the Python's alignment.
    pub percent: u64,
}

/// `status` with what Status takes of `of`, its session: `format_status`'s arguments, as the Python's
/// `show_status` gives them, and `align_link`'s. A unit that refuses it is the error.
pub fn look(status: &Fields, of: &Snapshot) -> Result<Sight, String> {
    let (flavor, ntp) = match of.flavor {
        Flavor::V8 => {
            let dates = date_settings(&of.config);
            ("v8", Some(dates.get("ntp").is_some_and(py::truthy)))
        }
        Flavor::V6 => ("v6", None),
    };
    let (version, config, board) = (&of.full_version, Some(&*of.config), Some(&*of.board));
    let groups = status_groups(status, Some(flavor), version, ntp, config, board)?;
    let link = link(status, of.flavor)?;
    Ok(Sight { groups, link })
}

/// The link of a status alone, which Status' own rows may refuse.
pub fn link(status: &Fields, flavor: Flavor) -> Result<Link, String> {
    if wlan_disabled(status)? {
        return Ok(Link::Off);
    }
    match flavor {
        Flavor::V8 => link_v8(status),
        Flavor::V6 => link_v6(status),
    }
}

fn link_v8(status: &Fields) -> Result<Link, String> {
    let all = each(part(status, "wireless")?, "sta")?;
    let mut stations = all.iter().filter_map(|station| dict(station).ok());
    let station = match (stations.next(), stations.count()) {
        (None, _) => return Ok(Link::Down),
        (Some(station), 0) => station,
        (Some(_), more) => return Ok(Link::Several(more + 1)),
    };
    let Some(link) = align_link(status, "v8", None)? else {
        return Ok(Link::Down);
    };
    Ok(Link::One {
        name: link.get("name").map(py::py_str).unwrap_or_default(),
        local: side(link.get("local")),
        remote: side(link.get("remote")),
        // (an infinite one, which `int` refuses, is none: Status shows nothing else of it)
        latency: int(get(station, "tx_latency")).ok().flatten(),
    })
}

fn link_v6(status: &Fields) -> Result<Link, String> {
    let count = get(part(status, "wireless")?, "count");
    let count = int(count).ok().flatten();
    let link = align_link(status, "v6", None)?;
    let there = count.map_or(link.is_some(), |count| count > 0);
    if !there {
        return Ok(Link::Down);
    }
    let local = side(link.as_ref().and_then(|link| link.get("local")));
    Ok(Link::Own { local, count })
}

/// A side of `align_link`'s: with none, as one with no signal.
fn side(of: Option<&Value>) -> Side {
    let number = |key| of.and_then(|side| side.get(key)).and_then(Value::as_i64);
    let signal = number("signal");
    let percent = number("percent").filter(|_| signal.is_some());
    Side {
        signal,
        percent: percent.and_then(|n| u64::try_from(n).ok()).unwrap_or(0),
    }
}

/// `_is_ap`: whether a status says that it is an access point.
pub fn is_ap(status: &Fields) -> Result<bool, String> {
    let mode = text(part(status, "wireless")?, "mode");
    Ok(mode.starts_with("ap") || mode == "master")
}

/// How many stations a status has: the rows that `station_rows` gives of it.
pub fn count(status: &Fields) -> Result<usize, String> {
    let all = each(part(status, "wireless")?, "sta")?;
    Ok(all.iter().filter(|station| dict(station).is_ok()).count())
}

/// The stations of a status, each with its data: `station_rows`, whose `before` and `seconds` it takes,
/// and the groups of its `station_text`.
pub fn listed(
    status: &Fields,
    before: &BTreeMap<String, Bytes>,
    seconds: f64,
) -> Result<Vec<Listed>, String> {
    let all = stations(status, before, Some(seconds))?.into_iter();
    all.map(|station| {
        let groups = station_groups(&station)?;
        Ok(Listed { station, groups })
    })
    .collect()
}

/// The stations of a status that can be the other end: those with a MAC (`graphs_screen`).
pub fn others(status: &Fields) -> Result<Vec<Other>, String> {
    let all = each(part(status, "wireless")?, "sta")?;
    let stations = all.iter().filter_map(|station| dict(station).ok());
    let other = |station| {
        let mac = some(station, "mac")?;
        Some(named(station, mac))
    };
    stations.filter_map(other).collect()
}

fn named(station: &Fields, mac: &Value) -> Result<Other, String> {
    Ok(Other {
        mac: hashable(mac)?.clone(),
        name: text(part(station, "remote")?, "hostname"),
    })
}

/// The columns of a sparkline: where there is room for it, and where there is less.
pub const SPARKS: [u16; 2] = [40, 30];
/// The characters of a label in a line of `chart_lines`, and those between its sparkline and its value.
const LABEL: usize = 15;
const GAP: usize = 2;

/// A line of `chart_lines`, in parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Charted {
    pub label: String,
    /// Its sparkline, in the columns of each of `SPARKS`.
    pub sparks: [String; 2],
    /// Its last value.
    pub value: String,
}

/// The lines of the graphs of both ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Charts {
    pub local: Vec<Charted>,
    /// The other end's name, and its lines: none while no status of the graphs had it.
    pub other: Option<(String, Vec<Charted>)>,
}

/// The graphs as `graphs_screen` draws them, for those ends.
pub fn charts(graphs: &LinkGraphs, of: &Ends) -> Result<Charts, String> {
    let other = of.other.as_ref();
    let other = other.and_then(|other| Some((other.title(), graphs.station(&other.mac)?)));
    let other = other.map(|(name, chart)| Ok::<_, String>((name, charted(chart, false)?)));
    Ok(Charts {
        local: charted(&graphs.local, of.average)?,
        other: other.transpose()?,
    })
}

fn charted(chart: &ChartData, average: bool) -> Result<Vec<Charted>, String> {
    let [wide, narrow] = SPARKS;
    let wides = chart_lines(chart, wide, average)?;
    let narrows = chart_lines(chart, narrow, average)?;
    let both = wides.iter().zip(&narrows).map(|(in_wide, in_narrow)| {
        let [label, spark, value] = parted(in_wide, wide);
        let [_, narrower, _] = parted(in_narrow, narrow);
        Charted {
            label,
            sparks: [spark, narrower],
            value,
        }
    });
    Ok(both.collect())
}

/// The label, the sparkline of `columns` and the value of a line of `chart_lines`.
fn parted(line: &str, columns: u16) -> [String; 3] {
    let mut chars = line.chars();
    let label: String = chars.by_ref().take(LABEL).collect();
    let spark = chars.by_ref().take(columns.into()).collect();
    let value = chars.skip(GAP).collect();
    [label.trim_end().to_owned(), spark, value]
}
