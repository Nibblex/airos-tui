//! The stations' section (E03-REQ-121 to 121.2, 123 to 123.21, 137.9 to 137.11, 140 to 140.5, 141.4,
//! 141.5): as the program shows it, whose session a script of the test runs, on a clock of the test; its
//! list and each station's page beside the Python's `stations_menu` and `station_text`. What it asks the
//! antenna for, and when, is `live.rs`'. Every value that a test writes is made up.

mod real;
mod screens;
mod stage;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use airos_tui::ui::text::{width, wrap};
use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::Data;
use airos_tui_flows::look::{is_ap, listed};
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_testing::{Rng, made_station, made_status, python, real_status, with};
use ratatui::crossterm::event::{Event, KeyCode};
use real::{Line, content_of, fields, focused, in_front, panel, signal, snapshot};
use screens::{DARK, Drawn, every, speaking, spoken};
use serde_json::{Value, json};
use stage::{Loop, R, told};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const DOWN: KeyCode = KeyCode::Down;

/// Its place in the panel.
const STATIONS: usize = 1;
const READING: &str = "Reading the stations…";
const AGAIN: &str = "Read them again";

fn mac(n: usize) -> String {
    format!("02:00:00:00:02:{n:02}")
}

/// The station `n`, with that name.
fn station(n: usize, name: &str) -> Value {
    let ip = format!("192.0.2.{}", 10 + n);
    let mut station = with(&made_station(), json!({"mac": mac(n), "lastip": ip}));
    station["remote"]["hostname"] = name.into();
    station
}

/// The status of an access point with stations of those names, from the number 1 on.
fn access_point(names: &[&str]) -> Value {
    let stations = names.iter().zip(1..).map(|(name, n)| station(n, name));
    made_status("ap-ptmp", &stations.collect::<Vec<_>>())
}

/// What the flow gives of those two status, `seconds` apart, the second one asked at `when`.
fn list(first: &Value, second: &Value, seconds: f64, when: f64) -> Result<What, String> {
    let before = listed(&fields(first), &BTreeMap::new(), 0.0)?;
    let before = before
        .into_iter()
        .map(|of| (of.station.mac, of.station.bytes));
    let second = fields(second);
    Ok(What::Data(Data::Stations {
        stations: listed(&second, &before.collect(), seconds)?,
        is_ap: is_ap(&second)?,
        when,
    }))
}

/// The command under way reads that list, asked `ago` seconds before now, and ends.
fn gives(on: &mut Loop, status: &Value, ago: f64) -> R<()> {
    let when = on.now() - ago;
    on.goes(READING)?;
    on.flows.sends(list(status, status, 1.0, when)?)?;
    on.flows.ends(End::Stay)?;
    on.bench.until_shown(&tr(READING, &[]), false)
}

/// Enters the section from the panel, and reads that.
fn reads(on: &mut Loop, status: &Value) -> R<()> {
    on.enters(STATIONS)?;
    gives(on, status, 0.0)
}

/// "Read them again", which reads that.
fn again(on: &mut Loop, status: &Value) -> R<()> {
    asks_again(on)?;
    gives(on, status, 0.0)
}

fn asks_again(on: &mut Loop) -> R<()> {
    let before = on.flows.ran().len();
    on.bench.presses(&[KeyCode::End, ENTER])?;
    stage::patiently("it", || on.flows.ran().len() > before)
}

/// Whether the focus is in the panel.
fn is_in_panel(on: &Loop) -> bool {
    on.bench.keys().contains(&tr("section", &[])) && focused(&on.bench.shown()).is_empty()
}

/// The first heading of its content, without its rule.
fn heading(on: &Loop) -> String {
    let content = content_of(&on.bench.checked());
    let first = content.first().cloned().unwrap_or_default();
    first.trim_matches(['─', ' ', '█', '░']).to_owned()
}

/// E03-REQ-121 to 121.2, 121.1: the sections of each airOS, and the stations' name as the status read on
/// connecting says it, whatever comes later.
#[test]
fn each_airos_has_its_sections() {
    for language in ["en", "es"] {
        let _turn = speaking(language);
        for (mode, is_ap) in [
            (json!("ap-ptmp"), true),
            (json!("ap-ptp"), true),
            (json!("ap"), true),
            (json!("master"), true),
            (json!("sta-ptmp"), false),
            (json!("sta-ptp"), false),
            (json!("sta"), false),
            (json!("made-up"), false),
            (json!(null), false),
        ] {
            let mut status = access_point(&["shed"]);
            status["wireless"]["mode"] = mode.clone();
            let its = tr(if is_ap { "Stations" } else { "Access point" }, &[]);
            let names = [
                tr("Status", &[]),
                its.clone(),
                tr("Graphs", &[]),
                tr("Alignment", &[]),
                "airView".to_owned(),
                String::new(),
            ];
            let program = tr("Program", &[]);
            let on = Line::default().session("panel-8", &status, Flavor::V8);
            let mut on = on.unwrap();
            let expected = [&names[..], std::slice::from_ref(&program)].concat();
            assert_eq!(panel(&on.bench.checked()), expected, "{mode}");
            // (a list of another mode has another sentence, under the same name)
            let another = made_status(if is_ap { "sta-ptmp" } else { "ap" }, &[station(1, "shed")]);
            reads(&mut on, &another).unwrap();
            assert_eq!(panel(&on.bench.checked()), expected, "{mode}");
            assert!(heading(&on).starts_with(&format!("{its} · ")), "{mode}");

            let on = Line::default().session("panel-6", &status, Flavor::V6);
            let aligns = tr("Alignment", &[]);
            let expected = [tr("Status", &[]), aligns, String::new(), program.clone()];
            assert_eq!(panel(&on.unwrap().bench.checked()), expected, "{mode}");
        }
    }
}

