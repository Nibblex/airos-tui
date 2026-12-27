//! The site survey, Device Discovery, ping and traceroute by themselves (E03-REQ-57, 60, 61), on a
//! written web and a clock of the test: how they are left, their times, what they say meanwhile, and
//! the password asked over them. What they send and show beside the Python's is `watched.rs`'s, and the
//! speed test is `speed.rs`'s.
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
use airos_tui_flows::live::Data;
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::{Ping, Traceroute};
use airos_tui_io::clock::Clock as _;
use airos_tui_io::error::Error;
use common::R;
use face::{NONE, api, ok, page_of, refused, too_deep};
use serde_json::{Value, json};
use stage::{Antenna, Reaction, Stage, asked, ended, entry, json_page, only, requests, scan};

const AT: &str = "127.0.0.165:0";
const STATUS: &str = "GET /status.cgi";
const LOGIN: &str = "POST /api/auth";

/// A tool, whose requests take 0.3 s, but for the survey's status, which takes none.
#[derive(Clone, Copy)]
struct Tool {
    name: &'static str,
    /// The page that it asks again.
    page: &'static str,
    runs: fn(&mut Session, &Asking<'_>) -> Result<(), Error>,
    /// When its first three requests start.
    starts: [f64; 3],
    /// Whether it goes on after a request that fails, but for the survey's first one.
    goes_on: bool,
    /// Whether it gives its results at its end alone.
    at_end: bool,
}

const SURVEY: Tool = Tool {
    name: "survey",
    page: "GET /survey.json.cgi",
    runs: |session, asking| session.survey(asking),
    starts: [0.0, 0.8, 1.6],
    goes_on: true,
    at_end: true,
};

const DISCOVERY: Tool = Tool {
    name: "discovery",
    page: "POST /discovery.cgi",
    runs: |session, asking| session.discover(asking),
    // (its first two pauses are of 0 s)
    starts: [0.0, 0.3, 1.6],
    goes_on: true,
    at_end: true,
};

const PING: Tool = Tool {
    name: "ping",
    page: "POST /pingtest_action.cgi",
    runs: |session, asking| {
        session.tools.ping = Ping {
            ip: "192.0.2.9".to_owned(),
            count: 5,
            size: 56,
        };
        session.ping(asking)
    },
    starts: [0.0, 0.5, 1.0],
    goes_on: false,
    at_end: false,
};

const TRACEROUTE: Tool = Tool {
    name: "traceroute",
    page: "POST /api/traceroute",
    runs: |session, asking| {
        session.tools.traceroute = Traceroute {
            host: "far.example".to_owned(),
            resolve: false,
        };
        session.traceroute(asking)
    },
    ..PING
};

const TOOLS: [Tool; 4] = [SURVEY, DISCOVERY, PING, TRACEROUTE];

impl Tool {
    fn is(&self, other: &Self) -> bool {
        self.name == other.name
    }

    /// Its `n`th good answer, from 1: with `n` in what it finds, and in the survey's all before it.
    fn good(&self, n: i64) -> Vec<u8> {
        if self.is(&SURVEY) {
            return scan(true, &(1..=n).map(|n| -n).collect::<Vec<_>>());
        }
        if self.is(&PING) {
            return ok(format!("0|192.0.2.9|{n}|64"));
        }
        json_page(&if self.is(&DISCOVERY) {
            json!({"devices": [{"hwaddr": format!("02:00:00:00:02:0{n}"), "wmode": n,
                                "ipv4": format!("192.0.2.{n}")}]})
        } else {
            json!({"hop": n, "rtts": [1.5]})
        })
    }

    /// An antenna with nine good answers, but for those of `bad`, by their places.
    fn antenna(&self, bad: &[(usize, Vec<u8>)]) -> Antenna {
        let answers = (0..9).map(|i| {
            let bad = bad.iter().find(|(at, _)| *at == i);
            let good = || self.good(i64::try_from(i).unwrap_or_default() + 1);
            (0.3, bad.map_or_else(good, |(_, bad)| bad.clone()))
        });
        Antenna::default()
            .with(STATUS, [(0.0, json_page(&json!({"made-up": 1})))])
            .with(self.page, answers)
    }

