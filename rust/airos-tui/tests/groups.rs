//! The groups of Status (E03-REQ-122 to 122.9, 122.17 to 122.19, 137.1): `sections::status::groups` beside the
//! Python's `format_status`, whose rows are all in them, once; and each kind of link, drawn. Every value
//! that a test writes is made up (INV-4).

mod screens;

use std::sync::Arc;

use airos_tui::sections::status::groups::{groups, signal, unknown};
use airos_tui::ui::sheet::{Group, METER, Sheet, Value as Shown};
use airos_tui::ui::theme::Token;
use airos_tui::ui::widget::Draw as _;
use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::rows::{self, GroupName, RowName};
use airos_tui_flows::channel::Snapshot;
use airos_tui_flows::look::{Link, Sight, look};
use airos_tui_testing::{Rng, made_station, made_status, python, real_status, recorded, with};
use screens::{Drawn, content, drawn, every, speaking, spoken};
use serde_json::{Map, Value, json};

const UNIT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../units/device-status");

/// A status, and what else Status takes: its web, the full version, the configuration and the board.
struct Case {
    status: Value,
    web: &'static str,
    version: String,
    config: Value,
    board: Value,
}

impl Case {
    fn new(status: Value, web: &'static str) -> Self {
        Self {
            status,
            web,
            version: String::new(),
            config: json!({}),
            board: json!({}),
        }
    }

    fn fields(value: &Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap_or_default()
    }

    fn of(&self) -> Snapshot {
        Snapshot {
            status: Arc::default(),
            when: 0.0,
            config: Arc::new(
                Config::from_value(&self.config).unwrap_or(Config::new("", Flavor::V8)),
            ),
            board: Arc::new(Self::fields(&self.board)),
            flavor: if self.web == "v8" {
                Flavor::V8
            } else {
                Flavor::V6
            },
            full_version: self.version.clone(),
        }
    }

    fn look(&self) -> Result<Sight, String> {
        look(&Self::fields(&self.status), &self.of())
    }

    fn json(&self) -> Value {
        json!([self.status, self.web, self.version, self.config, self.board])
    }
}

/// The statuses of the simulator, of each web and mode, with its station and without, as its web gives
/// them.
fn simulated() -> Vec<Case> {
    let script = r#"
import airos_simulator
for version, mode, station in lines():
    device = airos_simulator.Device(version, "made-up", "made-up", 1, 60, mode=mode, station=station)
    say(device.status())
"#;
    let mut devices = Vec::new();
    for version in [8, 6] {
        for mode in ["bridge", "router"] {
            devices.extend([false, true].map(|station| json!([version, mode, station])));
        }
    }
    let answers = python(script, &devices).into_iter().zip(&devices);
    let case = |(status, device): (Value, &Value)| {
        Case::new(status, if device[0] == 8 { "v8" } else { "v6" })
    };
    answers.map(case).collect()
}

/// Those of the unit's recording that have a web, but the ones with a number that JSON does not write.
fn from_the_recording() -> Vec<Case> {
    let mut out = Vec::new();
    for case in recorded(UNIT) {
        let args = &case["args"];
        if case["fn"] != "format_status" || args[0].to_string().contains("\"$") {
            continue;
        }
        let web = match args[1].as_str() {
            Some("v8") => "v8",
            Some("v6") => "v6",
            _ => continue,
        };
        let or_empty = |value: &Value| {
            if value.is_object() {
                value.clone()
            } else {
                json!({})
            }
        };
        let ntp = if args[3] == true {
            "enabled"
        } else {
            "disabled"
        };
        out.push(Case {
            version: args[2].as_str().unwrap_or_default().to_owned(),
            config: with(&or_empty(&args[4]), json!({"ntpclient.status": ntp})),
            board: or_empty(&args[5]),
            ..Case::new(args[0].clone(), web)
        });
    }
    out
}

