//! The live sections by themselves (E03-REQ-57 to 60), on a written web and a clock of the test: their
//! rates and their times, how they are left, the status that the session keeps, and the password asked
//! over a reading; how Graphs, Alignment and airView start (E03-REQ-125 to 129.4), and the stations,
//! which are read once (E03-REQ-123). What they send and show beside the Python's is `watched.rs`'s.
//!
//! Every user, password and session here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;
mod stage;

use std::sync::Arc;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_device_status::port::value::Fields;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::What;
use airos_tui_flows::live::{AirView, Data};
use airos_tui_flows::look::{AIRVIEW_VIEWS, AirviewSession, Alignment, alignment, view};
use airos_tui_flows::session::Session;
use airos_tui_io::clock::Clock as _;
use airos_tui_io::error::Error;
use airos_tui_testing::{made_station, made_status, with};
use common::{R, page};
use face::{NONE, api, page_of, refused, too_deep};
use serde_json::{Value, json};
use stage::{
    Antenna, Reaction, Shows, Stage, airing, asked, ended, json_page, only, requests, rounded,
    scan, spectrum, stations_text, times,
};

const AT: &str = "127.0.0.164:0";
const STATUS: &str = "GET /status.cgi";
const SPECTRUM: &str = "GET /airviewdata.cgi";
const LOGIN: &str = "POST /api/auth";

