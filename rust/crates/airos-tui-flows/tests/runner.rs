//! The session's thread (E03-REQ-86 to 87, 89 to 89.4, 91, 91.2; INV-1, INV-5): the order of its
//! commands, the flow of each one, how each one ends, and when the thread does. The test is its
//! interface, on written webs.
//!
//! Every user, password and session here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;
mod stage;

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{Command, End, Event, Given, Order, Question, Section, Tool, What};
use airos_tui_flows::runner::{Running, start, start_with};
use airos_tui_flows::session::Session;
use airos_tui_io::clock::{Clock, Stop, SystemClock};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::recent::{RECENT_FILE, recent_devices, remember_device};
use airos_tui_testing::Scratch;
use common::{PATIENT, R, Web, data_dir, mode};
use face::{Hands, Holding, Log, NONE, Site, USER, api, connect_to, ok, page_of, pages};
use serde_json::{Value, json};
use stage::{Antenna, airing, entry, figures, numbered, scan, serve, spectrum};

/// Where the held webs are.
const AT: &str = "127.0.0.180:0";

/// The interface's side of a session's thread.
struct Interface {
    running: Running,
    last: Cell<u64>,
}

impl Interface {
    fn new(data: &DataDir, clock: Arc<dyn Clock>) -> R<Self> {
        Ok(Self::of(told(start(data.clone(), clock))?))
    }

    fn of(running: Running) -> Self {
        let last = Cell::new(0);
        Self { running, last }
    }

    fn sends(&self, command: Command) -> R<Given> {
        self.last.set(self.last.get() + 1);
        let (order, given) = Order::new(self.last.get(), command);
        told(self.running.orders.send(order))?;
        Ok(given)
    }

    fn next(&self) -> R<Event> {
        told(self.running.events.recv_timeout(PATIENT))
    }

    /// The events up to that command's `Ended`, and how it ended. Its questions are cancelled.
    fn until_ended(&self, number: u64) -> R<(Vec<Event>, End)> {
        let mut events = Vec::new();
        loop {
            let event = self.next()?;
            match event.what {
                What::Ended(end) if event.command == number => return Ok((events, end)),
                What::Question(Question::Fill(_, _, reply)) => reply.cancel(),
                What::Question(Question::Tell(_, reply)) => reply.give(()),
                What::Question(_) => return Err("another question".into()),
                _ => events.push(event),
            }
        }
    }

    /// Runs a command, and gives what it said and how it ended.
    fn runs(&self, command: Command) -> R<(Vec<Event>, End)> {
        let _given = self.sends(command)?;
        self.until_ended(self.last.get())
    }

    /// Whether the thread is over, with nothing more to say.
    fn over(&self) -> bool {
        matches!(
            self.running.events.recv_timeout(PATIENT),
            Err(RecvTimeoutError::Disconnected)
        )
    }
}

fn told<T, E: std::fmt::Display>(result: Result<T, E>) -> R<T> {
    result.map_err(|error| error.to_string())
}

/// An airOS 8 with ping's page and the survey's, whose status says how many times it was asked.
fn site() -> Site {
    let status = |n: u8| ok(json!({"made-up": n}).to_string());
    Site::v8()
        .with("GET /status.cgi", [1, 2, 3, 4, 5, 6].map(status))
        .with("POST /pingtest_action.cgi", [ok("0|192.0.2.9|1|64")])
        .with("GET /survey.json.cgi", [scan(false, &[-50])])
}

/// A connected interface on that web, which waits for no pause.
fn connected(held: &Holding, data: &DataDir) -> R<Interface> {
    let there = Interface::new(data, Arc::<Hands>::default())?;
    let (_, end) = there.runs(Command::Connect(held.connect(data)))?;
    if end != End::Stay {
        return Err(format!("{end:?}"));
    }
    held.log.take();
    Ok(there)
}