/// E03-REQ-120.5, 123.6, 123.15, 124.17: beside the panel, with no list yet, the sentence that it has
/// inside, with the number of the session's last status; and nothing is asked.
#[test]
fn before_its_first_reading() {
    let _turn = speaking("en");
    let several = "station(s) connected. Choose one to see its data.";
    let one = "The access point this station is connected to.";
    let none = "Not connected to an access point.";
    let of = |mode: &str, count: usize| {
        let stations: Vec<Value> = (1..=count).map(|n| station(n, "shed")).collect();
        made_status(mode, &stations)
    };
    for (status, name, sentence) in [
        (
            of("ap-ptmp", 0),
            "Stations",
            "No station is connected.".to_owned(),
        ),
        (of("ap-ptmp", 1), "Stations", format!("1 {several}")),
        (of("ap-ptmp", 3), "Stations", format!("3 {several}")),
        (of("sta-ptmp", 1), "Access point", one.to_owned()),
        (of("sta-ptmp", 0), "Access point", none.to_owned()),
    ] {
        let on = Line::default().session("before", &status, Flavor::V8);
        let mut on = on.unwrap();
        for _ in 0..2 {
            on.bench.press(DOWN).unwrap();
            for _ in 0..5 {
                on.goes_by(1.0).unwrap();
            }
            let content = content_of(&on.bench.checked());
            assert!(
                content[0].starts_with(&format!("─ {name} ─")),
                "{content:#?}"
            );
            let text = content[1..].join(" ");
            let text: Vec<&str> = text.split_whitespace().collect();
            assert_eq!(text.join(" "), sentence, "{content:#?}");
            assert!(!on.has("kick") && !on.has("reconnect"));
            assert_eq!(signal(&on.bench.shown()), "");
            on.bench.press(DOWN).unwrap();
            assert!(on.has("Graphs: capacity, throughput and latency, live"));
            on.bench.press(DOWN).unwrap();
            assert!(!on.has(" ago "));
            on.bench.presses(&[KeyCode::Up; 3]).unwrap();
        }
        assert_eq!(on.flows.ran().len(), 2); // (the connection, and Status)
    }

    // The stations of the last status, which Status read.
    let on = Line::default().session("before-status", &of("ap-ptmp", 1), Flavor::V8);
    let mut on = on.unwrap();
    on.enters(0).unwrap();
    let last = snapshot(&of("ap-ptmp", 3), on.now());
    on.flows.sends(What::Snapshot(last)).unwrap();
    on.goes_back().unwrap();
    on.bench.press(DOWN).unwrap();
    assert!(on.has(&format!("3 {several}")));
    // (what is no station does not count; one of another mode has that one's sentence; and one that cannot
    // be counted has none)
    let mut with_another = of("ap-ptmp", 2);
    let stations = with_another["wireless"]["sta"].as_array_mut().unwrap();
    stations.push(json!("made-up"));
    for (status, sentence) in [
        (with_another, format!("2 {several}")),
        (of("sta-ptmp", 1), one.to_owned()),
        (
            json!({"wireless": ["made-up"]}),
            "No station is connected.".to_owned(),
        ),
    ] {
        on.bench.press(KeyCode::Up).unwrap();
        on.enters(0).unwrap();
        let last = snapshot(&status, on.now());
        on.flows.sends(What::Snapshot(last)).unwrap();
        on.goes_back().unwrap();
        on.bench.press(DOWN).unwrap();
        assert!(on.has(&sentence), "{sentence}");
        assert!(heading(&on).starts_with("Stations"), "{sentence}");
    }
}

/// E03-REQ-123.2, 137.9: "Reading the stations…" over the sentence, and then over the last list; and the bar
/// with no signal, whatever it shows.
#[test]
fn it_reads_over_what_there_is() {
    let _turn = speaking("en");
    let status = access_point(&["shed", "tower", "barn"]);
    let on = Line::default().session("over", &status, Flavor::V8);
    let mut on = on.unwrap();
    on.enters(STATIONS).unwrap();
    assert_eq!(on.flows.ran().last().unwrap(), "enter Stations");
    on.goes(READING).unwrap();
    assert!(on.has(READING) && on.has("3 station(s) connected."));
    assert_eq!(signal(&on.bench.checked()), "");
    gives(&mut on, &status, 0.0).unwrap();
    assert!(on.has("shed") && on.has(AGAIN));
    assert_eq!(signal(&on.bench.checked()), "");
    on.bench.press(ENTER).unwrap();
    assert!(on.has("Device Name"));
    assert_eq!(signal(&on.bench.checked()), "");
    on.bench.press(ESC).unwrap();
    asks_again(&mut on).unwrap();
    on.goes(READING).unwrap();
    let shown = on.bench.checked();
    assert!(shown.has(READING) && shown.has("─ Stations · 0 s ago ─"));
    assert_eq!(signal(&shown), "");
    assert_eq!(on.flows.ran().len(), 4);
}

