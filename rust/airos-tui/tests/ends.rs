//! How the interface ends, in a pseudo-terminal (E03-REQ-90.3, 91.4 to 92.1, 94 to 94.6, 97.5; INV-4): a
//! program of the tests, this binary run again on an ignored test, opens it on a session's thread, with
//! the web of a test or with commands that do what their section says. Each end has its code, leaves the
//! terminal as it was, and shows no password.
//!
//! Every user, password and session here is made up.

#[path = "../../crates/airos-tui-io/tests/common/mod.rs"]
mod common;
#[path = "../../crates/airos-tui-flows/tests/face/mod.rs"]
mod face;
mod pty;
mod screens;
mod stage;

use std::fs;
use std::process::Stdio;
use std::rc::Rc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use airos_tui::app::link::Starts;
use airos_tui::app::open::open;
use airos_tui::app::state::App;
use airos_tui::reported;
use airos_tui_core_i18n::port::catalog::{detect_language, install, set_language};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{Command, End, Section, Tool, What};
use airos_tui_flows::live::Failure;
use airos_tui_flows::prompt::{Decision, Field, Form, Kind, Progress, Prompt};
use airos_tui_flows::runner::{start, start_with};
use airos_tui_io::clock::SystemClock;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::panic::ERROR_FILE;
use airos_tui_io::recent::{RECENT_FILE, remember_device};
use airos_tui_testing::Scratch;
use common::mode;
use face::{Holding, Site, USER};
use pty::{ENTER, LEAVE, Pty, R, Run, by_sh, in_child, runs, told};
use rustix::process::Signal;
use stage::{Shared, Stands, connect, reading};

/// Where the web of a program is, if it has one: then it runs the flows.
const WEB: &str = "AIROS_TUI_TEST_WEB";
/// Whether the debug log is on.
const DEBUG: &str = "AIROS_TUI_TEST_DEBUG";
/// `Seen::skips`.
const SKIPS: &str = "AIROS_TUI_TEST_SKIPS";
/// The program of the tests.
const NAME: &str = "child_runs_the_interface";
/// A file of its Data folder's: its commands wait for it.
const GO: &str = "go";
const SECRET: &str = "s3cr3t";

const F1: &str = "\x1bOP";
const F5: &str = "\x1b[15~";
const F7: &str = "\x1b[18~";
const F8: &str = "\x1b[19~";
const F9: &str = "\x1b[20~";
const DOWN: &str = "\x1b[B";
const ESC: &str = "\x1b";
const CTRL_C: &str = "\x03";
/// The ends of a program that waits for nothing.
const AT_ONCE: Duration = Duration::from_secs(5);

#[test]
#[ignore = "run in a pseudo-terminal by the tests below"]
fn child_runs_the_interface() {
    let Some(dir) = in_child() else {
        return;
    };
    install(airos_tui_catalog::ES);
    set_language(detect_language(None));
    let status = reported(&dir, || {
        let debug = std::env::var_os(DEBUG).is_some();
        open(&dir, debug, |look| {
            let seen = Shared::default();
            let clock = Arc::new(SystemClock);
            let web = std::env::var(WEB).ok();
            let starts: Starts = if web.is_some() {
                let (data, clock) = (dir.clone(), clock.clone());
                Box::new(move || start(data.clone(), clock.clone()))
            } else {
                let (data, clock) = (dir.clone(), clock.clone());
                Box::new(move || {
                    let data = data.clone();
                    start_with(clock.clone(), move |command, _, asking| {
                        plays(&command, asking, &data)
                    })
                })
            };
            let to = web.map_or_else(
                || connect("192.0.2.1", &dir),
                |web| face::connect_to(&web, USER.map(Some), &face::agent("held", "en", 0), &dir),
            );
            {
                let mut seen = seen.borrow_mut();
                seen.next.push_back(Command::Connect(to));
                seen.next.push_back(Command::Run(Tool::SpeedTest));
                let skips = std::env::var(SKIPS).ok();
                seen.skips = skips.and_then(|skips| skips.parse().ok()).unwrap_or(1);
            }
            let owner = Box::new(Stands(Rc::clone(&seen)));
            App::new(owner, starts, clock, look, dir.clone())
        })
    });
    std::process::exit(status.into());
}