    /// A stage with that antenna, where each result has the numbers of what it has.
    fn stage(&self, antenna: Antenna) -> R<Stage> {
        let mut stage = Stage::new(AT, Flavor::V8, antenna)?;
        stage.shows = (Box::new(|what: &What| {
            vec![match what {
                What::Reading(reading) => json!(["reading", reading.when, numbers(&reading.data)]),
                What::Data(data) => json!(["data", numbers(data)]),
                what => entry(what),
            }]
        }) as stage::Shows)
            .into();
        Ok(stage)
    }
}

/// The numbers that `Tool::good` put in what was found; -1 where there is none.
fn numbers(data: &Data) -> Vec<i64> {
    let number = |fields: &Fields, name: &str| {
        let number = fields.get(name).and_then(Value::as_f64);
        number.map_or(-1, |number| number.abs() as i64)
    };
    match data {
        Data::AccessPoints(found) => found.iter().map(|ap| number(ap, "signal")).collect(),
        Data::Devices(devices) => {
            let fields = devices.iter().map(|device| &device.fields);
            fields.map(|fields| number(fields, "wmode")).collect()
        }
        Data::Ping(replies) => replies.iter().map(|r| number(r, "time")).collect(),
        Data::Traceroute(rows) => rows.iter().map(|row| number(row, "hop")).collect(),
        _ => vec![-1],
    }
}

/// What a tool gave, but its requests, its progress and the last status of the session.
fn given(log: &[Value]) -> Vec<Value> {
    let other = ["request", "progress", "snapshot", "form", "question"];
    let given = |entry: &&Value| !other.iter().any(|kind| entry[0] == *kind);
    log.iter().filter(given).cloned().collect()
}

/// E03-REQ-57.3: a reading and a failure of each tool that gives them, each with the time when its
/// request started.
#[test]
fn each_result_has_its_time() {
    for tool in [PING, TRACEROUTE] {
        let mut stage = tool.stage(tool.antenna(&[(2, NONE.to_vec())])).unwrap();
        assert_eq!(ended(&stage.runs(tool.runs)), "well");
        let log = stage.log.take();
        assert_eq!(asked(&log, tool.page), tool.starts, "{}", tool.name);
        let expected = [
            json!(["reading", 0.0, [1]]),
            json!(["reading", 0.5, [1, 2]]),
            json!(["failure", 1.0, "error", true]),
        ];
        assert_eq!(given(&log), expected, "{}", tool.name);
    }
    // The survey's: at its status, 2 s after the clock's start; at its first read; and at the third
    // one that is lost in a row.
    let lost = |at| (at, NONE.to_vec());
    let no_status = SURVEY.antenna(&[]).with(STATUS, [(0.3, NONE.to_vec())]);
    let slow = json_page(&json!({"made-up": 1}));
    let slow = SURVEY.antenna(&[lost(0)]).with(STATUS, [(0.5, slow)]);
    let third = SURVEY.antenna(&[lost(2), lost(3), lost(4)]);
    for (antenna, when) in [(no_status, 2.0), (slow, 2.5), (third, 2.0 + 4.0 * 0.8)] {
        let mut stage = SURVEY.stage(antenna).unwrap();
        stage.clock.pass(2.0);
        assert_eq!(ended(&stage.runs(SURVEY.runs)), "well");
        let mut given = given(&stage.log.take());
        assert_eq!(given.len(), 1);
        assert_eq!(stage::times(&given), [stage::rounded(when)]);
        given[0][1] = Value::Null;
        assert_eq!(given[0], json!(["failure", null, "error", true]));
    }
}

/// E03-REQ-57.6.
#[test]
fn a_slip_ends_it() {
    for tool in TOOLS {
        for at in 0..3 {
            // (a ping's answer is no JSON: that of its login is)
            let slip = if tool.is(&PING) {
                page_of(403)
            } else {
                too_deep()
            };
            let antenna = tool.antenna(&[(at, slip)]);
            let antenna = antenna.with(LOGIN, [(0.0, too_deep())]);
            let mut stage = tool.stage(antenna).unwrap();
            assert_eq!(ended(&stage.runs(tool.runs)), "bug", "{}", tool.name);
            let log = stage.log.take();
            assert_eq!(asked(&log, tool.page).len(), at + 1, "{}", tool.name);
            // (no list, and no failure: the readings before it alone)
            let readings = if tool.at_end { 0 } else { at };
            assert_eq!(given(&log).len(), readings, "{}: {log:?}", tool.name);
            assert_eq!(only(&log, "reading").len(), readings);
            let last = tool.starts[at] + 0.3;
            assert!((stage.clock.monotonic() - last).abs() < 1e-6);
        }
    }
    let antenna = SURVEY.antenna(&[]).with(STATUS, [(0.3, too_deep())]);
    let mut stage = SURVEY.stage(antenna).unwrap();
    assert_eq!(ended(&stage.runs(SURVEY.runs)), "bug");
    let log = stage.log.take();
    assert_eq!(requests(&log), [(STATUS.to_owned(), 0.0)]);
    assert!(given(&log).is_empty());
    // Device Discovery's, in the status that the session has: nothing is said or sent.
    let mut stage = DISCOVERY.stage(DISCOVERY.antenna(&[])).unwrap();
    let status = json!({"interfaces": 5});
    stage.session.status = Arc::new(status.as_object().unwrap().clone());
    assert_eq!(ended(&stage.runs(DISCOVERY.runs)), "bug");
    assert_eq!(stage.log.take(), Vec::<Value>::new());
}

/// E03-REQ-57.8, 57.9, 57.25, 61.5.
#[test]
fn a_stop_ends_it() {
    for tool in TOOLS {
        let [_, _, third] = tool.starts;
        // During each request, that answers or that fails; and in the pause before the third one.
        let mut cases = vec![(third - 0.1, None, 2)];
        for (at, start) in tool.starts.into_iter().enumerate() {
            cases.push((start + 0.1, None, at + 1));
            cases.push((start + 0.1, Some(at), at + 1));
        }
        for (leaves, lost, sent) in cases {
            let bad: Vec<_> = lost.map(|at| (at, NONE.to_vec())).into_iter().collect();
            let mut stage = tool.stage(tool.antenna(&bad)).unwrap();
            stage.leaves_after(leaves);
            assert_eq!(ended(&stage.runs(tool.runs)), "well");
            let log = stage.log.take();
            let name = format!("{} left at {leaves}, {lost:?}", tool.name);
            assert_eq!(asked(&log, tool.page), tool.starts[..sent], "{name}");
            // (no wait after it)
            let last = tool.starts[sent - 1] + 0.3;
            assert!(
                (stage.clock.monotonic() - leaves.max(last)).abs() < 1e-6,
                "{name}"
            );

            let answered = sent - usize::from(lost.is_some());
            let all: Vec<_> = (1..=answered).collect();
            let start = tool.starts[sent - 1];
            let given = given(&log);
            if tool.is(&SURVEY) && lost == Some(0) {
                // (a scan that did not start)
                assert_eq!(given, [json!(["failure", 0.0, "error", true])], "{name}");
            } else if tool.at_end {
                assert_eq!(given, [json!(["data", all])], "{name}");
            } else if lost.is_some() {
                let failure = json!(["failure", start, "error", true]);
                assert_eq!(given.last(), Some(&failure), "{name}");
                assert_eq!(given.len(), sent, "{name}");
            } else {
                assert_eq!(
                    given.last(),
                    Some(&json!(["reading", start, all])),
                    "{name}"
                );
                assert_eq!(given.len(), sent, "{name}");
            }
        }
        // Before it asks at all.
        let mut stage = tool.stage(tool.antenna(&[])).unwrap();
        stage.stop.set();
        assert_eq!(ended(&stage.runs(tool.runs)), "well");
        let log = stage.log.take();
        assert!(requests(&log).is_empty());
        let nothing = if tool.at_end {
            vec![json!(["data", []])]
        } else {
            Vec::new()
        };
        assert_eq!(given(&log), nothing, "{}", tool.name);
    }
    // The survey left during its status: it starts no scan.
    let status = json_page(&json!({"made-up": 1}));
    let antenna = SURVEY.antenna(&[]).with(STATUS, [(0.3, status)]);
    let mut stage = SURVEY.stage(antenna).unwrap();
    stage.leaves_after(0.1);
    assert_eq!(ended(&stage.runs(SURVEY.runs)), "well");
    let log = stage.log.take();
    assert_eq!(requests(&log), [(STATUS.to_owned(), 0.0)]);
    assert_eq!(given(&log), [json!(["data", []])]);
}

/// E03-REQ-60.4: refused at each of its requests, with no password after it, a wrong one, and the
/// tool left while the question is open.
#[test]
fn no_password_ends_it() {
    for tool in TOOLS {
        let mut refusals: Vec<(Antenna, usize)> = Vec::new();
        for at in 0..3 {
            refusals.push((tool.antenna(&[(at, page_of(403))]), at));
        }
        if tool.is(&SURVEY) {
            let antenna = tool.antenna(&[]).with(STATUS, [(0.0, page_of(403))]);
            refusals.push((antenna, 0));
        }
        let reactions = [
            (Reaction::Cancels, 1),
            (Reaction::Gives("made-up-wrong"), 2),
            (Reaction::Leaves, 1),
        ];
        for (i, (antenna, answered)) in refusals.into_iter().enumerate() {
            for (reaction, logins) in reactions.clone() {
                let refusals = (0..5).map(|_| (0.0, refused()));
                let antenna = antenna.clone().with(LOGIN, refusals);
                let mut stage = tool.stage(antenna).unwrap();
                // (past the 60 s of the survey, which is refused all the same)
                stage.reactions = vec![(70.0, reaction)].into();
                let end = stage.runs(tool.runs);
                let log = stage.log.take();
                let name = format!("{} refused at {i}", tool.name);
                assert_eq!(only(&log, "form").len(), 1, "{name}");

                // Nothing after its login but the other password's.
                let sent: Vec<_> = requests(&log).into_iter().map(|(page, _)| page).collect();
                let first = sent.iter().position(|page| page == LOGIN).unwrap();
                assert_eq!(sent[first..], vec![LOGIN; logins], "{name}");
                let asked = answered + usize::from(i < 3);
                assert_eq!(stage::asked(&log, tool.page).len(), asked, "{name}");

                let mut given = given(&log);
                let last = given.pop().unwrap();
                if tool.is(&DISCOVERY) {
                    // (it has no failure: its list, and then its error)
                    let found: Vec<_> = (1..=answered).collect();
                    assert_eq!((last, ended(&end)), (json!(["data", found]), "refused"));
                    assert!(given.is_empty(), "{name}");
                    continue;
                }
                assert_eq!(ended(&end), "well", "{name}");
                assert_eq!((&last[0], &last[2]), (&json!("failure"), &json!("refused")));
                assert_eq!(last[3], true);
                let readings = if tool.at_end { 0 } else { answered };
                assert_eq!(given.len(), readings, "{name}");
            }
        }
    }
}

/// E03-REQ-60.3: a right password whose login gets no answer, and one whose request is then rejected
/// after another login, at the tool's second request.
#[test]
fn another_error_after_the_password() {
    for tool in TOOLS {
        let logins = |logins: [Vec<u8>; 3]| logins.map(|login| (0.0, login));
        let lost = tool.antenna(&[(1, page_of(403))]);
        let lost = lost.with(LOGIN, logins([refused(), NONE.to_vec(), api(1)]));
        let bad: Vec<_> = (1..4).map(|at| (at, page_of(403))).collect();
        let rejected = tool
            .antenna(&bad)
            .with(LOGIN, logins([refused(), api(1), api(2)]));
        for (antenna, kind, asked) in [(lost, "error", 2), (rejected, "rejected", 4)] {
            let mut stage = tool.stage(antenna).unwrap();
            stage.reactions = vec![(1.0, Reaction::Gives("made-up-new"))].into();
            stage.leaves_after(6.0);
            assert_eq!(ended(&stage.runs(tool.runs)), "well");
            let log = stage.log.take();
            let name = format!("{}, {kind}", tool.name);
            assert_eq!(only(&log, "form").len(), 1, "{name}");
            let sent = stage::asked(&log, tool.page).len();
            if tool.goes_on {
                assert!(sent > asked, "{name}: {sent}");
                // (the list has what the others found, and nobody knows of the one lost)
                let given = given(&log);
                assert_eq!((given.len(), &given[0][0]), (1, &json!("data")), "{name}");
                let found = given[0][1].as_array().unwrap();
                if tool.is(&DISCOVERY) {
                    assert_eq!((found.len(), sent), (2, asked + 1), "{name}");
                }
            } else {
                assert_eq!(sent, asked, "{name}");
                let failure = given(&log).pop().unwrap();
                assert_eq!(
                    (&failure[2], &failure[3]),
                    (&json!(kind), &json!(true)),
                    "{name}"
                );
            }
        }
    }
    // Where the survey ends at any error, it does here too.
    let antenna = SURVEY.antenna(&[(0, page_of(403))]);
    let logins = [(0.0, refused()), (0.0, NONE.to_vec())];
    let mut stage = SURVEY.stage(antenna.with(LOGIN, logins)).unwrap();
    stage.reactions = vec![(1.0, Reaction::Gives("made-up-new"))].into();
    assert_eq!(ended(&stage.runs(SURVEY.runs)), "well");
    let given = given(&stage.log.take());
    assert_eq!(given, [json!(["failure", 0.0, "error", true])]);
}

/// E03-REQ-57.26, 57.39: a text, which can be stopped, before any request; and no other event until the
/// list. Both texts are the Python's in `watched.rs`.
#[test]
fn the_scans_say_one_thing() {
    let survey = "Scanning for access points (it takes about half a minute)…";
    let over = scan(false, &[-1, -2]);
    let antennas = [
        (
            SURVEY,
            SURVEY.antenna(&[(1, NONE.to_vec()), (2, over)]),
            survey,
        ),
        (
            DISCOVERY,
            DISCOVERY.antenna(&[(2, NONE.to_vec())]),
            "Scanning, please wait...",
        ),
    ];
    for (tool, antenna, text) in antennas {
        let mut stage = tool.stage(antenna).unwrap();
        assert_eq!(ended(&stage.runs(tool.runs)), "well");
        let log = stage.log.take();
        assert_eq!(log[0], json!(["progress", text, true]));
        let events = log.iter().filter(|entry| entry[0] != "request");
        let events: Vec<_> = events.skip(1).map(|entry| entry[0].clone()).collect();
        if tool.is(&SURVEY) {
            assert_eq!(events, ["data", "snapshot"]);
        } else {
            assert_eq!(events, ["data"]);
        }
        assert_eq!(only(&log, "data"), [json!(["data", [1, 2]])]);
        assert_eq!(asked(&log, tool.page), tool.starts);
    }
}