/// What ends a reading with no list, and what is told of it: nothing if the user stopped it.
fn failures() -> [(End, Option<[&'static str; 2]>); 7] {
    let auth = |which| Error::Auth {
        message: "The made-up device said no.".to_owned(),
        detail: String::new(),
        which,
    };
    let answer = |text: &str| End::Failed(Error::AirOS(text.to_owned()));
    let silence = Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    };
    let slip = Error::Bug {
        class: "AttributeError".to_owned(),
        message: "'list' object has no attribute 'get'".to_owned(),
    };
    let denied = Some(["Access denied", "The made-up device said no."]);
    [
        (End::Stay, None),
        (
            answer("The made-up device says 500."),
            Some(["Error", "says 500."]),
        ),
        (answer("It is no JSON."), Some(["Error", "It is no JSON."])),
        (End::Failed(silence), Some(["Error", "made-up silence"])),
        (End::Failed(auth(Refusal::Refused)), denied),
        (End::Failed(auth(Refusal::Rejected)), denied),
        (
            End::Failed(slip),
            Some(["Unexpected error", "last-error.txt"]),
        ),
    ]
}

/// E03-REQ-123.3 to 123.5, 123.14, 137.10, 137.11: a reading that ends with no list: with none from before,
/// the panel has the focus; else the list is as it was, with its age and its focus; and what went wrong is
/// told once.
#[test]
fn a_reading_with_no_list() {
    let _turn = speaking("en");
    let status = access_point(&["shed", "tower", "barn", "mill"]);
    for (end, says) in failures() {
        for with_one in [false, true] {
            let what = format!("{end:?}, {with_one}");
            let on = Line::default().session("no-list", &status, Flavor::V8);
            let mut on = on.unwrap();
            on.enters(STATIONS).unwrap();
            if with_one {
                gives(&mut on, &status, 0.0).unwrap();
                on.bench.presses(&[DOWN, DOWN]).unwrap();
                on.goes_by(30.0).unwrap();
                // (entered again: "Read them again" would have the focus)
                on.bench.press(ESC).unwrap();
                on.enters(STATIONS).unwrap();
            }
            on.goes(READING).unwrap();
            on.flows.ends(end.clone()).unwrap();
            on.bench.until_shown(READING, false).unwrap();
            if let Some(says) = says {
                assert!(says.iter().all(|text| on.has(text)), "{what}");
                on.bench.press(ENTER).unwrap();
            }
            assert!(!on.has("Got it") && !on.has("Unexpected error"), "{what}");
            assert_eq!(is_in_panel(&on), !with_one, "{what}");
            if with_one {
                assert_eq!(heading(&on), "Stations · 30 s ago", "{what}");
                assert!(focused(&on.bench.shown()).starts_with("barn  "), "{what}");
            } else {
                assert!(
                    on.has("4 station(s) connected.") && !on.has(AGAIN),
                    "{what}"
                );
                // (it can be entered again)
                reads(&mut on, &status).unwrap();
                assert!(focused(&on.bench.shown()).starts_with("shed  "), "{what}");
            }
            assert_eq!(on.flows.ran().len(), 4, "{what}");
        }
    }
}

/// E03-REQ-123.6: another session starts with no list, with another antenna and with the same one.
#[test]
fn another_session_starts_with_no_list() {
    let _turn = speaking("en");
    let status = access_point(&["shed", "tower"]);
    let on = Line::default().session("sessions", &status, Flavor::V8);
    let mut on = on.unwrap();
    for (next, sentence) in [
        (status.clone(), "2 station(s) connected."),
        (access_point(&["other"]), "1 station(s) connected."),
    ] {
        reads(&mut on, &status).unwrap();
        on.bench.press(ESC).unwrap();
        assert!(on.has("shed") && on.has("─ Stations · 0 s ago ─"));
        on.disconnects().unwrap();
        on.begins(&next, Flavor::V8).unwrap();
        on.bench.press(DOWN).unwrap();
        assert!(on.has(sentence) && on.has("─ Stations ──"));
        for gone in ["shed", " ago", AGAIN, "MAC"] {
            assert!(!on.has(gone), "{gone}: {:#?}", on.bench.shown().rows());
        }
    }
}

/// E03-REQ-123.11, 123.12: which row has the focus after each reading.
#[test]
fn the_focus_after_each_reading() {
    let _turn = speaking("en");
    let three = access_point(&["shed", "tower", "barn"]);
    let none = access_point(&[]);
    let row = |on: &Loop| {
        let row = focused(&on.bench.shown());
        row.split("  ").next().unwrap_or_default().to_owned()
    };
    let session = || {
        Line::default()
            .session("focus", &three, Flavor::V8)
            .unwrap()
    };
    // With none from before: the first station, or the last row.
    for (status, first) in [(&three, "shed"), (&none, AGAIN)] {
        let mut on = session();
        reads(&mut on, status).unwrap();
        assert_eq!(row(&on), first);
    }
    // The second one, left and entered again, with the same ones, in another order and without it.
    let stations = |all: &[usize]| {
        let names = ["", "shed", "tower", "barn"];
        let all = all.iter().map(|n| station(*n, names[*n]));
        made_status("ap-ptmp", &all.collect::<Vec<_>>())
    };
    let mut on = session();
    reads(&mut on, &three).unwrap();
    on.bench.press(DOWN).unwrap();
    for (all, expected) in [
        (&[1, 2, 3][..], "tower"),
        (&[3, 1, 2], "tower"),
        (&[3, 1], "barn"),
        // (the last list has the first one: that is the row of this session now)
        (&[1, 2, 3], "barn"),
    ] {
        on.bench.press(ESC).unwrap();
        assert_eq!(row(&on), "");
        reads(&mut on, &stations(all)).unwrap();
        assert_eq!(row(&on), expected, "{all:?}");
    }
    // "Read them again" keeps it, however many there are.
    let mut on = session();
    reads(&mut on, &three).unwrap();
    for status in [&three, &stations(&[1]), &none, &three] {
        again(&mut on, status).unwrap();
        assert_eq!(row(&on), AGAIN);
    }
    // Several with no MAC are the same one.
    let [mut second, mut third] = [station(2, "tower"), station(3, "barn")];
    (second["mac"], third["mac"]) = (json!(""), json!(""));
    let nobody = made_status("ap-ptmp", &[station(1, "shed"), second, third]);
    let mut on = session();
    reads(&mut on, &nobody).unwrap();
    on.bench.presses(&[DOWN, DOWN]).unwrap();
    assert_eq!(row(&on), "barn");
    on.bench.press(ESC).unwrap();
    reads(&mut on, &nobody).unwrap();
    assert_eq!(row(&on), "tower");
}

/// E03-REQ-120.6, 123.13, 123.14, 123.17: the age of the second status in the list, in a station's page and
/// beside the panel, on the clock.
#[test]
fn it_says_how_old_its_list_is() {
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let ages = match language {
            "en" => ["0 s ago", "2 s ago", "59 s ago", "1 min ago"],
            _ => ["hace 0 s", "hace 2 s", "hace 59 s", "hace 1 min"],
        };
        let its = tr("Stations", &[]);
        let status = access_point(&["shed", ""]);
        // (one that takes 2 s says it as it comes; and a whole second at a time)
        for (ago, passes, age) in [
            (0.0, 0.0, ages[0]),
            (2.0, 0.0, ages[1]),
            (0.0, 59.0, ages[2]),
            (2.0, 57.9, ages[2]),
            (0.0, 60.0, ages[3]),
        ] {
            let on = Line::default().session("age", &status, Flavor::V8);
            let mut on = on.unwrap();
            on.enters(STATIONS).unwrap();
            gives(&mut on, &status, ago).unwrap();
            assert_eq!(on.flows.ran().len(), 3);
            on.goes_by(passes).unwrap();
            assert_eq!(heading(&on), format!("{its} · {age}"));
            // A station's page: with its name, and with its MAC if it has none.
            let second = mac(2);
            for name in ["shed", second.as_str()] {
                on.bench.press(ENTER).unwrap();
                assert_eq!(heading(&on), format!("{its} · {name} · {age}"));
                on.bench.presses(&[ESC, DOWN]).unwrap();
            }
            on.bench.press(ESC).unwrap();
            assert_eq!(heading(&on), format!("{its} · {age}"));
            assert!(is_in_panel(&on) && on.has(&tr(AGAIN, &[])) && on.has("shed"));
            // (and after another section)
            on.bench
                .presses(&[DOWN, DOWN, KeyCode::Up, KeyCode::Up])
                .unwrap();
            assert_eq!(heading(&on), format!("{its} · {age}"));
            assert!(is_in_panel(&on) && on.has("shed"));
        }
        // It changes as the time goes by, in each place, and draws once for it.
        let on = Line::default().session("age-goes", &status, Flavor::V8);
        let mut on = on.unwrap();
        reads(&mut on, &status).unwrap();
        // (that its command ended draws too)
        for _ in 0..20 {
            on.bench.turn().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        for (keys, sees) in [(&[][..], ""), (&[ENTER], "shed · "), (&[ESC, ESC], "")] {
            on.bench.presses(keys).unwrap();
            let before = heading(&on);
            on.bench.drawn();
            on.goes_by(0.4).unwrap();
            assert_eq!((heading(&on), on.bench.drawn()), (before.clone(), 0));
            on.goes_by(0.6).unwrap();
            assert_ne!(heading(&on), before);
            assert_eq!(on.bench.drawn(), 1);
            assert!(heading(&on).starts_with(&format!("{its} · {sees}")));
        }
    }
}

/// E03-REQ-123.16, 123.18, 123.19: a station's page and the way back, with Esc and with ←, the focus on
/// that station; nothing is asked. A page that does not fit scrolls.
#[test]
fn a_station_and_back() {
    let names = ["shed", "tower", "barn", "mill", "house"];
    every(|case| {
        let status = access_point(&names);
        let on = Line::default()
            .of(case)
            .session("page", &status, Flavor::V8);
        let mut on = on.unwrap();
        reads(&mut on, &status).unwrap();
        on.bench.presses(&[DOWN, DOWN]).unwrap();
        for back in [ESC, KeyCode::Left] {
            on.bench.press(ENTER).unwrap();
            let shown = on.bench.checked();
            let its = tr("Stations", &[]);
            let ago = spoken(case, "0 s ago", "hace 0 s");
            assert_eq!(heading(&on), format!("{its} · barn · {ago}"));
            assert!(shown.has(&tr("Device Name", &[])) && !shown.has("tower"));
            assert!(!shown.has(&tr(AGAIN, &[])));
            on.bench.press(KeyCode::End).unwrap();
            let shown = on.bench.checked();
            let last = shown.find(&tr("Connection Time", &[]));
            let wireless = shown.find(&tr("Cable Length", &[]));
            assert!(last.is_some() || wireless.is_some(), "{:#?}", shown.rows());
            assert!(
                on.bench
                    .keys()
                    .contains(&spoken(case, "Esc back", "Esc volver"))
            );
            on.bench.press(KeyCode::Char('x')).unwrap();
            on.bench.press(ENTER).unwrap(); // (nothing there takes them)
            on.bench.press(back).unwrap();
            let shown = on.bench.checked();
            assert!(focused(&shown).starts_with("barn  "), "{:#?}", shown.rows());
            assert_eq!(heading(&on), format!("{its} · {ago}"));
        }
        on.bench.press(ESC).unwrap();
        assert_eq!(on.flows.ran().len(), 3);
        // Left from a page, with Tab in a small window, it is the list again.
        if case.size.0 < 80 {
            on.enters(STATIONS).unwrap();
            on.bench.presses(&[ENTER, KeyCode::Tab]).unwrap();
            on.bench.press(KeyCode::Tab).unwrap();
            assert!(on.bench.checked().has(&tr(AGAIN, &[])));
        }
    });
}

// -- beside the Python ---------------------------------------------------------------------------

/// What `stations_menu` shows of two status, those seconds apart, but for what kicks and reconnects; and
/// `station_text` of each of its rows.
const MENU: &str = r#"
from types import SimpleNamespace
from airos_tui.core.i18n import set_language
from airos_tui.screens import stations

class UI:
    def infobox(self, *args):
        pass
    def menu(self, title, text, items, **options):
        self.shown = [title, text, [label for tag, label in items if tag not in ("k", "r")]]

class App(stations.StationsScreens):
    def _read_stations(self, title):
        self.rows = super()._read_stations(title)
        return self.rows

language, *cases = lines()
set_language(language)
for first, second, seconds in cases:
    app, both, times = App(), iter([given(first), given(second)]), iter([0.0, seconds])
    app.ui, app.status = UI(), given(first)
    app.dev = SimpleNamespace(flavor="v8", status=lambda: next(both))
    stations.time = SimpleNamespace(sleep=lambda _: None, monotonic=lambda: next(times))
    app.stations_menu()
    say([app.ui.shown, [stations.station_text(row) for row in app.rows]])
say(None)
"#;

/// The statuses with stations of the repository's fixtures.
fn fixtures() -> R<Vec<Value>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/python-airos");
    let mut files = Vec::new();
    for file in told(fs::read_dir(folder))? {
        files.push(told(file)?.path());
    }
    files.retain(|file| file.extension().is_some_and(|end| end == "json"));
    files.sort();
    let read = |file: &_| told(serde_json::from_str(&told(fs::read_to_string(file))?));
    let mut out = files.iter().map(read).collect::<R<Vec<Value>>>()?;
    out.push(real_status());
    let has_stations = |status: &Value| {
        let stations = status["wireless"]["sta"].as_array();
        stations.is_some_and(|stations| !stations.is_empty())
    };
    out.retain(has_stations);
    Ok(out)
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
        _ => value.clone(),
    }
}

