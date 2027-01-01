//! The live sections and the tools beside the Python's (E03-REQ-57, 61, 64, 67; INV-1, INV-9): its
//! screens, with their own `UI.watch`, and the flows here get the same written answers, which take the
//! same time on each one's clock, in both languages. Each leaves one log, in order, of its requests,
//! with the time when each one started, and of what it shows.
//!
//! The Python's keyboard is the test's, and so is its clock: each wait is a nanosecond longer there, as
//! a sum of decimals may never reach the second. Every user and password here is made up.
//!
//! Each test runs alone, in a namespace and a process of its own, whose language it changes.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;
mod stage;

use std::sync::{Arc, Mutex};

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{Arg, install, set_language, tr};
use airos_tui_device_airview::port::session::AirviewSession;
use airos_tui_device_status::port::value::Fields;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::{AirView, Data, Figures, Reading};
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::{Ping, SpeedTest, Traceroute};
use airos_tui_io::clock::Stop;
use airos_tui_io::error::Error;
use airos_tui_testing::{Rng, Scratch, catalog, made_station, made_status};
use common::{R, Web, outside, page, python};
use face::{Log, NONE, locked, ok, page_of};
use serde_json::{Value, json};
use stage::{
    Antenna, NOW, Reaction, Shows, Stage, TICKET, airing, alignment_text, field, figures,
    figures_text, graphs_text, hops_text, json_page, numbered, pings_text, rounded, scan, serve,
    spectrum, views,
};

/// Runs the screen of each line of its input, and says its log.
const WATCH: &str = r#"
import collections, os, threading, time, types
os.environ["TZ"] = "UTC"
time.tzset()
from airos_tui.core.errors import SwitchDevice
from airos_tui.core.i18n import set_language, tr
from airos_tui.device import airview as model, client
from airos_tui.screens import airview, nettools, stations, tools, ui
from airos_tui.screens.app import App

class Clock:
    """The time of a case. What a program sleeps is what it asked for."""
    def __init__(self):
        self.at = 0.0
    def monotonic(self):
        return self.at
    def time(self):
        return NOW
    def sleep(self, seconds):
        self.at += seconds

clock = Clock()
for module in (airview, nettools, stations, tools, ui):
    module.time = clock
model.AirviewSession.__init__.__defaults__ = (clock.monotonic, None)
ui.sys = types.SimpleNamespace(stdin=types.SimpleNamespace(isatty=lambda: True))

def tell(*entry):
    log.append(list(entry))

class Screen:
    """In the place of curses: it gives the key at its time."""
    def __init__(self, backtitle):
        pass
    def __enter__(self):
        return self
    def __exit__(self, *exc):
        pass
    def rows(self):
        return 40
    def draw(self, *args):
        pass
    def key(self, seconds):
        hands.rests()
        at = case["key"]
        if at is not None and clock.at + seconds >= at:
            clock.at, hands.left = max(clock.at, at), True
            return True
        clock.at += max(seconds, 0) + 1e-9
        return False

ui.LiveScreen = Screen

class Hands(ui.UI):
    """The UI of a case, with its own `watch`, and what its user chooses."""
    def __init__(self):
        self.backtitle, self.prog, self.is_dialog = "", "dialog", True
        self.left, self.rested, self.threads = False, False, []
        self.lost = False           # (the last request of a speed test)
        self.choices = list(case.get("choices", []))
    def _ensure_room(self):
        pass
    def rests(self):
        """The first pause: the threads that it started are over by then."""
        for thread in self.threads:
            thread.join()
        self.rested = True
    def _live(self, body, footer, title, rows):
        tell("shown", shown(body))
        return body, 7, 60
    def watch(self, title, render, **options):
        super().watch(title, render, **options)
        tell("left" if self.left else "over")
    def infobox(self, title, text):
        if case["screen"] != "speed test":      # (its interface says that it starts)
            tell("info", text)
    def msgbox(self, title, text):
        tell("box", title if case["screen"] == "switch" else None, shown(text))
    textbox = msgbox
    def menu(self, title, text, items, **options):
        """What it shows in the list of the stations, and in the questions of Graphs and of Alignment; and
        what the user chooses, for these after some seconds."""
        if case["screen"] == "stations":
            tell("list", app._is_ap(), [[row["mac"], station_text(row)] for row in rows])
        elif case["screen"] in ("graphs", "alignment"):
            tell("choose", round(clock.at, 6), title, text, [label for _tag, label in items])
        else:
            return self.choices.pop(0) if self.choices else None
        seconds, choice = self.choices.pop(0) if self.choices else (0, None)
        clock.sleep(seconds)
        return choice

class Helper(threading.Thread):
    def start(self):
        hands.threads.append(self)
        super().start()

nettools.threading = types.SimpleNamespace(Thread=Helper)

def marked(devices, marks):
    # (its box of an error comes before its list: here, after it)
    boxes = [log.pop() for entry in log[-1:] if entry[0] == "box"]
    tell("list", [list(device) for device in zip(devices, marks)])
    log.extend(boxes)
    return ["" for _ in devices], ""

tools.found_line, tools.mark_connected = lambda device: device, marked

raw = client.AirOS._raw

def timed(dev, method, path, body=None, *args, **options):
    page = f"{method} {path.split('?')[0]}"
    beside = page == case["beside"]
    tell("beside" if beside else "request", None if beside else clock.at,
         f"{method} {path}", body or "")
    takes = case["takes"].get(page, [0])[:came[page] + 1]
    came[page] += 1
    try:
        return raw(dev, method, path, body, *args, **options)
    finally:
        if not beside:
            clock.at += takes[-1]

client.AirOS._raw = timed

speed_test = client.AirOS.speed_test

def tested(dev, fields):
    hands.lost = True
    answer = speed_test(dev, fields)
    hands.lost = False
    return answer

client.AirOS.speed_test = tested

rows = []
def listed(*args):
    rows[:] = rows_of(*args)
    return list(rows)
rows_of, stations.station_rows = stations.station_rows, listed
station_text = stations.station_text

def views(session, view, width, height, now):
    return "\f".join(drawn(session, view, 80, 24, now) for view in model.AIRVIEW_VIEWS)
drawn, airview.airview_text = airview.airview_text, views

def shown(body):
    """What a screen shows, as the test compares it: airView's four views; and with no ping until the
    threads that ask them are over."""
    if case["screen"] == "airview":
        return body.split("\f")
    if hands.lost and body.endswith(tr("Any key stops it.")):
        return None                 # (its last figures, with another time)
    if case["screen"] == "speed test" and "\n" in body and not hands.rested:
        return "\n".join(line for i, line in enumerate(body.split("\n")) if i != 1)
    return body

def survey():
    found = app._survey_scan("")
    if found is not None:
        tell("list", found)

def switch():
    try:
        app._switch_to(case["to"])
    except SwitchDevice as e:
        tell("end", "switch", str(e))

SCREENS = {"graphs": lambda: app.graphs_screen(), "stations": lambda: app.stations_menu(),
           "alignment": lambda: app.align_antenna(),
           "airview": lambda: app.airview_tool(), "survey": survey, "switch": switch,
           "discovery": lambda: app.antenna_discovery(),
           "ping": lambda: app._run_ping("", case["settings"]),
           "traceroute": lambda: app._run_traceroute("", case["settings"]),
           "speed test": lambda: app._run_speedtest("", case["settings"])}

for case in lines():
    set_language(case["language"])
    log, came, clock.at, hands = [], collections.Counter(), 0.0, Hands()
    dev = client.AirOS(case["target"], "ubnt", "made-up-password")
    dev.flavor = case["flavor"]
    app = App(hands, dev)
    app.status = case.get("status", {})
    SCREENS[case["screen"]]()
    hands.rests()
    say(log)
"#;

/// What a screen and a flow do.
#[derive(Clone)]
struct Case {
    name: String,
    flavor: Flavor,
    antenna: Antenna,
    /// When the user leaves it: with none, it has to end by itself.
    leaves: Option<f64>,
    /// What else the Python's screen needs.
    given: Value,
}

fn case(name: impl Into<String>, antenna: Antenna, leaves: impl Into<Option<f64>>) -> Case {
    Case {
        name: name.into(),
        flavor: Flavor::V8,
        antenna,
        leaves: leaves.into(),
        given: json!({}),
    }
}

impl Case {
    /// With what else the Python's screen needs.
    fn given(self, given: Value) -> Self {
        Self { given, ..self }
    }

    fn on(self, flavor: Flavor) -> Self {
        Self { flavor, ..self }
    }

