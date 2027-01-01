//! What the units give of what was read, for who shows it (AD-48): the groups of the Python's Status, and
//! the link that Status starts with; the stations, each with its data; the graphs, line by line; the
//! alignment, in parts; and the views of airView. The session's thread looks at what it read before it
//! gives it, and the interface as it draws it, with the same inputs: what the first one lets pass is
//! drawn.

use std::collections::BTreeMap;

use airos_tui_core_config::port::config::{Flavor, dict, int};
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_airview::port::session::airview_text;
pub use airos_tui_device_airview::port::session::{AIRVIEW_VIEWS, AirviewSession};
use airos_tui_device_graphs::port::graphs::{ChartData, chart_lines};
pub use airos_tui_device_graphs::port::graphs::{GRAPH_POINTS, LinkGraphs};
use airos_tui_device_stations::port::stations::{Bytes, stations};
use airos_tui_device_stations::port::text::station_groups;
use airos_tui_device_status::port::device::wlan_disabled;
use airos_tui_device_status::port::rows::Group;
use airos_tui_device_status::port::status::status_groups;
use airos_tui_device_status::port::value::{Fields, each, get, hashable, part, some, text};
use airos_tui_device_system::port::device::airview_offered;
use airos_tui_device_system::port::time::date_settings;
use airos_tui_device_tools::port::align::{align_link, align_text};
use airos_tui_io::clock::local_time;
use serde_json::Value;

use crate::channel::Snapshot;
use crate::live::{Aligned, Ends, Listed, Other};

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

/// A station that Alignment can align with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub mac: String,
    /// Its row in the question of `align_antenna`.
    pub row: String,
}

/// The stations of a status that Alignment can align with: those whose MAC is a text, which is what
/// `align_link` takes.
pub fn candidates(status: &Fields) -> Result<Vec<Candidate>, String> {
    let all = each(part(status, "wireless")?, "sta")?;
    let stations = all.iter().filter_map(|station| dict(station).ok());
    let candidate = |station| {
        let mac = some(station, "mac")?.as_str()?;
        Some(offered(station, mac))
    };
    stations.filter_map(candidate).collect()
}

fn offered(station: &Fields, mac: &str) -> Result<Candidate, String> {
    let name = some(part(station, "remote")?, "hostname");
    let name = name.map_or_else(|| mac.to_owned(), py::py_str);
    let signal = py::py_str(get(station, "signal"));
    Ok(Candidate {
        mac: mac.to_owned(),
        row: format!("{name}  ({mac}, {signal} dBm)"),
    })
}

/// What `align_text` says, in parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alignment {
    /// There is no link: its sentence.
    NoLink(String),
    Link {
        /// "Link with" its name, or empty with none.
        title: String,
        /// The local one and, where `align_link` gives it, the remote one.
        sides: Vec<Aimed>,
        /// The warnings of both, without their mark.
        warnings: Vec<String>,
        /// The noise floor and the CINR, or empty.
        last: String,
    },
}

/// A side of the link that is aligned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aimed {
    pub name: String,
    pub side: Side,
    /// Its signal, or "-".
    pub figure: String,
    /// Its best one, in words.
    pub best: String,
    /// How many dB its signal is below its best; none with no signal.
    pub below: Option<i64>,
    /// The line of its chains, where it has one.
    pub chains: Option<String>,
}

/// The mark of a warning in `align_text`, and what its bars are made of.
const WARNS: &str = "⚠ ";
const BAR: [char; 2] = ['█', '░'];

/// The alignment as `align_antenna` shows it.
pub fn alignment(of: &Aligned) -> Result<Alignment, String> {
    let mut best = of.best.clone();
    let Some(link) = &of.link else {
        return align_text(None, &mut best).map(Alignment::NoLink);
    };
    let whole = align_text(Some(link), &mut best)?;
    // (the name of the title is its one free text: without it, each line is known by how it starts)
    let mut nameless = link.clone();
    nameless.insert("name".to_owned(), "".into());
    let text = align_text(Some(&nameless), &mut best)?;
    let title = whole.strip_suffix(&text).unwrap_or_default();
    let mut keys = ["local", "remote"].into_iter();
    let (mut sides, mut warnings, mut last) = (Vec::new(), Vec::new(), String::new());
    for line in text.split('\n').filter(|line| !line.is_empty()) {
        if let Some(warning) = line.strip_prefix(WARNS) {
            warnings.push(warning.to_owned());
        } else if let Some((before, after)) = line.split_once(BAR) {
            let key = keys.next().unwrap_or_default();
            let highest = best.get(key).and_then(Value::as_i64);
            sides.push(aimed(before, after, side(link.get(key)), highest));
        } else if let Some(chains) = line.strip_prefix("  ") {
            let of: Option<&mut Aimed> = sides.last_mut();
            of.into_iter()
                .for_each(|side| side.chains = Some(chains.to_owned()));
        } else {
            line.clone_into(&mut last);
        }
    }
    Ok(Alignment::Link {
        title: title.trim_end_matches('\n').to_owned(),
        sides,
        warnings,
        last,
    })
}

/// A side, by what its line of `align_text` has before its bar and after its start.
fn aimed(before: &str, after: &str, side: Side, highest: Option<i64>) -> Aimed {
    // (a signal starts with its minus, also the one that there is not)
    let (name, _) = before.rsplit_once('-').unwrap_or((before, ""));
    let below = |signal| Some(highest?.saturating_sub(signal));
    Aimed {
        name: name.trim_end().to_owned(),
        figure: before[name.len()..].trim_end().to_owned(),
        best: after.trim_start_matches(BAR).trim_start().to_owned(),
        below: side.signal.and_then(below),
        chains: None,
        side,
    }
}

/// `airview_offered`, for the panel: whether a board has airView. One that the unit refuses has none.
pub fn has_airview(board: &Fields) -> bool {
    airview_offered(board).unwrap_or(false)
}

/// A view of airView, line by line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// Its title and its legend; or the message that takes the place of the view, alone.
    pub head: Vec<String>,
    /// Its chart, with its axis; or what is said in its place.
    pub chart: Vec<String>,
}

/// One of `AIRVIEW_VIEWS`, for those columns and rows and at that UNIX time, as `airview_tool` draws it. It
/// draws a copy, so that nothing but a reading moves the waveform's power of the moment to its next frame.
pub fn view(
    session: &AirviewSession,
    view: &str,
    columns: usize,
    rows: usize,
    now: f64,
) -> Result<View, String> {
    let mut session = session.clone();
    let text = airview_text(&mut session, view, columns, rows, now, &local_time)?;
    let mut head: Vec<String> = text.split('\n').map(str::to_owned).collect();
    // (where it is narrow, the waveform's legend has a line more, for the power of the moment)
    let moment = tr("the power right now", &[]);
    let lines = match head.get(2) {
        _ if session.blocked.is_some() => 1,
        Some(line) if line.ends_with(&moment) => 3,
        _ => 2,
    };
    let chart = head.split_off(lines.min(head.len()));
    Ok(View { head, chart })
}