/// Another status with the same stations, whose counters grew, went back, or are not there.
fn later(status: &Value, rng: &mut Rng) -> Value {
    let mut later = status.clone();
    let all = later["wireless"]["sta"].as_array_mut();
    for station in all.into_iter().flatten() {
        let kind = rng.below(5);
        for key in ["rx_bytes", "tx_bytes"] {
            let more = [0, 125, 40_000, 9_000_000, 700_000_000][rng.below(5)];
            let Some(count) = station.pointer_mut(&format!("/stats/{key}")) else {
                continue;
            };
            *count = match (kind, count.as_i64()) {
                (0, _) | (_, None) => json!(null),
                (1, Some(before)) => json!(before / 2),
                (_, Some(before)) => json!(before + more),
            };
        }
    }
    later
}

/// Two status and the seconds between both.
type Case = (Value, Value, f64);

fn cases() -> R<Vec<Case>> {
    let mut rng = Rng(0x5747_1057);
    let mut out = Vec::new();
    for status in fixtures()? {
        out.push((status.clone(), later(&status, &mut rng), 1.25));
    }
    assert!(out.len() > 8, "{}", out.len());
    let names: Vec<String> = (1..=41).map(|n| format!("station-{n}")).collect();
    let many = access_point(&names.iter().map(String::as_str).collect::<Vec<_>>());
    out.push((many.clone(), later(&many, &mut rng), 1.0));
    // (a status that takes 2 s, with 1 s before it)
    let grows = access_point(&["shed"]);
    let mut grew = grows.clone();
    grew["wireless"]["sta"][0]["stats"] = json!({"rx_bytes": 105607600, "tx_bytes": 31375000});
    out.push((grows, grew, 3.0));
    // At random: with no name, no signal, no capacity, no IP, `0.0.0.0`, one that is no object, none, and
    // a mode that is another one in the second status.
    let modes = [
        "ap-ptmp", "ap-ptp", "sta-ptmp", "sta-ptp", "master", "", "made-up",
    ];
    for _ in 0..200 {
        let stations: Vec<Value> = (1..=rng.below(5))
            .map(|n| {
                if rng.below(12) == 0 {
                    return [json!("made-up"), json!(7), json!(null)][rng.below(3)].clone();
                }
                let name = ["shed", "", "Tower of the north side", "ñandú"][rng.below(4)];
                let ip = ["192.0.2.7", "0.0.0.0", ""][rng.below(3)];
                let of = with(&station(n, name), json!({ "lastip": ip }));
                let least = [0, 10, 40][rng.below(3)];
                thinned(&of, &mut rng, least)
            })
            .collect();
        let first = made_status(rng.pick(&modes), &stations);
        let mut second = later(&first, &mut rng);
        second["wireless"]["mode"] = rng.pick(&modes).into();
        out.push((first, second, 1.0 + rng.below(9) as f64 / 4.0));
    }
    Ok(out)
}