/// E03-REQ-121 to 121.2: what connecting says, before its first `Snapshot`, of the sections that there are:
/// the airOS, and whether the status that it read is of an access point, as the Python's `_is_ap`.
#[test]
fn connected_says_which_sections_there_are() {
    let scratch = Scratch::new("runner-connected").unwrap();
    let modes = [
        json!("ap"),
        json!("ap-ptp"),
        json!("ap-ptmp"),
        json!("master"),
        json!("sta"),
        json!("sta-ptmp"),
        json!("made-up"),
        json!(""),
        json!(null),
    ];
    let mut cases: Vec<(Value, bool)> = (modes.iter().zip(0..))
        .map(|(mode, n)| (json!({"mode": mode}), n < 4))
        .collect();
    cases.extend([(json!({}), false), (json!(["made-up"]), false)]);
    for (n, (wireless, is_ap)) in cases.into_iter().enumerate() {
        for (flavor, site) in [(Flavor::V8, Site::v8()), (Flavor::V6, Site::v6())] {
            let mut status = face::status(if flavor == Flavor::V8 {
                "v8.7.19"
            } else {
                "v6.3.26"
            });
            status["wireless"] = wireless.clone();
            let held = Holding::new(AT, site.status(&status)).unwrap();
            let data = data_dir(&scratch.path(&format!("{n}-{flavor:?}")));
            let there = Interface::new(&data, Arc::<Hands>::default()).unwrap();
            let to = Command::Connect(held.connect(&data));
            let (events, end) = there.runs(to).unwrap();
            assert_eq!(end, End::Stay, "{wireless}");
            let known: Vec<_> = (events.iter())
                .filter_map(|event| match &event.what {
                    What::Connected(to) => Some(Some((to.flavor, to.is_ap))),
                    What::Snapshot(_) => Some(None),
                    _ => None,
                })
                .collect();
            assert_eq!(known, [Some((flavor, is_ap)), None], "{wireless}");
        }
    }
}

/// The status of the last `Snapshot`.
fn snapshot(events: &[Event]) -> Option<Value> {
    let mut statuses = events.iter().filter_map(|event| match &event.what {
        What::Snapshot(snapshot) => Some(snapshot.status.get("made-up").cloned()),
        _ => None,
    });
    statuses.next_back().flatten()
}

/// E03-REQ-86.1, 86.3, 87.
#[test]
fn one_at_a_time_and_in_their_order() {
    let scratch = Scratch::new("runner-order").unwrap();
    let data = data_dir(&scratch.path(""));
    let held = Holding::new(AT, site()).unwrap();
    let there = connected(&held, &data).unwrap();

    held.hold();
    let status = there.sends(Command::Enter(Section::Status)).unwrap();
    let ping = there.sends(Command::Run(Tool::Ping)).unwrap();
    let survey = there.sends(Command::Run(Tool::SiteSurvey)).unwrap();
    held.wait().unwrap();
    let first = there.next().unwrap();
    assert_eq!(first.command, status.number);
    assert!(matches!(first.what, What::Reading(_)));
    // (the read under way is alone, and nothing else is said)
    assert_eq!(pages(&held.log), ["GET /status.cgi"]);
    assert!(there.running.events.try_recv().is_err());

    status.stop();
    held.let_go().unwrap();
    let (events, end) = there.until_ended(status.number).unwrap();
    assert_eq!(end, End::Stay);
    assert!(events.iter().all(|event| event.command == status.number));
    // (its answer was read whole: it is the session's)
    assert_eq!(snapshot(&events), Some(json!(3)));
    for given in [&ping, &survey] {
        let (events, end) = there.until_ended(given.number).unwrap();
        assert_eq!(end, End::Stay);
        assert!(!events.is_empty());
        assert!(events.iter().all(|event| event.command == given.number));
    }
    assert!(there.running.events.try_recv().is_err());
    let pings = vec!["POST /pingtest_action.cgi"; 5];
    let scan = vec!["GET /status.cgi", "GET /survey.json.cgi"];
    assert_eq!(pages(&held.log), [pings, scan].concat());
}

/// E03-REQ-86, 86.4: each has its own `Stop`, and one that was left before it started sends nothing.
#[test]
fn left_before_it_starts() {
    let scratch = Scratch::new("runner-left").unwrap();
    let data = data_dir(&scratch.path(""));
    let held = Holding::new(AT, site()).unwrap();
    let there = connected(&held, &data).unwrap();

    held.hold();
    let sections = [Section::Status, Section::Graphs, Section::Alignment];
    let given = sections.map(|section| there.sends(Command::Enter(section)).unwrap());
    held.wait().unwrap();
    let numbers = given.each_ref().map(|given| given.number);
    drop(given); // (as leaving it)
    held.let_go().unwrap();
    let (_, end) = there.until_ended(numbers[0]).unwrap();
    assert_eq!(end, End::Stay);
    for number in &numbers[1..] {
        let event = there.next().unwrap();
        assert_eq!(event.command, *number);
        assert!(matches!(event.what, What::Ended(End::Stay)));
    }
    assert_eq!(pages(&held.log), ["GET /status.cgi"]);
    // The next one is not left.
    let (events, end) = there.runs(Command::Run(Tool::Ping)).unwrap();
    assert_eq!((events.len(), end), (6, End::Stay));
}

