//! What the searches of a run found, where they looked and where the next ones start (EXPERIENCE.md,
//! Connect, Searching, A found device; E03-REQ-101.8 to 101.17, 104.2, 104.10 to 104.17, 105.1, 106 to
//! 107.2, 137.3 to 137.6, 140.1). It stays, with its age, while the list comes and goes: only the end of
//! another search changes it.

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_discovery::port::device::{Device, merge_active, web_says};
use airos_tui_device_discovery::port::packets::usable;
use airos_tui_device_discovery::port::plans::BROADCAST;
use airos_tui_device_discovery::port::texts::{
    discovery_json, discovery_line, format_discovered, setup_legend, setup_warning,
};
use serde_json::Value;

use super::searching::Network;
use super::status::age;
use crate::searches::{NO_IPV4, NOBODY_HINT, airos_only, named, place_of};
use crate::ui::list::{Body, Row};
use crate::ui::notice::Confirmation;
use crate::ui::still::Still;
use crate::ui::text::{Narrow, Parts};

/// What the last searches left.
struct Group {
    /// Every device that answered, as the active search joins its own to them.
    all: Vec<Device>,
    /// The airOS antennas among them: the rows.
    shown: Vec<Device>,
    /// Where the last search that was not active looked, if it was not refused.
    place: Option<String>,
    /// Where the active search looked, if one ended after it.
    scanned: Option<String>,
    /// Whether this computer had no IPv4 address to search there with.
    alone: bool,
    /// When the last one ended.
    when: f64,
}

/// The searches of a run.
pub struct Searches {
    network: Arc<dyn Network>,
    /// Where the first one looks: `--target`, else this computer's networks.
    first: String,
    /// Where the last one that was not active looked, or would have: none before the first one ended.
    last: Option<String>,
    /// The ports that the active search starts with: the last ones that it asked, or `--ports`.
    ports: Vec<u16>,
    group: Option<Group>,
}

impl Searches {
    /// With what the command line says.
    pub fn new(target: Option<&str>, ports: Vec<u16>, network: Arc<dyn Network>) -> Self {
        let target = target.filter(|target| !target.is_empty());
        Self {
            network,
            first: place_of(target.unwrap_or(BROADCAST)),
            last: None,
            ports,
            group: None,
        }
    }

    pub fn network(&self) -> Arc<dyn Network> {
        Arc::clone(&self.network)
    }

    /// Where the first search looks, and an address left empty (E03-REQ-101.2, 101.3).
    pub fn first(&self) -> &str {
        &self.first
    }

    /// Whether there was a search: the other ones are offered after it (E03-REQ-104).
    pub fn is_after(&self) -> bool {
        self.last.is_some()
    }

    /// Where "Search again" looks (E03-REQ-104.2).
    pub fn last(&self) -> &str {
        self.last.as_deref().unwrap_or(&self.first)
    }

    /// Where the active search starts (E03-REQ-104.10).
    pub fn active(&self) -> &str {
        let scanned = self.group.as_ref().and_then(|group| group.scanned.as_ref());
        scanned.map_or(self.last(), |scanned| scanned)
    }

    pub fn ports(&self) -> &[u16] {
        &self.ports
    }

    /// The first search's place is refused: the others are offered, with that place (E03-REQ-104.17).
    /// Whether it was the first one.
    pub fn refuses(&mut self, place: &str) -> bool {
        let is_first = self.last.is_none();
        if is_first {
            self.last = Some(place.to_owned());
        }
        is_first
    }

    /// A search that is not active is over, at `now`: what it found takes the place of what there was
    /// (E03-REQ-101.8). `alone`: this computer has no address for it.
    pub fn finds(
        &mut self,
        place: &str,
        all: Vec<Device>,
        alone: bool,
        now: f64,
    ) -> Result<(), String> {
        self.group = Some(Group {
            shown: airos_only(all.clone())?,
            all,
            place: Some(place.to_owned()),
            scanned: None,
            alone,
            when: now,
        });
        self.last = Some(place.to_owned());
        Ok(())
    }

    /// An active search is over: what it found goes with what there was (E03-REQ-104.14).
    pub fn adds(
        &mut self,
        (place, ports): (&str, &[u16]),
        webs: &[Device],
        alone: bool,
        now: f64,
    ) -> Result<(), String> {
        let before = self.group.as_ref();
        let all = merge_active(before.map_or(&[], |group| &group.all), webs)?;
        self.group = Some(Group {
            shown: airos_only(all.clone())?,
            all,
            place: before.and_then(|group| group.place.clone()),
            scanned: Some(place.to_owned()),
            alone,
            when: now,
        });
        self.ports = ports.to_vec();
        Ok(())
    }

