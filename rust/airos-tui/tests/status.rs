//! Status and its states (E03-REQ-58.3, 78, 79, 116.1, 116.2, 120.2 to 120.6, 121.3, 122.12, 122.13, 137 to
//! 139.4, 141.2): the section as the program shows it, whose session a script of the test runs, on a clock of the
//! test. Its groups are `groups.rs`'. Every value here is made up.

mod real;
mod screens;
mod stage;

use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::{Data, Failure, Reading};
use airos_tui_flows::prompt::{Field, Form, Kind, Progress, Prompt as _};
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_testing::{made_station, made_status, with};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use real::{Line, in_front, is_muted, said, snapshot};
use screens::{every, speaking, spoken};
use serde_json::{Value, json};
use stage::{Loop, R};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;

/// The status of an access point with those stations, each by its signal.
fn status(signals: &[i64]) -> Value {
    let station = |(i, signal): (usize, &i64)| {
        let mac = format!("02:00:00:00:02:{i:02}");
        with(
            &made_station(),
            json!({"signal": signal, "rssi": 18, "mac": mac}),
        )
    };
    let stations: Vec<Value> = signals.iter().enumerate().map(station).collect();
    made_status("ap-ptmp", &stations)
}

fn reading(status: &Value, when: f64) -> What {
    let status = status.as_object().cloned().unwrap_or_default();
    What::Reading(Reading {
        data: Data::Status(status.into()),
        when,
    })
}

fn failure(error: Error, ends: bool) -> What {
    What::Failure(Failure {
        error,
        when: 0.0,
        ends,
    })
}

fn no_answer() -> Error {
    Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    }
}

fn denied(which: Refusal) -> Error {
    Error::Auth {
        message: "The made-up device said no.".to_owned(),
        detail: String::new(),
        which,
    }
}

/// In Status, whose command is under way, with a status asked `before` seconds ago.
fn within(line: &Line, first: &Value, before: f64) -> R<Loop> {
    let mut on = line.scripted("status")?;
    on.bench.turn()?;
    on.bench.press(ENTER)?;
    let when = airos_tui_io::clock::Clock::monotonic(&*on.clock) - before;
    on.logs_in_tower(snapshot(first, when))?;
    stage::patiently("Status", || on.flows.ran().len() == 2)?;
    assert_eq!(on.flows.ran()[1], "enter Status");
    // (what the session already had is its first reading)
    on.flows.sends(reading(first, when))?;
    on.bench.turn()?;
    Ok(on)
}

fn devices() -> Line {
    Line::with(&[("192.0.2.1", "ubnt")])
}

fn now(on: &Loop) -> f64 {
    airos_tui_io::clock::Clock::monotonic(&*on.clock)
}

/// Those seconds go by, and it draws.
fn passes(on: &mut Loop, seconds: f64) -> R<()> {
    on.clock.pass(seconds);
    on.bench.turn()?;
    Ok(())
}

/// The antenna answers with that status, asked `ago` seconds before now.
fn answers(on: &mut Loop, status: &Value, ago: f64) -> R<()> {
    let when = now(on) - ago;
    on.flows.sends(reading(status, when))?;
    on.bench.turn()?;
    Ok(())
}

/// What the bar says at its right, after the antenna's address: its signal, or nothing.
fn bar(on: &Loop) -> String {
    let row = on.bench.shown().row(0);
    let signal = row.split_once("192.0.2.1").map(|(_, signal)| signal.trim());
    signal.unwrap_or("no antenna").to_owned()
}

/// The first heading of its content.
fn heading(on: &Loop) -> String {
    let rows = on.bench.shown().rows();
    let row = rows.iter().find(|row| row.contains("─ Link with"));
    let row = row.cloned().unwrap_or_default();
    let from = row.find("─ Link").unwrap_or(0);
    row[from..].trim_matches(['─', ' ', '█', '░']).to_owned()
}

/// Its line over the data, or none.
fn line(on: &Loop) -> Option<String> {
    said(&on.bench.shown())
}