/// What the commands of a program with no web do, by the section that sends each.
fn plays(command: &Command, asking: &Asking<'_>, data: &DataDir) -> End {
    let go = || {
        while !data.path().join(GO).exists() && !asking.stopped() {
            thread::sleep(Duration::from_millis(1));
        }
    };
    match command {
        Command::Connect(_) => End::Stay,
        // The password, and then nothing.
        Command::Enter(Section::Status) => {
            asks_password(asking);
            End::Stay
        }
        Command::Enter(Section::Stations) => End::Stay,
        // The password, and then a slip of the program.
        Command::Enter(Section::Graphs) => {
            asks_password(asking);
            End::Failed(Error::Bug {
                class: "KeyError".to_owned(),
                message: "'made-up'".to_owned(),
            })
        }
        // An event, once it is told to.
        Command::Enter(Section::Alignment) => {
            go();
            asking.send(What::Reading(reading(1.0)));
            asking.send(What::Reading(reading(2.0)));
            End::Stay
        }
        // Readings with no pause.
        Command::Enter(Section::AirView) => {
            let mut n = 0.0;
            while !asking.stopped() {
                asking.send(What::Reading(reading(n)));
                n += 1.0;
                thread::sleep(Duration::from_millis(1));
            }
            End::Stay
        }
        // A question, once it is told to, and its answer.
        Command::Run(Tool::SiteSurvey) => {
            go();
            let decision = Decision {
                title: "Asked to decide".to_owned(),
                text: "This or that?".to_owned(),
                warns: false,
                warnings: Vec::new(),
                buttons: vec!["This".to_owned(), "That".to_owned()],
                focus: 1,
                limit: None,
            };
            let decided = asking.decide(decision, None);
            asking.send(What::Failure(Failure {
                error: Error::AirOS(format!("{decided:?}")),
                when: 0.0,
                ends: false,
            }));
            End::Stay
        }
        // The password, once it is told to.
        Command::Run(Tool::SpeedTest) => {
            go();
            asks_password(asking);
            End::Stay
        }
        // A command that says what it does, which nobody can stop, and does not end.
        Command::Run(_) => {
            asking.progress(Progress {
                doing: "Never ending".to_owned(),
                done: None,
                stoppable: false,
            });
            loop {
                thread::sleep(Duration::from_secs(1));
            }
        }
        Command::SwitchTo(_) | Command::Disconnect => End::NotConnected,
    }
}

fn asks_password(asking: &Asking<'_>) {
    let form = Form {
        title: "Asked for it".to_owned(),
        text: String::new(),
        fields: vec![Field::new("Password", Kind::Password(String::new()))],
        accept: "Give".to_owned(),
        back: "Back".to_owned(),
        focus: 0,
        enter_accepts: true,
    };
    let _ = asking.fill(form, &mut |_| Vec::new());
}

/// A program of the tests, to run.
struct Program {
    scratch: Scratch,
    data: DataDir,
    /// The line of `sh` that runs it.
    script: &'static str,
    /// Whether its standard error is its terminal.
    errors_here: bool,
    variables: Vec<(&'static str, String)>,
}

impl Program {
    fn new(name: &str) -> R<Self> {
        let scratch = Scratch::new(name)?;
        let data = DataDir::at(scratch.path("airos-tui"));
        fs::create_dir_all(data.path()).map_err(told("the Data folder"))?;
        Ok(Self {
            scratch,
            data,
            script: r#"exec "$@""#,
            errors_here: false,
            variables: vec![("TERM", "xterm-256color".to_owned())],
        })
    }

    fn with(mut self, variable: &'static str, value: impl Into<String>) -> Self {
        self.variables.push((variable, value.into()));
        self
    }

