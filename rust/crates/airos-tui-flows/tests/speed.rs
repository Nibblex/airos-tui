//! The speed test by itself (E03-REQ-57, 60, 64 to 66; INV-4): how it is left, its times, its stop, the
//! password asked over it, and its pings, from their own thread. What it sends and shows beside the
//! Python's is `watched.rs`'s.
//!
//! A written web answers each request in 0.25 s of the test's clock, and each ping in no time. Which
//! thread asks first is not the test's to say: `falls` runs a case until its threads meet as it needs.
//!
//! Every user, password and session here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;
mod stage;

use std::cell::RefCell;
use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{Event, What};
use airos_tui_flows::helper::beside;
use airos_tui_flows::live::Data;
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::SpeedTest;
use airos_tui_io::clock::Stop;
use airos_tui_io::debug;
use airos_tui_io::error::Error;
use airos_tui_testing::Scratch;
use common::{Crowd, R, data_dir, outside, page, path_of};
use face::{Hands, NONE, api, ok, page_of, refused, too_deep};
use serde_json::{Value, json};
use stage::{Antenna, Reaction, Stage, ended, entry, field, figures, numbered, only, session};

const AT: &str = "127.0.0.166:0";
const PAGE: &str = "GET /sptest_action.cgi";
const PINGS: &str = "POST /pingtest_action.cgi";
const LOGIN: &str = "POST /api/auth";
const OTHER: &str = "192.0.2.50";
/// The other antenna's password.
const SECRET: &str = "made-up-other&ñ";

fn settings() -> SpeedTest {
    SpeedTest {
        ip: OTHER.to_owned(),
        user: "ubnt".to_owned(),
        password: SECRET.to_owned(),
        duration: 10,
        ..SpeedTest::default()
    }
}

