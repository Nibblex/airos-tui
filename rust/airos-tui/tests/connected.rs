//! The interface on the session's thread itself, with the flows' requests, on webs of written answers
//! (E03-REQ-84.3, 86 to 90.2, 93.3; INV-1, INV-5): what a section that is left does with the read under
//! way, what a stopped tool gives, and how a session ends.
//!
//! Every user, password and session here is made up.

#[path = "../../crates/airos-tui-io/tests/common/mod.rs"]
mod common;
#[path = "../../crates/airos-tui-flows/tests/face/mod.rs"]
mod face;
mod screens;
mod stage;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use airos_tui::app::state::Over;
use airos_tui_flows::channel::Command;
use airos_tui_flows::runner::start;
use airos_tui_io::clock::Clock as _;
use airos_tui_io::data::DataDir;
use airos_tui_io::recent::{RECENT_FILE, recent_devices, remember_device};
use common::{mode, path_of};
use face::{Holding, NONE, Site, api, ok, page_of, pages, refused};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use screens::speaking;
use serde_json::json;
use stage::{ALIGNMENT, Bench, Hours, PING, QUIET, R, START, STATUS, SURVEY, patiently};

const ESC: KeyCode = KeyCode::Esc;
const AT: &str = "127.0.0.178:0";
const STATUS_PAGE: &str = "GET /status.cgi";
const PING_PAGE: &str = "POST /pingtest_action.cgi";
const SPEED_PAGE: &str = "GET /sptest_action.cgi";

/// A status that says how many times it was asked. Connecting asks it twice.
fn status(n: i64) -> Vec<u8> {
    let mut status = face::status("v8.7.19");
    status["made-up"] = json!(n);
    ok(status.to_string())
}

/// A read of the survey, with an access point.
fn scan(goes_on: bool) -> Vec<u8> {
    let ap = json!({"mac": "02:00:00:00:01:01", "essid": "ap", "hostname": "tower",
                    "ieee_mode": "11acvht80", "airmax_ie": "enabled", "mode": "Master",
                    "airmax_mode": "ptmp", "htcap": 1, "signal_level": -50, "noise_level": -90,
                    "encryption": "wpa2", "auth_suites": "PSK", "frequency": 5500, "center1": 5530});
    let state = if goes_on { "scanning" } else { "idle" };
    ok(json!({"scan_status": state, "scan_data": [ap]}).to_string())
}