/// A station whose only row of the other end's wireless is one that the link takes.
fn with_a_group_for_the_link() -> Case {
    let station = json!({"uptime": 312, "signal": -62, "remote": {"hostname": "shed"}});
    let wireless = json!({"mode": "sta-ptp", "essid": "link-1", "sta": [station]});
    Case::new(json!({ "wireless": wireless }), "v8")
}

/// An airOS 6 with a link of which it says nothing.
fn with_no_row_of_its_link() -> Case {
    Case::new(json!({"wireless": {"essid": "link-1", "count": 1}}), "v6")
}

/// `value` without some of its fields, at any depth.
fn thinned(value: &Value, rng: &mut Rng, least: usize) -> Value {
    match value {
        Value::Object(fields) => {
            let mut kept = serde_json::Map::new();
            for (key, value) in fields {
                if rng.below(100) >= least {
                    kept.insert(key.clone(), thinned(value, rng, least));
                }
            }
            Value::Object(kept)
        }
        Value::Array(items) => {
            let items = items.iter();
            Value::Array(items.map(|item| thinned(item, rng, least)).collect())
        }
        _ => value.clone(),
    }
}

/// 200 with fields missing, on both webs, of no, one, two and three stations.
fn at_random() -> Vec<Case> {
    let mut rng = Rng(0x57a7_0511);
    let mut out = Vec::new();
    for n in 0..200 {
        let stations: Vec<Value> = (0..n % 4)
            .map(|i| {
                with(
                    &made_station(),
                    json!({"mac": format!("02:00:00:00:00:1{i}")}),
                )
            })
            .collect();
        let modes = ["ap-ptmp", "sta-ptp", "ap-ptp", "sta-ptmp"];
        let mut status = made_status(rng.pick(&modes), &stations);
        let radio = json!({"signal": -60 - rng.below(20) as i64, "rssi": rng.below(40),
                           "count": rng.below(3)});
        status["wireless"] = with(&status["wireless"], radio);
        status["interfaces"][1]["enabled"] = json!(n % 10 > 0);
        let least = [0, 5, 20, 50][rng.below(4)];
        let ntp = if rng.below(2) == 0 {
            "enabled"
        } else {
            "disabled"
        };
        let place = json!({"system.latitude": "10.0", "system.longitude": "20.0",
                           "ntpclient.status": ntp});
        out.push(Case {
            version: "WA.ar934x.v8.7.25.48568.260730.1010".to_owned(),
            config: if rng.below(2) == 0 {
                place
            } else {
                json!({ "ntpclient.status": ntp })
            },
            board: json!({"feature.gps": rng.below(2).to_string()}),
            ..Case::new(
                thinned(&status, &mut rng, least),
                if n % 8 < 5 { "v8" } else { "v6" },
            )
        });
    }
    out
}

/// A text with no spaces: the Python writes none between a value and a label that fills its column.
fn even(text: &str) -> String {
    text.split_whitespace().collect()
}

/// The lines of a row, as the Python writes them but for its spaces.
fn lines(row: &airos_tui::ui::sheet::Row) -> Vec<String> {
    let text = match &row.value {
        Shown::Text(value) | Shown::Meter(value, _) | Shown::Spark(_, value) => {
            format!("{} {value}", row.label)
        }
        Shown::Under(value) if value.is_empty() => row.label.clone(),
        Shown::Under(value) => format!("{}\n{value}", row.label),
        Shown::Says(text) | Shown::Warns(text) => text.clone(),
        Shown::Figures(_) => "the figures are Alignment's".to_owned(),
    };
    text.split('\n')
        .map(even)
        .filter(|line| !line.is_empty())
        .collect()
}

/// A Python's group: its heading, with none for the device's, and its lines.
type Theirs = (String, Vec<String>);