/// `remote` and `start`, taken.
fn taken() -> Vec<u8> {
    ok(r#"{"status": 0}"#)
}

fn going(seconds: i64) -> Vec<u8> {
    numbered(figures(json!(9), json!(seconds)))
}

fn over() -> Vec<u8> {
    numbered(figures(json!(10), json!(3)))
}

fn reply(ms: f64) -> Vec<u8> {
    ok(format!("0|{OTHER}|{ms}|64"))
}

/// An antenna that gives those answers, in order, to what the test asks.
fn antenna(answers: impl IntoIterator<Item = Vec<u8>>) -> Antenna {
    let answers = answers.into_iter().map(|answer| (0.25, answer));
    let antenna = Antenna::default().with(PAGE, answers);
    antenna.with_beside(PINGS, [3.0, 1.5, 2.0].map(reply))
}

/// Its stage, where each result has its shortest ping and its time.
fn stage(antenna: Antenna) -> R<Stage> {
    let mut stage = Stage::new(AT, Flavor::V8, antenna)?;
    stage.session.tools.speed_test = settings();
    stage.helped = true;
    stage.shows = (Box::new(|what: &What| {
        vec![match what {
            What::Reading(reading) => match &reading.data {
                Data::SpeedTest(figures) => json!(["reading", reading.when, figures.elapsed_ms]),
                _ => json!(["another reading"]),
            },
            What::Data(Data::SpeedTest(figures)) => {
                json!(["data", figures.ping, figures.elapsed_ms])
            }
            what => entry(what),
        }]
    }) as stage::Shows)
        .into();
    Ok(stage)
}

/// Runs its speed test. Its helper thread is over then (E03-REQ-65.2): it has no client any more.
fn runs(stage: &mut Stage) -> (Result<(), Error>, Vec<Value>) {
    let end = stage.runs(|session, asking| session.speed_test(asking));
    assert_eq!(Arc::strong_count(&stage.session.device), 1);
    (end, stage.log.take())
}

/// What the test asked for, in order: each `action`, and the logins.
fn actions(log: &[Value]) -> Vec<String> {
    let requests = only(log, "request").into_iter();
    let actions = requests.map(|entry| {
        let line = entry[2].as_str().unwrap_or_default();
        let action = field(line, "action");
        if action.is_empty() { line } else { action }.to_owned()
    });
    actions.collect()
}

/// What it gave.
fn given(log: &[Value]) -> Vec<Value> {
    let kinds = ["reading", "failure", "over", "data"];
    let given = |entry: &&Value| kinds.iter().any(|kind| entry[0] == *kind);
    log.iter().filter(given).cloned().collect()
}

/// Whether some of its three pings did not go. When the test ends for good, one that waits for its turn
/// still goes, and those before it have gone: with no end of theirs, all three always go.
fn left_pings(log: &[Value]) -> bool {
    only(log, "beside").len() < 3
}

/// Runs a case until its threads meet as it needs, which it says; what it asserts holds each time.
fn falls(mut case: impl FnMut() -> bool) {
    assert!((0..100).any(|_| case()), "its threads never met so");
}

/// E03-REQ-57.3, 57.36, 57.40: each with the time when it was asked, and that of the test so far.
#[test]
fn each_result_has_its_time() {
    let answers = [taken(), taken(), going(1), going(2), NONE.to_vec(), over()];
    let mut stage = stage(antenna(answers)).unwrap();
    let (end, log) = runs(&mut stage);
    assert_eq!(ended(&end), "well");
    let expected = [
        json!(["reading", 0.5, 250.0]),
        json!(["reading", 1.25, 1000.0]),
        json!(["failure", 2.0, "error", false]),
        json!(["reading", 2.75, 2500.0]),
        json!(["over"]),
        json!(["data", 1.5, 2500.0]),
    ];
    assert_eq!(given(&log), expected);
}

/// E03-REQ-57.34: ten in a row.
#[test]
fn each_test_has_its_numbers() {
    let (mut tickets, mut ids) = (HashSet::new(), HashSet::new());
    for _ in 0..10 {
        let mut stage = stage(antenna([taken(), taken(), going(1), over()])).unwrap();
        let (_, log) = runs(&mut stage);
        let sent = only(&log, "request");
        let lines: Vec<&str> = sent.iter().filter_map(|entry| entry[2].as_str()).collect();
        let ticket = field(lines[0], "ticket");
        assert!(ticket.parse::<u16>().unwrap() < 1000);
        assert!(lines.iter().all(|line| field(line, "ticket") == ticket));
        tickets.insert(ticket.to_owned());
        let id = field(lines[0], "airosid");
        assert!(
            id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{id}"
        );
        ids.insert(id.to_owned());
    }
    assert!(tickets.len() > 1 && ids.len() == 10);
}

/// E03-REQ-57.6: in the answer to each of its requests, its stop included.
#[test]
fn a_slip_ends_it() {
    let good = [taken(), taken(), going(1)];
    let sent = ["remote", "start", "status", "stop"];
    for at in 0..4 {
        let case = || {
            let answers = good.iter().take(at).cloned().chain([too_deep()]);
            let mut stage = stage(antenna(answers)).unwrap();
            stage.leaves_after(0.9); // (in the first pause)
            let (end, log) = runs(&mut stage);
            assert_eq!(ended(&end), "bug", "{at}");
            assert_eq!(actions(&log), sent[..=at]);
            let readings = usize::from(at == 3);
            assert_eq!(given(&log).len(), readings, "{at}: {log:?}");
            left_pings(&log)
        };
        if at == 0 {
            falls(case); // (it ends before its last pings)
        } else {
            case();
        }
    }
}

/// E03-REQ-57.8, 57.9, 64: its stop goes at once, once and last.
#[test]
fn a_stop_ends_it() {
    let reading = json!(["reading", 1.25, 1000.0]);
    let failure = json!(["failure", 1.25, "error", false]);
    let pause = [taken(), taken(), going(1), taken()];
    let answers = [taken(), taken(), going(1), going(2), taken()];
    let mut lost = answers.clone();
    lost[3] = NONE.to_vec();
    let cases = [
        (1.0, pause.to_vec(), None, 1.0),
        (1.35, answers.to_vec(), Some(reading), 1.5),
        (1.35, lost.to_vec(), Some(failure), 1.5),
    ];
    for (leaves, answers, last, stops) in cases {
        let mut stage = stage(antenna(answers)).unwrap();
        stage.leaves_after(leaves);
        let (end, log) = runs(&mut stage);
        assert_eq!(ended(&end), "well");
        let sent = only(&log, "request");
        let actions = actions(&log);
        assert_eq!(actions.last().unwrap(), "stop");
        assert_eq!(actions.iter().filter(|action| *action == "stop").count(), 1);
        assert_eq!(stage::times(&sent).last(), Some(&stops));
        // (the time of the summary has the stop's)
        let mut expected = vec![json!(["reading", 0.5, 250.0])];
        expected.extend(last);
        expected.push(json!(["data", 1.5, (stops + 0.25 - 0.5) * 1000.0]));
        assert_eq!(given(&log), expected);
    }
    // Before it asks at all.
    let mut stage = stage(antenna([taken()])).unwrap();
    stage.stop.set();
    let (end, log) = runs(&mut stage);
    assert_eq!((ended(&end), log.len()), ("well", 0), "{log:?}");
}

/// E03-REQ-64.2, 64.3.
#[test]
fn stopped_as_it_starts() {
    let no = || ok(r#"{"status": 1}"#);
    let failure = |when: f64| vec![json!(["failure", when, "error", true])];
    let summary = vec![json!(["data", null, 250.0])];
    let cases = [
        // (during `remote`: its answer starts nothing)
        (0.1, vec![taken()], &["remote"][..], Vec::new()),
        (0.1, vec![no()], &["remote"], failure(0.0)),
        (0.1, vec![NONE.to_vec()], &["remote"], failure(0.0)),
        // (during `start`)
        (0.3, vec![taken()], &["remote", "start", "stop"], summary),
        (
            0.3,
            vec![taken(), no()],
            &["remote", "start"],
            failure(0.25),
        ),
        (
            0.3,
            vec![taken(), NONE.to_vec()],
            &["remote", "start"],
            failure(0.25),
        ),
    ];
    for (leaves, answers, sent, gives) in cases {
        let mut stage = stage(antenna(answers)).unwrap();
        stage.leaves_after(leaves);
        let (end, log) = runs(&mut stage);
        assert_eq!(ended(&end), "well");
        assert_eq!(actions(&log), sent);
        let mut given = given(&log);
        // (with no pause, its pings are as they fall)
        if let Some(data) = given.last_mut().filter(|last| last[0] == "data") {
            data[1] = Value::Null;
        }
        assert_eq!(given, gives);
    }
}

/// E03-REQ-64.4: it ends as if the antenna had taken it, and asks for no password.
#[test]
fn a_stop_that_fails() {
    for answer in [
        NONE.to_vec(),
        page_of(500),
        page_of(403),
        page(200, "", "no JSON"),
    ] {
        let answers = [taken(), taken(), going(1), answer];
        let antenna = antenna(answers).with(LOGIN, [(0.0, refused())]);
        let mut stage = stage(antenna).unwrap();
        stage.leaves_after(1.0);
        let (end, log) = runs(&mut stage);
        assert_eq!(ended(&end), "well");
        assert_eq!(actions(&log)[..4], ["remote", "start", "status", "stop"]);
        assert!(only(&log, "form").is_empty());
        let expected = [json!(["reading", 0.5, 250.0]), json!(["data", 1.5, 750.0])];
        assert_eq!(given(&log), expected);
    }
}

/// E03-REQ-60.4, 64.5, 65.3: refused at each of its requests, with no password after it, a wrong one,
/// and the test left while the question is open.
#[test]
fn no_password_ends_it() {
    let good = [taken(), taken(), going(1)];
    let reactions = [
        (Reaction::Cancels, 1),
        (Reaction::Gives("made-up-wrong"), 2),
        (Reaction::Leaves, 1),
    ];
    for at in 0..4 {
        for (reaction, logins) in reactions.clone() {
            let case = || {
                let answers = good.iter().take(at).cloned().chain([page_of(403)]);
                let refusals = (0..5).map(|_| (0.0, refused()));
                let mut stage = stage(antenna(answers).with(LOGIN, refusals)).unwrap();
                stage.reactions = vec![(7.0, reaction.clone())].into();
                let (end, log) = runs(&mut stage);
                assert_eq!(ended(&end), "well");
                let mut sent = ["remote", "start", "status", "status"][..=at].to_vec();
                sent.extend(vec![LOGIN; logins]);
                assert_eq!(actions(&log), sent);
                assert_eq!(only(&log, "form").len(), 1);

                let mut given = given(&log);
                if at >= 2 {
                    // (one that started has its last figures)
                    assert_eq!(given.pop().unwrap()[0], "data");
                }
                let failure = given.pop().unwrap();
                assert_eq!(failure[0], "failure");
                assert_eq!(
                    (&failure[2], &failure[3]),
                    (&json!("refused"), &json!(true))
                );
                assert_eq!(given.len(), usize::from(at == 3));

                left_pings(&log)
            };
            if at == 0 {
                falls(case); // (it ends before its last pings)
            } else {
                case();
            }
        }
    }
}

/// E03-REQ-60.3: a right password whose login gets no answer, and one whose request is then rejected
/// after another login; at each of its requests.
#[test]
fn another_error_after_the_password() {
    let good = [taken(), taken(), going(1)];
    for at in 0..4 {
        let lost = [page_of(403)].to_vec();
        let rejected = [page_of(403), page_of(403), page_of(403)].to_vec();
        let of = |bad: Vec<Vec<u8>>, logins: [Vec<u8>; 3]| {
            let answers = good.iter().take(at).cloned().chain(bad).chain([over()]);
            antenna(answers).with(LOGIN, logins.map(|login| (0.0, login)))
        };
        let lost = of(lost, [refused(), NONE.to_vec(), api(1)]);
        let rejected = of(rejected, [refused(), api(1), api(2)]);
        for (antenna, kind) in [(lost, "error"), (rejected, "rejected")] {
            let mut stage = stage(antenna).unwrap();
            stage.reactions = vec![(1.0, Reaction::Gives("made-up-new"))].into();
            let (end, log) = runs(&mut stage);
            assert_eq!(ended(&end), "well");
            assert_eq!(only(&log, "form").len(), 1);
            let given = given(&log);
            let failure = given.iter().find(|entry| entry[0] == "failure").unwrap();
            let ends = at < 2; // (its start alone)
            assert_eq!((&failure[2], &failure[3]), (&json!(kind), &json!(ends)));
            if ends {
                assert_eq!(given.len(), 1);
            } else {
                let last = given[given.len() - 2..].iter().map(|entry| &entry[0]);
                assert_eq!(last.collect::<Vec<_>>(), ["over", "data"]);
            }
        }
    }
}

/// E03-REQ-66, 66.1: the second ping gets no answer, or the antenna refuses its login.
#[test]
fn a_ping_that_fails() {
    for second in [NONE.to_vec(), page_of(403), page_of(500)] {
        let antenna = antenna([taken(), taken(), going(1), going(2), over()]);
        let antenna = antenna.with_beside(PINGS, [reply(3.0), second, reply(1.0)]);
        let mut stage = stage(antenna.with(LOGIN, [(0.0, refused())])).unwrap();
        let (end, log) = runs(&mut stage);
        assert_eq!(ended(&end), "well");
        assert_eq!(only(&log, "beside").len(), 2);
        assert!(only(&log, "form").is_empty());
        let mut sent = actions(&log);
        sent.retain(|action| action != LOGIN);
        assert_eq!(sent, ["remote", "start", "status", "status", "status"]);
        let last = json!(["data", 3.0, 1750.0]);
        assert_eq!(given(&log)[3..], [json!(["over"]), last]);
    }
}

/// E03-REQ-66.2: a panic beside a test goes up once it is over.
#[test]
fn a_helper_that_panics() {
    let mut stage = stage(antenna([taken(), taken(), going(1), over()])).unwrap();
    let test = || stage.runs(|session, asking| session.speed_test(asking));
    let command = || beside(|| panic!("made up"), test);
    let panic = catch_unwind(AssertUnwindSafe(command));
    assert_eq!(panic.unwrap_err().downcast_ref(), Some(&"made up"));
    let last = [json!(["over"]), json!(["data", 1.5, 1000.0])];
    assert_eq!(given(&stage.log.take())[2..], last);
}

/// A web whose connections each have a thread, for the pings that take a while of the real time.
struct Crowded {
    crowd: Crowd,
    session: Session,
    stop: Stop,
    /// What the test gave, each with how many pings had come by then.
    gave: RefCell<Vec<(&'static str, usize)>>,
}

impl Crowded {
    /// Whose test has those answers, and whose pings wait so long. `at_ping` is called at each one.
    fn new(answers: Vec<Vec<u8>>, waits: Duration, at_ping: fn(&Stop)) -> R<Self> {
        let (stop, came) = (Stop::new(), AtomicUsize::new(0));
        let leaves = stop.clone();
        let is_ping = |request: &str| request.starts_with(PINGS);
        let keeps = move |request: &str| {
            let brief = Duration::from_millis(20);
            if is_ping(request) { waits } else { brief }
        };
        let crowd = Crowd::start(AT, keeps, move |request| {
            if is_ping(request) {
                at_ping(&leaves);
                return reply(1.5);
            }
            let answer = answers.get(came.fetch_add(1, Ordering::Relaxed));
            let answer = answer.or(answers.last()).cloned().unwrap_or_default();
            let text = String::from_utf8_lossy(&answer);
            let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);
            ok(body.replace(stage::TICKET, field(path_of(request), "ticket")))
        })?;
        let mut session = session(&format!("http://{}", crowd.at), Flavor::V8)?;
        session.tools.speed_test = settings();
        Ok(Self {
            crowd,
            session,
            stop,
            gave: RefCell::default(),
        })
    }

    fn pings(&self) -> usize {
        let came = self.crowd.came();
        came.iter().filter(|came| came.starts_with(PINGS)).count()
    }

    fn runs(&self) -> Result<(), Error> {
        let events = |event: Event| {
            let kind = match event.what {
                What::Reading(_) => "reading",
                What::Failure(_) => "failure",
                What::Over => "over",
                What::Data(_) => "data",
                _ => "another event",
            };
            self.gave.borrow_mut().push((kind, self.pings()));
            true
        };
        let clock = Arc::<Hands>::default();
        let end = (self.session).speed_test(&Asking::new(1, self.stop.clone(), clock, &events));
        assert_eq!(Arc::strong_count(&self.session.device), 1);
        end
    }

    /// The actions of the test, in order.
    fn actions(&self) -> Vec<String> {
        let came = self.crowd.came();
        let of = came.iter().filter(|came| came.starts_with(PAGE));
        let of = of.map(|came| field(path_of(came), "action").to_owned());
        of.collect()
    }
}

/// E03-REQ-65, 65.1: wherever they fall among the test's requests, and also if it does not start.
#[test]
fn the_pings_go_beside_it() {
    let no = ok(r#"{"status": 1}"#);
    let well = vec![taken(), taken(), going(1), going(2), over()];
    for answers in [well, vec![no]] {
        let sent = answers.len();
        let test = Crowded::new(answers, Duration::from_millis(500), |_| ()).unwrap();
        assert_eq!(ended(&test.runs()), "well");
        assert_eq!((test.pings(), test.actions().len()), (3, sent));
        assert_eq!(test.crowd.most(), 1);
        let form = format!("\r\n\r\nip_addr={OTHER}&ping_size=56");
        let came = test.crowd.came();
        let pings = came.iter().filter(|came| came.starts_with(PINGS));
        assert!(pings.clone().all(|ping| ping.ends_with(&form)), "{came:?}");
    }
}

/// E03-REQ-65.2, 65.3.
#[test]
fn it_ends_with_its_pings() {
    // Left while the antenna has the first ping: no other one.
    let answers = vec![taken(), taken(), going(1)];
    let brief = Duration::from_millis(50);
    let test = Crowded::new(answers, brief, Stop::set).unwrap();
    assert_eq!(ended(&test.runs()), "well");
    assert_eq!(test.pings(), 1);
    let actions = test.actions();
    let stops = actions.iter().filter(|action| *action == "stop").count();
    assert_eq!(
        stops,
        usize::from(actions.iter().any(|action| action == "start"))
    );
    assert!(stops == 0 || actions.last().unwrap() == "stop");

    // Over before its last pings: they all go, and its results do not wait for them.
    falls(|| {
        let answers = vec![taken(), taken(), over()];
        let test = Crowded::new(answers, brief, |_| ()).unwrap();
        assert_eq!(ended(&test.runs()), "well");
        assert_eq!(test.pings(), 3);
        let gave = test.gave.borrow();
        let kinds: Vec<_> = gave.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(kinds, ["reading", "over", "data"]);
        gave[2].1 < 3
    });
}

/// INV-4, alone in its process, which has one debug log.
#[test]
fn no_event_has_the_password() {
    if outside("no_event_has_the_password").unwrap() {
        return;
    }
    let scratch = Scratch::new("speed-secret").unwrap();
    let path = debug::start(&data_dir(&scratch.path(""))).unwrap();
    let no = ok(r#"{"status": 1, "message": "no such login"}"#);
    let refusing = antenna([taken(), taken(), page_of(403)]);
    let cases = [
        antenna([taken(), taken(), going(1), over()]),
        antenna([taken(), taken(), NONE.to_vec(), page_of(500), over()]),
        antenna([no.clone()]),
        antenna([taken(), no]),
        antenna([NONE.to_vec()]),
        antenna([page_of(500)]),
        antenna([too_deep()]),
        refusing.with(LOGIN, [(0.0, refused())]),
        antenna([page_of(403)]).with(LOGIN, [(0.0, refused())]),
    ];
    let count = cases.len();
    for antenna in cases {
        let mut stage = stage(antenna).unwrap();
        stage.shows = (Box::new(|what: &What| {
            vec![match what {
                What::Reading(reading) => match &reading.data {
                    Data::SpeedTest(figures) => json!([format!("{figures:?}")]),
                    _ => json!(["another reading"]),
                },
                What::Data(Data::SpeedTest(figures)) => json!([format!("{figures:?}")]),
                What::Failure(failure) => {
                    json!([failure.error.to_string(), format!("{:?}", failure.error)])
                }
                what => entry(what),
            }]
        }) as stage::Shows)
            .into();
        let (end, log) = runs(&mut stage);
        let log = log
            .iter()
            .filter(|entry| entry[0] != "request" && entry[0] != "beside");
        let text: String = log.map(Value::to_string).collect();
        assert!(!text.is_empty() || end.is_err());
        let text = format!("{text}{end:?}");
        assert!(!text.contains("made-up-other"), "{text}");
    }
    debug::stop();
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.matches("sptest_action.cgi").count() >= count);
    assert!(!text.contains("made-up-other"), "{text}");
}