    /// What the user answers to the question of the station: the row that is the Python's choice, or an
    /// Esc.
    fn reactions(&self) -> Vec<(f64, Reaction)> {
        let after = self.given["choices"][0][0].as_f64();
        let row = self.given["row"].as_u64();
        let reaction = row.map_or(Reaction::Cancels, |row| Reaction::Chooses(row as usize));
        after.map(|after| (after, reaction)).into_iter().collect()
    }

    /// The line that `WATCH` reads.
    fn line(&self, screen: &str, language: &str, web: &Web) -> Value {
        let flavor = if self.flavor == Flavor::V8 {
            "v8"
        } else {
            "v6"
        };
        let mut line = json!({
            "screen": screen, "language": language, "flavor": flavor,
            "target": format!("http://{}", web.at), "key": self.leaves,
            "takes": self.antenna.takes(), "beside": self.antenna.beside,
        });
        for (name, value) in self.given.as_object().into_iter().flatten() {
            line[name] = value.clone();
        }
        line
    }
}

/// The address of the webs: each program has one of its own for each case, at another port.
const AT: &str = "127.0.0.160:0";

/// Runs those cases in the Python's `screen` and as `command`, whose events `shows` writes as the
/// Python's screen shows them, and compares the logs. It gives the flows' logs in the first language,
/// each with a `when` for each reading and each failure.
fn both(
    screen: &str,
    cases: &[Case],
    mut command: impl FnMut(&Case, &mut Session, &Asking<'_>) -> Result<(), Error>,
    shows: impl Fn(&Case, &Arc<Mutex<bool>>) -> Shows,
) -> R<Vec<Vec<Value>>> {
    assert!(install(&catalog()));
    let mut webs: Vec<Web> = Vec::new();
    let mut lines = Vec::new();
    let languages = ["en", "es"];
    for language in languages {
        for case in cases {
            let web = serve(AT, case.antenna.clone(), None, &Log::default())?;
            lines.push(case.line(screen, language, &web));
            webs.push(web);
        }
    }
    let scratch = Scratch::new(&format!("watched-{}", screen.replace(' ', "-")))?;
    let script = WATCH.replace("NOW", &NOW.to_string());
    let mut theirs = python(&script, &scratch.0, &lines)?.into_iter();
    let mut logs = Vec::new();
    for language in languages {
        assert_eq!(set_language(language), language);
        for case in cases {
            let mut stage = Stage::new(AT, case.flavor, case.antenna.clone())?;
            stage.helped = true;
            stage.shows = with_when(shows(case, &stage.slept)).into();
            if let Some(leaves) = case.leaves {
                stage.leaves_after(leaves);
            }
            stage.reactions = case.reactions().into();
            let end = stage.runs(|session, asking| command(case, session, asking));
            let mut ours = stage.log.take();
            if let Err(error) = end {
                ours.push(json!(["box", null, error.to_string()]));
            }
            if case.leaves.is_some() && count(&ours, "over") == 0 {
                let at = ours.iter().rposition(|entry| entry[0] == "shown");
                ours.insert(at.map_or(ours.len(), |at| at + 1), json!(["left"]));
            }
            let name = format!("{} ({language})", case.name);
            asked_when(&name, &ours);
            let theirs = theirs.next().ok_or("the Python said too little")?;
            let theirs = theirs.as_array().ok_or("no log")?;
            same(&name, &compared(&ours), &compared(theirs));
            logs.push(ours);
        }
    }
    logs.truncate(cases.len());
    Ok(logs)
}

/// `shows`, and when each reading and each failure was asked.
fn with_when(mut shows: Shows) -> Shows {
    Box::new(move |what| {
        let when = match what {
            What::Reading(reading) => Some(reading.when),
            What::Failure(failure) => Some(failure.when),
            _ => None,
        };
        let when = when.map(|when| json!(["when", when]));
        when.into_iter().chain(shows(what)).collect()
    })
}

/// E03-REQ-57.3: each reading and each failure has the time of the last request before it.
fn asked_when(name: &str, log: &[Value]) {
    let mut last = &Value::Null;
    for entry in log {
        match entry[0].as_str() {
            Some("request") => last = &entry[1],
            Some("when") => assert_eq!(entry[1], *last, "{name}"),
            _ => {}
        }
    }
}

/// A log as it is compared: its times to the microsecond, what is asked beside the rest at its end,
/// and the ticket and the id of a speed test without their digits.
fn compared(log: &[Value]) -> Vec<Value> {
    let ours = ["when", "status", "failed"];
    let log = log
        .iter()
        .filter(|entry| !ours.iter().any(|kind| entry[0] == *kind));
    let mut log: Vec<Value> = log.cloned().collect();
    log.sort_by_key(|entry| entry[0] == "beside");
    for entry in &mut log {
        if let Some(time) = entry[1].as_f64().filter(|_| entry[0] == "request") {
            entry[1] = rounded(time).into();
        }
        if entry[0] == "beside" {
            entry[1] = Value::Null;
        }
        if entry[0] == "request"
            && let Some(line) = entry[2].as_str()
        {
            entry[2] = without_numbers(line).into();
        }
    }
    log
}

/// A request without the digits of its ticket and of its id, which have to be good ones.
fn without_numbers(line: &str) -> String {
    let mut line = line.to_owned();
    let ticket = field(&line, "ticket").to_owned();
    if !ticket.is_empty() {
        let good = ticket.parse().is_ok_and(|n: u16| n < 1000);
        assert!(good && !ticket.starts_with("00"), "{line}");
        line = line.replace(&format!("ticket={ticket}"), "ticket=TICKET");
    }
    let id = field(&line, "airosid").to_owned();
    if !id.is_empty() {
        let digits = id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        assert!(digits && id.len() == 32, "{line}");
        assert!(
            id[12..].starts_with('4') && "89ab".contains(&id[16..17]),
            "{line}"
        );
        line = line.replace(&id, "ID");
    }
    line
}

fn same(name: &str, ours: &[Value], theirs: &[Value]) {
    let differs = ours.iter().zip(theirs).position(|(a, b)| a != b);
    let at = differs.unwrap_or(ours.len().min(theirs.len()));
    let told = |log: &[Value]| {
        log.get(at)
            .map_or("(nothing)".to_owned(), |v| format!("{v:#}"))
    };
    assert!(
        ours == theirs,
        "{name}: entry {at} of {} and {}\nours: {}\nthe Python's: {}",
        ours.len(),
        theirs.len(),
        told(ours),
        told(theirs),
    );
}

/// What shows a reading or a text of a screen.
fn shown(text: R<impl Into<Value>>) -> Vec<Value> {
    vec![json!(["shown", text.map_or_else(Value::from, Into::into)])]
}

/// The text of an error in a screen.
fn no_answer(text: &'static str, error: &Error) -> String {
    tr(text, &[("error", Arg::Str(&error.to_string()))])
}

/// What each of these flows gives to no screen: the end of a status that it kept.
fn other(what: &What) -> Vec<Value> {
    match what {
        What::Snapshot(_) => Vec::new(),
        _ => vec![json!(["another event"])],
    }
}

/// The times when the requests of a log started.
fn started(log: &[Value]) -> Vec<f64> {
    stage::times(&stage::only(log, "request"))
}

/// How many entries of that kind a log has.
fn count(log: &[Value], kind: &str) -> usize {
    log.iter().filter(|entry| entry[0] == kind).count()
}

/// A status with that station and another one, and the counters of the read `n`.
fn linked(rng: &mut Rng, n: u64, both: bool) -> Value {
    let mut station = |mac: &str| {
        let mut station = made_station();
        station["mac"] = mac.into();
        station["tx_latency"] = json!(rng.below(40));
        station["stats"] = json!({"rx_bytes": n * 1_000_000 + rng.below(900_000) as u64,
                                  "tx_bytes": n * 300_000 + rng.below(90_000) as u64});
        station["airmax"]["dl_capacity"] = json!(rng.below(300_000));
        station
    };
    let mut stations = vec![station("02:00:00:00:00:02")];
    if both {
        stations.push(station("02:00:00:00:00:03"));
    }
    let mut status = made_status("ap-ptmp", &stations);
    status["host"]["uptime"] = json!(1000 + n);
    status["host"]["timestamp"] = json!(5_000_000 + 1000 * n + rng.below(50) as u64);
    status["interfaces"][1]["status"]["rx_bytes"] = json!(n * 2_000_000);
    status["interfaces"][1]["status"]["tx_bytes"] = json!(n * 500_000 + rng.below(9_000) as u64);
    status
}

/// E03-REQ-57, 57.1, 57.4, 57.12, 124.1, 124.18, 125.1: the whole screen, from its first status.
#[test]
fn graphs() {
    if outside("graphs").unwrap() {
        return;
    }
    const SECOND: &str = "02:00:00:00:00:03";
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut cases = Vec::new();
    // The story's reads, after the first status: the fourth one is lost. The user takes 5 s to choose.
    let mut answers: Vec<(f64, Vec<u8>)> = [0.3, 0.3, 0.3, 2.5, 0.3, 0.3]
        .into_iter()
        .zip(0..)
        .map(|(takes, n)| (takes, json_page(&linked(&mut rng, n, true))))
        .collect();
    answers[4].1 = NONE.to_vec();
    let antenna = Antenna::default().with("GET /status.cgi", answers.clone());
    let chosen = json!({"choices": [[5.0, SECOND]], "row": 1});
    cases.push(case("five reads", antenna, 11.3).given(chosen));
    // With one station there is no question; and with no answer to it, nothing more.
    let alone = (0..6).map(|n| (0.3, json_page(&linked(&mut rng, n, false))));
    let antenna = Antenna::default().with("GET /status.cgi", alone.collect::<Vec<_>>());
    cases.push(case("one station", antenna, 4.5));
    let antenna = Antenna::default().with("GET /status.cgi", answers);
    cases.push(case("the user goes back", antenna, None).given(json!({"choices": [[2.0, null]]})));
    // Webs that take no time, and longer than a second: 130 reads, and the first ones of an antenna of
    // each mode, whose station goes, comes back and changes its name; and one with none at first.
    for (n, takes) in [0.0, 0.3, 1.5].into_iter().enumerate() {
        for (mode, stations) in [("ap-ptmp", 2), ("ap-ptp", 1), ("sta-ptmp", 1), ("ap", 0)] {
            let reads = if n == 0 { 131 } else { 9 };
            let answers = (0..reads).map(|n| {
                let mut status = linked(&mut rng, n, true);
                status["wireless"]["mode"] = mode.into();
                let all = status["wireless"]["sta"].as_array_mut().unwrap();
                all.truncate(if n == 0 { stations } else { 2 });
                if (60..70).contains(&n) {
                    all.clear();
                }
                if n > 20
                    && let Some(first) = all.first_mut()
                {
                    first["remote"]["hostname"] = "renamed".into();
                }
                (takes, json_page(&status))
            });
            let antenna = Antenna::default().with("GET /status.cgi", answers.collect::<Vec<_>>());
            let lasts = f64::from(u32::try_from(reads).unwrap()) * f64::max(takes, 1.0) - 1.6;
            let given = json!({"choices": [[0.0, SECOND]], "row": 1});
            let name = format!("{mode}, {takes} s");
            cases.push(case(name, antenna, lasts).given(given));
        }
    }
    // Statuses at random, where the second station goes and comes back, and reads that fail.
    let first = (0.3, json_page(&linked(&mut rng, 0, true)));
    let answers = (1..40).map(|n| {
        let there = !(12..20).contains(&n);
        let status = json_page(&linked(&mut rng, n, there));
        let lost = [NONE.to_vec(), page_of(500), json_page(&json!([1]))];
        let answer = match rng.below(12) {
            bad @ 0..3 => lost[bad].clone(),
            _ => status,
        };
        (rng.below(30) as f64 / 20.0, answer)
    });
    let answers: Vec<_> = [first].into_iter().chain(answers).collect();
    let antenna = Antenna::default().with("GET /status.cgi", answers);
    let chosen = json!({"choices": [[0.0, SECOND]], "row": 1});
    cases.push(case("at random", antenna, 45.0).given(chosen));

    let command =
        |_: &Case, session: &mut Session, asking: &Asking<'_>| session.read_graphs(asking);
    let shows = |_: &Case, _: &Arc<Mutex<bool>>| -> Shows {
        Box::new(|what| match what {
            What::Reading(Reading {
                data: Data::Graphs { of, graphs, .. },
                ..
            }) => {
                let drawn = graphs.as_ref().map(|graphs| graphs_text(graphs, of));
                drawn.map_or_else(Vec::new, shown) // (the Python shows nothing of its first status)
            }
            What::Failure(failure) if !failure.ends => {
                shown(Ok(no_answer("No answer: {error}", &failure.error)))
            }
            What::Question(_) => Vec::new(),
            what => other(what),
        })
    };
    let logs = both("graphs", &cases, command, shows).unwrap();
    // (the first status, the question for 5 s, and then a read a second from the first one)
    assert_eq!(started(&logs[0]), [0.0, 5.3, 6.3, 7.3, 9.8, 10.8]);
    assert_eq!(started(&logs[1]), [0.0, 0.3, 1.3, 2.3, 3.3, 4.3]);
    assert_eq!(
        (started(&logs[2]), count(&logs[2], "choose")),
        (vec![0.0], 1)
    );
    for (log, case) in logs.iter().zip(&cases).skip(3).take(12) {
        let asked = count(log, "choose");
        assert_eq!(
            asked,
            usize::from(case.name.starts_with("ap-ptmp")),
            "{}",
            case.name
        );
        assert!(count(log, "shown") > 5, "{}", case.name);
    }
    assert!(count(logs.last().unwrap(), "shown") > 30);
}

/// E03-REQ-123.1, 123.7, 123.21: the list of the stations, read twice a second apart, with the bytes of
/// those two reads alone; and "Read them again" 30 s later.
#[test]
fn the_stations() {
    if outside("the_stations").unwrap() {
        return;
    }
    const MACS: [&str; 3] = ["02:00:00:00:00:02", "02:00:00:00:00:03", ""];
    let mut rng = Rng(0x6a09_e667_f3bc_c908);
    let modes = ["ap-ptmp", "ap-ptp", "sta-ptmp", "master", "", "made-up"];
    let mut cases = Vec::new();
    for n in 0..24 {
        // Statuses whose counters grow, go back or are missing, and whose stations and mode change.
        let answers = (0..4_u64).map(|i| {
            let stations = MACS.iter().take(rng.below(4)).map(|mac| {
                let mut station = made_station();
                station["mac"] = (*mac).into();
                station["stats"] = match rng.below(6) {
                    0 => json!({}),
                    1 => json!({"rx_bytes": 7, "tx_bytes": 9}),
                    _ => json!({"rx_bytes": (i + 1) * 1_000_000 + rng.below(900_000) as u64,
                                "tx_bytes": (i + 1) * 300_000 + rng.below(90_000) as u64}),
                };
                station
            });
            let stations: Vec<Value> = stations.collect();
            let status = made_status(modes[rng.below(6)], &stations);
            ([0.0, 0.6, 2.0, 0.3][rng.below(4)], json_page(&status))
        });
        let antenna = Antenna::default().with("GET /status.cgi", answers.collect::<Vec<_>>());
        let again = json!({"choices": [[30.0, "r"], [0.0, null]]});
        cases.push(case(format!("at random {n}"), antenna, None).given(again));
    }
    let command = |_: &Case, session: &mut Session, asking: &Asking<'_>| {
        session.read_stations(asking)?;
        asking.clock().sleep(30.0, &Stop::new());
        session.read_stations(asking)
    };
    let shows = |_: &Case, _: &Arc<Mutex<bool>>| -> Shows {
        Box::new(|what| match what {
            What::Progress(progress, _) => vec![json!(["info", progress.doing])],
            What::Data(Data::Stations {
                stations, is_ap, ..
            }) => vec![json!(["list", is_ap, stage::stations_text(stations)])],
            what => other(what),
        })
    };
    let logs = both("stations", &cases, command, shows).unwrap();
    let mut speeds = 0;
    for (log, case) in logs.iter().zip(&cases) {
        let times = started(log);
        let takes = &case.antenna.takes()["GET /status.cgi"];
        let ends = |i: usize| rounded(times[i] + takes[i].as_f64().unwrap());
        assert_eq!(times.len(), 4, "{}", case.name);
        let expected = [0.0, ends(0) + 1.0, ends(1) + 30.0, ends(2) + 1.0].map(rounded);
        assert_eq!(times, expected, "{}", case.name);
        speeds += json!(log).to_string().matches("bps").count();
    }
    assert!(speeds > 30, "{speeds}");
}