/// E03-REQ-58.3, 138, 138.3: Status opens with a status of 0.4, 2.9, 3 and 60 s before: plain, or muted
/// with its age until the next answer; and the seconds that an answer takes count from the entry.
#[test]
fn it_opens_with_the_last_status() {
    let _turn = speaking("en");
    for (before, muted) in [(0.4, false), (2.9, false), (3.0, true), (60.0, true)] {
        let mut on = within(&devices(), &status(&[-58]), before).unwrap();
        let shown = on.bench.checked();
        assert_eq!(is_muted(&shown, "-58 dBm"), muted, "{before}");
        assert_eq!(line(&on), None);
        let age = match before {
            3.0 => " · 3 s ago",
            60.0 => " · 1 min ago",
            _ => "",
        };
        assert_eq!(heading(&on), format!("Link with shed{age}"));
        assert_eq!(bar(&on), if muted { "" } else { "-58 dBm" });
        passes(&mut on, 2.0).unwrap();
        assert_eq!(line(&on), None, "{before}");
        answers(&mut on, &status(&[-61]), 2.0).unwrap();
        assert!(!is_muted(&on.bench.checked(), "-61 dBm"), "{before}");
        assert_eq!((heading(&on).as_str(), line(&on)), ("Link with shed", None));
        assert_eq!(bar(&on), "-61 dBm");
    }
}

/// E03-REQ-138 to 138.3, 138.5, 138.6: from 3 s after the last answer, a line with the seconds, over the
/// data, muted with their age; and then as they were, with the same scroll.
#[test]
fn nobody_answers() {
    let _turn = speaking("en");
    let small = Line {
        size: (60, 18),
        ..devices()
    };
    let mut on = within(&small, &status(&[-58]), 0.0).unwrap();
    answers(&mut on, &status(&[-59]), 0.0).unwrap();
    on.bench.press(KeyCode::Down).unwrap();
    // (the local signal is above it)
    let muted = |on: &Loop| {
        let shown = on.bench.checked();
        let at = shown.find("-61 dBm").unwrap();
        shown.is(at, Token::Muted, Token::Surface)
    };
    let before = on.bench.shown().rows();
    assert!(on.has("↑ 2 lines before") && !muted(&on));
    passes(&mut on, 2.9).unwrap();
    assert_eq!(on.bench.shown().rows(), before);
    assert_eq!(bar(&on), "-59 dBm");
    passes(&mut on, 0.1).unwrap();
    let says = |seconds: u64| Some(format!("No answer for {seconds} s. Still trying."));
    assert_eq!(line(&on), says(3));
    assert!(muted(&on) && bar(&on) != "-59 dBm");
    on.bench.drawn();
    passes(&mut on, 0.9).unwrap();
    assert_eq!((line(&on), on.bench.drawn()), (says(3), 0));
    passes(&mut on, 0.1).unwrap();
    assert_eq!((line(&on), on.bench.drawn()), (says(4), 1));
    // (a read that fails with no answer says it too, and does not start the seconds again)
    passes(&mut on, 8.0).unwrap();
    on.flows.sends(failure(no_answer(), false)).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(line(&on), says(12));
    on.bench.press(KeyCode::Up).unwrap();
    assert_eq!(heading(&on), "Link with shed · 12 s ago");
    assert_eq!(line(&on), says(12));
    on.bench.press(KeyCode::Down).unwrap();
    answers(&mut on, &status(&[-59]), 0.2).unwrap();
    assert_eq!(on.bench.shown().rows(), before);
    assert!(!muted(&on));

    // A web that refuses the connection: at once, with 1 s at least.
    on.flows.sends(failure(no_answer(), false)).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(line(&on), says(1));
    passes(&mut on, 1.9).unwrap();
    assert_eq!(line(&on), says(1));
    passes(&mut on, 0.1).unwrap();
    assert_eq!(line(&on), says(2));
    answers(&mut on, &status(&[-59]), 0.0).unwrap();
    assert_eq!(line(&on), None);
}

/// E03-REQ-138.3: entered 5 min after its last reading, the seconds count from the entry, and the age from
/// the data.
#[test]
fn nobody_answers_since_it_was_entered() {
    let _turn = speaking("en");
    let mut on = within(&devices(), &status(&[-58]), 300.0).unwrap();
    assert_eq!(heading(&on), "Link with shed · 5 min ago");
    assert_eq!(line(&on), None);
    passes(&mut on, 2.9).unwrap();
    assert_eq!(line(&on), None);
    passes(&mut on, 0.1).unwrap();
    assert_eq!(line(&on).unwrap(), "No answer for 3 s. Still trying.");
    assert_eq!(heading(&on), "Link with shed · 5 min ago");
}