/// The groups of the text of `format_status`.
fn theirs(text: &str) -> Vec<Theirs> {
    let mut out = vec![(String::new(), Vec::new())];
    for line in text.split('\n') {
        let heading = line
            .strip_prefix("── ")
            .and_then(|line| line.strip_suffix(" ──"));
        if let Some(heading) = heading {
            out.push((heading.to_owned(), Vec::new()));
        } else if let Some((_, lines)) = out.last_mut() {
            lines.push(even(line));
        }
    }
    for (_, lines) in &mut out {
        lines.retain(|line| !line.is_empty());
    }
    out
}

/// What the first group has that the Python's Status has not, which is taken out: how many rows.
fn take_the_new(first: &mut Group, link: &Link) -> usize {
    let before = first.rows.len();
    match link {
        Link::One { .. } => {
            let new = ["Local signal", "Remote signal", "Latency"].map(|label| tr(label, &[]));
            first.rows.retain(|row| !new.contains(&row.label));
        }
        Link::Several(_) | Link::Down => first.rows.clear(),
        Link::Own { .. } | Link::Off => {}
    }
    before - first.rows.len()
}

/// E03-REQ-122, 122.2, 122.8, 122.17, 141.1: each row of the Python's Status is there, once, and nothing
/// else but what the link adds; its groups in their order, under the Python's headings, the rows of each
/// one in the Python's.
#[test]
fn every_row_of_the_pythons_status_is_there_once() {
    let mut cases = simulated();
    cases.push(Case::new(real_status(), "v8"));
    cases.extend(from_the_recording());
    assert!(cases.len() > 500, "{}", cases.len());
    cases.extend(at_random());
    cases.extend([with_a_group_for_the_link(), with_no_row_of_its_link()]);
    let script = r#"
from airos_tui.core.i18n import set_language
from airos_tui.device.tools import align_link
from airos_tui.device.status import format_status, wlan_disabled
from airos_tui.device.system import date_settings
language, *cases = lines()
set_language(language)
for status, web, version, cfg, board in cases:
    status, cfg = given(status), config(cfg)
    ntp = date_settings(cfg)["ntp"] if web == "v8" else None
    say([attempt(lambda: format_status(status, web, version, ntp, cfg=cfg, board=board)),
         attempt(lambda: back(align_link(status, web, None))),
         attempt(lambda: wlan_disabled(status))])
"#;
    let script = format!("{script}say(None)\n");
    let mut links = std::collections::BTreeMap::<&str, usize>::new();
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let mut inputs = vec![json!(language)];
        inputs.extend(cases.iter().map(Case::json));
        let answers = python(&script, &inputs);
        for (case, answer) in cases.iter().zip(&answers) {
            let sight = match case.look() {
                Ok(sight) => sight,
                Err(error) => {
                    let failed = answer[0][0] == "error" || answer[1][0] == "error";
                    assert!(failed, "{error}: {}", case.json());
                    *links.entry("refused").or_default() += 1;
                    continue;
                }
            };
            let text = answer[0][1].as_str().unwrap_or_default();
            assert_eq!(answer[0][0], "ok", "{text}: {}", case.json());
            *links.entry(kind(&sight.link)).or_default() += 1;
            same(&sight, text, &answer[1][1], case);
        }
    }
    for kind in ["off", "down", "one", "several", "own", "refused"] {
        assert!(
            links.get(kind).is_some_and(|count| *count > 10),
            "{links:?}"
        );
    }
}

/// Whether an airOS 6 says something of its link.
fn of_the_link(sight: &Sight) -> bool {
    let names = [
        RowName::Signal,
        RowName::Ccq,
        RowName::Rates,
        RowName::AirmaxQuality,
        RowName::Capacity,
        RowName::Distance,
    ];
    let wireless = |group: &&rows::Group| group.name == GroupName::Wireless;
    let mut rows = sight.groups.iter().filter(wireless).flat_map(|g| &g.rows);
    rows.any(|row| row.name.is_some_and(|name| names.contains(&name)))
}