/// A status with those stations, each with its MAC, its signal and the other side's.
fn aligned(stations: &[(&str, i64, i64)]) -> Value {
    let side = |side: &mut Value, signal: i64| {
        side["signal"] = json!(signal);
        side["rssi"] = json!(signal + 95);
        side["chainrssi"] = json!([signal + 92, signal + 85, 0]);
        side["rx_chainmask"] = json!(3);
    };
    let stations = stations.iter().map(|(mac, signal, remote)| {
        let mut station = made_station();
        station["mac"] = json!(mac);
        side(&mut station, *signal);
        side(&mut station["remote"], *remote);
        station
    });
    let mut status = made_status("ap-ptmp", &stations.collect::<Vec<_>>());
    // (airOS 6's)
    let signal = status["wireless"]["sta"][0]["signal"].as_i64().unwrap_or(0);
    side(&mut status["wireless"], signal);
    status
}

/// An antenna in that mode with those stations.
fn in_mode(mode: &str, mut status: Value) -> Value {
    status["wireless"]["mode"] = mode.into();
    status
}

/// E03-REQ-57.2, 57.4, 57.13, 57.14, 125.6 to 126.3: the whole screen, from its first status.
#[test]
fn alignment() {
    if outside("alignment").unwrap() {
        return;
    }
    const ONE: &str = "02:00:00:00:00:02";
    const TWO: &str = "02:00:00:00:00:03";
    let answers = |statuses: &[Option<Value>], takes: &[f64]| {
        let answer = |status: &Option<Value>| {
            let status = status.as_ref();
            status.map_or(NONE.to_vec(), json_page)
        };
        let answers = statuses.iter().map(answer);
        let answers = answers.zip(takes.iter().copied().cycle());
        let answers: Vec<_> = answers.map(|(answer, takes)| (takes, answer)).collect();
        Antenna::default().with("GET /status.cgi", answers)
    };
    let one = |signal, remote| aligned(&[(ONE, signal, remote)]);
    let none = || aligned(&[]);
    let both_of = || aligned(&[(ONE, -60, -61), (TWO, -50, -51)]);
    let next = |signal| aligned(&[(TWO, signal, -51)]);
    let with_no_mac = |signal| {
        let mut status = one(signal, -51);
        status["wireless"]["sta"][0]["mac"] = Value::Null;
        status
    };
    // Readings after the first status, whose signal is the best one. The first one fails, and then two in
    // a row; a best that stays through no link and through a failure; signals that rise and fall, one that
    // saturates; and one that takes 12 s to fail.
    let lost = [
        None,
        Some(one(-60, -61)),
        None,
        None,
        Some(one(-62, -63)),
        Some(one(-59, -64)),
    ];
    let best = [
        Some(one(-70, -66)),
        Some(one(-55, -68)),
        Some(none()),
        Some(one(-60, -50)),
        None,
        Some(one(-61, -58)),
        Some(one(-20, -49)),
    ];
    // The station that was there goes, and another one comes; and then the first one, after it.
    let another = [
        Some(one(-60, -61)),
        Some(next(-50)),
        Some(aligned(&[(TWO, -40, -41), (ONE, -65, -66)])),
    ];
    // None, and then one, and then a different one.
    let comes = [Some(none()), Some(one(-60, -61)), Some(next(-70))];
    let nameless = [Some(with_no_mac(-60)), Some(one(-62, -61)), Some(none())];
    let mut cases = Vec::new();
    for takes in [&[0.3, 2.5][..], &[0.0], &[0.3], &[1.5]] {
        for (name, readings) in [
            ("lost", &lost[..]),
            ("best", &best),
            ("another one", &another),
            ("one comes", &comes),
            ("with no MAC", &nameless),
        ] {
            for (mode, first) in [
                ("ap-ptmp", one(-50, -40)),
                ("sta-ptmp", one(-50, -40)),
                ("ap-ptp", none()),
                ("ap", with_no_mac(-40)),
            ] {
                let first = Some(in_mode(mode, first));
                let answers = answers(&[&[first], readings].concat(), takes);
                // (what the status of the connection says is no part of it)
                let before = if mode.starts_with("ap") {
                    "sta-ptmp"
                } else {
                    "ap-ptmp"
                };
                let given = json!({"status": in_mode(before, one(-50, -40))});
                let name = format!("{name}, {mode}, {takes:?}");
                for flavor in [Flavor::V8, Flavor::V6] {
                    cases.push(
                        case(&*name, answers.clone(), 16.0)
                            .on(flavor)
                            .given(given.clone()),
                    );
                }
            }
        }
    }
    let mut slow = answers(&[Some(one(-50, -40)), Some(one(-60, -61))], &[0.3]);
    slow = slow.with(
        "GET /status.cgi",
        [
            (0.3, json_page(&one(-50, -40))),
            (0.3, json_page(&one(-60, -61))),
            (12.0, NONE.to_vec()),
            (0.3, json_page(&one(-62, -61))),
        ],
    );
    for flavor in [Flavor::V8, Flavor::V6] {
        cases.push(case("one that is slow to fail", slow.clone(), 17.0).on(flavor));
    }
    let whole = cases.len();
    // Several: the second one is chosen 5 s later, changes its place, goes and comes back. (airOS 6 asks
    // for none.)
    let readings = [
        Some(both_of()),
        Some(both_of()),
        Some(aligned(&[(TWO, -45, -41), (ONE, -65, -66)])),
        Some(one(-30, -31)),
        Some(both_of()),
    ];
    let mut many = made_status("ap-ptmp", &[]);
    let odd = [
        ("02:00:00:00:00:04", json!(null), json!("")),
        ("02:00:00:00:00:05", json!("-61"), json!(null)),
    ];
    let stations = odd.into_iter().map(|(mac, signal, name)| {
        let mut station = made_station();
        (station["mac"], station["signal"]) = (mac.into(), signal);
        station["remote"]["hostname"] = name;
        station
    });
    many["wireless"]["sta"] = stations.collect();
    let last = [Some(many)];
    for (name, readings, row) in [
        ("the second one of two", &readings[..], Some(1)),
        ("the first one of two", &readings, Some(0)),
        ("none of two", &readings, None),
        ("odd rows", &last, Some(1)),
    ] {
        for flavor in [Flavor::V8, Flavor::V6] {
            let choice = row.map(|row| (row + 1).to_string());
            let given = json!({"choices": [[5.0, choice]], "row": row});
            let leaves = (row.is_some() || flavor == Flavor::V6).then_some(12.0);
            let case = case(name, answers(readings, &[0.3]), leaves);
            cases.push(case.given(given).on(flavor));
        }
    }
    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        let status = case.given["status"].as_object().cloned();
        session.status = Arc::new(status.unwrap_or_default());
        session.read_alignment(asking)
    };
    let shows = |_: &Case, _: &Arc<Mutex<bool>>| -> Shows {
        Box::new(|what| match what {
            What::Reading(Reading {
                data: Data::Alignment { aligned, .. },
                ..
            }) => {
                let drawn = aligned.as_ref().map(alignment_text);
                drawn.map_or_else(Vec::new, shown) // (the Python shows nothing of its first status)
            }
            What::Failure(failure) if !failure.ends => {
                let text = "The device does not answer: {error}";
                shown(Ok(no_answer(text, &failure.error)))
            }
            What::Question(_) => Vec::new(),
            what => other(what),
        })
    };
    let logs = both("alignment", &cases, command, shows).unwrap();
    // (a status, one at once, and then 1 s after each one ends; on airOS 6, no second one at once)
    assert_eq!(started(&logs[0])[..4], [0.0, 0.3, 3.8, 5.1]);
    assert_eq!(started(&logs[1])[..4], [0.0, 1.3, 4.8, 6.1]);
    assert_eq!(started(&logs[whole - 2])[..5], [0.0, 0.3, 1.6, 14.6, 15.9]);
    // (the question for 5 s)
    assert_eq!(started(&logs[whole])[..3], [0.0, 5.3, 6.6]);
    for (n, (log, case)) in logs.iter().zip(&cases).enumerate() {
        let asks = n >= whole && case.flavor == Flavor::V8;
        assert_eq!(count(log, "choose"), usize::from(asks), "{}", case.name);
        let shows = !case.name.starts_with("none of") || !asks;
        assert_eq!(count(log, "shown") > 3, shows, "{}", case.name);
    }
    // An access point's only station is not another one's signal; any other is the first one there is.
    let no_link = |log: &[Value]| {
        let shown = stage::only(log, "shown").into_iter();
        let shown =
            shown.filter(|entry| entry[1].as_str().is_some_and(|text| text.starts_with("No")));
        shown.count()
    };
    let of = |name: &str| {
        let at = cases.iter().position(|case| case.name == name);
        no_link(&logs[at.unwrap()])
    };
    assert_eq!(of("another one, ap-ptmp, [0.3]"), 1);
    for mode in ["sta-ptmp", "ap-ptp", "ap"] {
        assert_eq!(of(&format!("another one, {mode}, [0.3]")), 0);
    }
}