/// E03-REQ-86.4, 89: one that was left before it started is not even begun, but for `Disconnect`.
#[test]
fn only_disconnect_runs_once_left() {
    let (says, ran) = channel();
    let (goes, waits) = channel();
    let runs = move |command, _: &mut Option<Session>, _: &Asking<'_>| {
        let name = match command {
            Command::Enter(section) => format!("{section:?}"),
            Command::Disconnect => "Disconnect".to_owned(),
            _ => "another one".to_owned(),
        };
        let _ = says.send(name);
        let _ = waits.recv_timeout(PATIENT);
        End::Stay
    };
    let there = Interface::of(start_with(Arc::new(SystemClock), runs).unwrap());
    let _given = there.sends(Command::Enter(Section::Status)).unwrap();
    assert_eq!(ran.recv_timeout(PATIENT).unwrap(), "Status");
    drop(there.sends(Command::Enter(Section::Graphs)).unwrap());
    drop(there.sends(Command::Disconnect).unwrap());
    goes.send(()).unwrap();
    goes.send(()).unwrap();
    for number in 1..=3 {
        assert_eq!(there.until_ended(number).unwrap().1, End::Stay);
    }
    assert!(there.over());
    assert_eq!(ran.iter().collect::<Vec<_>>(), ["Disconnect"]);
}