/// A live section, and what it reads.
#[derive(Clone, Copy)]
struct Section {
    name: &'static str,
    flavor: Flavor,
    /// The page whose answers its readings are.
    page: &'static str,
    reads: fn(&mut Session, &Asking<'_>) -> Result<(), Error>,
    /// The seconds from a read to the next one, and whether they count from its start.
    every: (f64, bool),
    /// How many reads go one after another before the first pause.
    at_once: usize,
}

const FROM_START: (f64, bool) = (1.0, true);

/// Status, Graphs, Alignment and airView; the first and the third on both airOS.
const SECTIONS: [Section; 6] = [
    section("status", Flavor::V8, |s, asking| s.read_status(asking)),
    section("status", Flavor::V6, |s, asking| s.read_status(asking)),
    // (its first status says whose they are)
    Section {
        at_once: 2,
        ..section("graphs", Flavor::V8, |s, asking| s.read_graphs(asking))
    },
    // (on airOS 8, its first status says which stations there are)
    Section {
        every: (1.0, false),
        at_once: 2,
        ..section("alignment", Flavor::V8, |s, asking| {
            s.read_alignment(asking)
        })
    },
    Section {
        every: (1.0, false),
        ..section("alignment", Flavor::V6, |s, asking| {
            s.read_alignment(asking)
        })
    },
    Section {
        page: SPECTRUM,
        every: (0.8, false),
        ..section("airview", Flavor::V8, |s, asking| s.read_airview(asking))
    },
];

const fn section(
    name: &'static str,
    flavor: Flavor,
    reads: fn(&mut Session, &Asking<'_>) -> Result<(), Error>,
) -> Section {
    Section {
        name,
        flavor,
        page: STATUS,
        reads,
        every: FROM_START,
        at_once: 1,
    }
}

impl Section {
    fn is_status(&self) -> bool {
        self.name == "status"
    }

    /// Its `n`th good answer, from 1.
    fn good(&self, n: i64) -> Vec<u8> {
        if self.page == SPECTRUM {
            return spectrum(n);
        }
        let mut status = airing(2, -1);
        status["made-up"] = json!(n);
        json_page(&status)
    }

    /// An antenna whose answers to it take `takes`: good ones, but for those of `bad`, by their
    /// places. Its other pages take no time.
    fn antenna(&self, takes: &[f64], bad: &[(usize, Vec<u8>)]) -> Antenna {
        let answers = takes.iter().zip(1..).enumerate().map(|(i, (takes, n))| {
            let bad = bad.iter().find(|(at, _)| *at == i);
            let answer = bad.map_or_else(|| self.good(n), |(_, bad)| bad.clone());
            (*takes, answer)
        });
        let answers: Vec<_> = answers.collect();
        Antenna::default()
            .with(STATUS, [(0.0, json_page(&airing(2, -1)))])
            .with(self.page, answers)
    }

    fn stage(&self, antenna: Antenna) -> R<Stage> {
        Stage::new(AT, self.flavor, antenna)
    }

    /// When its next read starts, after one from `start` to `end`.
    fn next(&self, start: f64, end: f64) -> f64 {
        match self.every {
            (every, true) => (start + every).max(end),
            (every, false) => end + every,
        }
    }

    /// When its reads start, for answers that take that: the first one at 0 s, but for Status, which
    /// starts with a status of 0 s.
    fn starts(&self, takes: &[f64]) -> Vec<f64> {
        let mut start = if self.is_status() { 1.0 } else { 0.0 };
        let starts = takes.iter().zip(1..).map(|(takes, n)| {
            let this = start;
            start = if n < self.at_once {
                this + takes
            } else {
                self.next(this, this + takes)
            };
            rounded(this)
        });
        starts.collect()
    }
}

/// The readings and the failures of a log, but for the statuses of airView.
fn given(log: &[Value]) -> Vec<Value> {
    let given = |entry: &&Value| entry[0] == "reading" || entry[0] == "failure";
    let own = |entry: &&Value| entry[2] != "airview runs" && entry[2] != "airview status";
    log.iter().filter(given).filter(own).cloned().collect()
}

/// E03-REQ-57.1, 57.3.
#[test]
fn each_section_keeps_its_rate() {
    for section in SECTIONS {
        let takes = [0.3, 0.3, 2.5, 0.3, 0.3];
        let mut stage = section
            .stage(section.antenna(&takes, &[(3, NONE.to_vec())]))
            .unwrap();
        stage.leaves_after(section.starts(&takes)[4] + 0.1);
        let end = stage.runs(section.reads);
        assert_eq!(ended(&end), "well");
        let log = stage.log.take();
        let starts = section.starts(&takes);
        if section.is_status() {
            assert_eq!(starts, [1.0, 2.0, 3.0, 5.5, 6.5]);
        }
        if section.at_once == 2 {
            let graphs = [0.0, 0.3, 1.3, 3.8, 4.8];
            let alignment = [0.0, 0.3, 1.6, 5.1, 6.4];
            let is_graphs = section.name == "graphs";
            assert_eq!(starts, if is_graphs { graphs } else { alignment });
        }
        assert_eq!(asked(&log, section.page), starts, "{}", section.name);
        // Each one with the time when its read started, and the lost one goes on.
        let mut given = given(&log);
        if section.is_status() {
            assert_eq!(given.remove(0), json!(["reading", 0.0, "status"]));
        }
        assert_eq!(times(&given), starts, "{}", section.name);
        let kinds = given.iter().map(|entry| entry[0].as_str().unwrap());
        let expected = ["reading", "reading", "reading", "failure", "reading"];
        assert_eq!(kinds.collect::<Vec<_>>(), expected);
        assert_eq!(
            (&given[3][2], &given[3][3]),
            (&json!("error"), &json!(false))
        );
    }
}

/// E03-REQ-57.6.
#[test]
fn a_slip_ends_it() {
    let mut cases: Vec<(Section, Antenna, usize)> = Vec::new();
    for section in SECTIONS {
        let slip = section.antenna(&[0.3, 0.3], &[(1, too_deep())]);
        cases.push((section, slip, 2));
    }
    // airView's, at its first status and at the next one; Graphs', in what it does with a good answer.
    let [.., airview] = SECTIONS;
    for good in [0, 1] {
        let mut statuses = vec![(0.0, json_page(&airing(2, -1))); good];
        statuses.push((0.0, too_deep()));
        let antenna = airview.antenna(&[0.3], &[]).with(STATUS, statuses);
        cases.push((airview, antenna, 0));
    }
    let odd = json_page(&json!({"host": [1]}));
    cases.push((
        SECTIONS[2],
        SECTIONS[2].antenna(&[0.3, 0.3], &[(1, odd)]),
        2,
    ));
    for (section, antenna, reads) in cases {
        let mut stage = section.stage(antenna).unwrap();
        stage.leaves_after(60.0);
        let end = stage.runs(section.reads);
        assert_eq!(ended(&end), "bug", "{}", section.name);
        let log = stage.log.take();
        assert_eq!(asked(&log, section.page).len(), reads, "{}", section.name);
        assert!(only(&log, "failure").is_empty() && only(&log, "over").is_empty());
        let last = requests(&log).last().map_or(0.0, |(_, when)| *when);
        assert!(stage.clock.monotonic() <= last + 0.31, "{}", section.name);
    }
}

/// E03-REQ-57.8, 57.9.
#[test]
fn a_stop_ends_it() {
    for section in SECTIONS {
        let takes = [0.3; 3];
        let starts = section.starts(&takes);
        let first = section.at_once;
        // In the first pause; during the read after it, that answers or that fails.
        for (leaves, lost, reads) in [
            (starts[first - 1] + 0.5, false, first),
            (starts[first] + 0.1, false, first + 1),
            (starts[first] + 0.1, true, first + 1),
        ] {
            let bad: &[_] = if lost { &[(first, NONE.to_vec())] } else { &[] };
            let mut stage = section.stage(section.antenna(&takes, bad)).unwrap();
            stage.leaves_after(leaves);
            assert_eq!(ended(&stage.runs(section.reads)), "well");
            let log = stage.log.take();
            assert_eq!(
                asked(&log, section.page),
                starts[..reads],
                "{}",
                section.name
            );
            let given = given(&log);
            assert_eq!(given.len(), reads + usize::from(section.is_status()));
            let last = given.last().unwrap();
            assert_eq!(last[0], if lost { "failure" } else { "reading" });
            assert!(!lost || last[3] == false);
            assert!(only(&log, "over").is_empty());
            // (no wait after it)
            let over = if reads == first {
                leaves
            } else {
                starts[first] + 0.3
            };
            assert!(
                (stage.clock.monotonic() - over).abs() < 1e-6,
                "{}",
                section.name
            );
        }
        // Before it reads at all.
        let mut stage = section.stage(section.antenna(&takes, &[])).unwrap();
        stage.stop.set();
        assert_eq!(ended(&stage.runs(section.reads)), "well");
        assert!(stage.log.take().is_empty());
    }
    // airView left during its first status, and during the next one: nothing after it (E03-REQ-129.1).
    let [.., airview] = SECTIONS;
    for (leaves, statuses) in [(0.1, &[0.0][..]), (0.4, &[0.0, 0.3])] {
        let slow = airview.antenna(&[0.3], &[]);
        let slow = slow.with(STATUS, [(0.3, json_page(&airing(2, -1)))]);
        let mut stage = airview.stage(slow).unwrap();
        stage.leaves_after(leaves);
        assert_eq!(ended(&stage.runs(airview.reads)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), statuses);
        assert_eq!(requests(&log).len(), statuses.len());
        assert!(given(&log).is_empty() && only(&log, "snapshot").len() == 1);
        assert_eq!(only(&log, "reading").len(), statuses.len());
    }
}

/// A command, and what its antenna gives.
type Command = Box<dyn Fn(&mut Session, &Asking<'_>) -> Result<(), Error>>;

/// E03-REQ-57.10, 57.11: ten commands, each with when it is left and the number of its last status that
/// answered, with its time; none if it read none.
#[test]
fn the_session_keeps_the_last_status() {
    let status = |n: i64| {
        let mut status = airing(2, -1);
        status["made-up"] = json!(n);
        status
    };
    let good = |n| (0.25, json_page(&status(n)));
    let lost = || (0.25, NONE.to_vec());
    let three = || Antenna::default().with(STATUS, [good(1), good(2), lost()]);
    let of_section = |i: usize| -> Command { Box::new(SECTIONS[i].reads) };
    let survey = || -> Command { Box::new(|s, asking| s.survey(asking)) };
    let survey_page = "GET /survey.json.cgi";
    let scans = |goes_on| three().with(survey_page, [(0.25, scan(goes_on, &[-60])), lost()]);
    let refusing = |third| three().with(STATUS, [good(1), good(2), (0.25, third)]);
    // (airView's status is read again in the step that starts 1 s after the last one)
    let airview = three().with(SPECTRUM, (1..9).map(|n| (0.25, spectrum(n))));
    type Case = (&'static str, Command, Antenna, f64, Option<(i64, f64)>);
    let commands: [Case; 10] = [
        ("graphs", of_section(2), three(), 2.5, Some((2, 0.25))),
        ("alignment", of_section(3), three(), 3.0, Some((2, 0.25))),
        ("airview", of_section(5), airview, 3.0, Some((2, 0.25))),
        ("status", of_section(0), three(), 3.5, Some((2, 2.0))),
        (
            "the survey, left",
            survey(),
            scans(true),
            1.8,
            Some((1, 0.0)),
        ),
        ("the survey", survey(), scans(false), 90.0, Some((1, 0.0))),
        (
            "graphs, with no password",
            of_section(2),
            refusing(page_of(403)).with(LOGIN, [(0.0, refused())]),
            90.0,
            Some((2, 0.25)),
        ),
        (
            "graphs, with a slip",
            of_section(2),
            refusing(too_deep()),
            90.0,
            Some((2, 0.25)),
        ),
        (
            "ping",
            Box::new(|s, asking| s.ping(asking)),
            three().with("POST /pingtest_action.cgi", [lost()]),
            90.0,
            None,
        ),
        (
            "status, left before it reads",
            of_section(0),
            three(),
            0.5,
            None,
        ),
    ];
    for (name, command, antenna, leaves, last) in commands {
        let mut stage = Stage::new(AT, Flavor::V8, antenna).unwrap();
        stage.leaves_after(leaves);
        let _ = stage.runs(&*command);
        let log = stage.log.take();
        let snapshots = only(&log, "snapshot");
        let Some((n, when)) = last else {
            assert!(snapshots.is_empty(), "{name}: {snapshots:?}");
            assert_eq!((stage.session.when, stage.session.status.len()), (0.0, 0));
            continue;
        };
        let expected = json!(["snapshot", when, status(n)]);
        assert_eq!(snapshots.len(), 1, "{name}");
        assert_eq!(log.last(), Some(&expected), "{name}");
        assert_eq!(rounded(stage.session.when), when, "{name}");
        assert_eq!(json!(*stage.session.status), status(n), "{name}");
    }
}

/// E03-REQ-58 to 58.2.
#[test]
fn status_starts_with_the_last_one() {
    let [status, _, _, alignment, ..] = SECTIONS;
    for (opens, first_read) in [(0.4, 1.0), (3.0, 3.0)] {
        let mut stage = status.stage(status.antenna(&[0.25; 9], &[])).unwrap();
        stage.session.status = Arc::new(airing(7, 7).as_object().unwrap().clone());
        stage.clock.pass(opens);
        stage.leaves_after(4.0);
        stage.shows = shows_statuses().into();
        assert_eq!(ended(&stage.runs(status.reads)), "well");
        let log = stage.log.take();
        // (its time is the one when it was asked, before the section was entered)
        assert_eq!(log[0], json!(["reading", 0.0, airing(7, 7)]));
        assert_eq!(asked(&log, STATUS)[..2], [first_read, first_read + 1.0]);
    }
    // After Alignment, whose last read fails.
    let bad = [(2, NONE.to_vec())];
    let antenna = status.antenna(&[0.25; 9], &bad);
    let mut stage = status.stage(antenna).unwrap();
    stage.leaves_after(2.0);
    stage.runs(alignment.reads).unwrap();
    assert_eq!(asked(&stage.log.take(), STATUS), [0.0, 0.25, 1.5]);
    stage.stop = Default::default();
    stage.leaves_after(2.0);
    stage.shows = shows_statuses().into();
    stage.runs(status.reads).unwrap();
    let log = stage.log.take();
    assert_eq!(log[0][1], 0.25);
    assert_eq!(log[0][2]["made-up"], 2);
    assert_eq!(asked(&log, STATUS)[0], 2.0);
}

/// A status that Status cannot show: one that a unit fails on, and one that it refuses with a
/// `ValueError`, for a place that is not on Earth. Both are slips of the program, as the Python tells them.
fn odd_ones() -> [Value; 2] {
    let far = json!({"distance": 100, "remote": {"gps": {"lat": "95", "lon": "10"}}});
    let far = json!({"wireless": {"distance": 100, "sta": [far]},
                     "gps": {"fix": 1, "lat": "1e20", "lon": "95"}});
    [json!({"wireless": [1]}), far]
}

/// E03-REQ-122.14, 122.16.
#[test]
fn a_status_that_cannot_be_shown() {
    let [status, ..] = SECTIONS;
    for odd in odd_ones() {
        // After a good one: it ends, with nothing given of it, and the session keeps the good one.
        let antenna = status.antenna(&[0.25; 4], &[(1, json_page(&odd))]);
        let mut stage = status.stage(antenna).unwrap();
        stage.leaves_after(60.0);
        assert_eq!(ended(&stage.runs(status.reads)), "bug");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), [1.0, 2.0]);
        assert_eq!(times(&given(&log)), [0.0, 1.0]);
        assert!(only(&log, "failure").is_empty() && only(&log, "over").is_empty());
        let mut good = airing(2, -1);
        good["made-up"] = json!(1);
        assert_eq!(log.last(), Some(&json!(["snapshot", 1.0, good])));
        assert_eq!(only(&log, "snapshot").len(), 1);
        assert_eq!(
            (json!(*stage.session.status), stage.session.when),
            (good, 1.0)
        );

        // Entered again, it starts with a request; and the next time, with what that one gave.
        stage.stop = Default::default();
        let again = rounded(stage.clock.monotonic());
        stage.leaves_after(0.5);
        assert_eq!(ended(&stage.runs(status.reads)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), [again]);
        assert_eq!(times(&given(&log)), [again]);
        stage.stop = Default::default();
        stage.leaves_after(0.1);
        assert_eq!(ended(&stage.runs(status.reads)), "well");
        let log = stage.log.take();
        assert_eq!((times(&given(&log)), requests(&log)), (vec![again], vec![]));

        // The one read while connecting: no request, and nothing given. Entered again, a request, also
        // after one that failed.
        let antenna = status.antenna(&[0.25; 4], &[(0, NONE.to_vec())]);
        let mut stage = status.stage(antenna).unwrap();
        stage.session.status = Arc::new(odd.as_object().unwrap().clone());
        assert_eq!(ended(&stage.runs(status.reads)), "bug");
        assert!(stage.log.take().is_empty());
        for (n, kind) in ["failure", "reading"].into_iter().enumerate() {
            stage.stop = Default::default();
            let again = rounded(stage.clock.monotonic());
            stage.leaves_after(0.5);
            assert_eq!(ended(&stage.runs(status.reads)), "well");
            let log = stage.log.take();
            assert_eq!(asked(&log, STATUS), [again], "{n}");
            assert_eq!(given(&log)[0][0], kind);
        }
    }
    // The other sections do not keep one either.
    for (section, odd) in [
        (SECTIONS[2], json!({"host": [1]})),
        (SECTIONS[3], json!({"wireless": [1]})),
    ] {
        let antenna = section.antenna(&[0.25; 4], &[(1, json_page(&odd))]);
        let mut stage = section.stage(antenna).unwrap();
        stage.leaves_after(60.0);
        assert_eq!(ended(&stage.runs(section.reads)), "bug");
        assert_eq!(stage.session.status["made-up"], 1, "{}", section.name);
    }
}

/// Each reading of Status, with its time and its status.
fn shows_statuses() -> stage::Shows {
    Box::new(|what| match what {
        What::Reading(reading) => match &reading.data {
            Data::Status(status) => vec![json!(["reading", reading.when, **status])],
            _ => vec![json!(["another reading"])],
        },
        _ => Vec::new(),
    })
}

/// The antenna refuses the session at the read `at` of a section, and then the login: with the logins
/// that follow, and what that read gives when it is sent again.
fn refusing(section: &Section, at: usize, logins: &[Vec<u8>], again: Vec<u8>) -> Antenna {
    let bad = [(at, page_of(403)), (at + 1, again)];
    let logins = [refused()]
        .iter()
        .chain(logins)
        .cloned()
        .collect::<Vec<_>>();
    let logins = logins.into_iter().map(|login| (0.1, login));
    section.antenna(&[0.3; 12], &bad).with(LOGIN, logins)
}

/// E03-REQ-59 to 59.2.
#[test]
fn the_password_over_a_reading() {
    for section in SECTIONS {
        if section.flavor == Flavor::V6 {
            continue; // (its login is of `session.rs`)
        }
        let antenna = refusing(&section, 2, &[api(1)], section.good(3));
        let mut stage = section.stage(antenna).unwrap();
        stage.reactions = vec![(30.0, Reaction::Gives("made-up-new"))].into();
        let third = section.starts(&[0.3; 3])[2];
        stage.leaves_after(third + 33.0);
        assert_eq!(ended(&stage.runs(section.reads)), "well");
        let log = stage.log.take();
        assert_eq!(only(&log, "form").len(), 1);

        // The third read, its login, nothing for 30 s; the login and that read alone.
        let asks = rounded(third + 0.4);
        assert_eq!(times(&only(&log, "form")), [asks], "{}", section.name);
        let again = rounded(asks + 30.1);
        let sent = requests(&log);
        let refused = sent.iter().position(|(page, _)| page == LOGIN).unwrap();
        let page = section.page.to_owned();
        let login = LOGIN.to_owned();
        assert_eq!(
            sent[refused - 1..refused + 3],
            [
                (page.clone(), third),
                (login.clone(), rounded(third + 0.3)),
                (login, rounded(asks + 30.0)),
                (page.clone(), again),
            ],
            "{}",
            section.name
        );
        // Its reading has the time of the one sent again, from which the next one counts.
        let given = given(&log);
        let there = times(&given).iter().position(|when| *when == again);
        assert_eq!(given[there.unwrap()][0], "reading");
        let next = asked(&log, section.page);
        let next = next.into_iter().find(|when| *when > again).unwrap();
        assert_eq!(
            next,
            rounded(section.next(again, again + 0.3)),
            "{}",
            section.name
        );
    }
}

/// E03-REQ-59.1, 59.2: airView refused at its status, which goes once more alone, and from which its
/// next status counts.
#[test]
fn the_password_over_the_status_of_airview() {
    let [.., airview] = SECTIONS;
    let running = || json_page(&airing(2, -1));
    let statuses = [
        (0.0, running()),
        (0.0, running()),
        (0.0, running()),
        (0.0, page_of(403)),
        (0.0, running()),
    ];
    let logins = [(0.0, refused()), (0.0, api(1))];
    // (the spectrum repeats from the refused step on: its pauses are then of 0.4 s)
    let antenna = airview.antenna(&[0.25; 12], &[(2, spectrum(2)), (3, spectrum(2))]);
    let antenna = antenna.with(STATUS, statuses).with(LOGIN, logins);
    let mut stage = airview.stage(antenna).unwrap();
    stage.reactions = vec![(30.0, Reaction::Gives("made-up-new"))].into();
    stage.leaves_after(34.0);
    assert_eq!(ended(&stage.runs(airview.reads)), "well");
    let log = stage.log.take();
    // (the step at 32.75 s is within 1 s of the one sent again, and not of the refused one)
    assert_eq!(asked(&log, STATUS), [0.0, 0.0, 1.05, 2.1, 32.1, 33.4]);
    assert_eq!(asked(&log, SPECTRUM), [0.0, 1.05, 32.1, 32.75, 33.4]);
}

/// E03-REQ-60 to 60.2.
#[test]
fn no_password_ends_it() {
    for section in SECTIONS {
        if section.flavor == Flavor::V6 {
            continue;
        }
        let gives = |password| (1.0, Reaction::Gives(password));
        for (reaction, logins) in [((1.0, Reaction::Cancels), 1), (gives("made-up-wrong"), 2)] {
            // (the page refuses each read from the second one on, until a login is taken)
            let bad: Vec<_> = (1..5).map(|at| (at, page_of(403))).collect();
            let mut refusals = vec![(0.0, refused()); logins + 1];
            refusals.push((0.0, api(1)));
            let antenna = section.antenna(&[0.3; 12], &bad[..2]).with(LOGIN, refusals);
            let mut stage = section.stage(antenna).unwrap();
            stage.reactions = vec![reaction, gives("made-up-new")].into();
            assert_eq!(ended(&stage.runs(section.reads)), "well");
            let log = stage.log.take();
            let mut last = given(&log).pop().unwrap();
            last[1] = Value::Null;
            assert_eq!(last, json!(["failure", null, "refused", true]));
            let sent = requests(&log);
            assert_eq!(
                sent.iter().filter(|(page, _)| page == LOGIN).count(),
                logins
            );
            assert_eq!(only(&log, "form").len(), 1, "{}", section.name);
            // Nothing in 60 s; entered again, the question comes at its first read.
            stage.clock.pass(60.0);
            assert!(stage.log.take().is_empty());
            stage.leaves_after(5.0);
            assert_eq!(ended(&stage.runs(section.reads)), "well");
            let log = stage.log.take();
            assert_eq!(only(&log, "form").len(), 1, "{}", section.name);
            assert!(only(&log, "failure").is_empty(), "{log:?}");
        }
    }
}

/// E03-REQ-60: airView refused at each status, and at its spectrum while the management radio is on,
/// whose message takes the place of any other failure.
#[test]
fn no_password_ends_airview() {
    let [.., airview] = SECTIONS;
    let statuses = |statuses: &[Vec<u8>]| {
        let bad: Vec<_> = (0..9).map(|at| (at, page_of(403))).collect();
        let statuses = statuses.iter().map(|status| (0.0, status.clone()));
        airview.antenna(&[0.3; 9], &bad).with(STATUS, statuses)
    };
    let (runs, radio) = (json_page(&airing(2, -1)), json_page(&airing(3, 2)));
    let cases = [
        (statuses(&[page_of(403)]), vec![STATUS, LOGIN]),
        (
            statuses(&[runs.clone(), page_of(403)]),
            vec![STATUS, STATUS, LOGIN],
        ),
        (
            statuses(&[runs, radio]),
            vec![STATUS, STATUS, SPECTRUM, LOGIN],
        ),
    ];
    for (antenna, expected) in cases {
        let mut stage = airview
            .stage(antenna.with(LOGIN, [(0.0, refused())]))
            .unwrap();
        stage.reactions = vec![(1.0, Reaction::Cancels)].into();
        stage.leaves_after(5.0);
        assert_eq!(ended(&stage.runs(airview.reads)), "well");
        let log = stage.log.take();
        let sent = requests(&log).into_iter().map(|(page, _)| page);
        assert_eq!(sent.collect::<Vec<_>>(), expected);
        let mut given = given(&log);
        given[0][1] = Value::Null;
        assert_eq!(given, [json!(["failure", null, "refused", true])]);
    }
}

/// E03-REQ-60.3.
#[test]
fn another_error_after_the_password() {
    for section in SECTIONS {
        if section.flavor == Flavor::V6 {
            continue;
        }
        // A right one whose login gets no answer; one whose read is then rejected, after another
        // login.
        let lost = refusing(&section, 1, &[NONE.to_vec()], section.good(3));
        let bad: Vec<_> = (1..4).map(|at| (at, page_of(403))).collect();
        let logins = [refused(), api(1), api(2)].map(|login| (0.0, login));
        let rejected = section.antenna(&[0.3; 12], &bad).with(LOGIN, logins);
        for (antenna, kind) in [(lost, "error"), (rejected, "rejected")] {
            let mut stage = section.stage(antenna).unwrap();
            stage.reactions = vec![(1.0, Reaction::Gives("made-up-new"))].into();
            stage.leaves_after(6.0);
            assert_eq!(ended(&stage.runs(section.reads)), "well");
            let log = stage.log.take();
            let failures = only(&log, "failure");
            assert_eq!(failures.len(), 1, "{}", section.name);
            assert_eq!(
                (&failures[0][2], &failures[0][3]),
                (&json!(kind), &json!(false))
            );
            assert_eq!(only(&log, "form").len(), 1);
            // It goes on, with no other question.
            let after = log.iter().position(|entry| entry[0] == "failure").unwrap();
            assert!(
                !only(&log[after..], "reading").is_empty(),
                "{}",
                section.name
            );
        }
    }
}

/// E03-REQ-57.17: what airView says of a page that is none of its own.
#[test]
fn airview_says_what_failed() {
    let [.., airview] = SECTIONS;
    let antenna = airview.antenna(&[0.3; 3], &[(1, page(500, "", "busy"))]);
    let mut stage = airview.stage(antenna).unwrap();
    stage.leaves_after(1.5);
    stage.shows = (Box::new(|what: &What| match what {
        What::Failure(failure) => vec![json!([failure.error.to_string()])],
        _ => Vec::new(),
    }) as stage::Shows)
        .into();
    stage.runs(airview.reads).unwrap();
    let log = stage.log.take();
    let said = log
        .iter()
        .filter(|entry| entry[0] != "request")
        .collect::<Vec<_>>();
    assert_eq!(said, [&json!(["airviewdata.cgi answered HTTP 500: busy"])]);
}

/// The status of an access point in PtMP with those stations, each by its MAC and its name.
fn linked(stations: &[(&str, &str)]) -> Value {
    let stations = stations.iter().map(|(mac, name)| {
        let mut station = made_station();
        station["mac"] = json!(mac);
        station["remote"]["hostname"] = json!(name);
        station
    });
    made_status("ap-ptmp", &stations.collect::<Vec<_>>())
}

const TWO: [(&str, &str); 3] = [
    ("", "with no MAC"),
    ("02:00:00:00:00:02", "shed"),
    ("02:00:00:00:00:03", ""),
];

/// What Graphs gives: whose graphs they are, how many points this device's have, and whether the last one
/// is of now.
fn shows_ends() -> Shows {
    Box::new(|what| match what {
        What::Reading(reading) => match &reading.data {
            Data::Graphs { of, graphs, .. } => {
                let other = of.other.as_ref().map(|other| (&other.mac, other.title()));
                let points = graphs.as_ref().map(|graphs| {
                    let latency = &graphs.local.points[6];
                    latency.iter().filter(|point| **point > 0.0).count()
                });
                vec![json!(["reading", reading.when, other, of.average, points])]
            }
            _ => vec![json!(["another reading"])],
        },
        what => vec![stage::entry(what)],
    })
}

/// Graphs on an antenna that answers that to its statuses, each after 0.25 s.
fn graphs_of(answers: impl IntoIterator<Item = Vec<u8>>) -> R<Stage> {
    let answers = answers.into_iter().map(|answer| (0.25, answer));
    let antenna = Antenna::default().with(STATUS, answers.collect::<Vec<_>>());
    let mut stage = SECTIONS[2].stage(antenna)?;
    stage.shows = shows_ends().into();
    Ok(stage)
}

/// E03-REQ-124.1, 124.2, 125.1 to 125.3: a first status that nobody answers, that is an error, and that has
/// two stations, which is asked once; and what comes after the answer.
#[test]
fn graphs_ask_for_their_first_status_until_it_comes() {
    let good = || json_page(&linked(&TWO));
    let mut stage = graphs_of([NONE.to_vec(), NONE.to_vec(), page_of(500), good()]).unwrap();
    stage.reactions = vec![(20.0, Reaction::Chooses(1))].into();
    stage.leaves_after(26.0);
    assert_eq!(ended(&stage.runs(SECTIONS[2].reads)), "well");
    let log = stage.log.take();
    // (a status each second until it answers; none for 20 s; one at once, and one a second from it)
    let times_of = [0.0, 1.0, 2.0, 3.0, 23.25, 24.25, 25.25];
    assert_eq!(asked(&log, STATUS), times_of);
    let failures = only(&log, "failure");
    assert_eq!(times(&failures), [0.0, 1.0, 2.0]);
    assert!(failures.iter().all(|failure| failure[3] == false));
    let question = json!([
        "choose",
        3.25,
        "Graphs",
        "Which station, as the other end?",
        ["shed  02:00:00:00:00:02", "?  02:00:00:00:00:03"]
    ]);
    assert_eq!(only(&log, "choose"), [question]);
    let other = json!(["02:00:00:00:00:03", "02:00:00:00:00:03"]);
    let expected: Vec<Value> = [Value::Null, json!(0), json!(0), json!(1)]
        .into_iter()
        .zip(&times_of[3..])
        .map(|(points, when)| json!(["reading", when, other, true, points]))
        .collect();
    assert_eq!(only(&log, "reading"), expected);
}

/// E03-REQ-125, 125.1, 125.5: who is asked for: none with one station that has a MAC, or with none; and
/// every one of 41.
#[test]
fn graphs_ask_which_of_several_stations() {
    let many: Vec<(String, String)> = (1..=41)
        .map(|n| (format!("02:00:00:00:01:{n:02}"), format!("station-{n}")))
        .collect();
    let many: Vec<(&str, &str)> = (many.iter())
        .map(|(mac, name)| (mac.as_str(), name.as_str()))
        .collect();
    let mut no_stations = linked(&[]);
    no_stations["wireless"]["mode"] = "ap-ptp".into();
    let cases = [
        (no_stations, 0, Value::Null, false),
        (
            linked(&TWO[..2]),
            0,
            json!(["02:00:00:00:00:02", "shed"]),
            true,
        ),
        (
            linked(&many),
            41,
            json!(["02:00:00:00:01:41", "station-41"]),
            true,
        ),
    ];
    for (status, rows, other, average) in cases {
        let mut stage = graphs_of([json_page(&status)]).unwrap();
        stage.reactions = vec![(1.0, Reaction::Chooses(40))].into();
        stage.leaves_after(3.0);
        assert_eq!(ended(&stage.runs(SECTIONS[2].reads)), "well");
        let log = stage.log.take();
        let asked = only(&log, "choose");
        assert_eq!(asked.len(), usize::from(rows > 0));
        let offered = asked
            .first()
            .map_or(0, |asked| asked[4].as_array().unwrap().len());
        assert_eq!(offered, rows);
        for reading in only(&log, "reading") {
            assert_eq!((&reading[2], &reading[3]), (&other, &json!(average)));
        }
    }
}

/// E03-REQ-125.4, 86.4: an Esc in the question, or the section left with it open, ends it well, with
/// nothing more sent and nothing given.
#[test]
fn graphs_with_no_station_chosen_end() {
    for reaction in [Reaction::Cancels, Reaction::Leaves] {
        let mut stage = graphs_of([json_page(&linked(&TWO))]).unwrap();
        stage.reactions = vec![(20.0, reaction)].into();
        assert_eq!(ended(&stage.runs(SECTIONS[2].reads)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), [0.0]);
        assert_eq!(only(&log, "choose").len(), 1);
        assert!(given(&log).is_empty());
        assert_eq!(rounded(stage.clock.monotonic()), 20.25);
        assert_eq!(log.last().unwrap()[0], "snapshot"); // (the session has it)
    }
}

/// E03-REQ-124.15, 137.12: what a unit refuses is a slip that ends Graphs: of its first status, of a later
/// one, and of its lines; and what only Status' refuses is not.
#[test]
fn graphs_that_cannot_be_drawn_end() {
    let good = linked(&TWO[..2]);
    let with = |path: &str, value: Value| {
        let mut status = good.clone();
        *status.pointer_mut(path).unwrap() = value;
        status
    };
    let huge = json!(2e305);
    let slips = [
        with("/wireless", json!([1])),
        with("/wireless/sta/1/mac", json!(["02:00:00:00:00:02"])),
        with("/wireless/sta/1/remote", json!([1])),
        with("/wireless/sta/1/airmax/dl_capacity", huge),
    ];
    for (n, slip) in slips.iter().enumerate() {
        for reads in [0, 10] {
            let answers = std::iter::repeat_n(json_page(&good), reads);
            let mut stage = graphs_of(answers.chain([json_page(slip)])).unwrap();
            stage.leaves_after(60.0);
            let end = stage.runs(SECTIONS[2].reads);
            let log = stage.log.take();
            // (a name counts only in the first status, and a capacity only from the second one on, whose
            // average is a point from the fourth one on)
            let expected = match (n, reads) {
                (2, 10) => None,
                (3, 0) => Some(4),
                (3, _) => Some(11),
                (_, reads) => Some(reads + 1),
            };
            let Some(expected) = expected else {
                assert_eq!(ended(&end), "well");
                continue;
            };
            assert_eq!(ended(&end), "bug", "{n}");
            assert_eq!(asked(&log, STATUS).len(), expected, "{n}");
            assert_eq!(given(&log).len(), expected - 1, "{n}");
            assert!(only(&log, "failure").is_empty());
        }
    }
    let odd = {
        let mut status = with("/host/totalram", json!("many"));
        status["host"]["freeram"] = json!("some");
        json_page(&status)
    };
    let mut stage = graphs_of([odd.clone()]).unwrap();
    stage.leaves_after(5.0);
    assert_eq!(ended(&stage.runs(SECTIONS[2].reads)), "well");
    assert_eq!(only(&stage.log.take(), "reading").len(), 6);
    let mut stage = stations_of([(0.25, odd)]).unwrap();
    assert_eq!(ended(&stage.runs(reads_stations)), "well");
    assert_eq!(only(&stage.log.take(), "list").len(), 1);
}

/// What the stations' section gives.
fn shows_stations() -> Shows {
    Box::new(|what| match what {
        What::Data(Data::Stations {
            stations,
            is_ap,
            when,
        }) => vec![json!(["list", when, is_ap, stations_text(stations)])],
        what => vec![stage::entry(what)],
    })
}

fn stations_of(answers: impl IntoIterator<Item = (f64, Vec<u8>)>) -> R<Stage> {
    let answers: Vec<_> = answers.into_iter().collect();
    let antenna = Antenna::default().with(STATUS, answers).with(
        LOGIN,
        [refused(), api(1), refused()].map(|login| (0.1, login)),
    );
    let mut stage = Stage::new(AT, Flavor::V8, antenna)?;
    stage.shows = shows_stations().into();
    Ok(stage)
}

fn reads_stations(session: &mut Session, asking: &Asking<'_>) -> Result<(), Error> {
    session.read_stations(asking)
}

/// Whose counters are those of the read `n`.
fn counted(n: u64) -> Vec<u8> {
    let mut status = linked(&TWO[1..2]);
    status["wireless"]["sta"][0]["stats"] = json!({"rx_bytes": n * 1_000_000, "tx_bytes": 0});
    json_page(&status)
}

/// E03-REQ-123.1, 123.2, 123.21: two reads, the second one 1 s after the first answer, under the progress
/// that the user can stop; also with the password asked again in either one, 10 s later.
#[test]
fn the_stations_are_read_twice() {
    // (the bytes are those between both answers, over the time between both)
    for (takes, starts, speed) in [
        ([0.0, 0.0], [0.0, 1.0], "8.00 Mbps"),
        ([0.6, 0.6], [0.0, 1.6], "5.00 Mbps"),
        ([0.6, 2.0], [0.0, 1.6], "2.67 Mbps"),
    ] {
        let mut stage = stations_of(takes.into_iter().zip([counted(1), counted(2)])).unwrap();
        assert_eq!(ended(&stage.runs(reads_stations)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), starts);
        assert_eq!(log[0], json!(["progress", "Reading the stations…", true]));
        let [list] = only(&log, "list").try_into().unwrap();
        assert_eq!(times(std::slice::from_ref(&list)), [starts[1]]);
        assert_eq!(
            (&list[2], &list[3][0][0]),
            (&json!(true), &json!("02:00:00:00:00:02"))
        );
        let text = list[3][0][1].as_str().unwrap();
        assert!(
            text.contains(&format!("Throughput RX      {speed}")),
            "{text}"
        );
        assert_eq!(rounded(stage.session.when), starts[1]);
        assert_eq!(
            rounded(stage.clock.monotonic()),
            rounded(starts[1] + takes[1])
        );
    }
    for at in [0, 1] {
        let answers = [counted(1), counted(2), counted(3)].map(|answer| (0.3, answer));
        let mut answers = answers.to_vec();
        answers.insert(at, (0.3, page_of(403)));
        let mut stage = stations_of(answers).unwrap();
        stage.reactions = vec![(10.0, Reaction::Gives("made-up-new"))].into();
        assert_eq!(ended(&stage.runs(reads_stations)), "well");
        let log = stage.log.take();
        let expected = [[0.0, 10.5, 11.8], [0.0, 1.3, 11.8]][at];
        assert_eq!(asked(&log, STATUS), expected);
        assert_eq!(times(&only(&log, "list")), [11.8]);
        assert_eq!(only(&log, "form").len(), 1);
    }
}

/// E03-REQ-123.3, 88.4: stopped at any moment, it sends nothing more, and gives no list and no error, also
/// where the read under way fails or is refused.
#[test]
fn the_stations_stopped() {
    let answers = [
        counted(1),
        NONE.to_vec(),
        page_of(500),
        page_of(403),
        json_page(&json!([1])),
    ];
    // (before the first request; during it; in the second between both; and during the last one)
    for (leaves, reads) in [(None, 0), (Some(0.1), 1), (Some(0.8), 1), (Some(1.5), 2)] {
        for bad in &answers {
            let mut stage = stations_of(if reads == 2 || leaves == Some(0.8) {
                vec![(0.3, counted(1)), (0.3, bad.clone())]
            } else {
                vec![(0.3, bad.clone())]
            })
            .unwrap();
            match leaves {
                Some(leaves) => stage.leaves_after(leaves),
                None => stage.stop.set(),
            }
            assert_eq!(ended(&stage.runs(reads_stations)), "well");
            let log = stage.log.take();
            assert_eq!(asked(&log, STATUS).len(), reads, "{leaves:?}");
            assert!(only(&log, "list").is_empty(), "{leaves:?}");
            assert!(only(&log, "form").is_empty(), "{leaves:?}");
        }
    }
}

/// E03-REQ-137.10, 137.11: a read that fails ends it with its error, also a password that is not given; and
/// a status that a unit refuses is a slip, which the session does not keep.
#[test]
fn the_stations_that_fail() {
    let slip = json_page(&json!({"wireless": [1]}));
    let cases = [
        (page_of(500), "error"),
        (NONE.to_vec(), "error"),
        (json_page(&json!([1])), "error"),
        (page_of(403), "refused"),
        (slip, "bug"),
    ];
    for (bad, kind) in cases {
        for at in [0, 1] {
            let mut answers = vec![(0.3, counted(1)); at];
            answers.push((0.3, bad.clone()));
            let mut stage = stations_of(answers).unwrap();
            assert_eq!(ended(&stage.runs(reads_stations)), kind, "{at}");
            let log = stage.log.take();
            assert_eq!(asked(&log, STATUS).len(), at + 1, "{kind}");
            assert!(only(&log, "list").is_empty());
            assert_eq!(only(&log, "form").len(), usize::from(kind == "refused"));
            // (the last status that answered is the session's: the first one, or that of before)
            assert_eq!(only(&log, "snapshot").len(), at);
            assert_eq!(stage.session.status.is_empty(), at == 0);
        }
    }
}

/// What Alignment gives: the title of its link and each signal with the best one, or its sentence; and
/// nothing of its first status.
fn shows_signals() -> Shows {
    Box::new(|what| match what {
        What::Reading(reading) => match &reading.data {
            Data::Alignment { aligned, .. } => {
                let said = aligned.as_ref().map(|aligned| match alignment(aligned) {
                    Ok(Alignment::NoLink(why)) => json!(why),
                    Ok(Alignment::Link { title, sides, .. }) => {
                        let side = &sides[0];
                        json!([title, side.side.signal, side.best, side.below])
                    }
                    Err(error) => json!({ "error": error }),
                });
                vec![json!(["reading", reading.when, said])]
            }
            _ => vec![json!(["another reading"])],
        },
        what => vec![stage::entry(what)],
    })
}

/// The status of an antenna in that mode with those stations, each by its MAC, its name and its signal.
fn aimed(mode: &str, stations: &[(Value, &str, Value)]) -> Value {
    let stations = stations.iter().map(|(mac, name, signal)| {
        let mut station = made_station();
        station["mac"] = mac.clone();
        station["remote"]["hostname"] = json!(name);
        station["signal"] = signal.clone();
        station
    });
    made_status(mode, &stations.collect::<Vec<_>>())
}

/// Alignment on an antenna that answers that to its statuses, each after 0.25 s.
fn alignment_of(flavor: Flavor, answers: impl IntoIterator<Item = Vec<u8>>) -> R<Stage> {
    let answers = answers.into_iter().map(|answer| (0.25, answer));
    let antenna = Antenna::default().with(STATUS, answers.collect::<Vec<_>>());
    let mut stage = Stage::new(AT, flavor, antenna)?;
    stage.shows = shows_signals().into();
    Ok(stage)
}

fn aligns(session: &mut Session, asking: &Asking<'_>) -> Result<(), Error> {
    session.read_alignment(asking)
}

/// E03-REQ-126.4, 125, 125.6, 125.7: a first status that nobody answers, that is an error, and that has
/// two stations, which is asked once; and what comes after the answer.
#[test]
fn alignment_asks_for_its_first_status_until_it_comes() {
    let two = [
        (json!(""), "with no MAC", json!(-80)),
        (json!("02:00:00:00:00:02"), "shed", json!(-60)),
        (json!("02:00:00:00:00:03"), "", Value::Null),
    ];
    let good = json_page(&aimed("ap-ptmp", &two));
    let mut moved = two.clone();
    moved.swap(1, 2);
    (moved[2].2, moved[2].1) = (json!(-50), "renamed");
    let moved = json_page(&aimed("ap-ptmp", &moved));
    let answers = [NONE.to_vec(), NONE.to_vec(), page_of(500), good, moved];
    let mut stage = alignment_of(Flavor::V8, answers).unwrap();
    stage.reactions = vec![(20.0, Reaction::Chooses(0))].into();
    stage.leaves_after(26.0);
    assert_eq!(ended(&stage.runs(aligns)), "well");
    let log = stage.log.take();
    // (a status each second until it answers; none for 20 s; one at once, and then 1 s after each one ends)
    let times_of = [0.0, 1.0, 2.0, 3.0, 23.25, 24.5, 25.75];
    assert_eq!(asked(&log, STATUS), times_of);
    let failures = only(&log, "failure");
    assert_eq!(times(&failures), [0.0, 1.0, 2.0]);
    assert!(failures.iter().all(|failure| failure[3] == false));
    let question = json!([
        "choose",
        3.25,
        "Antenna alignment",
        "The link to align:",
        [
            "shed  (02:00:00:00:00:02, -60 dBm)",
            "02:00:00:00:00:03  (02:00:00:00:00:03, None dBm)"
        ]
    ]);
    assert_eq!(only(&log, "choose"), [question]);
    let link = json!(["Link with renamed", -50, "best -50 dBm", 0]);
    let readings = only(&log, "reading");
    assert_eq!(readings[0], json!(["reading", 3.0, null]));
    for (reading, when) in readings[1..].iter().zip(&times_of[4..]) {
        assert_eq!(*reading, json!(["reading", when, link]));
    }
    assert_eq!(readings.len(), 4);
    // One that takes 12 s to fail: the next one at once. On airOS 6 there is no such first status.
    for (flavor, starts) in [
        (Flavor::V8, [0.0, 12.0, 12.25]),
        (Flavor::V6, [0.0, 13.0, 14.25]),
    ] {
        let one = json_page(&aimed("sta-ptmp", &two[1..2]));
        let antenna = Antenna::default().with(STATUS, [(12.0, NONE.to_vec()), (0.25, one)]);
        let mut stage = Stage::new(AT, flavor, antenna).unwrap();
        stage.leaves_after(14.3);
        assert_eq!(ended(&stage.runs(aligns)), "well");
        assert_eq!(asked(&stage.log.take(), STATUS)[..3], starts);
    }
}

/// E03-REQ-125, 125.6, 125.8, 125.9: who is asked for, and who is aligned then.
#[test]
fn alignment_asks_which_of_several_stations() {
    let mac = |n: usize| json!(format!("02:00:00:00:01:{n:02}"));
    let many: Vec<_> = (1..=41).map(|n| (mac(n), "one", json!(-n64(n)))).collect();
    let none = (Value::Null, "with no MAC", json!(-80));
    let odd = (json!(["a MAC"]), "with an odd one", json!(-81));
    // (the stations of a status of that mode, how many rows, and the signal that it aligns)
    let cases = [
        ("ap-ptmp", many.clone(), 41, Some(-41)),
        ("sta-ptmp", many[..2].to_vec(), 2, Some(-2)),
        ("ap-ptmp", vec![none.clone(), many[0].clone()], 0, Some(-1)),
        ("ap-ptmp", vec![odd, many[0].clone()], 0, Some(-1)),
        (
            "sta-ptmp",
            vec![none.clone(), many[0].clone()],
            0,
            Some(-80),
        ),
        ("ap-ptmp", vec![none.clone()], 0, Some(-80)),
        (
            "ap-ptmp",
            vec![none, many[0].clone(), many[1].clone()],
            2,
            Some(-2),
        ),
        ("ap-ptmp", vec![], 0, None),
    ];
    for (n, (mode, stations, rows, signal)) in cases.into_iter().enumerate() {
        let mut stage = alignment_of(Flavor::V8, [json_page(&aimed(mode, &stations))]).unwrap();
        stage.reactions = vec![(1.0, Reaction::Chooses(rows.max(1) - 1))].into();
        stage.leaves_after(3.0);
        assert_eq!(ended(&stage.runs(aligns)), "well");
        let log = stage.log.take();
        let asked = only(&log, "choose");
        let offered = asked
            .first()
            .map_or(0, |of| of[4].as_array().unwrap().len());
        assert_eq!((asked.len(), offered), (usize::from(rows > 0), rows), "{n}");
        let last = only(&log, "reading").pop().unwrap();
        match signal {
            Some(signal) => assert_eq!(last[2][1], signal, "{n}"),
            None => assert!(last[2].is_string(), "{n}: {last}"),
        }
    }
}

fn n64(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(0)
}

/// E03-REQ-125.7: an Esc in the question, or the section left with it open, ends it well, with nothing
/// more sent and nothing given.
#[test]
fn alignment_with_no_station_chosen_ends() {
    for reaction in [Reaction::Cancels, Reaction::Leaves] {
        let mut stage = alignment_of(Flavor::V8, [json_page(&linked(&TWO))]).unwrap();
        stage.reactions = vec![(20.0, reaction)].into();
        assert_eq!(ended(&stage.runs(aligns)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, STATUS), [0.0]);
        assert_eq!(only(&log, "choose").len(), 1);
        assert!(given(&log).is_empty());
        assert_eq!(rounded(stage.clock.monotonic()), 20.25);
        assert_eq!(log.last().unwrap()[0], "snapshot"); // (the session has it)
    }
}

/// E03-REQ-137.17, 137.18: what a unit refuses is a slip that ends Alignment, of its first status and of a
/// later one; and what only Status' refuses is not.
#[test]
fn an_alignment_that_cannot_be_drawn_ends() {
    let good = linked(&TWO[1..2]);
    let with = |path: &str, value: Value| {
        let mut status = good.clone();
        *status.pointer_mut(path).unwrap() = value;
        json_page(&status)
    };
    let slips = [
        with("/wireless", json!([1])),
        with("/wireless/sta/0/remote", json!([1])),
    ];
    for slip in slips {
        for reads in [0, 10] {
            for flavor in [Flavor::V8, Flavor::V6] {
                let answers = std::iter::repeat_n(json_page(&good), reads);
                let mut stage = alignment_of(flavor, answers.chain([slip.clone()])).unwrap();
                stage.leaves_after(60.0);
                let end = stage.runs(aligns);
                let log = stage.log.take();
                if flavor == Flavor::V6 && ended(&end) == "well" {
                    continue; // (it reads nothing of the stations)
                }
                assert_eq!(ended(&end), "bug");
                assert_eq!(asked(&log, STATUS).len(), reads + 1);
                assert_eq!(given(&log).len(), reads);
                assert!(only(&log, "failure").is_empty());
            }
        }
    }
    let mut odd = good.clone();
    (odd["host"]["totalram"], odd["host"]["freeram"]) = (json!("many"), json!("some"));
    let mut stage = alignment_of(Flavor::V8, [json_page(&odd)]).unwrap();
    stage.leaves_after(5.0);
    assert_eq!(ended(&stage.runs(aligns)), "well");
    assert_eq!(only(&stage.log.take(), "reading").len(), 5);
}

/// airView on an antenna that answers those statuses, each after 0.25 s, and a new spectrum each time.
fn airview_of(statuses: impl IntoIterator<Item = Vec<u8>>, spectra: &[Vec<u8>]) -> R<Stage> {
    let slowly = |answer: Vec<u8>| (0.25, answer);
    let statuses: Vec<_> = statuses.into_iter().map(slowly).collect();
    let antenna = Antenna::default()
        .with(STATUS, statuses)
        .with(SPECTRUM, spectra.iter().cloned().map(slowly));
    Stage::new(AT, Flavor::V8, antenna)
}

fn airs(session: &mut Session, asking: &Asking<'_>) -> Result<(), Error> {
    session.read_airview(asking)
}

/// E03-REQ-129.1, 129.4, 138.11: a first status that nobody answers, and that is an error; and each answer
/// from there, a status before its spectrum too, with the time when it was asked.
#[test]
fn airview_asks_for_its_first_status_until_it_comes() {
    let spectra: Vec<_> = (1..9).map(spectrum).collect();
    let runs = json_page(&airing(2, -1));
    let answers = [NONE.to_vec(), NONE.to_vec(), page_of(500), runs.clone()];
    let answers = answers
        .into_iter()
        .chain([runs.clone(), NONE.to_vec(), runs]);
    let mut stage = airview_of(answers, &spectra).unwrap();
    stage.shows = with_answers().into();
    stage.leaves_after(6.2);
    assert_eq!(ended(&stage.runs(airs)), "well");
    let log = stage.log.take();
    let given: Vec<Value> = (log.iter())
        .filter(|entry| entry[0] == "reading" || entry[0] == "failure")
        .cloned()
        .collect();
    let expected = [
        json!(["failure", 0.0, "error", false]),
        json!(["failure", 1.0, "error", false]),
        json!(["failure", 2.0, "error", false]),
        json!(["reading", 3.0, "airview runs"]),
        json!(["reading", 3.25, "airview status", true]),
        json!(["reading", 3.5, "airview"]),
        // (its status fails, and its spectrum comes)
        json!(["reading", 4.55, "airview status", false]),
        json!(["reading", 4.8, "airview"]),
        json!(["reading", 5.85, "airview status", true]),
        json!(["reading", 6.1, "airview"]),
    ];
    let mut given = given;
    for entry in &mut given {
        entry[1] = rounded(entry[1].as_f64().unwrap()).into();
    }
    assert_eq!(given, expected);
}

/// Each event, and whether a status before a spectrum answered.
fn with_answers() -> Shows {
    Box::new(|what| {
        let mut entry = stage::entry(what);
        if let What::Reading(reading) = what
            && let Data::AirView(AirView::Status(got)) = &reading.data
            && let Some(entry) = entry.as_array_mut()
        {
            entry.push(got.is_ok().into());
        }
        vec![entry]
    })
}

/// E03-REQ-129, 129.3: an airView that does not run says why, once, and sends nothing more; entered again,
/// it reads again.
#[test]
fn an_airview_that_does_not_run_reads_nothing_more() {
    let statuses = [airing(0, -1), airing(3, 2), airing(2, -1)].map(|status| json_page(&status));
    let mut stage = airview_of(statuses, &[spectrum(1)]).unwrap();
    for _ in 0..2 {
        assert_eq!(ended(&stage.runs(airs)), "well");
        let log = stage.log.take();
        assert_eq!(requests(&log).len(), 1);
        let kinds: Vec<_> = log.iter().map(|entry| entry[0].clone()).collect();
        assert_eq!(kinds, ["request", "reading", "over", "snapshot"]);
        assert_eq!(log[1][2], "airview off");
        stage.clock.pass(60.0);
        assert!(stage.log.take().is_empty());
    }
    stage.leaves_after(2.0);
    assert_eq!(ended(&stage.runs(airs)), "well");
    assert!(asked(&stage.log.take(), SPECTRUM).len() > 1);
}

/// E03-REQ-137.17, 137.18: what a unit refuses is a slip that ends airView: of its first status, of a later
/// one, of a spectrum, and of what draws it; and what only Status, or the bar, refuses is not.
#[test]
fn an_airview_that_cannot_be_drawn_ends() {
    // (a spectrum with that in place of what it has there)
    let odd = |path: &str, of: &str| {
        let text = String::from_utf8(spectrum(3)).unwrap();
        let (_, body) = text.split_once("\r\n\r\n").unwrap();
        let mut spectrum: Value = serde_json::from_str(body).unwrap();
        *spectrum.pointer_mut(path).unwrap() = json!("ODD");
        spectrum.to_string().replace("\"ODD\"", of)
    };
    let huge = "9".repeat(400);
    // (one that is read well, and whose axis cannot be drawn)
    let wide = odd("/stFreqGridLabels", "[-1e308, 0, 1e308]");
    let mut session = AirviewSession::new(Fields::new());
    let read = serde_json::from_str(&wide).unwrap();
    session.give_read(Ok(&read)).unwrap();
    assert!(session.error.is_none() && session.blocked.is_none());
    let drawn = AIRVIEW_VIEWS.map(|name| view(&session, name, 80, 24, 0.0));
    assert!(drawn.iter().any(Result::is_err));
    let runs = json_page(&airing(2, -1));
    let far = r#"{"services": {"airview": HUGE}}"#.replace("HUGE", &"9".repeat(400));
    for good in [0, 10] {
        // Its spectrum: a whole number that no float holds, and that axis.
        let spectra: Vec<_> = (0..good).map(|_| spectrum(1)).collect();
        for (what, bad) in [
            ("a total", odd("/totalSamples/0", &huge)),
            ("a frequency", odd("/stFreqGridLabels/0", &huge)),
            ("its axis", wide.clone()),
        ] {
            let spectra = [spectra.clone(), vec![face::ok(bad)]].concat();
            let status = |n: usize| with(&airing(2, -1), json!({"host": {"uptime": n}}));
            let statuses = (1..30).map(|n| json_page(&status(n)));
            let mut stage = airview_of(statuses, &spectra).unwrap();
            stage.leaves_after(60.0);
            assert_eq!(ended(&stage.runs(airs)), "bug", "{what}");
            let log = stage.log.take();
            assert_eq!(asked(&log, SPECTRUM).len(), good + 1, "{what}");
            assert_eq!(given(&log).len(), good, "{what}");
            assert!(only(&log, "failure").is_empty());
            // (the last status was good: the session has it)
            let last = status(asked(&log, STATUS).len());
            assert_eq!(Value::Object(Fields::clone(&stage.session.status)), last);
            let snapshots = only(&log, "snapshot");
            assert_eq!(snapshots.len(), 1);
            assert_eq!(snapshots[0][2], last);
        }
        // Its status.
        let statuses = std::iter::repeat_n(runs.clone(), good).chain([face::ok(&far)]);
        let mut stage = airview_of(statuses, &[spectrum(1)]).unwrap();
        stage.leaves_after(60.0);
        assert_eq!(ended(&stage.runs(airs)), "bug");
        assert_eq!(asked(&stage.log.take(), STATUS).len(), good + 1);
    }
    let mut odd = airing(2, -1);
    odd["wireless"] = json!([1]);
    odd["host"] = json!({"totalram": "many", "freeram": "some"});
    let mut stage = airview_of([json_page(&odd)], &[spectrum(1)]).unwrap();
    stage.leaves_after(9.0);
    assert_eq!(ended(&stage.runs(airs)), "well");
    assert!(asked(&stage.log.take(), SPECTRUM).len() > 5);
}

/// E03-REQ-128.7: drawing a view, any and as often as it is, does not move the power of the moment: each
/// reading does, once.
#[test]
fn only_a_reading_moves_the_waveform() {
    let mut stage = airview_of([json_page(&airing(2, -1))], &[spectrum(3)]).unwrap();
    stage.shows = (Box::new(|what: &What| match what {
        What::Reading(reading) => match &reading.data {
            Data::AirView(AirView::Views(session)) => {
                let draws = || {
                    let views = AIRVIEW_VIEWS.map(|name| view(session, name, 80, 24, 0.0));
                    views.map(Result::unwrap)
                };
                let first = draws();
                assert_eq!((draws(), draws()), (first.clone(), first.clone()));
                vec![json!(first[0].chart.join("\n"))]
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }) as Shows)
        .into();
    stage.leaves_after(6.0);
    assert_eq!(ended(&stage.runs(airs)), "well");
    let log = stage.log.take();
    let drawn: Vec<_> = log.iter().filter(|entry| entry.is_string()).collect();
    // (three frames)
    assert!(drawn.len() > 5, "{}", drawn.len());
    assert!(drawn[0] != drawn[1] && drawn[1] != drawn[2] && drawn[0] != drawn[2]);
    assert!(drawn.windows(4).all(|frames| frames[0] == frames[3]));
}