/// airView's answers, a letter each. The spectrum: `n`, a new one; `s`, the same one; `x`, no answer;
/// `o`, one of another shape; `e`, an empty page. The status, after the first one, which says that it runs:
/// `r`, it runs; `d`, it is off; `m`, the management radio is on; `x`, no answer. Each takes the next of
/// its seconds, in turns.
fn hearing(spectra: &str, statuses: &str, takes: [&[f64]; 2]) -> Antenna {
    let mut n = 0;
    let spectra = spectra.chars().map(|kind| match kind {
        'x' => NONE.to_vec(),
        'o' => json_page(&json!({"stPowrMin": -125})),
        'e' => ok(""),
        kind => {
            n += i64::from(kind == 'n');
            spectrum(n)
        }
    });
    let statuses = ['r'].into_iter().chain(statuses.chars());
    let statuses = statuses.map(|kind| match kind {
        'x' => NONE.to_vec(),
        'd' => json_page(&airing(0, -1)),
        'm' => json_page(&airing(3, 2)),
        _ => json_page(&airing(2, -1)),
    });
    let [spectra, statuses]: [Vec<_>; 2] = [
        takes[0].iter().copied().cycle().zip(spectra).collect(),
        takes[1].iter().copied().cycle().zip(statuses).collect(),
    ];
    Antenna::default()
        .with("GET /airviewdata.cgi", spectra)
        .with("GET /status.cgi", statuses)
}