fn kind(link: &Link) -> &'static str {
    match link {
        Link::Off => "off",
        Link::Down => "down",
        Link::One { .. } => "one",
        Link::Several(_) => "several",
        Link::Own { .. } => "own",
    }
}

/// Compares the groups of a status with the Python's text and with its `align_link`.
fn same(sight: &Sight, text: &str, align: &Value, case: &Case) {
    let case = case.json();
    let mut ours = groups(sight);
    let theirs = theirs(text);
    // Their order.
    let titles: Vec<&str> = ours.iter().map(|group| group.title.as_str()).collect();
    let (device, connected) = (tr("Device", &[]), tr("── Connected devices ──", &[]));
    let connected = connected.trim_matches(['─', ' ']).to_owned();
    // (none for a group whose rows all went to the link, nor for a link with no row to take)
    let taken: Vec<String> = match &sight.link {
        Link::Own { .. } if !of_the_link(sight) => Vec::new(),
        Link::One { .. } | Link::Own { .. } => ours[0].rows.iter().flat_map(lines).collect(),
        _ => Vec::new(),
    };
    let [wireless, far] =
        ["── Wireless ──", "── Wireless (the other end) ──"].map(|text| tr(text, &[]));
    let [wireless, far] = [&wireless, &far].map(|text| text.trim_matches(['─', ' ']));
    let since = even(&tr("Connection Time", &[]));
    let is_taken = |heading: &str, row: &String| {
        let of_it = heading == wireless || (heading == far && row.starts_with(&since));
        of_it && taken.contains(row)
    };
    let stays = |of: &Theirs| of.1.is_empty() || of.1.iter().any(|row| !is_taken(&of.0, row));
    let (stations, others): (Vec<&str>, Vec<&str>) = (theirs[1..].iter())
        .filter(|of| stays(of))
        .map(|(heading, _)| heading.as_str())
        .partition(|heading| *heading == connected);
    let (wireless, others): (Vec<&str>, Vec<&str>) =
        others.into_iter().partition(|heading| *heading == wireless);
    let mut expected = Vec::new();
    let named = match &sight.link {
        Link::Off => None,
        Link::Own { .. } if !of_the_link(sight) => None,
        Link::One { name, .. } if !name.is_empty() => {
            use airos_tui_core_i18n::port::catalog::Arg;
            Some(tr("Link with {name}", &[("name", Arg::Str(name))]))
        }
        _ => Some(tr("Link", &[])),
    };
    expected.extend(named.as_deref());
    expected.extend(stations);
    expected.extend(wireless);
    expected.push(&device);
    expected.extend(others);
    assert_eq!(titles, expected, "{case}");

    // The link, as `align_link` gives it.
    if let Link::One {
        name,
        local,
        remote,
        ..
    } = &sight.link
    {
        assert_eq!(align["name"].as_str().unwrap_or(name), name);
        for (ours, theirs) in [(local, &align["local"]), (remote, &align["remote"])] {
            let signal = theirs["signal"].as_i64();
            assert_eq!(ours.signal, signal, "{case}");
            let percent = theirs["percent"].as_u64().filter(|_| signal.is_some());
            assert_eq!(ours.percent, percent.unwrap_or(0), "{case}");
        }
        let labels: Vec<&str> = ours[0].rows.iter().map(|row| row.label.as_str()).collect();
        assert_eq!(
            labels[..2],
            [tr("Local signal", &[]), tr("Remote signal", &[])]
        );
        assert!(matches!(ours[0].rows[0].value, Shown::Meter(_, full) if full == local.percent));
        assert!(matches!(ours[0].rows[1].value, Shown::Meter(_, full) if full == remote.percent));
    }

    // Its rows, each once.
    if !matches!(sight.link, Link::Off) {
        let new = take_the_new(&mut ours[0], &sight.link);
        let expected = match &sight.link {
            Link::One { latency, .. } => 2 + usize::from(latency.is_some()),
            Link::Own { .. } => 0,
            _ => 1,
        };
        assert_eq!(new, expected, "{case}");
    }
    let of = |group: &Group| -> Vec<String> { group.rows.iter().flat_map(lines).collect() };
    let mut all: Vec<String> = ours.iter().flat_map(of).collect();
    let mut wanted: Vec<String> = theirs.iter().flat_map(|(_, lines)| lines.clone()).collect();
    all.sort();
    wanted.sort();
    assert_eq!(all, wanted, "{case}");
    // (and in their order in each group that the Python has too)
    for group in &ours {
        let heading = if group.title == device {
            ""
        } else {
            group.title.as_str()
        };
        let Some((_, lines)) = theirs.iter().find(|(theirs, _)| theirs == heading) else {
            continue;
        };
        let mut left = lines.iter();
        for line in of(group) {
            assert!(left.any(|theirs| *theirs == line), "{line} in {lines:?}");
        }
    }
}

