//! What the units give of a status, for who shows it (AD-48): the groups of the Python's Status, and
//! the link that Status starts with. The session's thread looks at each status of Status before it
//! gives it, and the interface as it draws one, with the same inputs: what the first one lets pass is
//! drawn.

use airos_tui_core_config::port::config::{Flavor, dict, int};
use airos_tui_core_config::port::py;
use airos_tui_device_status::port::device::wlan_disabled;
use airos_tui_device_status::port::rows::Group;
use airos_tui_device_status::port::status::status_groups;
use airos_tui_device_status::port::value::{Fields, each, get, part};
use airos_tui_device_system::port::time::date_settings;
use airos_tui_device_tools::port::align::align_link;
use serde_json::Value;

use crate::channel::Snapshot;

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
    let link = if wlan_disabled(status)? {
        Link::Off
    } else {
        match of.flavor {
            Flavor::V8 => link_v8(status)?,
            Flavor::V6 => link_v6(status)?,
        }
    };
    Ok(Sight { groups, link })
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