/// The five values of a row of `stations_menu`, without its spaces nor the `↓`.
fn values_of(row: &str) -> Option<[String; 5]> {
    let name: String = row.chars().take(20).collect();
    let rest: String = row.chars().skip(22).collect();
    let (mac, rest) = rest.split_once("  ")?;
    let (signal, rest) = rest.split_once(" dBm  ")?;
    let (capacity, ip) = rest.split_once(" ↓  ")?;
    let signal = format!("{} dBm", signal.trim());
    Some([name.trim(), mac, &signal, capacity.trim(), ip].map(str::to_owned))
}

/// The rows of a list, each by its columns, and "Read them again"; and that the capacities end together,
/// where their title does.
fn rows_of(shown: &Drawn) -> R<Vec<Vec<String>>> {
    let Some((name, top)) = shown.find(&format!("{}  ", tr("Name", &[]))) else {
        return Ok(Vec::new());
    };
    let at = |title: &str| {
        let row = shown.row(top);
        let (before, _) = row.split_once(title).ok_or_else(|| row.clone())?;
        told(u16::try_from(before.chars().count()))
    };
    let capacity = tr("Capacity ↓", &[]);
    let ends = at(&capacity)? + told(u16::try_from(capacity.chars().count()))?;
    let (mac, signal, ip) = (at("MAC")?, at(&tr("Signal", &[]))?, at("IP  ")?);
    assert_eq!(ends + 2, ip);
    let mut out = Vec::new();
    for y in top + 1.. {
        let span = |from, to| shown.span(from, y, to - from).trim().to_owned();
        if span(name, ip + 5).is_empty() {
            return Ok(out);
        }
        let figures = span(signal, ends);
        let (dbm, capacity) = figures.split_once(" dBm").ok_or("no dBm")?;
        assert_ne!(shown.cell(ends - 1, y).symbol(), " ");
        assert_eq!(shown.span(ends, y, 2), "  ");
        out.push(vec![
            span(name, mac),
            span(mac, signal),
            format!("{dbm} dBm"),
            capacity.trim().to_owned(),
            span(ip, ip + 20),
        ]);
    }
    Err("the rows have no end".to_owned())
}