    /// The antennas found: the rows of the group, in their order.
    pub fn devices(&self) -> &[Device] {
        self.group.as_ref().map_or(&[], |group| &group.shown)
    }

    /// The heading of the group, if there is one (E03-REQ-101.10 to 101.14).
    pub fn title(&self, now: f64) -> Option<Parts> {
        self.group.as_ref().map(|group| group.title(now))
    }

    /// What the group has under it: its rows, each with its help line, or why it has none.
    pub fn body(&self) -> Result<Option<Body>, String> {
        self.group.as_ref().map(Group::body).transpose()
    }

    /// What `?` says of the group (E03-REQ-137.6).
    pub fn help(&self) -> Result<Option<String>, String> {
        let help = |group: &Group| match group.shown.as_slice() {
            [] => Ok(group.nobody().join("\n\n")),
            _ => group.sentence(),
        };
        self.group.as_ref().map(help).transpose()
    }
}

impl Group {
    fn title(&self, now: f64) -> Parts {
        let mut places: Vec<&String> = self.place.iter().chain(&self.scanned).collect();
        places.dedup();
        let count = match self.shown.len() {
            0 => tr("none", &[]),
            count => count.to_string(),
        };
        let age = age(now - self.when);
        let values = [("count", Arg::Str(&count)), ("age", Arg::Str(&age))];
        if places == [BROADCAST] {
            return tr("Found on your network: {count} · {age}", &values).into();
        }
        let places: Vec<String> = places.into_iter().map(|place| named(place)).collect();
        // (its own mark, which no text has, tells where the place goes in each language)
        let [count, age] = values;
        let values = [("where", Arg::Str("\0")), count, age];
        let title = tr("Found on {where}: {count} · {age}", &values);
        let (before, after) = title.split_once('\0').unwrap_or((&title, ""));
        Parts::new([
            (before.to_owned(), Narrow::Stays),
            (places.join(", "), Narrow::IsCut),
            (after.to_owned(), Narrow::Stays),
        ])
    }

    /// Where they looked, as the Python's list says it.
    fn place(&self) -> String {
        match (&self.place, &self.scanned) {
            (Some(place), Some(scanned)) => {
                let (place, scanned) = (named(place), named(scanned));
                let values = [("where", Arg::Str(&place)), ("scanned", Arg::Str(&scanned))];
                tr("{where} and, with the active search, {scanned}", &values)
            }
            (Some(place), None) | (None, Some(place)) => named(place),
            (None, None) => String::new(),
        }
    }

    /// What the Python says over its list, with what its marks mean (E03-REQ-101.16).
    fn sentence(&self) -> Result<String, String> {
        let place = self.place();
        let values = [
            ("count", Arg::Num(self.shown.len().to_string())),
            ("where", Arg::Str(&place)),
        ];
        let sentence = tr(
            concat!(
                "{count} device(s) on {where}. Choose one to see its data; no user or ",
                "password needed."
            ),
            &values,
        );
        Ok(sentence + &setup_legend(&self.shown)?)
    }

    /// That nobody answered, and why it may be (E03-REQ-137.3, 137.4, 105.1).
    fn nobody(&self) -> Vec<String> {
        let place = self.place();
        let nobody = tr(
            "No airOS antenna answered on {where}.",
            &[("where", Arg::Str(&place))],
        );
        if self.alone {
            return vec![nobody, tr(NO_IPV4, &[])];
        }
        let mut out = vec![nobody, tr(NOBODY_HINT, &[])];
        if self.scanned.is_none() {
            out.push(tr(
                concat!(
                    "The active search also finds antennas with discovery off: it asks each ",
                    "address for its web, without a user or password."
                ),
                &[],
            ));
        }
        out
    }

    fn body(&self) -> Result<Body, String> {
        if self.shown.is_empty() {
            let texts = self.nobody();
            return Ok(Body::Still(Still::Text {
                whole: texts.join("\n\n"),
                // (`NO_IPV4` stays)
                short: texts.into_iter().next().filter(|_| !self.alone),
            }));
        }
        let marked = (self.shown.iter()).map(|d| setup_warning(d).map(|text| !text.is_empty()));
        let marked = marked.collect::<Result<Vec<bool>, _>>()?.contains(&true);
        let help = self.sentence()?;
        let row = |d| Ok(Row::of_parts(row_parts(d, marked)?).help(help.clone()));
        let rows: Result<Vec<Row>, String> = self.shown.iter().map(row).collect();
        rows.map(Body::Rows)
    }
}

/// Whether an airOS antenna is among those devices.
pub fn has_antennas(devices: &[Device]) -> bool {
    airos_only(devices.to_vec()).is_ok_and(|antennas| !antennas.is_empty())
}