/// The rows of a group, each as its label and its value.
fn rows(group: &Group) -> Vec<(String, String)> {
    let row = |row: &airos_tui::ui::sheet::Row| match &row.value {
        Shown::Text(value)
        | Shown::Meter(value, _)
        | Shown::Spark(_, value)
        | Shown::Under(value) => (row.label.clone(), value.clone()),
        Shown::Says(text) | Shown::Warns(text) => (String::new(), text.clone()),
        Shown::Figures(_) => (String::new(), "the figures are Alignment's".to_owned()),
    };
    group.rows.iter().map(row).collect()
}

fn labels(group: &Group) -> Vec<String> {
    rows(group).into_iter().map(|(label, _)| label).collect()
}

fn first(status: Value, web: &'static str) -> Vec<Group> {
    let sight = Case::new(status, web).look();
    sight.map(|sight| groups(&sight)).unwrap_or_default()
}

/// An infinity as the units have it, which Python reads in `1e999`: the only number that `_int` refuses.
fn infinite() -> Value {
    json!({"$num": "Infinity"})
}

/// A station with those signals, and no remote one with none.
fn station(rssi: u64, latency: Option<i64>, remote: bool) -> Value {
    let mut station = with(
        &made_station(),
        json!({"rssi": rssi, "tx_latency": latency}),
    );
    let far = if remote {
        json!({"signal": -61, "rssi": rssi})
    } else {
        json!({"signal": null, "rssi": rssi})
    };
    station["remote"] = with(&station["remote"], far);
    station
}

fn shown(case: &screens::Case, groups: Vec<Group>) -> Drawn {
    let sheet = Sheet::new(groups);
    drawn(case.size, case.look, |_, buf, look| {
        sheet.draw(content(case.size), buf, look)
    })
}