/// A text without its spaces nor the rules of its headings.
fn even(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && *c != '─')
        .collect()
}

/// E03-REQ-123.7 to 123.10, 123.16, 123.20, 123.21: each list has the Python's rows, value by value and in
/// its order, its sentence, and "Read them again" the last one, always; and each station's page has the
/// text of the Python's, whole, in its groups and its order.
#[test]
fn it_shows_what_the_pythons_shows() {
    let cases = cases().unwrap();
    let mut speeds = 0;
    let mut sentences = std::collections::BTreeSet::new();
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let mut inputs = vec![json!(language)];
        inputs.extend(cases.iter().map(|case| json!(case)));
        let answers = python(MENU, &inputs);
        let line = Line {
            size: (130, 56),
            ..Line::default()
        };
        let on = line.session("python", &access_point(&["shed"]), Flavor::V8);
        let mut on = on.unwrap();
        on.enters(STATIONS).unwrap();
        for (n, ((first, second, seconds), theirs)) in cases.iter().zip(&answers).enumerate() {
            if n > 0 {
                asks_again(&mut on).unwrap();
            }
            on.goes(READING).unwrap();
            let when = on.now();
            on.flows
                .sends(list(first, second, *seconds, when).unwrap())
                .unwrap();
            on.flows.ends(End::Stay).unwrap();
            on.bench.until_shown(&tr(READING, &[]), false).unwrap();
            let shown = on.bench.checked();
            let content = content_of(&shown);
            // The sentence, and the rows.
            let (text, rows) = (
                theirs[0][1].as_str().unwrap(),
                theirs[0][2].as_array().unwrap(),
            );
            sentences.insert(text.split_once(' ').map_or("", |(_, text)| text).to_owned());
            assert_eq!(content[1], format!(" {text}"), "{second}");
            let theirs_rows: Vec<[String; 5]> = rows
                .iter()
                .map(|row| values_of(row.as_str().unwrap()).unwrap())
                .collect();
            let ours = rows_of(&shown).unwrap();
            assert_eq!(ours.len(), rows.len(), "{content:#?}");
            for (ours, theirs) in ours.iter().zip(&theirs_rows) {
                let name: String = ours[0].chars().take(20).collect();
                assert_eq!(
                    (name.trim(), &ours[1..]),
                    (theirs[0].as_str(), &theirs[1..])
                );
            }
            let before = if rows.is_empty() { 3 } else { 5 + rows.len() };
            let last: Vec<&String> = content[before..]
                .iter()
                .filter(|row| !row.is_empty())
                .collect();
            let expected = format!("   {}", tr(AGAIN, &[]));
            assert!(last[0].starts_with(&expected), "{content:#?}");
            assert!(last[1].chars().all(|c| c == '─'), "{content:#?}"); // (the help line's rule)

            // Each station's page, with two rows a line, and with one: those of the fixtures, and the first
            // ones of the others.
            let pages = match (language, n) {
                (_, 0..12) => 3,
                ("en", _) => 2,
                _ => usize::from(n % 3 == 0),
            };
            let texts = theirs[1].as_array().unwrap();
            for (row, text) in texts.iter().enumerate().take(pages) {
                let text = text.as_str().unwrap();
                speeds += text.matches("bps").count();
                on.bench.press(KeyCode::Home).unwrap();
                on.bench.presses(&vec![DOWN; row]).unwrap();
                on.bench.press(ENTER).unwrap();
                for size in [None, Some((60, 60))] {
                    if let Some((across, down)) = size {
                        on.bench.hears(Event::Resize(across, down)).unwrap();
                    }
                    let page = content_of(&on.bench.checked());
                    let mut ours = even(&page[1..].concat());
                    // (a heading that is cut has its title whole under it)
                    if page[0].contains('…') {
                        let from = ours.find(&even(&tr("Device Name", &[])));
                        ours.drain(..from.unwrap());
                    }
                    assert_eq!(ours, even(text), "{size:?}: {page:#?}\n{text}");
                }
                on.bench.hears(Event::Resize(130, 56)).unwrap();
                on.bench.press(ESC).unwrap();
            }
        }
        assert_eq!(on.flows.ran().len(), 2 + cases.len());
    }
    // (some with their throughput, and each of the Python's sentences in both languages)
    assert!(speeds > 150, "{speeds}");
    assert_eq!(sentences.len(), 8, "{sentences:?}");
}