/// The Python's four views after each step, from the copies that the readings have: that of a failure
/// is the last one, with its error and with the statuses since then.
fn airview_shows() -> Shows {
    let mut copy = AirviewSession::new(Fields::new());
    Box::new(move |what| match what {
        What::Reading(Reading {
            data: Data::AirView(got),
            ..
        }) => match got {
            AirView::Views(session) => {
                copy = (**session).clone();
                shown(views(&mut copy))
            }
            AirView::Off(why) => vec![json!(["box", null, [why]])],
            // (the Python shows nothing until the spectrum)
            AirView::Runs(status) => {
                copy = AirviewSession::new(Fields::clone(status));
                vec![json!(["status"])]
            }
            AirView::Status(got) => {
                copy.give_status(0.0, got.as_deref().ok().cloned());
                vec![json!(["status"])]
            }
        },
        // (after why it does not run: the Python's box ends it)
        What::Over => Vec::new(),
        What::Failure(failure) if !failure.ends => {
            let text = failure.error.to_string();
            if matches!(failure.error, Error::Io { .. }) {
                assert_eq!(copy.give_read(Err(text)), Ok(()));
            } else {
                copy.error = Some(text);
            }
            shown(views(&mut copy))
                .into_iter()
                .chain([json!(["failed"])])
                .collect()
        }
        what => other(what),
    })
}

/// E03-REQ-57.15 to 57.18, 57.38, 129 to 129.3, 129.5: the whole screen, from its first status, with its
/// menu answered at once.
#[test]
fn airview() {
    if outside("airview").unwrap() {
        return;
    }
    // (`leaves` counts from the answer of the first status)
    let hears = |name: &str, spectra: &str, statuses: &str, takes: [&[f64]; 2], leaves: f64| {
        let given = json!({"choices": ["1"]});
        case(
            name,
            hearing(spectra, statuses, takes),
            takes[1][0] + leaves,
        )
        .given(given)
    };
    let brief: [&[f64]; 2] = [&[0.15], &[0.15]];
    let mut cases = vec![
        hears("rates", "nsssnsss", "r", [&[0.15, 0.15, 1.2], &[0.15]], 9.0),
        hears("at once", "nsssnnnn", "r", [&[0.0], &[0.0]], 9.0),
        hears("slow", "nsssnnnn", "r", [&[0.6], &[0.6]], 10.0),
        // (after a pause of 0.8 s, and of 0.4 s)
        hears("the spectrum fails", "nxnssssxoossonn", "r", brief, 12.0),
        hears("the status fails", "nnsssnnnn", "xrxxrx", brief, 9.0),
        hears("both fail", "xxnssxxsnn", "xxrxxrx", brief, 9.0),
        hears(
            "soon after a status that failed",
            "nssssssss",
            "rx",
            [&[0.05], &[0.05]],
            6.02,
        ),
        // It is off, and then on; its status fails, and the spectrum, before its message and after.
        hears("off", "nnnxnnxnnnnn", "rddxddxrrr", brief, 14.0),
        hears(
            "off as the spectrum fails",
            "nxnnxxnnnn",
            "rdddddrr",
            brief,
            12.0,
        ),
        // The management radio, with which the spectrum is empty.
        hears("the radio", "nneeeennn", "rrmmmmrr", brief, 12.0),
        hears(
            "the radio after a failure",
            "nxxeeexnnn",
            "rrrmmmmrr",
            brief,
            12.0,
        ),
        // (known from the first status alone)
        case(
            "the radio as it is entered",
            Antenna::default()
                .with("GET /airviewdata.cgi", [(0.15, ok(""))])
                .with(
                    "GET /status.cgi",
                    [(0.15, json_page(&airing(2, 2))), (0.15, NONE.to_vec())],
                ),
            6.15,
        )
        .given(json!({"choices": ["1"]})),
    ];
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    for n in 0..12 {
        let mut some = |of: &str| -> String {
            let kinds: Vec<char> = of.chars().collect();
            (0..40).map(|_| kinds[rng.below(kinds.len())]).collect()
        };
        let (spectra, statuses) = (some("nnsssssxoe"), some("rrrrddmx"));
        let takes: [&[f64]; 2] = [&[0.05, 0.3, 0.1, 1.2], &[0.02, 0.7, 0.1]];
        // (during its last spectrum by then: one left during a status reads no spectrum, but in the
        // Python, which looks at its keys after both)
        let mut alone = Stage::new(AT, Flavor::V8, hearing(&spectra, &statuses, takes)).unwrap();
        alone.leaves_after(25.0);
        assert!(alone.runs(Session::read_airview).is_ok());
        let last = stage::asked(&alone.log.take(), "GET /airviewdata.cgi")
            .pop()
            .unwrap();
        let name = format!("at random {n}");
        let leaves = last + 0.01 - takes[1][0];
        cases.push(hears(&name, &spectra, &statuses, takes, leaves));
    }

    // Those that do not run, as it is entered; and "2", which does.
    let watched = cases.len();
    let states = [
        json!(0),
        json!(1),
        json!(2),
        json!(3),
        json!("2"),
        Value::Null,
        json!("a word"),
    ];
    for state in &states {
        for radio in [-1, 2] {
            let mut status = airing(0, radio);
            status["services"]["airview"] = state.clone();
            let runs = *state == 2 || *state == "2";
            let antenna = hearing("nnnn", "r", brief);
            let antenna = antenna.with("GET /status.cgi", [(0.15, json_page(&status))]);
            let case = case(format!("{state}, {radio}"), antenna, runs.then_some(3.65));
            cases.push(case.given(json!({"choices": ["1"]})));
        }
    }

    let flow = |_: &Case, session: &mut Session, asking: &Asking<'_>| session.read_airview(asking);
    let logs = both("airview", &cases, flow, |_, _| airview_shows()).unwrap();

    // Its rates, from the end of a spectrum: 0.8 s after a new one and after its first repeat, and
    // then 0.4 s; the status first, twice as it is entered.
    let spectra: Vec<f64> = stage::asked(&logs[0], "GET /airviewdata.cgi");
    assert_eq!(spectra[..5], [0.3, 1.4, 2.5, 4.25, 4.8]);
    let statuses = stage::asked(&logs[0], "GET /status.cgi");
    assert_eq!(statuses[..3], [0.0, 0.15, 1.25]);
    // Each answer is an event, a status too, and the failures only where the Python shows no message.
    for (log, case) in logs.iter().zip(&cases).take(watched) {
        let read = stage::asked(log, "GET /status.cgi").len();
        assert_eq!(count(log, "status"), read, "{}", case.name);
        assert!(count(log, "shown") > 3, "{}", case.name);
    }
    let failed = [0, 3, 7, 8, 9, 10].map(|n| count(&logs[n], "failed"));
    // (one that nobody answers is a failure under its message too; an empty one is none there)
    assert_eq!(failed, [0, 5, 2, 3, 0, 3]);
    // One request, where it does not run.
    for (log, case) in logs.iter().zip(&cases).skip(watched) {
        let runs = case.leaves.is_some();
        assert_eq!(count(log, "box"), usize::from(!runs), "{}", case.name);
        assert_eq!(count(log, "request") == 1, !runs, "{}", case.name);
    }
}