/// E03-REQ-138.4: an answer that is an error says its text, until 3 s go by with no other.
#[test]
fn an_answer_that_is_an_error() {
    let _turn = speaking("en");
    let answer = |message: &str| Error::AirOS(message.to_owned());
    let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
    for error in [
        answer("The made-up device says 500."),
        answer("The made-up answer is no JSON."),
        denied(Refusal::Rejected),
    ] {
        passes(&mut on, 1.0).unwrap();
        let text = error.to_string();
        on.flows.sends(failure(error, false)).unwrap();
        on.bench.turn().unwrap();
        assert_eq!(line(&on), Some(text));
        assert!(is_muted(&on.bench.checked(), "-58 dBm"));
        assert!(!on.has("Access denied") && !on.has("Got it"));
    }
    assert_eq!(heading(&on), "Link with shed · 3 s ago");
    passes(&mut on, 2.9).unwrap();
    assert_eq!(line(&on).unwrap(), "The made-up device said no.");
    passes(&mut on, 0.1).unwrap();
    assert_eq!(line(&on).unwrap(), "No answer for 3 s. Still trying.");
    // (one that nobody answers, soon after an error, says that nobody does)
    on.flows.sends(failure(answer("Made up."), false)).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(line(&on).unwrap(), "Made up.");
    on.flows.sends(failure(no_answer(), false)).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(line(&on).unwrap(), "No answer for 1 s. Still trying.");
    answers(&mut on, &status(&[-58]), 0.0).unwrap();
    assert_eq!(line(&on), None);
}

/// The password of a session that the antenna no longer takes, asked over a section.
fn asks(asking: &Asking<'_>) -> bool {
    let form = Form {
        title: "Connect".to_owned(),
        text: "Password of ubnt on 192.0.2.1:".to_owned(),
        fields: vec![Field::new("", Kind::Password(String::new()))],
        accept: "Connect".to_owned(),
        back: "Cancel".to_owned(),
        focus: 0,
        enter_accepts: true,
    };
    asking.fill(form, &mut |_| Vec::new()).is_some()
}

/// E03-REQ-139 to 139.4: the box over Status, which does not say that it is still trying; its seconds do
/// not count; and "Access denied" over the muted data, until Status is entered again.
#[test]
fn the_password_is_asked_over_it() {
    let _turn = speaking("en");
    for gives in [true, false] {
        let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
        passes(&mut on, 1.0).unwrap();
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        for seconds in [0.0, 1.9, 0.1, 7.0] {
            passes(&mut on, seconds).unwrap();
            assert!(on.has("Password of ubnt on 192.0.2.1:"));
            assert!(!on.has("Still trying") && line(&on).is_none());
        }
        assert!(on.has("10 s ago"), "{:#?}", on.bench.shown().rows());
        on.bench.press(KeyCode::Char('x')).unwrap();
        on.bench.press(if gives { ENTER } else { ESC }).unwrap();
        assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), gives);
        if gives {
            // (an answer that takes 2 s: nothing is said of those 10 s)
            on.bench.turn().unwrap();
            passes(&mut on, 2.0).unwrap();
            assert_eq!(line(&on), None);
            answers(&mut on, &status(&[-60]), 2.0).unwrap();
            assert!(!is_muted(&on.bench.checked(), "-60 dBm"));
            continue;
        }
        let refused = denied(Refusal::Refused);
        on.flows.sends(failure(refused, true)).unwrap();
        on.flows.ends(End::Stay).unwrap();
        on.bench.until_shown("─ Access denied ─", true).unwrap();
        assert!(on.has("The made-up device said no."));
        on.bench.press(ENTER).unwrap();
        for seconds in [0.0, 3.0, 57.0] {
            passes(&mut on, seconds).unwrap();
            assert_eq!(line(&on).unwrap(), "Access denied");
            assert!(is_muted(&on.bench.checked(), "-58 dBm"));
            assert_eq!(bar(&on), "");
        }
        assert_eq!(on.flows.ran().len(), 2);
        // (entered again, it asks again)
        on.bench.press(ESC).unwrap();
        assert_eq!(line(&on), None);
        on.bench.press(ENTER).unwrap();
        stage::patiently("it", || on.flows.ran().len() == 3).unwrap();
        assert_eq!(line(&on), None);
        assert!(is_muted(&on.bench.checked(), "-58 dBm"));
        answers(&mut on, &status(&[-60]), 0.0).unwrap();
        assert!(!is_muted(&on.bench.checked(), "-60 dBm"));
    }
}