    /// Whose standard error is its terminal, with the debug log on.
    fn debugging(self) -> Self {
        Self {
            errors_here: true,
            ..self.with(DEBUG, "1")
        }
    }

    fn by(self, script: &'static str) -> Self {
        Self { script, ..self }
    }

    fn runs(&self, meanwhile: impl FnOnce(&mut Pty)) -> R<Run> {
        let mut process = by_sh(self.script, NAME, &self.scratch.0)?;
        process.envs(self.variables.iter().map(|(name, value)| (name, value)));
        runs(process, &self.scratch, self.errors_here, meanwhile)
    }

    fn goes(&self) {
        let told = fs::write(self.data.path().join(GO), "");
        assert!(told.is_ok(), "{told:?}");
    }

    /// Its files have no password, nor does what it wrote.
    fn hides_it(&self, run: &Run) -> R<()> {
        for text in [&run.text, &run.errors] {
            assert!(!text.contains(SECRET), "{text:?}");
        }
        for entry in fs::read_dir(self.data.path()).map_err(told("the Data folder"))? {
            let path = entry.map_err(told("the Data folder"))?.path();
            let text = fs::read(&path).map_err(told("a file of its"))?;
            let text = String::from_utf8_lossy(&text);
            assert!(!text.contains(SECRET), "{}", path.display());
        }
        Ok(())
    }
}

/// Connects, and goes from the first section to the panel.
fn connects(pty: &mut Pty) {
    pty.wait_for("[No session]");
    pty.shows(F1, "keys of Quiet");
    pty.shows(ESC, "Esc disconnect");
}

/// Connects, and enters the section at that place of the panel.
fn enters(pty: &mut Pty, section: usize) {
    const NAMES: [&str; 7] = [
        "Quiet",
        "Status",
        "Graphs",
        "Alignment",
        "airView",
        "Survey",
        "Ping",
    ];
    connects(pty);
    for name in &NAMES[1..=section] {
        pty.shows(DOWN, &format!("[{name}]"));
    }
    pty.write("\r");
    pty.wait_until("Esc disconnect", false);
}

/// What a signal does.
const SIGNALS: [(Signal, i32); 3] = [(Signal::HUP, 129), (Signal::TERM, 143), (Signal::INT, 0)];
/// What is written after the screen: the cursor, and where the debug log is.
const LOG: &str = "What was sent to the device and what it answered: ";

/// E03-REQ-94 to 94.2, INV-4: each signal, wherever the interface is, with the debug log on.
#[test]
fn a_signal_ends_it_at_once() {
    for (signal, code) in SIGNALS {
        for case in ["section", "question", "no pause"] {
            let program = Program::new("ends-signal").unwrap().debugging();
            let run = program
                .runs(|pty| {
                    match case {
                        "section" => enters(pty, 0),
                        "question" => {
                            enters_password(pty, 1);
                            pty.shows(SECRET, "••••••");
                        }
                        _ => {
                            enters(pty, 4);
                            pty.wait_for("reading");
                        }
                    }
                    pty.signal(signal).unwrap();
                })
                .unwrap();
            at_once(&run, code);
            program.hides_it(&run).unwrap();
            let place = program.data.path().join("debug.log");
            let last = run.after_the_screen().replace("\r\n", "\n");
            assert_eq!(
                last,
                format!("\x1b[?25h{LOG}{}\n", place.display()),
                "{case}"
            );
            assert!(place.exists());
        }
    }
}

/// It ended with that code, with the terminal as it was, and waited for nothing.
fn at_once(run: &Run, code: i32) {
    assert_eq!(
        run.status.code(),
        Some(code),
        "{:?} {:?}",
        run.status,
        run.text
    );
    assert!(run.took < AT_ONCE, "{:?}", run.took);
    run.restored();
}

fn enters_password(pty: &mut Pty, section: usize) {
    enters(pty, section);
    pty.wait_for_box("Asked for it");
}

/// A web with a connected program, which goes to Status and waits for an answer that does not come. What
/// `recent.json` has then, another program's antenna first.
fn waits_for_ever(pty: &mut Pty, web: &Holding, data: &DataDir) -> R<Vec<u8>> {
    connects(pty);
    pty.shows(DOWN, "[Status]");
    remember_device(data, "192.0.2.7", "other");
    web.hold();
    pty.write("\r");
    web.wait()?;
    fs::read(data.path().join(RECENT_FILE)).map_err(told(RECENT_FILE))
}

fn web(at: &str) -> R<(Holding, String)> {
    let web = Holding::new(at, Site::v8())?;
    let address = format!("http://{}", web.web.at);
    Ok((web, address))
}

/// E03-REQ-94, 94.1, 90.3: with a read that never ends, and while its session ends; and Ctrl+C twice.
/// `recent.json` stays as it was.
#[test]
fn a_read_that_never_ends_holds_nothing() {
    for (signal, code) in SIGNALS {
        for disconnecting in [false, true] {
            let (web, address) = web("127.0.0.177:0").unwrap();
            let program = Program::new("ends-read").unwrap().with(WEB, address);
            let mut before = Vec::new();
            let run = program
                .runs(|pty| {
                    before = waits_for_ever(pty, &web, &program.data).unwrap();
                    if disconnecting {
                        pty.shows(CTRL_C, "Disconnecting…");
                    }
                    pty.signal(signal).unwrap();
                })
                .unwrap();
            at_once(&run, code);
            assert_eq!(run.errors, "");
            let recent = program.data.path().join(RECENT_FILE);
            assert!(String::from_utf8_lossy(&before).contains("192.0.2.7"));
            assert_eq!(fs::read(recent).unwrap(), before);
        }
    }

    let (web, address) = web("127.0.0.177:0").unwrap();
    let program = Program::new("ends-twice").unwrap().with(WEB, address);
    let mut before = Vec::new();
    let run = program
        .runs(|pty| {
            before = waits_for_ever(pty, &web, &program.data).unwrap();
            pty.shows(CTRL_C, "Disconnecting…");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    run.left();
    let recent = program.data.path().join(RECENT_FILE);
    assert_eq!(fs::read(recent).unwrap(), before);
}

/// E03-REQ-95: Ctrl+C, once its session ended.
#[test]
fn ctrl_c_leaves_it() {
    let program = Program::new("ends-ctrl-c").unwrap().debugging();
    let run = program
        .runs(|pty| {
            enters(pty, 0);
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    assert!(run.after_the_screen().contains(LOG));
    assert_eq!(run.report, None);
}

/// E03-REQ-94.3: a signal that was ignored as the program started changes nothing, and the others end it.
#[test]
fn an_ignored_signal_stays_ignored() {
    let scripts = [
        r#"trap "" HUP; exec "$@""#,
        r#"trap "" TERM; exec "$@""#,
        r#"trap "" INT; exec "$@""#,
    ];
    for (i, script) in scripts.into_iter().enumerate() {
        for other in 1..3 {
            let (other, code) = SIGNALS[(i + other) % 3];
            let program = Program::new("ends-ignored").unwrap().by(script);
            let run = program
                .runs(|pty| {
                    enters(pty, 0);
                    for (letter, shown) in [("x", "<x>"), ("y", "<xy>")] {
                        pty.signal(SIGNALS[i].0).unwrap();
                        thread::sleep(Duration::from_millis(50));
                        pty.shows(letter, shown);
                    }
                    pty.signal(other).unwrap();
                })
                .unwrap();
            at_once(&run, code);
        }
    }
}

/// E03-REQ-94.4: a second SIGHUP or SIGTERM, while the first one's end waits for a terminal that holds
/// what is written, or for a drawing that does.
#[test]
fn a_second_signal_ends_the_first_ones_end() {
    use std::os::unix::process::ExitStatusExt as _;
    for (first, second) in [
        (Signal::TERM, Signal::TERM),
        (Signal::HUP, Signal::TERM),
        (Signal::TERM, Signal::HUP),
    ] {
        for section in [6, 3] {
            let program = Program::new("ends-second").unwrap();
            let run = program
                .runs(|pty| {
                    enters(pty, section);
                    pty.hold(true).unwrap();
                    thread::sleep(Duration::from_millis(100));
                    pty.signal(first).unwrap();
                    thread::sleep(Duration::from_millis(300));
                    pty.signal(second).unwrap();
                })
                .unwrap();
            assert_eq!(
                run.status.signal(),
                Some(second.as_raw()),
                "{first:?} {section}"
            );
            assert!(run.took < AT_ONCE);
        }
    }
}

/// E03-REQ-94.6: the terminal goes away with SIGHUP ignored, with no session and with a command that never
/// ends; and with a SIGHUP, which comes from the system as its terminal goes.
#[test]
fn a_terminal_that_goes_away() {
    for connected in [false, true] {
        let program = Program::new("ends-gone")
            .unwrap()
            .by(r#"trap "" HUP; exec "$@""#);
        let run = program
            .runs(|pty| {
                if connected {
                    enters(pty, 6);
                    pty.wait_for("Never ending");
                } else {
                    pty.wait_for("[No session]");
                }
                pty.close().unwrap();
            })
            .unwrap();
        assert_eq!(run.status.code(), Some(1), "{connected}");
        assert!(run.took < AT_ONCE, "{:?}", run.took);
    }
    // (its session's, as a shell's: it gets the SIGHUP)
    let program = Program::new("ends-gone")
        .unwrap()
        .by(r#"exec setsid -c "$@""#);
    let run = program
        .runs(|pty| {
            enters(pty, 4); // (while it draws)
            pty.close().unwrap();
        })
        .unwrap();
    assert_eq!(run.status.code(), Some(129), "{:?}", run.errors);
    assert!(run.took < AT_ONCE, "{:?}", run.took);
}

/// E03-REQ-97.5: with no terminal for what it draws, or none at all; and with its keys in one, its
/// standard input being another thing.
#[test]
fn it_needs_a_terminal() {
    let texts = [
        ("en", "The screens need a terminal.\n"),
        ("es", "Las pantallas necesitan una terminal.\n"),
    ];
    for (language, text) in texts {
        // Its standard output is a file.
        let program = Program::new("ends-none").unwrap();
        let file = program.scratch.path("out");
        let mut process = by_sh(r#"exec "$@" >"$OUT""#, NAME, &program.scratch.0).unwrap();
        process.env("OUT", &file).env("AIROS_LANG", language);
        let run = runs(process, &program.scratch, false, |_| {}).unwrap();
        assert_eq!(run.status.code(), Some(1));
        assert_eq!(run.errors, text);
        assert!(!fs::read_to_string(&file).unwrap().contains('\x1b'));
        assert_eq!(run.text, "");
        // No terminal at all.
        let mut process = by_sh(r#"exec setsid -w "$@""#, NAME, &program.scratch.0).unwrap();
        process.env("AIROS_LANG", language).stdin(Stdio::null());
        let out = process.output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(String::from_utf8_lossy(&out.stderr), text);
        assert!(!String::from_utf8_lossy(&out.stdout).contains('\x1b'));
    }

    let program = Program::new("ends-pipe")
        .unwrap()
        .by(r#"exec setsid -c sh -c 'true | "$@"' sh "$@""#);
    let run = program
        .runs(|pty| {
            enters(pty, 0);
            pty.shows("x", "<x>");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
}

/// The notice of a panic, whose report is in the Data folder, for its user alone.
fn told_a_panic(program: &Program, pty: &mut Pty, keys: &str) {
    pty.write(keys);
    pty.wait_for_box("Unexpected error");
    let report = program.data.path().join(ERROR_FILE);
    assert_eq!(mode(&report), Ok(0o600));
}

/// E03-REQ-91.4: a panic at a key, twice with a drawing between both; at an event; and at a drawing, with
/// a question open, which still answers. The section is as it was.
#[test]
fn a_panic_leaves_the_screen_on() {
    let program = Program::new("ends-key").unwrap();
    let run = program
        .runs(|pty| {
            enters(pty, 0);
            pty.shows("x", "<x>");
            for (letter, shown) in [("y", "<xy>"), ("z", "<xyz>")] {
                told_a_panic(&program, pty, F5);
                pty.write("\r");
                pty.wait_until("Unexpected error", false);
                pty.shows(letter, shown);
            }
            assert!(pty::raw(pty).unwrap());
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    run.left();
    assert!(
        run.report
            .as_ref()
            .unwrap()
            .contains("made-up trouble at a key")
    );
    assert!(!run.text.contains("made-up trouble"));

    let program = Program::new("ends-event").unwrap();
    let run = program
        .runs(|pty| {
            enters(pty, 3);
            pty.shows(F7, "<7>");
            program.goes();
            told_a_panic(&program, pty, "");
            pty.write("\r");
            pty.wait_until("Unexpected error", false);
            pty.wait_for("reading 2"); // (the next event)
            pty.wait_for("<7>");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    run.left();
    assert!(
        run.report
            .as_ref()
            .unwrap()
            .contains("made-up trouble at a event")
    );

    let program = Program::new("ends-drawing").unwrap().with(SKIPS, "0");
    let run = program
        .runs(|pty| {
            enters(pty, 5);
            pty.shows(F8, "<8>");
            program.goes();
            told_a_panic(&program, pty, "");
            pty.write("\r");
            pty.wait_for_box("Asked to decide"); // (which opened under the notice)
            pty.shows("\r", "failure Button(1)");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    run.left();
    assert!(
        run.report
            .as_ref()
            .unwrap()
            .contains("made-up trouble at a drawing")
    );
}

/// E03-REQ-92, 92.1: a panic at each drawing ends it with 1, and says it once out of the screen.
#[test]
fn a_second_panic_ends_it() {
    let program = Program::new("ends-panics").unwrap();
    let run = program
        .runs(|pty| {
            enters(pty, 0);
            pty.write(F9);
        })
        .unwrap();
    at_once(&run, 1);
    let report = program.data.path().join(ERROR_FILE);
    let text = "Something went wrong in this program. The details are in";
    assert_eq!(run.errors, format!("{text} {}.\n", report.display()));
    assert_eq!(mode(&report), Ok(0o600));
    assert!(
        run.report
            .as_ref()
            .unwrap()
            .contains("made-up trouble at a drawing")
    );
    // (it is written once, and nothing more on the screen)
    assert!(!run.text.contains(text));
    assert_eq!(run.after_the_screen(), "\x1b[?25h");
    assert!(run.text.contains(ENTER) && run.text.contains(LEAVE));
}

/// INV-4: a password that is being typed, with a panic while its box is open, and with a slip of the
/// program once it was given, the debug log on.
#[test]
fn a_password_is_nowhere() {
    // (the box, and each letter but the last, are drawn: the panic is at that one)
    let program = Program::new("ends-secret")
        .unwrap()
        .debugging()
        .with(SKIPS, SECRET.len().to_string());
    let run = program
        .runs(|pty| {
            enters(pty, 0);
            pty.write(F1);
            pty.shows(F8, "<8>");
            program.goes();
            pty.wait_for_box("Asked for it");
            told_a_panic(&program, pty, SECRET);
            pty.write("\r"); // (and it is still open)
            pty.wait_until("Unexpected error", false);
            pty.wait_for("••••••");
            pty.shows("\r", "ended Stay");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    let report = run.report.as_ref().unwrap();
    assert!(report.contains("made-up trouble at a drawing"));
    program.hides_it(&run).unwrap();

    let program = Program::new("ends-secret").unwrap().debugging();
    let run = program
        .runs(|pty| {
            enters_password(pty, 2);
            pty.shows(SECRET, "••••••");
            pty.shows("\r", "Unexpected error");
            pty.write(CTRL_C);
        })
        .unwrap();
    at_once(&run, 0);
    assert!(run.report.as_ref().unwrap().contains("KeyError: 'made-up'"));
    program.hides_it(&run).unwrap();
}