/// The ticket's eighth difference: airView's wait starts as its read ends, and what it takes to work the
/// spectrum out is not added to it; one longer than the wait is only late.
#[test]
fn airview_waits_from_the_end_of_its_read() {
    let asked = |works: f64| {
        let antenna = hearing("nsssnsss", "r", [&[0.15], &[0.15]]);
        let mut stage = Stage::new(AT, Flavor::V8, antenna).unwrap();
        stage.works = works;
        stage.leaves_after(9.0);
        stage.runs(Session::read_airview).unwrap();
        let log = stage.log.take();
        ["GET /airviewdata.cgi", "GET /status.cgi"].map(|page| stage::asked(&log, page))
    };
    let near = |a: &[f64], b: &[f64]| {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    };
    let [spectra, statuses] = asked(0.0);
    assert!(spectra.len() > 10, "{spectra:?}");
    let [again, status_again] = asked(0.1);
    assert!(near(&spectra, &again), "{spectra:?} {again:?}");
    assert!(
        near(&statuses, &status_again),
        "{statuses:?} {status_again:?}"
    );
    let [late, _] = asked(1.0);
    assert!(
        near(&late[..2], &[spectra[0], spectra[0] + 0.15 + 1.0 + 0.15]),
        "{late:?}"
    );
}

/// What a survey shows, but its list: an empty one is a box.
fn survey_shows() -> Shows {
    Box::new(|what| match what {
        What::Progress(progress, _) => vec![json!(["info", progress.doing])],
        What::Data(Data::AccessPoints(found)) if found.is_empty() => {
            vec![json!(["box", null, tr("No scan results.", &[])])]
        }
        What::Data(Data::AccessPoints(found)) => vec![json!(["list", found])],
        What::Failure(failure) if failure.ends => {
            vec![json!(["box", null, failure.error.to_string()])]
        }
        what => other(what),
    })
}

/// E03-REQ-57.2, 57.7, 57.20 to 57.24.
#[test]
fn the_survey() {
    if outside("the_survey").unwrap() {
        return;
    }
    let status = || json_page(&json!({"made-up": 1}));
    let survey = |name: &str, status: (f64, Vec<u8>), reads: Vec<(f64, Vec<u8>)>| {
        let antenna = Antenna::default().with("GET /status.cgi", [status]);
        case(name, antenna.with("GET /survey.json.cgi", reads), None)
    };
    let (some, none) = ([-70, -60, 1, 0, -60, -90], || NONE.to_vec());
    let one = || scan(true, &[-70]);
    let cases = [
        survey(
            "over at the first",
            (0.3, status()),
            vec![(0.3, scan(false, &some))],
        ),
        survey(
            "over at the third",
            (0.3, status()),
            vec![
                (0.3, scan(true, &[])),
                (2.0, one()),
                (0.3, scan(false, &some)),
            ],
        ),
        survey("no status", (0.3, none()), vec![(0.3, one())]),
        survey("a bad status", (0.3, page_of(500)), vec![(0.3, one())]),
        survey(
            "no first read",
            (0.3, status()),
            vec![(0.3, page(500, "", "busy"))],
        ),
        survey(
            "two lost, one, three lost",
            (0.3, status()),
            vec![
                (0.3, one()),
                (0.3, none()),
                (0.3, page_of(500)),
                (0.3, scan(true, &some)),
                (0.3, none()),
                (0.3, none()),
                (0.3, page(500, "", "the third")),
            ],
        ),
        survey(
            "the third past its time",
            (0.3, status()),
            vec![(0.3, one()), (0.3, none()), (0.3, none()), (70.0, none())],
        ),
        survey(
            "the second past its time",
            (0.3, status()),
            vec![(0.3, scan(true, &some)), (0.3, none()), (70.0, none())],
        ),
        survey(
            "it never ends",
            (1.0, status()),
            vec![(0.1, scan(true, &some))],
        ),
        // (the read 60 ends 60 s after the scan started)
        survey(
            "a read that ends in time",
            (1.0, status()),
            vec![(0.0, one()), (0.5, scan(true, &some))],
        ),
        survey("nothing", (0.3, status()), vec![(0.3, scan(false, &[]))]),
        survey(
            "a last read that is lost",
            (0.3, status()),
            vec![(0.3, scan(true, &some)), (61.0, none())],
        ),
    ];
    let command = |_: &Case, session: &mut Session, asking: &Asking<'_>| session.survey(asking);
    let logs = both("survey", &cases, command, |_, _| survey_shows()).unwrap();
    let reads: Vec<usize> = logs.iter().map(|log| count(log, "request") - 1).collect();
    assert_eq!(reads, [1, 3, 0, 0, 1, 7, 4, 3, 101, 61, 1, 2]);
    let lists: Vec<usize> = logs.iter().map(|log| count(log, "list")).collect();
    assert_eq!(lists, [1, 1, 0, 0, 0, 0, 0, 1, 1, 1, 0, 1]);
}

/// E03-REQ-61 to 61.4.
#[test]
fn device_discovery() {
    if outside("device_discovery").unwrap() {
        return;
    }
    let answer = |devices: Value| json_page(&json!({ "devices": devices }));
    let device = |mac: &str, ip: &str, name: &str| json!({"hwaddr": mac, "ipv4": ip, "hostname": name, "product": "Rocket", "wmode": 3});
    let one = |name: &str| device("02:00:00:00:02:01", "192.0.2.30", name);
    let scans = [
        (0.5, answer(json!([one("old")]))),
        (
            1.0,
            answer(json!([
                device("02:00:00:00:02:02", "192.0.2.4", "b"),
                one("newer")
            ])),
        ),
        (
            5.0,
            answer(json!([one("newest"), "no device", {"ipv4": "192.0.2.100"}])),
        ),
    ];
    let page_of_scans = "POST /discovery.cgi";
    let mut cases = vec![case(
        "three scans",
        Antenna::default().with(page_of_scans, scans.clone()),
        None,
    )];
    for n in 0..3 {
        let mut scans = scans.clone();
        scans[n].1 = page(500, "", "busy");
        let antenna = Antenna::default().with(page_of_scans, scans);
        cases.push(case(format!("the scan {n} fails"), antenna, None));
    }
    let failing = ["one", "two", "three"].map(|text| (0.5, page(500, "", text)));
    let antenna = Antenna::default().with(page_of_scans, failing);
    cases.push(case("none works", antenna, None));
    // Which one is this antenna, out of order: by its address, by the MAC of its second interface, by
    // another of the device's addresses; and one with no MAC, and one at an address of the status.
    let status = json!({"interfaces": [
        {"ifname": "eth0", "hwaddr": "02:00:00:00:02:0a", "status": {"ipaddr": "192.0.2.77"}},
        {"ifname": "ath0", "hwaddr": "02:00:00:00:02:0b"},
        {"ifname": "br0"},
        "no interface",
    ]});
    let mut elsewhere = device("02:00:00:00:02:05", "192.0.2.9", "by another address");
    elsewhere["addresses"] = json!([{"ip": "192.0.2.8"}, {"ip": "127.0.0.160"}]);
    let found = json!([
        device("02:00:00:00:02:04", "192.0.2.200", "another one"),
        device("02:00:00:00:02:0B", "192.0.2.20", "by its second MAC"),
        device("02:00:00:00:02:0a", "192.0.2.21", "by its first MAC"),
        elsewhere,
        device("", "192.0.2.3", "with no MAC"),
        device(
            "02:00:00:00:02:06",
            "192.0.2.77",
            "at an address of the status"
        ),
        device("02:00:00:00:02:07", "127.0.0.160", "by its address"),
    ]);
    let antenna = Antenna::default().with(page_of_scans, [(0.5, answer(found))]);
    cases.push(case("marks", antenna, None).given(json!({ "status": status })));

    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        let status = case.given["status"].as_object().cloned();
        session.status = Arc::new(status.unwrap_or_default());
        session.discover(asking)
    };
    let shows = |_: &Case, _: &Arc<Mutex<bool>>| -> Shows {
        Box::new(|what| match what {
            What::Progress(progress, _) => vec![json!(["info", progress.doing])],
            What::Data(Data::Devices(devices)) => {
                let devices = devices
                    .iter()
                    .map(|device| json!([device.fields, device.this]));
                vec![json!(["list", devices.collect::<Vec<_>>()])]
            }
            what => other(what),
        })
    };
    let logs = both("discovery", &cases, command, shows).unwrap();
    assert_eq!(started(&logs[0]), [0.0, 0.5, 2.5]);
    // (the Python says the error before its list)
    assert_eq!(logs[4].last().unwrap()[0], "box");
    let marks = stage::only(&logs[5], "list")[0][1].clone();
    let marks: Vec<bool> = (marks.as_array().unwrap().iter())
        .map(|device| device[1] == true)
        .collect();
    assert_eq!(marks, [true, false, true, true, true, false, false]);
}