/// E03-REQ-120.2, 120.3, 120.6, 137.2: beside the panel, its last rows, muted, with their age; and again
/// after "Program".
#[test]
fn beside_the_panel() {
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let ago = |text: &str| -> String {
            match (language, text) {
                ("en", text) => text.to_owned(),
                (_, "0 s ago") => "hace 0 s".to_owned(),
                (_, "59 s ago") => "hace 59 s".to_owned(),
                (_, "30 s ago") => "hace 30 s".to_owned(),
                (_, "1 min ago") => "hace 1 min".to_owned(),
                _ => "hace 2 min".to_owned(),
            }
        };
        let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
        let rows = |on: &Loop| -> Vec<String> {
            // (the content's rows, but for its first heading, whose age changes)
            let rows = on.bench.shown().rows();
            let content = rows[3..28].iter().map(|row| row.chars().skip(20).collect());
            content.collect()
        };
        let before = rows(&on);
        on.bench.press(ESC).unwrap();
        on.flows.ends(End::Stay).unwrap();
        assert!(on.has(&ago("0 s ago")));
        for (seconds, age) in [(59.9, "59 s ago"), (0.1, "1 min ago"), (65.0, "2 min ago")] {
            passes(&mut on, seconds).unwrap();
            assert!(on.has(&ago(age)), "{age}: {:#?}", on.bench.shown().rows());
            assert_eq!(rows(&on), before);
            let label = tr("Local signal", &[]);
            assert!(on.has(&label) && is_muted(&on.bench.checked(), "-58 dBm"));
            assert_eq!(bar(&on), "");
        }
        on.bench.press(KeyCode::Down).unwrap();
        assert!(!on.has("-58 dBm"));
        on.bench.press(KeyCode::Up).unwrap();
        assert_eq!(rows(&on), before);
        assert!(on.has(&ago("2 min ago")));
        assert_eq!(on.flows.ran().len(), 2);
    }
    // Left after 30 s with no answer.
    let _turn = speaking("en");
    let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
    passes(&mut on, 30.0).unwrap();
    assert!(line(&on).is_some());
    on.bench.press(ESC).unwrap();
    assert_eq!(line(&on), None);
    assert_eq!(heading(&on), "Link with shed · 30 s ago");
}

/// E03-REQ-137.2, 138.2: Ctrl+C in Status, whose request goes on: behind "Disconnecting…", its rows are old,
/// and nothing says that it still tries.
#[test]
fn it_is_not_open_as_it_disconnects() {
    let _turn = speaking("en");
    let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
    assert_eq!(bar(&on), "-58 dBm");
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(on.bench.hears(Event::Key(ctrl_c)).unwrap(), None);
    for (seconds, age) in [(0.0, "0 s"), (1.0, "1 s"), (11.0, "12 s")] {
        passes(&mut on, seconds).unwrap();
        assert!(on.has("Disconnecting…"));
        assert_eq!(heading(&on), format!("Link with shed · {age} ago"));
        assert!(is_muted(&on.bench.checked(), "-58 dBm"));
        assert_eq!((bar(&on), line(&on)), (String::new(), None));
    }
}