/// A flow, called by itself.
type Flow = fn(&mut Session, &Asking<'_>) -> Result<(), Error>;

/// A command, and the flow that stories 8 and 9 built for it.
struct Case {
    command: Command,
    flow: Flow,
    /// The page that only it asks.
    page: &'static str,
    /// When the user leaves it, if it does not end by itself.
    left: f64,
}

fn cases() -> Vec<Case> {
    let case = |command, page, left, flow| Case {
        command,
        flow,
        page,
        left,
    };
    let status = "GET /status.cgi";
    let ever = 1000.0;
    vec![
        case(Command::Enter(Section::Status), status, 2.5, |s, a| {
            s.read_status(a)
        }),
        case(Command::Enter(Section::Graphs), status, 2.5, |s, a| {
            s.read_graphs(a)
        }),
        case(Command::Enter(Section::Stations), status, ever, |s, a| {
            s.read_stations(a)
        }),
        case(Command::Enter(Section::Alignment), status, 4.5, |s, a| {
            s.read_alignment(None, a)
        }),
        case(
            Command::Enter(Section::AirView),
            "GET /airviewdata.cgi",
            3.0,
            |s, a| {
                let status = Arc::clone(&s.status);
                s.read_airview(&status, a)
            },
        ),
        case(
            Command::Run(Tool::SiteSurvey),
            "GET /survey.json.cgi",
            ever,
            |s, a| s.survey(a),
        ),
        case(
            Command::Run(Tool::DeviceDiscovery),
            "POST /discovery.cgi",
            ever,
            |s, a| s.discover(a),
        ),
        case(
            Command::Run(Tool::Ping),
            "POST /pingtest_action.cgi",
            ever,
            |s, a| s.ping(a),
        ),
        case(
            Command::Run(Tool::Traceroute),
            "POST /api/traceroute",
            0.7,
            |s, a| s.traceroute(a),
        ),
        case(
            Command::Run(Tool::SpeedTest),
            "GET /sptest_action.cgi",
            ever,
            |s, a| s.speed_test(a),
        ),
    ]
}

/// An antenna with what connecting asks and what each flow does, whose answers take a while.
fn antenna(v8: bool) -> Antenna {
    let firmware = if v8 { "v8.7.19" } else { "v6.3.26" };
    let status = |n: i64| {
        let mut status = airing(2, -1);
        status["made-up"] = json!(n);
        status["wireless"] = json!({"mode": "sta-ptp", "sta": []});
        status["host"] = json!({"fwversion": firmware});
        ok(status.to_string())
    };
    let slowly = |answer: Vec<u8>| (0.1, answer);
    let taken = ok(r#"{"status": 0}"#);
    let going = numbered(figures(json!(9), json!(1)));
    let over = numbered(figures(json!(10), json!(3)));
    let hop = |n: i64| ok(json!({"hop": n, "rtts": [1.5]}).to_string());
    let antenna = Antenna::default()
        .with("GET /", [(0.0, ok("<html>"))])
        .with("GET /status.cgi", (1..40).map(status).map(slowly))
        .with("GET /airviewdata.cgi", (1..40).map(spectrum).map(slowly))
        .with(
            "GET /survey.json.cgi",
            [scan(true, &[-60]), scan(false, &[-60, -50])].map(slowly),
        )
        .with("POST /discovery.cgi", [slowly(ok(r#"{"devices": []}"#))])
        .with("POST /api/traceroute", (1..9).map(hop).map(slowly))
        .with(
            "GET /sptest_action.cgi",
            [taken.clone(), taken, going, over].map(slowly),
        );
    if v8 {
        let configuration = ok(face::configuration(""));
        antenna
            .with(
                "GET /api/info/public",
                [(0.0, ok(r#"{"ui_lang": "en_US"}"#))],
            )
            .with("POST /api/auth", [(0.0, api(1))])
            .with("GET /getcfg.cgi", [(0.0, configuration)])
            .with("GET /test_mode.cgi", [(0.0, ok(r#"{"active": 0}"#))])
            .with("GET /api/warnings", [(0.0, ok("{}"))])
    } else {
        let login = face::login_page("first_login : false");
        let caps = ok("var radio_caps = 2;\nvar testmode = '';");
        antenna
            .with("GET /login.cgi", [(0.0, login)])
            .with("POST /login.cgi", [(0.0, face::to(302, "/index.cgi"))])
            .with("GET /index.cgi", [(0.0, ok("<html>"))])
            .with("GET /cfg.cgi", [(0.0, ok(face::configuration("")))])
            .with("GET /getboardinfo.sh", [(0.0, ok("board.name=made-up\n"))])
            .with("GET /system.cgi", [(0.0, caps)])
    }
}

/// A web with that antenna on a clock of its own. The speed test's pings go from another thread.
fn stands(antenna: Antenna) -> R<(Web, Arc<Hands>, Log)> {
    let (clock, log) = (Arc::<Hands>::default(), Log::default());
    let web = serve("127.0.0.180:0", antenna, Some(Arc::clone(&clock)), &log)?;
    Ok((web, clock, log))
}

/// The requests of a log, with their times, their queries and their bodies, but for the numbers that
/// each speed test makes.
fn sent(log: &Log) -> Vec<Value> {
    let own = |field: &&str| !field.starts_with("ticket=") && !field.starts_with("airosid=");
    let request = |entry: &Value| {
        let line = entry[2].as_str().unwrap_or_default();
        let fields: Vec<&str> = line.split(['?', '&']).filter(own).collect();
        json!([entry[1], fields, entry[3]])
    };
    let log = log.take();
    let requests = log.iter().filter(|entry| entry[0] == "request");
    requests.map(request).collect()
}

/// What a command said, how it ended, and what it sent.
type Ran = (Vec<Value>, End, Vec<Value>);

/// Its flow, called on this thread after connecting.
fn by_itself(case: &Case, antenna: Antenna, data: &DataDir) -> R<Ran> {
    let (web, clock, log) = stands(antenna)?;
    let said = RefCell::new(Vec::new());
    let events = |event: Event| {
        match event.what {
            What::Question(Question::Tell(_, reply)) => reply.give(()),
            what => said.borrow_mut().push(entry(&what)),
        }
        true
    };
    let to = connect_to(&format!("http://{}", web.at), USER.map(Some), "x", data);
    let asking = Asking::new(1, Stop::new(), clock.clone(), &events);
    let session = told(Session::connect(&to, &asking))?;
    let mut session = session.ok_or_else(|| format!("{:?} {:?}", said.take(), log.take()))?;
    log.take();
    said.take();
    let stop = Stop::new();
    let leaves = stop.clone();
    clock.after(case.left, move || leaves.set());
    let asking = Asking::new(2, stop, clock, &events);
    let end = (case.flow)(&mut session, &asking);
    let end = end.err().map_or(End::Stay, End::Failed);
    Ok((said.take(), end, sent(&log)))
}

/// The same command, on the session's thread.
fn on_the_thread(case: Case, antenna: Antenna, data: &DataDir) -> R<Ran> {
    let (web, clock, log) = stands(antenna)?;
    let there = Interface::new(data, clock.clone())?;
    let to = connect_to(&format!("http://{}", web.at), USER.map(Some), "x", data);
    there.runs(Command::Connect(to))?;
    log.take();
    let (order, given) = Order::new(2, case.command);
    clock.after(case.left, move || drop(given));
    told(there.running.orders.send(order))?;
    let (events, end) = there.until_ended(2)?;
    let said = events.iter().map(|event| entry(&event.what)).collect();
    Ok((said, end, sent(&log)))
}

/// E03-REQ-86.2: the requests and the events of each command are its flow's, on both webs.
#[test]
fn each_command_runs_its_flow() {
    let scratch = Scratch::new("runner-flows").unwrap();
    let data = data_dir(&scratch.path(""));
    let pages = |antenna: Antenna| {
        // (from the helper's thread, in no order with the others)
        antenna.with_beside("POST /pingtest_action.cgi", [ok("0|192.0.2.9|1|64")])
    };
    for v8 in [true, false] {
        for (i, case) in cases().into_iter().enumerate() {
            let page = case.page;
            if !v8 && page.contains("airview") {
                continue; // (airOS 6 has none)
            }
            let pings = matches!(case.command, Command::Run(Tool::Ping));
            let antenna = || {
                if pings {
                    antenna(v8).with(page, [(0.1, ok("0|192.0.2.9|1|64"))])
                } else {
                    pages(antenna(v8))
                }
            };
            let expected = by_itself(&case, antenna(), &data).unwrap();
            let ran = on_the_thread(case, antenna(), &data).unwrap();
            assert_eq!(ran, expected, "{i} {page}");
            let (said, end, sent) = ran;
            assert_eq!(end, End::Stay, "{i} {page}");
            assert!(!said.is_empty(), "{i} {page}");
            let asks = |request: &Value| request[1][0].as_str().is_some_and(|line| line == page);
            // (the client says of airOS 6 that it has no survey, and asks nothing)
            let has = v8 || !page.contains("survey");
            assert_eq!(sent.iter().any(asks), has, "{i} {page}: {sent:?}");
        }
    }
}

/// E03-REQ-86.2: what a slip gives, and another antenna, reached or not.
#[test]
fn each_outcome() {
    let scratch = Scratch::new("runner-outcomes").unwrap();
    let data = data_dir(&scratch.path(""));
    let (web, clock, _log) =
        stands(antenna(true).with("GET /survey.json.cgi", [(0.0, face::too_deep())])).unwrap();
    let there = Interface::new(&data, clock).unwrap();
    let address = format!("http://{}", web.at);
    let to = connect_to(&address, USER.map(Some), "x", &data);
    let (events, end) = there.runs(Command::Connect(to)).unwrap();
    assert_eq!(end, End::Stay);
    let snapshots = events
        .iter()
        .filter(|event| matches!(event.what, What::Snapshot(_)));
    assert_eq!(snapshots.count(), 1);

    let (_, end) = there.runs(Command::Run(Tool::SiteSurvey)).unwrap();
    assert!(matches!(end, End::Failed(Error::Bug { .. })), "{end:?}");
    let (_, end) = there.runs(Command::SwitchTo(address.clone())).unwrap();
    assert_eq!(end, End::Switch(address));
    // (nothing listens there: it is told, and this session goes on)
    let nobody = "http://127.0.0.180:1".to_owned();
    let (_, end) = there.runs(Command::SwitchTo(nobody)).unwrap();
    assert_eq!(end, End::Stay);
    let (_, end) = there.runs(Command::Run(Tool::DeviceDiscovery)).unwrap();
    assert_eq!(end, End::Stay);
}

/// E03-REQ-86.5, 91.2: a `Connect` with no session ends the thread, and the next one is another's.
#[test]
fn a_connect_with_no_session_ends_the_thread() {
    let scratch = Scratch::new("runner-connect").unwrap();
    let data = data_dir(&scratch.path(""));
    let system = || Arc::new(SystemClock);

    // Cancelled in its form.
    let held = Holding::new(AT, site()).unwrap();
    let mut to = held.connect(&data);
    to.password = None;
    let there = Interface::new(&data, system()).unwrap();
    let (_, end) = there.runs(Command::Connect(to)).unwrap();
    assert_eq!(end, End::NotConnected);
    assert!(there.over());

    // Stopped while its web answers, and before it starts.
    held.hold();
    let there = Interface::new(&data, system()).unwrap();
    let given = there.sends(Command::Connect(held.connect(&data))).unwrap();
    held.wait().unwrap();
    given.stop();
    held.let_go().unwrap();
    let (_, end) = there.until_ended(1).unwrap();
    assert_eq!(end, End::NotConnected);
    assert!(there.over());
    held.log.take();
    let there = Interface::new(&data, system()).unwrap();
    let (order, given) = Order::new(1, Command::Connect(held.connect(&data)));
    drop(given);
    there.running.orders.send(order).unwrap();
    let (events, end) = there.until_ended(1).unwrap();
    assert_eq!((events.len(), end), (0, End::NotConnected));
    assert!(there.over());
    assert!(pages(&held.log).is_empty());

    // With no answer, which is told, and with none to its configuration, which is still to be.
    for (page, told) in [("GET /", true), ("GET /getcfg.cgi", false)] {
        let held = Holding::new(AT, site().with(page, [NONE.to_vec()])).unwrap();
        let there = Interface::new(&data, system()).unwrap();
        let to = Command::Connect(held.connect(&data));
        let (_, end) = there.runs(to).unwrap();
        assert_eq!(end == End::NotConnected, told, "{page}: {end:?}");
        assert_eq!(matches!(end, End::Failed(Error::Io { .. })), !told);
        assert!(there.over());
    }

    // One that panics.
    let there = Interface::of(start_with(system(), |_, _, _| panic!("made-up trouble")).unwrap());
    let to = Command::Connect(held.connect(&data));
    let (events, end) = there.runs(to).unwrap();
    assert_eq!((events.len(), end), (0, End::Panicked));
    assert!(there.over());

    // Another thread connects.
    let there = connected(&held, &data).unwrap();
    let (_, end) = there.runs(Command::Run(Tool::Ping)).unwrap();
    assert_eq!(end, End::Stay);
}

/// What `recent.json` has, by its addresses.
fn remembered(data: &DataDir) -> Vec<String> {
    let devices = recent_devices(data).into_iter();
    devices.map(|device| device.target).collect()
}

/// E03-REQ-89, 89.2 to 89.4; INV-1, INV-5.
#[test]
fn disconnecting() {
    let scratch = Scratch::new("runner-disconnect").unwrap();
    let data = data_dir(&scratch.path(""));
    for reads in [false, true] {
        let held = Holding::new(AT, site()).unwrap();
        let there = connected(&held, &data).unwrap();
        let this = held.web.at.to_string();
        assert_eq!(remembered(&data)[0], this);
        // (another program connects to another one meanwhile)
        remember_device(&data, "192.0.2.7", "other");
        assert_eq!(remembered(&data)[..2], ["192.0.2.7", &this]);

        let mut last = 0;
        if reads {
            held.hold();
            let given = there.sends(Command::Enter(Section::Status)).unwrap();
            held.wait().unwrap();
            last = given.number;
        }
        let given = there.sends(Command::Disconnect).unwrap();
        let number = given.number;
        drop(given); // (it is done all the same)
        if reads {
            // (nothing is written before the last request is over)
            assert_eq!(remembered(&data)[0], "192.0.2.7");
            held.let_go().unwrap();
            assert_eq!(there.until_ended(last).unwrap().1, End::Stay);
        }
        let (events, end) = there.until_ended(number).unwrap();
        assert_eq!((events.len(), end), (0, End::NotConnected));
        assert!(there.over());
        assert_eq!(pages(&held.log).len(), usize::from(reads));
        assert_eq!(remembered(&data)[..2], [&this, "192.0.2.7"]);
        assert_eq!(mode(&data.path().join(RECENT_FILE)).unwrap(), 0o600);
        assert_eq!(recent_devices(&data)[0].user, USER[0]);
    }
}

/// E03-REQ-91: a flow that panics once it has read the status, and the next command.
#[test]
fn a_command_that_panics_leaves_the_session_as_it_was() {
    let scratch = Scratch::new("runner-panic").unwrap();
    let data = data_dir(&scratch.path(""));
    let held = Holding::new(AT, site()).unwrap();
    let there = start_with(Arc::new(SystemClock), |command, session, asking| {
        if let Command::Connect(to) = &command {
            *session = Session::connect(to, asking).unwrap();
            return End::Stay;
        }
        let session = session.as_mut().unwrap();
        if let Command::Run(_) = command {
            let panics = |event: Event| match event.what {
                What::Reading(_) => panic!("made-up trouble"),
                _ => true,
            };
            let asking = Asking::new(0, Stop::new(), Arc::new(SystemClock), &panics);
            session.read_graphs(&asking).unwrap();
        }
        asking.send(What::Snapshot(session.snapshot()));
        session.device.status().unwrap();
        End::Stay
    });
    let there = Interface::of(there.unwrap());
    let (events, _) = there.runs(Command::Connect(held.connect(&data))).unwrap();
    let before = snapshot(&events);
    assert_eq!(before, Some(json!(2)));
    held.log.take();

    let (events, end) = there.runs(Command::Run(Tool::Ping)).unwrap();
    assert_eq!((events.len(), end), (0, End::Panicked));
    assert_eq!(pages(&held.log), ["GET /status.cgi"]); // (it did read it)
    let (events, end) = there.runs(Command::Enter(Section::Status)).unwrap();
    assert_eq!(end, End::Stay);
    assert_eq!(snapshot(&events), before);
    assert_eq!(pages(&held.log), ["GET /status.cgi"]);
    // (it is still there to be left)
    assert_eq!(there.runs(Command::Disconnect).unwrap().1, End::Stay);
    assert!(there.over());
}

/// E03-REQ-53: the interface gone, with a command under way and with none.
#[test]
fn with_no_interface_the_thread_ends() {
    let scratch = Scratch::new("runner-gone").unwrap();
    let data = data_dir(&scratch.path(""));
    for command in [
        Command::Enter(Section::Status),
        Command::Run(Tool::SiteSurvey),
    ] {
        let held = Holding::new(AT, site()).unwrap();
        // (who has its clock says whether the thread is there)
        let clock = Arc::new(Counted(SystemClock));
        let there = Interface::new(&data, clock.clone()).unwrap();
        let to = Command::Connect(held.connect(&data));
        assert_eq!(there.runs(to).unwrap().1, End::Stay);
        let live = matches!(command, Command::Enter(_));
        let given = there.sends(command).unwrap();
        if live {
            there.next().unwrap(); // (and it goes on)
        } else {
            there.until_ended(given.number).unwrap();
        }
        assert!(Arc::strong_count(&clock) > 1);
        drop(there);
        let ended = (0..PATIENT.as_millis()).any(|_| {
            thread::sleep(Duration::from_millis(1));
            Arc::strong_count(&clock) == 1
        });
        assert!(ended, "the thread goes on");
        drop(given);
    }
}

struct Counted(SystemClock);

impl Clock for Counted {
    fn now(&self) -> f64 {
        self.0.now()
    }

    fn monotonic(&self) -> f64 {
        self.0.monotonic()
    }

    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        self.0.sleep(seconds, stop)
    }
}

/// INV-1: a web that refuses the session is asked again only by the flow, not by its thread.
#[test]
fn nothing_is_sent_of_its_own() {
    let scratch = Scratch::new("runner-nothing").unwrap();
    let data = data_dir(&scratch.path(""));
    let held = Holding::new(AT, site().with("POST /pingtest_action.cgi", [page_of(500)])).unwrap();
    let there = connected(&held, &data).unwrap();
    let (events, end) = there.runs(Command::Run(Tool::Ping)).unwrap();
    assert_eq!(end, End::Stay);
    assert!(matches!(&events[0].what, What::Failure(failure) if failure.ends));
    assert_eq!(pages(&held.log), ["POST /pingtest_action.cgi"]);
}