/// Ping's and traceroute's results so far, and the error that ended them, as a text.
type Table = fn(&Case, &[Arc<Fields>], Option<&str>) -> R<String>;

/// What ping and traceroute show: `screen` after each result, and `last` once they are over.
fn table_shows(case: &Case, screen: Table, last: Table) -> Shows {
    let (case, mut results) = (case.clone(), Vec::new());
    Box::new(move |what| {
        let ended = |results: &[Arc<Fields>], error: Option<&str>| {
            let text = last(&case, results, error).unwrap_or_else(|error| error);
            [json!(["over"]), json!(["box", null, text])]
        };
        match what {
            What::Reading(Reading {
                data: Data::Ping(so_far) | Data::Traceroute(so_far),
                ..
            }) => {
                results.clone_from(so_far);
                shown(screen(&case, &results, None))
            }
            What::Over => ended(&results, None).to_vec(),
            What::Failure(failure) if failure.ends => {
                let error = failure.error.to_string();
                let mut entries = shown(screen(&case, &results, Some(&error)));
                entries.extend(ended(&results, Some(&error)));
                entries
            }
            what => other(what),
        }
    })
}

/// A setting of the tool, of those that both programs get.
fn setting<'a>(case: &'a Case, name: &str) -> &'a str {
    case.given["settings"][name].as_str().unwrap_or_default()
}

/// E03-REQ-57.5, 57.7, 57.27, 57.28, 57.32.
#[test]
fn ping() {
    if outside("ping").unwrap() {
        return;
    }
    let pings = |ip: &str, count: i64, size: i64, replies: &[&str]| {
        let replies = replies.iter().map(|reply| match *reply {
            "" => NONE.to_vec(),
            reply => ok(reply),
        });
        let replies = std::iter::repeat(0.3).zip(replies);
        let antenna = Antenna::default().with("POST /pingtest_action.cgi", replies);
        let settings = json!({"ip": ip, "count": count, "size": size});
        case(format!("{count} to {ip}"), antenna, None).given(json!({ "settings": settings }))
    };
    let (good, other_good) = ("0|192.0.2.9|1.25|64", "0|gw.example|12|63");
    let cases = [
        pings("192.0.2.9", 1, 56, &[good]),
        pings(
            "192.0.2.10",
            3,
            1000,
            &[good, other_good, "0|192.0.2.9|0.5|64"],
        ),
        // (no reply, and another error of the antenna)
        pings("192.0.2.9", 4, 56, &[good, "-4|x", "-1|x", other_good]),
        pings("192.0.2.9", 5, 56, &[good, ""]),
        pings("192.0.2.9", 5, 56, &[""]),
    ];
    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        let settings = &case.given["settings"];
        session.tools.ping = Ping {
            ip: setting(case, "ip").to_owned(),
            count: settings["count"].as_i64().unwrap(),
            size: settings["size"].as_i64().unwrap(),
        };
        session.ping(asking)
    };
    let screen: Table = |case, replies, _| {
        let doing = tr("Pinging {ip}…", &[("ip", Arg::Str(setting(case, "ip")))]);
        Ok(format!("{doing}\n\n{}", pings_text(replies)?))
    };
    let last: Table = |_, replies, error| {
        let error = error.map(|error| format!("\n\n{}: {error}", tr("Error", &[])));
        Ok(pings_text(replies)? + &error.unwrap_or_default())
    };
    let shows = |case: &Case, _: &Arc<Mutex<bool>>| table_shows(case, screen, last);
    let logs = both("ping", &cases, command, shows).unwrap();
    assert_eq!(started(&logs[1]), [0.0, 0.5, 1.0]);
    let sent = logs.iter().map(|log| count(log, "request"));
    assert_eq!(sent.collect::<Vec<_>>(), [1, 3, 4, 2, 1]);
}

/// E03-REQ-57.5, 57.29 to 57.32.
#[test]
fn traceroute() {
    if outside("traceroute").unwrap() {
        return;
    }
    let hop = |n: i64, more: Value| {
        let mut hop = json!({"hop": n, "ip": format!("192.0.2.{n}"),
                             "hostname": format!("hop{n}.example"), "rtts": [1.5, 2, "3"]});
        for (name, value) in more.as_object().into_iter().flatten() {
            hop[name] = value.clone();
        }
        json_page(&hop)
    };
    let traces = |name: &str, resolve: bool, hops: Vec<Vec<u8>>| {
        let hops = std::iter::repeat(0.3).zip(hops);
        let antenna = Antenna::default().with("POST /api/traceroute", hops);
        let settings = json!({"host": "far.example", "resolve": resolve});
        case(name, antenna, None).given(json!({ "settings": settings }))
    };
    let four = || {
        vec![
            hop(1, json!({"target_ip": "192.0.2.90"})),
            hop(2, json!({"timeout": true, "target_ip": "192.0.2.91"})),
            hop(3, json!({"target_ip": "192.0.2.92", "last_hop": false})),
            hop(4, json!({"ip": "192.0.2.92", "last_hop": 0})),
            hop(5, json!({"last_hop": true})),
        ]
    };
    let error = |error: Value| hop(3, json!({ "error": error }));
    let last = |more: Value| vec![hop(1, json!({})), hop(2, more)];
    let cases = [
        traces("four hops", false, four()),
        traces("four hops with names", true, four()),
        traces(
            "no reply of the last",
            false,
            last(json!({"timeout": 1, "last_hop": true})),
        ),
        traces("a last of 1", false, last(json!({"last_hop": 1}))),
        traces("it never ends", false, vec![hop(1, json!({}))]),
        traces(
            "an error at first",
            false,
            vec![error("no such host".into())],
        ),
        traces(
            "an error at the third",
            false,
            vec![
                hop(1, json!({})),
                hop(2, json!({})),
                error(json!(["odd", 1])),
            ],
        ),
        traces(
            "no error",
            false,
            vec![
                error("".into()),
                error(Value::Null),
                hop(3, json!({"last_hop": true})),
            ],
        ),
        traces("a lost one", false, vec![hop(1, json!({})), NONE.to_vec()]),
        traces("the first one lost", false, vec![NONE.to_vec()]),
    ];
    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        session.tools.traceroute = Traceroute {
            host: setting(case, "host").to_owned(),
            resolve: case.given["settings"]["resolve"] == true,
        };
        session.traceroute(asking)
    };
    let screen: Table = |case, rows, error| {
        let doing = [("host", Arg::Str(setting(case, "host")))];
        let doing = tr("Tracing the way to {host}…", &doing);
        Ok(format!("{doing}\n\n{}", hops_text(rows, error)?))
    };
    let last: Table = |_, rows, error| hops_text(rows, error);
    let shows = |case: &Case, _: &Arc<Mutex<bool>>| table_shows(case, screen, last);
    let logs = both("traceroute", &cases, command, shows).unwrap();
    let sent = logs.iter().map(|log| count(log, "request"));
    assert_eq!(sent.collect::<Vec<_>>(), [5, 5, 2, 2, 30, 1, 3, 3, 2, 1]);
    let asked = stage::only(&logs[0], "request");
    let forms = asked.iter().filter_map(|entry| entry[3].as_str());
    let targets = forms.map(|form| field(&format!("?{form}"), "target").to_owned());
    let expected = [
        "far.example",
        "192.0.2.90",
        "192.0.2.90",
        "192.0.2.92",
        "192.0.2.92",
    ];
    assert_eq!(targets.collect::<Vec<_>>(), expected);
}

/// The settings of a speed test, as the Python has them.
fn testing(direction: &str, port: &str, duration: i64) -> Value {
    json!({"settings": {"ip": "192.0.2.50", "port": port, "user": "ubnt", "direction": direction,
                        "password": "made-up&ñ other", "duration": duration, "remember": false}})
}