/// E03-REQ-122.1 to 122.3, 122.9, 122.18, 122.19: airOS 8 with one station, as an access point and as a
/// station.
#[test]
fn one_link() {
    every(|case| {
        let area = content(case.size);
        for mode in ["ap-ptmp", "sta-ptp"] {
            for (rssi, percent) in [(0, 0_u16), (18, 50), (36, 100), (40, 100)] {
                let mut near = station(rssi, Some(0), true);
                near["distance"] = json!(1350);
                near["remote"]["gps"] = json!({"fix": 0});
                let mut status = made_status(mode, &[near]);
                status["wireless"]["distance"] = json!(1350);
                let ours = first(status, "v8");
                let title = spoken(case, "Link with shed", "Enlace con shed");
                assert_eq!(ours[0].title, title);
                let said = rows(&ours[0]);
                let value = |label: &str| {
                    let label = tr(label, &[]);
                    let row = said.iter().find(|(of, _)| *of == label);
                    row.map(|(_, value)| value.as_str())
                };
                assert_eq!(value("Local signal"), Some("-62 dBm"));
                assert_eq!(value("Remote signal"), Some("-61 dBm"));
                assert_eq!(value("Latency"), Some("0 ms"));
                let expected = [
                    "Local signal",
                    "Remote signal",
                    "CINR",
                    "Noise floor",
                    "Capacity ↓/↑",
                    "Distance",
                    "Latency",
                    "Connection Time",
                ];
                assert_eq!(labels(&ours[0]), expected.map(|label| tr(label, &[])));

                // Drawn: both meters, in ink, of 40 columns or what is left.
                let screen = shown(case, ours);
                for (label, signal) in [("Local signal", "-62 dBm"), ("Remote signal", "-61 dBm")] {
                    let at = screen.find(&tr(label, &[])).unwrap();
                    let row = screen.span(area.x, at.1, area.width - 2);
                    assert!(row.contains(signal), "{row}");
                    let full = row.matches('█').count();
                    let all = full + row.matches('░').count();
                    assert!(all == usize::from(METER) || area.width < 73, "{row}");
                    let part = usize::from(percent) * all / 100;
                    assert!(full.abs_diff(part) <= 1 && (percent != 100 || full == all));
                    if let Some(x) = row.chars().position(|c| c == '█') {
                        let at = (area.x + u16::try_from(x).unwrap(), at.1);
                        assert!(screen.is(at, Token::Ink, Token::Surface));
                    }
                }
            }
        }

        // With no signal of the other end, and no latency.
        let ours = first(made_status("ap-ptp", &[station(18, None, false)]), "v8");
        let said = rows(&ours[0]);
        assert_eq!(said[1], (tr("Remote signal", &[]), "-".to_owned()));
        assert_eq!(ours[0].rows[1].value, Shown::Meter("-".to_owned(), 0));
        assert!(!labels(&ours[0]).contains(&tr("Latency", &[])));

        // With one that is no number, or that is infinite: the same, and the rest of the link as it was.
        let mut odd = station(18, Some(2), true);
        let mut status = made_status("ap-ptp", &[odd.clone()]);
        let mut expected = labels(&first(status, "v8")[0]);
        expected.retain(|label| *label != tr("Latency", &[]));
        for latency in [json!("fast"), json!([2]), infinite()] {
            odd["tx_latency"] = latency;
            status = made_status("ap-ptp", &[odd.clone()]);
            assert_eq!(labels(&first(status, "v8")[0]), expected);
        }

        // Too far, and both distances that do not match: in the warning's color, and nothing else is.
        let ours = first(made_status("ap-ptmp", &[station(18, Some(2), true)]), "v8");
        let warns = |row: &&airos_tui::ui::sheet::Row| matches!(row.value, Shown::Warns(_));
        assert_eq!(
            ours[0].rows.iter().filter(warns).count(),
            2,
            "{:?}",
            ours[0]
        );
        assert!(
            !ours[1..]
                .iter()
                .flat_map(|group| &group.rows)
                .any(|row| warns(&row))
        );
        let warnings = rows(&ours[0])
            .into_iter()
            .filter(|(label, _)| label.is_empty());
        let warnings: Vec<String> = warnings.map(|(_, text)| text).collect();
        assert!(warnings.iter().all(|text| text.starts_with('⚠')));
        let screen = shown(case, ours);
        let colored = |token| {
            let color = screen.look.color(token);
            let in_it = |cell: &&ratatui::buffer::Cell| cell.fg == color && cell.symbol() != " ";
            screen.buffer.content().iter().filter(in_it).count()
        };
        let wanted: usize = warnings
            .iter()
            .map(|text| text.chars().filter(|c| !c.is_whitespace()).count())
            .sum();
        let other = [
            Token::Ink,
            Token::Muted,
            Token::Line,
            Token::Accent,
            Token::Surface,
        ];
        let sames = other.map(|token| screen.look.color(token));
        if !sames.contains(&screen.look.color(Token::Warn)) {
            assert_eq!(colored(Token::Warn), wanted);
        }
        if !sames.contains(&screen.look.color(Token::Ok)) {
            assert_eq!(colored(Token::Ok), 0);
        }
    });
}