/// A device's text, or an empty one.
fn text<'a>(d: &'a Device, key: &str) -> &'a str {
    d.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// `discovery_line`, in parts: its airOS goes first, then its mode, and then its name is cut
/// (E03-REQ-140.1). They are found from its end, as its name may have the `·` that goes between them.
pub fn row_parts(d: &Device, marked: bool) -> Result<Parts, String> {
    let line = discovery_line(d, marked)?;
    let of_web = d.get("web").and_then(|web| web.get("airos"));
    let airos = [
        text(d, "version"),
        of_web.and_then(Value::as_str).unwrap_or_default(),
        "?",
    ];
    let airos = airos.into_iter().find(|airos| !airos.is_empty());
    let mode = discovery_json(d)?
        .get("mode")
        .and_then(Value::as_str)
        .map(str::to_uppercase);
    let model = Some(text(d, "model")).filter(|model| !model.is_empty());
    let mut left = line.as_str();
    let mut cut = |part: Option<String>| {
        let part = part.map(|part| format!(" · {part}"));
        let before = part
            .as_ref()
            .and_then(|part| left.strip_suffix(part.as_str()));
        before.map_or_else(String::new, |before| {
            left = before;
            part.unwrap_or_default()
        })
    };
    let airos = cut(airos.map(|airos| format!("airOS {airos}")));
    let mode = cut(mode);
    let model = cut(Some(model.unwrap_or("?").to_owned()));
    // (its IP, with the mark of what it lacks, and a space after each)
    let head = text(d, "ip").chars().count().max(15) + if marked { 3 } else { 1 };
    let head = left
        .char_indices()
        .nth(head)
        .map_or(left.len(), |(at, _)| at);
    let (head, name) = left.split_at(head);
    Ok(Parts::new([
        (head.to_owned(), Narrow::Stays),
        (name.to_owned(), Narrow::IsCut),
        (model, Narrow::Stays),
        (mode, Narrow::Goes),
        (airos, Narrow::Goes),
    ]))
}

/// What the device still waits for, which this version cannot do: the note of it, or none
/// (E03-REQ-107, 107.1).
fn setup_note(d: &Device) -> Result<Option<String>, String> {
    if web_says(d, "first_setup")? {
        return Ok(Some(tr(
            concat!(
                "It waits for its first setup (country, language and its terms, and the ",
                "administrator). This version cannot do it yet: use its web, or airos-tui 2.x."
            ),
            &[],
        )));
    }
    Ok(web_says(d, "factory_password")?.then(|| {
        tr(
            concat!(
                "It still has the factory user and password. This version cannot set new ones yet: ",
                "use its web, or airos-tui 2.x."
            ),
            &[],
        )
    }))
}

/// The data of a found device, as a page, and whether its first button connects to it
/// (E03-REQ-106 to 107.2).
pub fn page(d: &Device) -> Result<(Confirmation, bool), String> {
    let mut data = format_discovered(d)?;
    let setup = setup_note(d)?;
    let connects = setup.is_none();
    if let Some(setup) = setup {
        // (its rows, and then its notes: what it waits for, and how to get to it)
        let (rows, notes) = data.rsplit_once("\n\n").unwrap_or((&data, ""));
        let ip = text(d, "ip");
        let unusable = ip.is_empty() || !usable(ip);
        let other = notes.split_once('\n').filter(|_| unusable);
        let other = other.map_or_else(String::new, |(_, other)| format!("\n{other}"));
        data = format!("{rows}\n\n{setup}{other}");
    }
    let name = [text(d, "hostname"), text(d, "ip")];
    let name = name.into_iter().find(|name| !name.is_empty());
    let back = tr("Back", &[]);
    let buttons = if connects {
        vec![tr("Connect", &[]), back]
    } else {
        vec![back]
    };
    let page = Confirmation::new(name.unwrap_or_default(), data, buttons, 0).page();
    Ok((page, connects))
}

/// `_connect_to`: what to connect to, its IP, or the URL of its web when it is not on its usual port
/// (E03-REQ-106.4).
pub fn address(d: &Device) -> String {
    let web = d.get("web");
    let of_web = |key: &str| web.and_then(|web| web.get(key));
    let usual = match of_web("scheme").and_then(Value::as_str) {
        Some("https") => 443,
        _ => 80,
    };
    let is_other = of_web("port")
        .and_then(Value::as_i64)
        .filter(|port| *port != usual);
    let url = is_other.and_then(|_| of_web("url")).and_then(Value::as_str);
    url.unwrap_or_else(|| text(d, "ip")).to_owned()
}