/// `remote` and `start`, taken.
fn taken() -> Vec<u8> {
    ok(r#"{"status": 0}"#)
}

/// The figures of a test that goes on.
fn going(seconds: i64) -> Vec<u8> {
    numbered(figures(json!(9), json!(seconds)))
}

fn over() -> Vec<u8> {
    numbered(figures(json!(10), json!(3)))
}

/// The figures of another test, in that state.
fn of_another(state: i64) -> Vec<u8> {
    let text = String::from_utf8_lossy(&figures(json!(state), json!(3))).into_owned();
    // (as long as what it replaces: the answer has said its length)
    let text = text.replace(&format!("\"{TICKET}\""), "1000000000");
    text.into_bytes()
}

/// `remote` and `start` taken, and those answers: each request takes a quarter of a second.
fn started_with(answers: Vec<Vec<u8>>) -> Vec<(f64, Vec<u8>)> {
    brief([vec![taken(), taken()], answers].concat())
}

fn brief(answers: Vec<Vec<u8>>) -> Vec<(f64, Vec<u8>)> {
    answers.into_iter().map(|answer| (0.25, answer)).collect()
}

/// A speed test with those answers, and pings of 3, 1.5 and 2 ms.
fn tested(name: &str, answers: Vec<(f64, Vec<u8>)>, leaves: Option<f64>) -> Case {
    let antenna = Antenna::default().with("GET /sptest_action.cgi", answers);
    let test = case(name, antenna, leaves).given(testing("dx", "80", 10));
    test.pinging(["3", "1.5", "2"].map(|ms| format!("0|192.0.2.50|{ms}|64")))
}

impl Case {
    /// With those replies to the pings that go beside it.
    fn pinging(mut self, replies: [String; 3]) -> Self {
        let pings = "POST /pingtest_action.cgi";
        self.antenna = self.antenna.with_beside(pings, replies.map(ok));
        self
    }
}

/// Speed tests that are not stopped.
fn tests_over() -> Vec<Case> {
    let mut cases = Vec::new();
    let usual = || started_with(vec![going(1), going(2), over()]);
    for direction in ["dx", "rx", "tx"] {
        let to = testing(direction, "8080", 10);
        cases.push(tested(&format!("in {direction}"), usual(), None).given(to));
    }
    // Not started, or with a `status` of 0 as a text.
    let bad = [
        NONE.to_vec(),
        page_of(400),
        ok(r#"{"status": 1, "message": "no such login"}"#),
        ok(r#"{"status": 1}"#),
        ok("{}"),
    ];
    for bad in bad {
        cases.push(tested("no remote", brief(vec![bad.clone()]), None));
        cases.push(tested("no start", brief(vec![taken(), bad]), None));
    }
    let as_text = || ok(r#"{"status": "0"}"#);
    let answers = vec![as_text(), as_text(), going(1), over()];
    cases.push(tested("a status as a text", brief(answers), None));
    // Its figures.
    let answers = vec![
        NONE.to_vec(),
        of_another(9),
        figures(json!(9), json!(1)),
        NONE.to_vec(),
        page_of(500),
        going(2),
        going(11),
    ];
    cases.push(tested("its figures", started_with(answers), None));
    // Its end: a state of 10, also with the user gone meanwhile; the time asked for.
    cases.push(tested("over at once", started_with(vec![over()]), None));
    let answers = started_with(vec![going(1), over()]);
    cases.push(tested("over as it is stopped", answers, Some(1.35)));
    for seconds in [json!(10), json!("10")] {
        let answers = vec![going(9), numbered(figures(json!(9), seconds))];
        cases.push(tested("its time", started_with(answers), None));
    }
    // The shortest ping.
    let good = |ms: &str| format!("0|192.0.2.50|{ms}|64");
    let pings = [
        ["-4|x".to_owned(), good("7.25"), good("8")],
        [good("3"), good("0"), good("2")],
        [good("0"), good("0"), good("0")],
    ];
    let pinging = pings.map(|pings| tested("pings", usual(), None).pinging(pings));
    cases.into_iter().chain(pinging).collect()
}

/// Speed tests that go on until the user stops them: before their time, with another's end, and with no
/// answer, however long that takes; in a pause, and during a request.
fn tests_stopped() -> Vec<Case> {
    let mut slow = started_with(vec![going(1), NONE.to_vec(), going(2)]);
    slow[3].0 = 200.0;
    let answers = || started_with(vec![going(1), going(2), taken()]);
    let mut brief_stop = answers();
    brief_stop[4].0 = 0.2;
    let nine = started_with(vec![going(9)]);
    let another = started_with(vec![of_another(10)]);
    vec![
        tested("before its time", nine, Some(20.0)),
        tested("another one's end", another, Some(5.0)),
        tested("no answer for long", slow, Some(203.0)),
        tested("stopped in a pause", answers(), Some(1.0)),
        tested("stopped in a read", answers(), Some(1.35)),
        tested("a stop of 0.2 s", brief_stop, Some(1.35)),
    ]
}

/// What the Python's screen and its boxes show of a speed test. They have no ping until the first
/// pause: those that go beside it may be late.
fn speed_shows(slept: &Arc<Mutex<bool>>) -> Shows {
    let slept = Arc::clone(slept);
    Box::new(move |what| {
        let text = |figures: &Figures, stage: &'static str| -> R<String> {
            let text = figures_text(figures, &tr(stage, &[]))?;
            let slept = *locked(&slept);
            let lines = text.split('\n').enumerate();
            let lines = lines.filter(|(i, _)| slept || *i != 1);
            Ok(lines.map(|(_, line)| line).collect::<Vec<_>>().join("\n"))
        };
        match what {
            What::Reading(Reading {
                data: Data::SpeedTest(figures),
                ..
            }) => {
                let stops = tr("Any key stops it.", &[]);
                shown(text(figures, "Started").map(|text| format!("{text}\n\n{stops}")))
            }
            // (its interface keeps the last figures: the Python's screen has another time alone)
            What::Failure(failure) if !failure.ends => vec![json!(["shown", null])],
            What::Failure(failure) => {
                let text = format!("{}: {}", tr("Error", &[]), failure.error);
                vec![json!(["box", null, text])]
            }
            What::Over => vec![json!(["over"])],
            What::Data(Data::SpeedTest(figures)) => {
                let text = text(figures, "Finished").unwrap_or_else(|error| error);
                vec![json!(["box", null, text])]
            }
            what => other(what),
        }
    })
}

/// E03-REQ-57.4, 57.33 to 57.37, 57.40, 64, 64.1.
#[test]
fn the_speed_test() {
    if outside("the_speed_test").unwrap() {
        return;
    }
    let (over, stopped) = (tests_over(), tests_stopped());
    let stops = [vec![false; over.len()], vec![true; stopped.len()]].concat();
    let cases = [over, stopped].concat();
    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        let settings = &case.given["settings"];
        let text = |name| setting(case, name).to_owned();
        session.tools.speed_test = SpeedTest {
            ip: text("ip"),
            port: text("port"),
            user: text("user"),
            password: text("password"),
            direction: text("direction"),
            duration: settings["duration"].as_i64().unwrap(),
            remember: false,
        };
        session.speed_test(asking)
    };
    let logs = both("speed test", &cases, command, |_, slept| speed_shows(slept)).unwrap();
    for ((log, case), stops) in logs.iter().zip(&cases).zip(stops) {
        assert_eq!(count(log, "beside"), 3, "{}", case.name);
        // (its stop, once and last)
        let sent = stage::only(log, "request");
        let at = sent.iter().position(is_stop);
        assert_eq!(at, stops.then(|| sent.len() - 1), "{}", case.name);
    }
}

/// Whether a request is a speed test's stop.
fn is_stop(entry: &Value) -> bool {
    let line = entry[2].as_str();
    line.is_some_and(|line| field(line, "action") == "stop")
}

/// E03-REQ-67.3, 67.4.
#[test]
fn not_reached() {
    if outside("not_reached").unwrap() {
        return;
    }
    // (a web on 443, at the host whose other port has none)
    let there = Web::start("127.0.0.162:443", |_| Vec::new()).unwrap();
    let to = [
        "127.0.0.163",
        "http://127.0.0.162:8081",
        "http://[",
        "",
        "127.0.0.162:70000",
    ];
    let cases = to.map(|to| case(to, Antenna::default(), None).given(json!({ "to": to })));
    let command = |case: &Case, session: &mut Session, asking: &Asking<'_>| {
        let end = session.switch_to(case.given["to"].as_str().unwrap(), asking);
        assert_eq!(end, End::Stay);
        Ok(())
    };
    let shows = |_: &Case, _: &Arc<Mutex<bool>>| -> Shows {
        Box::new(|what| match what {
            // (its notice is written as it is answered)
            What::Question(_) => Vec::new(),
            what => other(what),
        })
    };
    let logs = both("switch", &cases, command, shows).unwrap();
    for (log, to) in logs.iter().zip(to) {
        assert_eq!((log.len(), &log[0][0]), (1, &json!("box")), "{to}");
    }
    assert!(there.got().unwrap().iter().all(Vec::is_empty));
}