/// E03-REQ-122.4 to 122.7, 122.17, 137.1: no station, several, and an airOS 8 that is off.
#[test]
fn other_links_of_airos_8() {
    every(|case| {
        let wireless = spoken(case, "Wireless", "Inalámbrico");
        let link = spoken(case, "Link", "Enlace");
        let connected = tr("── Connected devices ──", &[]);
        let connected = connected.trim_matches(['─', ' ']).to_owned();
        let down = tr(
            concat!(
                "No link: the device is not connected (to an access point, or no station is ",
                "connected to it). The signal shows up as soon as there is one."
            ),
            &[],
        );
        for (count, listed) in [(0, 0), (2, 2), (41, 40)] {
            let station = |i| {
                with(
                    &made_station(),
                    json!({"mac": format!("02:00:00:00:01:{i:02x}")}),
                )
            };
            let stations: Vec<Value> = (0..count).map(station).collect();
            let case_of = Case::new(made_status("ap-ptmp", &stations), "v8");
            let sight = case_of.look().unwrap();
            let ours = groups(&sight);
            assert_eq!(ours[0].title, link);
            let screen = shown(case, ours.clone());
            if count == 0 {
                assert_eq!(rows(&ours[0]), [(String::new(), down.clone())]);
                assert_eq!(ours[1].title, wireless);
                assert_eq!(signal(&sight.link), None);
            } else {
                let several = spoken(
                    case,
                    &format!("{count} stations connected: their list is in Stations."),
                    &format!("{count} estaciones conectadas: su lista está en Estaciones."),
                );
                assert_eq!(rows(&ours[0]), [(String::new(), several)]);
                assert_eq!((&ours[1].title, &ours[2].title), (&connected, &wireless));
                assert_eq!(ours[1].rows.len(), listed);
                let stations = spoken(
                    case,
                    &format!("{count} stations"),
                    &format!("{count} estaciones"),
                );
                assert_eq!(signal(&sight.link), Some(stations));
                assert!(screen.has("02:00:00:00:01:00"));
            }
            // (what the link does not take stays with the wireless ones)
            let group = ours.iter().find(|group| group.title == wireless).unwrap();
            assert!(labels(group).contains(&tr("Noise floor", &[])));
        }
        for stations in [0, 1, 2] {
            let stations = vec![made_station(); stations];
            let mut status = made_status("ap-ptmp", &stations);
            status["interfaces"][1]["enabled"] = json!(false);
            let sight = Case::new(status, "v8").look().unwrap();
            assert_eq!(sight.link, Link::Off);
            assert_eq!(signal(&sight.link), None);
            let titles: Vec<String> = (groups(&sight).into_iter())
                .map(|group| group.title)
                .collect();
            let first = if stations.len() == 2 {
                &connected
            } else {
                &wireless
            };
            assert_eq!(titles[0], *first);
            assert!(!titles.contains(&link));
        }
    });
}