/// E03-REQ-116.2: a session after another one starts with nothing of its status.
#[test]
fn another_session_starts_with_no_rows() {
    let _turn = speaking("en");
    let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
    let theirs = ["-58 dBm", "Link with shed", "link-1", "LiteBeam 5AC"];
    assert!(theirs.iter().all(|text| on.has(text)));
    let leaves = [ESC, ESC, KeyCode::Left, ENTER];
    on.bench.presses(&leaves).unwrap();
    on.flows.ends(End::Stay).unwrap(); // (its read)
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_idle().unwrap();
    on.bench.press(ENTER).unwrap();
    stage::patiently("it", || on.flows.ran().len() == 4).unwrap();
    on.flows.sends(What::Connected(stage::tower())).unwrap();
    let reading_it = Progress {
        doing: "Reading it".to_owned(),
        done: None,
        stoppable: true,
    };
    on.flows.sends(What::Progress(reading_it, None)).unwrap();
    on.bench.turn().unwrap();
    let shown = on.bench.checked();
    assert!(shown.has("Reading it") && shown.has("─ Link ─"));
    let at = shown.find("Distance").unwrap();
    assert!(shown.row(at.1).contains('…'), "{:#?}", shown.rows());
    for text in theirs.into_iter().chain(["dBm", " ago"]) {
        assert!(!shown.has(text), "{text}: {:#?}", shown.rows());
    }
    assert_eq!(bar(&on), "");
}

/// E03-REQ-137.1, 137.2: the bar's signal, of each number of links.
#[test]
fn the_signal_in_the_bar() {
    let _turn = speaking("en");
    let mut on = within(&devices(), &status(&[-58]), 0.0).unwrap();
    let address = "";
    let mut off = status(&[-58]);
    off["interfaces"][1]["enabled"] = json!(false);
    for (status, expected) in [
        (status(&[-58]), "-58 dBm"),
        (status(&[-61]), "-61 dBm"),
        (status(&[]), address),
        (status(&[-58, -61]), "2 stations"),
        (status(&[-58, -61, -70]), "3 stations"),
        (off, address),
        (status(&[-58]), "-58 dBm"),
    ] {
        passes(&mut on, 1.0).unwrap();
        answers(&mut on, &status, 0.0).unwrap();
        assert_eq!(bar(&on), expected);
    }
    on.bench.press(ESC).unwrap();
    assert_eq!(bar(&on), address);
}

/// E03-REQ-122.12, 122.13: readings that come while it is scrolled leave its first line where it was.
#[test]
fn readings_keep_its_scroll() {
    let _turn = speaking("en");
    let small = Line {
        size: (60, 18),
        ..devices()
    };
    let mut on = within(&small, &status(&[-58]), 0.0).unwrap();
    // (the first one goes to the third line)
    for _ in 0..11 {
        on.bench.press(KeyCode::Down).unwrap();
    }
    assert!(on.has("↑ 12 lines before") && on.has("more lines"));
    let labels = |on: &Loop| -> Vec<String> {
        let rows = on.bench.shown().rows();
        let rows = rows[2..16].iter();
        rows.map(|row| row.chars().take(20).collect()).collect()
    };
    let before = labels(&on);
    for signal in [-59, -60, -61] {
        passes(&mut on, 1.0).unwrap();
        answers(&mut on, &status(&[signal]), 0.0).unwrap();
        assert!(on.has("↑ 12 lines before"));
        assert_eq!(labels(&on), before);
    }
    // One with fewer rows than the scroll: its last page.
    on.bench.press(KeyCode::End).unwrap();
    answers(&mut on, &made_status("ap-ptmp", &[]), 0.0).unwrap();
    let shown = on.bench.checked();
    assert!(shown.has("lines before") && !shown.has("more lines"));
    let few = json!({"wireless": {"sta": []}});
    answers(&mut on, &few, 0.0).unwrap();
    assert!(!on.has("lines before") && on.has("─ Link ─"));
    assert!(!on.bench.keys().contains("scroll") && on.bench.keys().contains("Esc back"));
}