/// An airOS 8 with what these sections and tools ask.
fn site() -> Site {
    Site::v8()
        .with(STATUS_PAGE, [1, 2, 3, 4, 5, 6, 7, 8].map(status))
        .with(PING_PAGE, [ok("0|192.0.2.9|1|64")])
        .with("GET /survey.json.cgi", [scan(true), scan(false)])
        .with(SPEED_PAGE, [ok(r#"{"status": 0, "state": 9}"#)])
}

/// An interface on the session's own threads.
struct On {
    bench: Bench,
    clock: Arc<Hours>,
    started: Arc<AtomicUsize>,
}

impl On {
    fn new(name: &str) -> R<Self> {
        let (clock, started) = (Arc::<Hours>::default(), Arc::<AtomicUsize>::default());
        let (its, count) = (Arc::clone(&clock), Arc::clone(&started));
        let starts = move |data: &DataDir| -> airos_tui::app::link::Starts {
            let data = data.clone();
            Box::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                start(data.clone(), its.clone())
            })
        };
        Ok(Self {
            bench: Bench::new(name, starts, clock.clone())?,
            clock,
            started,
        })
    }

    /// Connected to that web, whose log is empty.
    fn connected(name: &str, web: &Holding) -> R<Self> {
        let mut on = Self::new(name)?;
        let to = web.connect(&on.bench.data);
        on.bench.runs(Command::Connect(to))?;
        on.bench.until("a session", |on| on.app.is_connected())?;
        web.log.take();
        Ok(on)
    }

    /// Whether a session's thread is there: who has the clock are the test, the interface and what
    /// starts them.
    fn alive(&self) -> bool {
        Arc::strong_count(&self.clock) > 3
    }

    fn has(&self, text: &str) -> bool {
        self.bench.shown().has(text)
    }

    /// Turns while the time goes by, until `done`.
    fn passes(&mut self, what: &str, mut done: impl FnMut(&Bench) -> bool) -> R<()> {
        let clock = Arc::clone(&self.clock);
        self.bench.until(what, |bench| {
            clock.pass(0.05);
            done(bench)
        })
    }

    /// The status that it holds, by its number, and when it was asked.
    fn held(&self) -> Option<(i64, f64)> {
        let snapshot = self.bench.app.snapshot()?;
        Some((snapshot.status.get("made-up")?.as_i64()?, snapshot.when))
    }

    /// The antennas of `recent.json`, in their order.
    fn remembered(&self) -> Vec<String> {
        let devices = recent_devices(&self.bench.data).into_iter();
        devices.map(|device| device.target).collect()
    }
}

fn ctrl_c() -> Event {
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    Event::Key(ctrl_c)
}

/// E03-REQ-84.3, 86, 87, 88: Esc and another section, both drawn before the antenna answers; that
/// request is whole, and the next command's goes after it.
#[test]
fn a_section_left_while_its_read_waits() {
    let _turn = speaking("en");
    let web = Holding::new(AT, site()).unwrap();
    let mut on = On::connected("connected-left", &web).unwrap();
    assert_eq!(on.held().unwrap().0, 2);
    web.hold();
    on.bench.enters(STATUS).unwrap();
    // (it starts with the last status, and then reads another one)
    on.passes("a reading", |bench| bench.got().len() == 1)
        .unwrap();
    on.clock.pass(10.0);
    web.wait().unwrap();

    on.bench.press(ESC).unwrap();
    assert!(on.bench.keys().contains("section"));
    on.bench.enters(PING).unwrap();
    assert!(on.has("[Ping]"));
    for _ in 0..20 {
        on.bench.turn().unwrap();
    }
    assert_eq!(pages(&web.log), [STATUS_PAGE]);
    assert_eq!(on.held().unwrap().0, 2);

    web.let_go().unwrap();
    on.passes("its end", |bench| {
        bench.got().last().is_some_and(|got| got == "ended Stay")
    })
    .unwrap();
    // (its answer was read whole, and was not drawn)
    assert_eq!(on.held().unwrap().0, 3);
    let got = on.bench.got();
    let readings = got.iter().filter(|got| got.starts_with("reading"));
    assert_eq!(readings.count(), 1 + 5);
    assert_eq!(pages(&web.log), [PING_PAGE; 5]);
}

/// E03-REQ-88.7: what is held of the session after Alignment is its last answer, with its time.
#[test]
fn the_last_status_of_a_section_that_was_left() {
    let _turn = speaking("en");
    let web = Holding::new(AT, site()).unwrap();
    let mut on = On::connected("connected-held", &web).unwrap();
    on.clock.pass(3.0);
    on.bench.enters(ALIGNMENT).unwrap();
    on.passes("a reading", |bench| !bench.got().is_empty())
        .unwrap();
    web.hold();
    on.clock.pass(10.0);
    web.wait().unwrap();
    let asked = on.clock.monotonic();
    let reads = i64::try_from(pages(&web.log).len()).unwrap();
    on.bench.press(ESC).unwrap();
    let got = on.bench.got();
    on.bench.drawn();
    assert_eq!(on.held().unwrap().0, 2);

    on.clock.pass(1.5);
    web.let_go().unwrap();
    let last = 2 + reads;
    let clock = Arc::clone(&on.clock);
    on.bench
        .until("its snapshot", |bench| {
            let snapshot = bench.app.snapshot().unwrap();
            snapshot.status.get("made-up") == Some(&json!(last)) && snapshot.when <= asked
        })
        .unwrap();
    assert!(
        (on.held().unwrap().1 - asked).abs() < 1e-9,
        "{:?} {asked}",
        on.held()
    );
    assert!(clock.monotonic() > asked);
    assert_eq!(on.bench.got(), got);
    assert_eq!(on.bench.drawn(), 0);
}

/// E03-REQ-88.2, 93.3: the password that a section asks as it is refused.
#[test]
fn the_password_that_a_section_asks() {
    let _turn = speaking("en");
    let refusing = || {
        let statuses = [status(1), status(2), page_of(403)];
        let site = site().with(STATUS_PAGE, statuses);
        site.with("POST /api/auth", [api(1), refused()])
    };
    let login = "POST /api/auth";

    // Left while its login is answered: it is not asked, and nothing is told.
    let web = Holding::new(AT, refusing()).unwrap();
    let mut on = On::connected("connected-refused", &web).unwrap();
    web.hold();
    on.bench.enters(STATUS).unwrap();
    on.passes("a reading", |bench| bench.got().len() == 1)
        .unwrap();
    on.clock.pass(10.0);
    web.wait().unwrap();
    web.let_one_go().unwrap();
    web.wait().unwrap();
    on.bench.press(ESC).unwrap();
    web.let_go().unwrap();
    on.bench.enters(PING).unwrap();
    let mut asked = false;
    on.passes("the next one", |bench| {
        asked |= bench.shown().has("Password of") || bench.shown().has("Access denied");
        bench.got().len() > 2
    })
    .unwrap();
    assert!(!asked);
    let sent = pages(&web.log);
    assert_eq!(sent[..2], [STATUS_PAGE, login]);
    assert!(sent[2..].iter().all(|page| page == PING_PAGE), "{sent:?}");

    // Not left: Esc in the question, and a wrong password.
    for gives in [false, true] {
        let web = Holding::new(AT, refusing()).unwrap();
        let mut on = On::connected("connected-refused", &web).unwrap();
        on.bench.enters(STATUS).unwrap();
        on.passes("the password", |bench| {
            bench.shown().has("Password of ubnt on")
        })
        .unwrap();
        if gives {
            on.bench.press(KeyCode::Char('x')).unwrap();
            on.bench.press(KeyCode::Enter).unwrap();
        } else {
            on.bench.press(ESC).unwrap();
        }
        on.bench.until_shown("─ Access denied ─", true).unwrap();
        on.bench.press(KeyCode::Enter).unwrap();
        assert!(!on.has("─ Access denied ─"));
        on.passes("its end", |bench| {
            bench.got().last().is_some_and(|got| got == "ended Stay")
        })
        .unwrap();
        assert!(!on.has("─ Access denied ─"));
        let expected = [STATUS_PAGE, login, login];
        assert_eq!(pages(&web.log), expected[..2 + usize::from(gives)]);
    }
}

/// E03-REQ-88.4 to 88.6, 49.19: the survey, stopped while a read waits, and one that ends by itself; a
/// ping that its section stops; and `Connect`, stopped in its probe.
#[test]
fn what_was_stopped_gives_what_it_has() {
    let _turn = speaking("en");
    let web = Holding::new(AT, site()).unwrap();
    let mut on = On::connected("connected-stopped", &web).unwrap();
    web.hold();
    on.bench.enters(SURVEY).unwrap();
    web.wait().unwrap(); // (the status)
    on.bench
        .until_shown("Scanning for access points", true)
        .unwrap();
    assert!(on.bench.keys().contains("Esc stop"));
    web.let_one_go().unwrap();
    web.wait().unwrap(); // (the read that starts the scan)
    on.bench.press(ESC).unwrap();
    for _ in 0..5 {
        assert!(on.has("Stopping…") && !on.bench.keys().contains("Esc"));
        on.bench.press(ESC).unwrap();
    }
    web.let_go().unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    assert_eq!(on.bench.got(), ["access points 1", "ended Stay"]);
    assert!(on.has("[Survey]") && on.has("access points 1"));

    on.bench.press(ESC).unwrap();
    on.bench.enters(SURVEY).unwrap();
    on.passes("its end", |bench| bench.got().len() == 4)
        .unwrap();
    assert_eq!(on.bench.got()[2..], ["access points 1", "ended Stay"]);
    assert!(!on.has("Scanning"));

    on.bench.press(ESC).unwrap();
    web.hold();
    on.bench.enters(PING).unwrap();
    web.wait().unwrap();
    on.bench.press(KeyCode::F(2)).unwrap();
    assert!(on.has("Stopping…"));
    web.let_go().unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    let got = on.bench.got();
    assert!(got[4].starts_with("reading"), "{got:?}");
    assert_eq!(got.last().unwrap(), "ended Stay");

    let mut on = On::new("connected-stopped").unwrap();
    web.log.take();
    web.hold();
    let to = web.connect(&on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    web.wait().unwrap();
    on.bench
        .until("its progress", |bench| bench.keys().contains("Esc stop"))
        .unwrap();
    on.bench.press(ESC).unwrap();
    assert!(on.has("Stopping…"));
    web.let_go().unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    assert!(on.has(START) && !on.bench.app.is_connected());
    patiently("its thread's end", || !on.alive()).unwrap();
    on.bench.turn().unwrap();
    assert!(!on.has("Unexpected error"));
    assert_eq!(pages(&web.log), ["GET /"]);
    assert!(on.remembered().is_empty());
}

/// E03-REQ-89 to 89.4, INV-1, INV-5: disconnected with nothing under way, with a read that waits, with a
/// question open and with a speed test going on.
#[test]
fn disconnecting() {
    let _turn = speaking("en");
    for case in ["nothing", "a read", "a question", "a speed test"] {
        let asks = case == "a question";
        let mut site = site();
        if asks {
            let statuses = [status(1), status(2), page_of(403)];
            site = site.with(STATUS_PAGE, statuses);
            site = site.with("POST /api/auth", [api(1), refused()]);
        }
        let web = Holding::new(AT, site).unwrap();
        let mut on = On::connected("connected-ends", &web).unwrap();
        let this = web.web.at.to_string();
        assert_eq!(on.remembered(), [this.as_str()], "{case}");
        // (another program connects to another one meanwhile)
        remember_device(&on.bench.data, "192.0.2.7", "other");
        on.bench.enters(QUIET).unwrap();
        let command = Command::Enter(airos_tui_flows::channel::Section::Status);
        match case {
            "a read" => {
                web.hold();
                on.bench.runs(command).unwrap();
                on.clock.pass(10.0);
                web.wait().unwrap();
            }
            "a question" => {
                on.bench.runs(command).unwrap();
                on.passes("it", |bench| bench.shown().has("Password of ubnt on"))
                    .unwrap();
            }
            "a speed test" => {
                let test = Command::Run(airos_tui_flows::channel::Tool::SpeedTest);
                on.bench.runs(test).unwrap();
                on.passes("its figures", |bench| bench.got().len() > 2)
                    .unwrap();
            }
            _ => {}
        }
        let before = pages(&web.log).len();
        assert_eq!(before == 0, case == "nothing", "{case}");
        let over = if asks {
            on.bench.hears(ctrl_c()).unwrap().is_some() // (its box has the other keys)
        } else {
            on.bench.runs(Command::Disconnect).unwrap();
            !on.bench.app.is_connected()
        };
        // (one that waits for no answer may end in the turn of its key)
        assert!(!over || case != "a read");
        if !over {
            assert!(on.has("Disconnecting…"), "{case}");
            assert!(!on.has("Password of"));
        }
        if case == "a read" {
            on.clock.pass(2.0);
            on.bench.turn().unwrap();
            assert!(on.has("Disconnecting…") && on.has("2 s"));
            assert_eq!(on.remembered(), ["192.0.2.7", &this]);
            web.let_go().unwrap();
        }
        if asks {
            assert_eq!(on.bench.until_over().unwrap(), Over::Left);
        } else {
            on.passes("its end", |bench| bench.shown().has(START))
                .unwrap();
            assert!(!on.bench.app.is_connected() && !on.has("Disconnecting…"));
        }
        assert_eq!(on.remembered(), [this.as_str(), "192.0.2.7"], "{case}");
        let file = on.bench.data.path().join(RECENT_FILE);
        assert_eq!(mode(&file).unwrap(), 0o600);
        patiently("its thread's end", || !on.alive()).unwrap();
        on.bench.turn().unwrap();
        assert!(!on.has("Unexpected error"), "{case}");
        // (nothing of its own: the speed test's stop alone, and what it had on its way)
        let log = web.log.take();
        let lines: Vec<&str> = face::requests(&log);
        if case == "a speed test" {
            let stops = lines.iter().filter(|line| line.contains("action=stop"));
            assert_eq!(stops.count(), 1, "{lines:?}");
            let last = lines
                .iter()
                .rfind(|line| line.contains("/sptest_action.cgi"));
            assert!(last.unwrap().contains("action=stop"), "{lines:?}");
            let others = |line: &&&str| {
                !line.contains("/sptest_action.cgi") && !line.contains("/pingtest_action.cgi")
            };
            assert_eq!(lines.iter().filter(others).count(), 0, "{lines:?}");
            assert!(lines.len() <= 3, "{lines:?}");
        } else {
            assert!(lines.is_empty(), "{case}: {lines:?}");
        }
    }
}

/// E03-REQ-90, 90.2: another antenna, given or found by a command, a search and leaving wait for the
/// last session, whose read is under way.
#[test]
fn what_comes_after_a_session() {
    let _turn = speaking("en");
    for next in ["connect", "switch", "search", "leave"] {
        let (web, other) = (
            Holding::new(AT, site()).unwrap(),
            Holding::new(AT, site()).unwrap(),
        );
        let mut on = On::connected("connected-next", &web).unwrap();
        let data = on.bench.data.clone();
        let (this, that) = (web.web.at.to_string(), other.web.at.to_string());
        on.bench.enters(QUIET).unwrap();
        if next == "switch" {
            // (its login is what the owner gives)
            on.bench.seen.borrow_mut().to = Some(web.connect(&data));
            let to = Command::SwitchTo(format!("http://{that}"));
            on.bench.runs(to).unwrap();
            on.passes("the other", |bench| {
                bench.app.is_connected() && bench.shown().has(&that)
            })
            .unwrap();
            // (it looked whether that web is there, which is no request)
            assert!(face::requests(&web.log.take()).is_empty());
        } else {
            web.hold();
            let section = airos_tui_flows::channel::Section::Status;
            on.bench.runs(Command::Enter(section)).unwrap();
            on.clock.pass(10.0);
            web.wait().unwrap();
            remember_device(&data, "192.0.2.7", "other");
            match next {
                "connect" => on.bench.runs(Command::Connect(other.connect(&data))),
                "search" => on.bench.press(KeyCode::F(3)),
                _ => on.bench.hears(ctrl_c()),
            }
            .unwrap();
            for _ in 0..20 {
                assert_eq!(on.bench.turn().unwrap(), None);
            }
            assert!(on.has("Disconnecting…"));
            assert_eq!(on.remembered(), ["192.0.2.7", &this]);
            assert!(other.log.take().is_empty());
            assert_eq!(on.bench.seen.borrow().searches, 0);
            assert_eq!(on.started.load(Ordering::SeqCst), 1);
            web.let_go().unwrap();
        }
        match next {
            "search" => {
                on.bench
                    .until("it", |bench| bench.seen.borrow().searches == 1)
                    .unwrap();
                assert_eq!(on.remembered(), [this.as_str(), "192.0.2.7"]);
            }
            "leave" => {
                assert_eq!(on.bench.until_over().unwrap(), Over::Left);
                assert_eq!(on.remembered(), [this.as_str(), "192.0.2.7"]);
            }
            _ => {
                on.bench
                    .until("a session", |bench| {
                        bench.app.is_connected() && bench.shown().has(&that)
                    })
                    .unwrap();
                // (this one as it was left, and then that one)
                assert_eq!(on.remembered()[..2], [that.as_str(), &this]);
                assert_eq!(on.started.load(Ordering::SeqCst), 2);
                assert_eq!(on.held().unwrap().0, 2);
            }
        }
    }
}

/// E03-REQ-90.1: Ctrl+C in a login's form, and while the login is answered.
#[test]
fn leaving_while_it_connects() {
    let _turn = speaking("en");
    for asks in [true, false] {
        let web = Holding::new(AT, site()).unwrap();
        let mut on = On::new("connected-login").unwrap();
        let mut to = web.connect(&on.bench.data);
        if asks {
            to.password = None;
        } else {
            web.hold();
        }
        on.bench.runs(Command::Connect(to)).unwrap();
        if asks {
            on.bench
                .until("its form", |bench| {
                    bench.keys().contains("type to change it")
                })
                .unwrap();
        } else {
            for _ in 0..3 {
                web.wait().unwrap();
                web.let_one_go().unwrap();
            }
            web.wait().unwrap();
        }
        let before = web.log.take();
        on.bench.hears(ctrl_c()).unwrap();
        if !asks {
            assert!(on.has("Stopping…"));
            for _ in 0..5 {
                assert_eq!(on.bench.turn().unwrap(), None);
            }
            web.let_go().unwrap();
        }
        assert_eq!(on.bench.until_over().unwrap(), Over::Left);
        patiently("its thread's end", || !on.alive()).unwrap();
        assert!(!before.is_empty());
        assert!(web.log.take().is_empty());
        assert!(on.remembered().is_empty() || !asks);
    }
}

/// E03-REQ-91.3: a login that is cancelled ends its thread, with nothing to say.
#[test]
fn a_login_that_is_cancelled() {
    let _turn = speaking("en");
    let web = Holding::new(AT, site()).unwrap();
    let mut on = On::new("connected-cancelled").unwrap();
    let mut to = web.connect(&on.bench.data);
    to.password = None;
    on.bench.runs(Command::Connect(to)).unwrap();
    on.bench
        .until("its form", |bench| {
            bench.keys().contains("type to change it")
        })
        .unwrap();
    on.bench.press(ESC).unwrap();
    patiently("its thread's end", || !on.alive()).unwrap();
    on.bench.turn().unwrap();
    assert!(!on.has("Unexpected error"));
    assert!(on.has(START) && !on.bench.app.is_connected());
}

/// A web that gives no answer: `Connect` says it, and there is no session.
#[test]
fn an_antenna_that_does_not_answer() {
    let _turn = speaking("en");
    let web = Holding::new(AT, site().with("GET /", [NONE.to_vec()])).unwrap();
    let mut on = On::new("connected-silent").unwrap();
    let to = web.connect(&on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    on.bench
        .until("a notice", |bench| bench.keys().contains("close"))
        .unwrap();
    on.bench.press(KeyCode::Enter).unwrap();
    patiently("its thread's end", || !on.alive()).unwrap();
    on.bench.turn().unwrap();
    assert!(!on.has("Unexpected error"));
    assert!(on.has(START) && !on.bench.app.is_connected());
    assert!(
        web.log
            .take()
            .iter()
            .all(|entry| path_of(entry[1].as_str().unwrap()) == "/")
    );
}