/// E03-REQ-123.21: the bytes are those between both status of one reading, over the time between both
/// answers: those of another reading, 30 s later, count from its own first one.
#[test]
fn its_throughput_is_of_its_own_reading() {
    let _turn = speaking("en");
    let counted = |bytes: u64| {
        let mut status = access_point(&["shed"]);
        status["wireless"]["sta"][0]["stats"] = json!({"rx_bytes": bytes, "tx_bytes": 0});
        status
    };
    let on = Line::default().session("speeds", &counted(0), Flavor::V8);
    let mut on = on.unwrap();
    on.enters(STATIONS).unwrap();
    // (1.5 MB in 3 s; and, after 100 MB that nobody counted, 0.5 MB in 1 s)
    for (n, (first, second, seconds, speed)) in [
        (0, 1_500_000, 3.0, "4.00 Mbps"),
        (101_500_000, 102_000_000, 1.0, "4.00 Mbps"),
        (102_000_000, 5, 1.0, "0 bps"),
    ]
    .into_iter()
    .enumerate()
    {
        if n > 0 {
            on.goes_by(30.0).unwrap();
            asks_again(&mut on).unwrap();
        }
        let given = list(&counted(first), &counted(second), seconds, on.now());
        on.flows.sends(given.unwrap()).unwrap();
        on.flows.ends(End::Stay).unwrap();
        on.bench.until_shown("─ Stations · 0 s ago", true).unwrap();
        on.bench.presses(&[KeyCode::Home, ENTER]).unwrap();
        let shown = on.bench.checked();
        let at = shown.find("Throughput RX").unwrap();
        let row = shown.span(at.0 + 21, at.1, 12);
        assert_eq!(row.trim(), speed, "{:#?}", shown.rows());
        on.bench.press(ESC).unwrap();
    }
}

// -- narrow windows, and each state --------------------------------------------------------------

/// E03-REQ-140 to 140.5, 123.20: names of 15 to 64 columns with IPs of 11 and 15, at each size, with the
/// panel in sight and without: whole where they fit, else with no IP, else cut; and the row's five values
/// first in the help line. 30 stations scroll.
#[test]
fn a_long_name_takes_the_ips_place() {
    let names: Vec<String> = [15, 16, 17, 25, 64].map(|n| "n".repeat(n)).into();
    let mut seen = [0; 3];
    every(|case| {
        for name in &names {
            for ip in ["192.168.1.2", "192.168.100.200"] {
                for together in [false, true] {
                    // (the columns are the same in every look)
                    if case.look != DARK && !(together && name.len() == 25) {
                        continue;
                    }
                    let mut all = vec![station(1, name)];
                    all[0]["lastip"] = ip.into();
                    if together {
                        all.extend((2..=30).map(|n| station(n, "shed")));
                    }
                    let status = made_status("ap-ptmp", &all);
                    let on = Line::default()
                        .of(case)
                        .session("narrow", &status, Flavor::V8);
                    let mut on = on.unwrap();
                    reads(&mut on, &status).unwrap();
                    for hides in [false, true] {
                        if hides && case.size.0 < 80 {
                            continue;
                        }
                        if hides {
                            on.bench.press(KeyCode::Tab).unwrap();
                        }
                        let shown = on.bench.checked();
                        let content = content_of(&shown);
                        let what = format!("{name}, {ip}, {hides} in {case:?}: {content:#?}");
                        let titles = content.iter().position(|row| row.contains("  MAC "));
                        let titles = titles.expect(&what);
                        let has_ip = content[titles].contains("  IP");
                        let row = &content[titles + 1];
                        assert_eq!(row.contains(ip), has_ip, "{what}");
                        let its = mac(1);
                        for value in [its.as_str(), "-62 dBm", "162.50 Mbps"] {
                            assert!(row.contains(value), "{what}");
                        }
                        let (written, _) = row.trim_start().split_once("  ").unwrap();
                        let is_cut = written.ends_with('…');
                        assert!(is_cut || written == name, "{what}");
                        assert!(!(is_cut && has_ip) || width(written) >= 16, "{what}");
                        seen[usize::from(is_cut) + usize::from(!has_ip)] += 1;
                        // (the help line, under its rule, in one line or more)
                        let rule = content
                            .iter()
                            .rposition(|row| !row.is_empty() && row.chars().all(|c| c == '─'));
                        let help = content[rule.expect(&what) + 1..].join(" ");
                        let whole = format!("{name} · {its} · -62 dBm · 162.50 Mbps · {ip}");
                        let expected = if is_cut || !has_ip {
                            whole
                        } else {
                            String::new()
                        };
                        assert_eq!(even(&help), even(&expected), "{what}");
                        // (the last row, where all of them do not fit)
                        assert_eq!(shown.has("░"), together, "{what}");
                    }
                    if together {
                        on.bench.press(KeyCode::End).unwrap();
                        let last = focused(&on.bench.checked());
                        assert_eq!(last, tr(AGAIN, &[]));
                    }
                }
            }
        }
    });
    assert!(seen.iter().all(|seen| *seen > 20), "{seen:?}");
}