/// E03-REQ-122.5 to 122.7, 122.17, 137.1: airOS 6, with each `count`, with a signal and without.
#[test]
fn links_of_airos_6() {
    every(|case| {
        let link = spoken(case, "Link", "Enlace");
        let connected = tr("── Connected devices ──", &[]);
        let connected = connected.trim_matches(['─', ' ']).to_owned();
        for (count, power, there) in [
            (json!(0), json!(-60), false),
            (json!(1), json!(-60), true),
            (json!(2), json!(-60), true),
            (json!(1), json!(0), true),
            (Value::Null, json!(-60), true),
            (infinite(), json!(-60), true),
            (Value::Null, json!(0), false),
            (Value::Null, Value::Null, false),
        ] {
            for stations in [vec![], vec![made_station()]] {
                let mut status = made_status("ap", &stations);
                let radio = json!({"count": count, "signal": power, "rssi": 18});
                status["wireless"] = with(&status["wireless"], radio);
                let sight = Case::new(status, "v6").look().unwrap();
                let ours = groups(&sight);
                assert_eq!(ours[0].title, link, "{count} {power}");
                assert_eq!(ours[1].title == connected, !stations.is_empty());
                let says = matches!(ours[0].rows[0].value, Shown::Says(_));
                assert_eq!(says, !there, "{count} {power}");
                let expected = match (there, count.as_i64()) {
                    (false, _) => None,
                    (true, Some(2)) => Some(spoken(case, "2 stations", "2 estaciones")),
                    _ if power == 0 => None,
                    _ => Some("-60 dBm".to_owned()),
                };
                assert_eq!(signal(&sight.link), expected, "{count} {power}");
                let meters = (ours.iter().flat_map(|group| &group.rows))
                    .filter(|row| matches!(row.value, Shown::Meter(..)));
                assert_eq!(meters.count(), usize::from(there && power != 0));
                if there {
                    let labels = labels(&ours[0]);
                    let signal = tr("Signal", &[]);
                    assert_eq!(labels.contains(&signal), power != 0, "{labels:?}");
                    for label in ["CCQ", "TX / RX rate", "Distance"] {
                        assert!(labels.contains(&tr(label, &[])), "{labels:?}");
                    }
                    shown(case, ours);
                }
            }
        }
        let mut status = made_status("ap", &[made_station()]);
        status["interfaces"][1]["enabled"] = json!(false);
        let sight = Case::new(status, "v6").look().unwrap();
        assert_eq!((sight.link.clone(), signal(&sight.link)), (Link::Off, None));
        assert_eq!(groups(&sight)[0].title, connected);
    });
}

/// E03-REQ-122.2, 122.17: no heading with nothing under it for what the link took, or for a link of which
/// airOS 6 says nothing; and the ones that the Python's Status has so stay.
#[test]
fn no_group_is_left_with_no_row() {
    let _turn = speaking("en");
    let titles = |case: &Case| -> Vec<(String, usize)> {
        let groups = groups(&case.look().unwrap()).into_iter();
        groups.map(|of| (of.title, of.rows.len())).collect()
    };
    let shown = titles(&with_a_group_for_the_link());
    assert_eq!(shown[0].0, "Link with shed", "{shown:?}");
    assert!(!shown.iter().any(|(title, _)| title.contains("Wireless (")));
    assert!(shown.contains(&("The other end: shed".to_owned(), 0)));
    let shown = titles(&with_no_row_of_its_link());
    assert_eq!(shown[0].0, "Wireless", "{shown:?}");
    // (all of its rows are the link's)
    let mut only = with_no_row_of_its_link();
    only.status = json!({"wireless": {"signal": -60, "count": 1}});
    let shown = titles(&only);
    assert_eq!(shown[0].0, "Link", "{shown:?}");
}

/// E03-REQ-116.2: what there is before the first status, with no value.
#[test]
fn before_the_first_status() {
    every(|case| {
        let ours = unknown();
        let said: Vec<(String, Vec<String>)> = ours
            .iter()
            .map(|group| (group.title.clone(), labels(group)))
            .collect();
        let all: Vec<String> = said
            .iter()
            .flat_map(|(title, labels)| [title].into_iter().chain(labels).cloned())
            .collect();
        let expected = spoken(
            case,
            "Link|Distance|Wireless|Mode|SSID|Frequency|Device|Name|Model|Firmware|Running for",
            "Enlace|Distancia|Inalámbrico|Modo|SSID|Frecuencia|Equipo|Nombre|Modelo|Firmware|\
             Encendido hace",
        );
        assert_eq!(all.join("|"), expected);
        let values = ours.iter().flat_map(rows).map(|(_, value)| value);
        assert!(values.into_iter().all(|value| value == "…"));
        let screen = shown(case, ours);
        assert!(screen.rows().iter().filter(|row| row.contains('…')).count() >= 4);
    });
}