/// E03-REQ-121.3, 121.7: on airOS 6 its help says where the stations, the graphs and airView are, in the Python's words; on
/// airOS 8, where the panel has them, it does not.
#[test]
fn its_help_on_airos_6() {
    every(|case| {
        for (flavor, says) in [(Flavor::V6, true), (Flavor::V8, false)] {
            let on = Line::default()
                .of(case)
                .session("status-help", &status(&[-58]), flavor);
            let mut on = on.unwrap();
            on.enters(0).unwrap();
            on.bench.press(KeyCode::Char('?')).unwrap();
            let shown: String = in_front(&on.bench.checked()).concat();
            let shown: String = shown.split_whitespace().collect();
            let has = |text: &str| {
                let text: String = tr(text, &[]).split_whitespace().collect();
                shown.contains(&text)
            };
            assert!(has("Device and link status") && has("scroll"));
            let stations = "On airOS 6 the stations are in the device's web (its main page).";
            let graphs = concat!(
                "The graphs are those of the airOS 8 web's main page; airOS 6 shows others, in its ",
                "web."
            );
            let airview = concat!(
                "On airOS 6, airView is a Java application of its web (Tools menu); this program does ",
                "not show it."
            );
            let its = [stations, graphs, airview];
            assert_eq!(its.map(has), [says; 3], "{shown}");
            // (in that order)
            let at = |text| shown.find(&tr(text, &[]).split_whitespace().collect::<String>());
            assert!(!says || at(stations) < at(graphs) && at(graphs) < at(airview));
        }
    });
}

/// E03-REQ-116.1, 116.2, 137, 141.2, 143, 78, 79: every state, drawn at each size, language and look; its
/// first one under "Reading…"; and its help.
#[test]
fn every_state_is_drawn() {
    every(|case| {
        let mut on = devices().of(case).scripted("status-drawn").unwrap();
        on.bench.turn().unwrap();
        on.bench.press(ENTER).unwrap();
        let reading_it = Progress {
            doing: "Reading…".to_owned(),
            done: None,
            stoppable: true,
        };
        on.flows.sends(What::Connected(stage::tower())).unwrap();
        on.flows.sends(What::Progress(reading_it, None)).unwrap();
        on.bench.turn().unwrap();
        let shown = on.bench.checked();
        assert!(shown.has("Reading…") && shown.row(0).starts_with(" Tower  NanoBeam"));
        let link = spoken(case, "─ Link ─", "─ Enlace ─");
        assert!(shown.has(&link) && shown.has("…"));
        assert_eq!(
            shown.has("Status") || shown.has("Estado"),
            case.size.0 >= 80
        );

        let when = now(&on);
        let first = status(&[-58]);
        on.flows
            .sends(What::Snapshot(snapshot(&first, when)))
            .unwrap();
        on.flows.ends(End::Stay).unwrap();
        on.bench
            .until("a session", |bench| bench.app.is_connected())
            .unwrap();
        on.bench.turn().unwrap();
        let shown = on.bench.checked();
        assert!(!shown.has("Reading…") && !is_muted(&shown, "-58 dBm"));
        assert!(shown.has(&spoken(case, "─ Link with shed ─", "─ Enlace con shed ─")));

        on.bench.press(KeyCode::Char('?')).unwrap();
        let shown = on.bench.checked();
        assert!(shown.has(&tr("Device and link status", &[])));
        assert!(shown.has(&spoken(case, "↑↓  scroll", "↑↓  bajar")));
        assert!(shown.has(&spoken(case, "Tab  panel", "Tab  panel")));
        on.bench.press(ESC).unwrap();

        passes(&mut on, 3.0).unwrap();
        let shown = on.bench.checked();
        let nobody = tr(
            "No answer for {seconds} s. Still trying.",
            &[("seconds", Arg::Str("3"))],
        );
        assert!(shown.has(&format!("! {nobody}")));
        assert!(shown.has(&spoken(case, "· 3 s ago ─", "· hace 3 s ─")));

        let refused = denied(Refusal::Refused);
        on.flows.sends(failure(refused, true)).unwrap();
        on.bench.turn().unwrap();
        on.bench.checked();
        on.bench.press(ENTER).unwrap();
        let shown = on.bench.checked();
        assert!(shown.has(&format!("! {}", tr("Access denied", &[]))));

        on.bench.press(ESC).unwrap();
        on.bench.checked();
        on.bench.press(ESC).unwrap();
        let asks = spoken(case, "Disconnect from Tower?", "¿Desconectar de Tower?");
        assert!(on.bench.checked().has(&asks));
        on.bench.hears(Event::Resize(98, 30)).unwrap();
        assert!(on.bench.checked().has(&asks));
    });
}