/// E03-REQ-140.3: beside IPs that take one column more each time, a name is cut down to 16 columns, and
/// with one less the IP goes.
#[test]
fn a_name_keeps_16_columns() {
    let _turn = speaking("en");
    let mut beside = Vec::new();
    let mut gone = 0;
    for columns in 25..=40 {
        let mut long = station(1, &"n".repeat(64));
        long["lastip"] = "1".repeat(columns).into();
        let status = made_status("ap-ptmp", &[long]);
        let on = Line::default().session("keeps", &status, Flavor::V8);
        let mut on = on.unwrap();
        reads(&mut on, &status).unwrap();
        on.bench.press(KeyCode::Tab).unwrap();
        let content = content_of(&on.bench.checked());
        let titles = content.iter().position(|row| row.contains("  MAC "));
        let titles = titles.unwrap();
        let (written, _) = content[titles + 1].trim_start().split_once("  ").unwrap();
        if content[titles].contains("  IP") {
            assert_eq!(gone, 0, "{content:#?}");
            beside.push(width(written));
        } else {
            gone += 1;
        }
    }
    assert!(beside.len() > 1 && gone > 0, "{beside:?}, {gone}");
    assert_eq!(beside.last(), Some(&16), "{beside:?}");
}

/// E03-REQ-78, 79, 123.8 to 123.10, 137, 141.4, 141.5, 143: each state of the section, drawn at each size,
/// language and look; with its keys, and its help.
#[test]
fn every_state_is_drawn() {
    every(|case| {
        let status = access_point(&["shed", "tower"]);
        let on = Line::default()
            .of(case)
            .session("drawn", &status, Flavor::V8);
        let mut on = on.unwrap();
        let sentence = spoken(
            case,
            "2 station(s) connected. Choose one to see its data.",
            "2 estación(es) conectada(s). Elige una para ver sus datos.",
        );
        let says = |on: &Loop, text: &str| {
            let shown = on.bench.checked();
            let bare = even(&in_front(&shown).concat());
            assert!(bare.contains(&even(text)), "{text}: {:#?}", shown.rows());
        };
        // Beside the panel.
        if case.size.0 >= 80 {
            on.bench.press(DOWN).unwrap();
            says(&on, &sentence);
            on.bench.press(KeyCode::Up).unwrap();
        }
        // As it reads, over nothing.
        on.enters(STATIONS).unwrap();
        on.goes(READING).unwrap();
        says(&on, &tr(READING, &[]));
        let stops = spoken(case, "Esc stop", "Esc detener");
        assert!(on.bench.keys().contains(&stops), "{}", on.bench.keys());
        // The list, its columns and its last row.
        gives(&mut on, &status, 0.0).unwrap();
        says(&on, &sentence);
        let shown = on.bench.checked();
        let content = content_of(&shown);
        let lines = wrap(&sentence, content[0].chars().count() - 2).len();
        let columns = spoken(
            case,
            "Name MAC Signal Capacity ↓",
            "Nombre MAC Señal Capacidad ↓",
        );
        // (the IP has room in the widest one)
        let ip = if case.size.0 < 98 { "" } else { " IP" };
        let heading: Vec<&str> = content[lines + 2].split_whitespace().collect();
        assert_eq!(heading.join(" "), columns + ip, "{content:#?}");
        let at = shown.find("MAC").unwrap();
        assert!(shown.is(at, Token::Muted, Token::Surface));
        assert!(focused(&shown).starts_with("shed  "));
        assert_eq!(content[lines + 5], "", "{content:#?}");
        assert!(content[lines + 6].starts_with(&format!("   {}", tr(AGAIN, &[]))));
        assert!(
            on.bench
                .keys()
                .contains(&spoken(case, "Enter open", "Intro abrir"))
        );
        on.bench.press(KeyCode::End).unwrap();
        on.bench.checked();
        assert!(
            on.bench
                .keys()
                .contains(&spoken(case, "Enter read", "Intro leer"))
        );
        // Its help, over the list and over a page.
        for (keys, its) in [
            (&[][..], [("choose", "elegir"), ("open", "abrir")]),
            (
                &[KeyCode::Home, ENTER],
                [("scroll", "bajar"), ("back", "volver")],
            ),
        ] {
            on.bench.presses(keys).unwrap();
            on.bench.press(KeyCode::Char('?')).unwrap();
            says(&on, &sentence);
            for (english, spanish) in its {
                says(&on, &format!("  {}", spoken(case, english, spanish)));
            }
            says(&on, &format!("Esc  {}", spoken(case, "back", "volver")));
            on.bench.press(ESC).unwrap();
        }
        on.bench.press(ESC).unwrap();
        // The two other sentences, and the notice of an error.
        for (mode, count, english, spanish) in [
            (
                "ap",
                0,
                "No station is connected.",
                "No hay ninguna estación conectada.",
            ),
            (
                "sta-ptmp",
                0,
                "Not connected to an access point.",
                "No está conectada a ningún punto de acceso.",
            ),
            (
                "sta-ptmp",
                1,
                "The access point this station is connected to.",
                "El punto de acceso al que está conectada esta estación.",
            ),
        ] {
            let stations = vec![station(1, "shed"); count];
            again(&mut on, &made_status(mode, &stations)).unwrap();
            says(&on, &spoken(case, english, spanish));
            assert_eq!(on.has("MAC"), count > 0);
        }
        asks_again(&mut on).unwrap();
        on.goes(READING).unwrap();
        let failed = Error::AirOS("The made-up device says 500.".to_owned());
        on.flows.ends(End::Failed(failed)).unwrap();
        on.bench.until_shown("says 500.", true).unwrap();
        on.bench.checked();
        on.bench.press(ENTER).unwrap();
        on.bench.press(ESC).unwrap();
        on.bench.checked();
    });
}
