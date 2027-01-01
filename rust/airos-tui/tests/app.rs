//! The interface's loop (E03-REQ-84 to 84.6, 88 to 88.7, 90 to 93.3, 95, 95.1; 49.18 to 49.20, 49.24,
//! 49.25, 53), on a window, keys and a clock of the test. Its commands run on a session's thread, where
//! each one does what the test says: no antenna is asked anything here.

mod screens;
mod stage;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use airos_tui::app::link::Starts;
use airos_tui::app::run::WAIT;
use airos_tui::app::section::Came;
use airos_tui::app::state::Over;
use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{
    Command, Connected, End, Event as Sent, Order, Section, Snapshot, Tool, What,
};
use airos_tui_flows::live::{Data, Failure};
use airos_tui_flows::prompt::{
    Choice, Decided, Decision, Field, Form, Held, Kind, Level, Notice, Problem, Progress, Prompt,
};
use airos_tui_flows::runner::Running;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_io::panic::{self, ERROR_FILE};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use screens::{key, speaking};
use serde_json::json;
use stage::{
    ALIGNMENT, Bench, Flows, GRAPHS, Hours, Loop, PING, QUIET, R, START, STATUS, SURVEY, connect,
    patiently, reading, tower,
};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;

fn typed(c: char) -> KeyCode {
    KeyCode::Char(c)
}

fn ctrl_c() -> Event {
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    Event::Key(ctrl_c)
}

fn going(doing: &str) -> What {
    let progress = Progress {
        doing: doing.to_owned(),
        done: None,
        stoppable: true,
    };
    What::Progress(progress, None)
}

fn snapshot(n: i64) -> Snapshot {
    let status = json!({"made-up": n});
    Snapshot {
        status: Arc::new(status.as_object().cloned().unwrap_or_default()),
        when: 1.0,
        config: Arc::new(Config::new("", Flavor::V8)),
        board: Arc::default(),
        flavor: Flavor::V8,
        full_version: String::new(),
    }
}

fn refused(which: Refusal) -> Error {
    Error::Auth {
        message: "made-up refusal".to_owned(),
        detail: String::new(),
        which,
    }
}

/// A refusal that ends a live section, which a notice tells.
fn denied(message: &str) -> What {
    let error = Error::Auth {
        message: message.to_owned(),
        detail: String::new(),
        which: Refusal::Refused,
    };
    What::Failure(Failure {
        error,
        when: 1.0,
        ends: true,
    })
}

fn no_answer() -> Error {
    Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    }
}

fn bug() -> Error {
    Error::Bug {
        class: "KeyError".to_owned(),
        message: "'made-up'".to_owned(),
    }
}

// -- the questions, one of each kind -------------------------------------------------------------

/// A question: what its flow asks, and what its answer says.
struct Asks {
    name: &'static str,
    /// What is in the window while it is open.
    shows: &'static str,
    asks: fn(&Asking<'_>) -> String,
    /// What the flow gets for Enter, for `x` and Enter, and for Esc.
    enter: &'static str,
    letter: &'static str,
    escape: &'static str,
}

fn form(fields: Vec<Field>) -> Form {
    Form {
        title: "Asked in a form".to_owned(),
        text: "What it asks for.".to_owned(),
        fields,
        accept: "Give".to_owned(),
        back: "Back".to_owned(),
        focus: 0,
        enter_accepts: true,
    }
}

fn word() -> Field {
    Field::new("Word", Kind::Text(String::new()))
}

fn said(values: Option<Vec<Held>>) -> String {
    let text = |held: &Held| match held {
        Held::Text(text) => text.clone(),
        Held::Row(row) => row.to_string(),
        Held::Is(is) => is.to_string(),
    };
    let texts = |values: Vec<Held>| values.iter().map(text).collect::<Vec<_>>().join(",");
    values.map_or("none".to_owned(), |values| format!("({})", texts(values)))
}

const QUESTIONS: [Asks; 5] = [
    Asks {
        name: "choose",
        shows: "Asked in a list",
        asks: |asking| {
            let choice = Choice {
                title: "Asked in a list".to_owned(),
                text: String::new(),
                rows: ["one", "two", "three"].map(str::to_owned).to_vec(),
                focus: 1,
                filtered: false,
            };
            format!("{:?}", asking.choose(choice))
        },
        enter: "Some(1)",
        letter: "Some(1)",
        escape: "None",
    },
    Asks {
        name: "fill, in a box",
        shows: "Asked in a form",
        asks: |asking| said(asking.fill(form(vec![word()]), &mut |_| Vec::new())),
        enter: "()",
        letter: "(x)",
        escape: "none",
    },
    Asks {
        name: "fill",
        shows: "Asked in a form",
        asks: |asking| {
            let mut fields = vec![Field::new("Row", Kind::YesNo(true)), word()];
            fields.reverse();
            fields[1] = fields[1].clone().only_if(|_| false);
            said(asking.fill(form(fields), &mut |_| Vec::new()))
        },
        enter: "(,true)",
        letter: "(x,true)",
        escape: "none",
    },
    Asks {
        name: "decide",
        shows: "Asked to decide",
        asks: |asking| format!("{:?}", asking.decide(decision(None), None)),
        enter: "Button(1)",
        letter: "Button(1)",
        escape: "Cancelled",
    },
    Asks {
        name: "tell",
        shows: "Told in a box",
        asks: |asking| {
            asking.tell(Notice {
                title: "Told in a box".to_owned(),
                text: "It was so.".to_owned(),
            });
            "seen".to_owned()
        },
        enter: "seen",
        letter: "seen",
        escape: "seen",
    },
];

fn decision(limit: Option<f64>) -> Decision {
    Decision {
        title: "Asked to decide".to_owned(),
        text: "This or that?".to_owned(),
        warns: false,
        warnings: Vec::new(),
        buttons: vec!["This".to_owned(), "That".to_owned()],
        focus: 1,
        limit,
    }
}

// -- the loop ------------------------------------------------------------------------------------

/// E03-REQ-84, 84.2: 2 s with nothing, and then one drawing for each change, and none without.
#[test]
fn it_draws_what_changes_and_waits_50_ms() {
    let _turn = speaking("en");
    let mut on = Loop::new("app-idle").unwrap();
    for _ in 0..40 {
        assert_eq!(on.bench.turn().unwrap(), None);
    }
    assert_eq!(on.bench.drawn(), 1); // (the first one)
    assert_eq!(WAIT, Duration::from_millis(50));
    assert!(on.bench.window.waits.iter().all(|wait| *wait == WAIT));

    // Keys: one that does nothing, a release, and one that does something.
    on.bench.press(KeyCode::F(12)).unwrap();
    let release = KeyEvent {
        kind: KeyEventKind::Release,
        ..key(typed('x'))
    };
    on.bench.hears(Event::Key(release)).unwrap();
    assert_eq!(on.bench.drawn(), 0);
    on.bench.press(typed('x')).unwrap();
    assert_eq!(on.bench.drawn(), 1);
    assert!(on.has("<x>"));
    // Another size.
    on.bench.hears(Event::Resize(80, 22)).unwrap();
    assert_eq!(on.bench.drawn(), 1);
    assert_eq!(on.bench.shown().buffer.area.width, 80);

    // An event.
    on.bench.connects(&on.flows).unwrap();
    on.enters(STATUS).unwrap();
    on.flows.reads(7.5).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(on.bench.drawn(), 1);
    assert!(on.has("reading 7.5"));
    on.bench.turn().unwrap();
    assert_eq!(on.bench.drawn(), 0);

    // The seconds of a section, and those of a progress.
    on.bench.seen.borrow_mut().counts = true;
    on.bench.turn().unwrap();
    for progress in [false, true] {
        if progress {
            on.bench.seen.borrow_mut().counts = false;
            on.flows.sends(going("Counting…")).unwrap();
            on.bench.turn().unwrap();
        }
        on.bench.drawn();
        for second in 1..=3 {
            for quarter in 0..4 {
                assert_eq!(on.bench.drawn(), 0, "{second} {quarter}");
                on.clock.pass(0.25);
                on.bench.turn().unwrap();
            }
            assert_eq!(on.bench.drawn(), 1, "{second}");
            let seconds = if progress {
                format!("{second} s")
            } else {
                format!("t={second}")
            };
            assert!(on.has(&seconds));
        }
    }
    let waits = &on.bench.window.waits;
    assert!(waits.iter().all(|wait| *wait <= WAIT));
}

/// E03-REQ-84.1.
#[test]
fn every_event_is_taken_before_it_draws() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-events", STATUS).unwrap();
    let sends = |asking: &Asking<'_>| {
        for n in 0..200 {
            asking.send(What::Reading(reading(f64::from(n))));
        }
    };
    on.flows.does(sends).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(on.bench.drawn(), 1);
    assert_eq!(on.bench.got().len(), 200);
    assert!(on.has("reading 199"));
}

/// E03-REQ-84.4: a box that came and went between two drawings drops no key, as it was never in sight.
#[test]
fn a_box_that_was_never_in_sight() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-unseen", SURVEY).unwrap();
    on.flows.sends(going("Searching…")).unwrap();
    on.flows.reads(1.0).unwrap();
    let keys = ['x', 'y'].map(|c| Event::Key(key(typed(c))));
    on.bench.window.keys.extend(keys);
    on.bench.turn().unwrap();
    assert!(on.has("<x>") && !on.has("Searching…"));
    on.bench.turn().unwrap();
    assert!(on.has("<xy>"));
}

/// E03-REQ-84.4, 84.6: keys pressed before a question was in sight answer nothing, and later ones do.
#[test]
fn keys_typed_before_a_box() {
    let _turn = speaking("en");
    for asks in &QUESTIONS {
        let mut on = Loop::within("app-typed", STATUS).unwrap();
        // (the first one goes to what was in sight)
        for keys in [[ENTER, typed('x'), ESC], [typed('x'), ESC, ENTER]] {
            for (then, expected) in [
                (vec![ENTER], asks.enter),
                (vec![typed('x'), ENTER], asks.letter),
                (vec![ESC], asks.escape),
            ] {
                let answer = on.flows.asks(asks.asks).unwrap();
                let keys = keys.iter().map(|code| Event::Key(key(*code)));
                on.bench.window.keys.extend(keys);
                on.bench.turn().unwrap();
                assert!(on.bench.window.keys.is_empty());
                assert!(on.has(asks.shows), "{}", asks.name);
                on.bench.turn().unwrap();
                assert!(answer.try_recv().is_err(), "{}", asks.name);
                for code in then {
                    on.bench.press(code).unwrap();
                }
                let answer = answer.recv_timeout(stage::PATIENT).unwrap();
                assert_eq!(answer, expected, "{}", asks.name);
                on.bench.until_shown(asks.shows, false).unwrap();
            }
        }
        // Another size among them is taken.
        let _answer = on.flows.asks(asks.asks).unwrap();
        let resize = Event::Resize(60, 18);
        let keys = [Event::Key(key(typed('x'))), resize, Event::Key(key(ENTER))];
        on.bench.window.keys.extend(keys);
        on.bench.turn().unwrap();
        assert!(on.has(asks.shows), "{}", asks.name);
        assert_eq!(on.bench.shown().buffer.area.height, 18);
        // And so is Ctrl+C.
        let mut on = Loop::within("app-typed", STATUS).unwrap();
        let answer = on.flows.asks(asks.asks).unwrap();
        on.bench
            .window
            .keys
            .extend([Event::Key(key(typed('x'))), ctrl_c()]);
        on.bench.turn().unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("Disconnecting…"), "{}", asks.name);
        let answer = answer.recv_timeout(stage::PATIENT).unwrap();
        assert_eq!(answer, asks.escape, "{}", asks.name);
        on.flows.ends(End::Stay).unwrap();
        on.flows.ends(End::NotConnected).unwrap();
        assert_eq!(on.bench.until_over().unwrap(), Over::Left);
    }

    // A progress and a notice open by themselves too.
    let mut on = Loop::within("app-typed", SURVEY).unwrap();
    let keys = [typed('x'), ESC].map(|code| Event::Key(key(code)));
    on.flows.sends(going("Searching…")).unwrap();
    on.bench.window.keys.extend(keys.clone());
    on.bench.turn().unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Searching…") && !on.has("Stopping…"));
    on.flows.ends(End::Failed(no_answer())).unwrap();
    on.bench.until_shown("made-up silence", true).unwrap();
    let mut on = Loop::within("app-typed", SURVEY).unwrap();
    on.flows
        .does(|asking| {
            let failure = Failure {
                error: refused(Refusal::Refused),
                when: 1.0,
                ends: true,
            };
            asking.send(What::Failure(failure));
        })
        .unwrap();
    on.bench.window.keys.extend(keys);
    on.bench.turn().unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("made-up refusal") && on.has("Access denied"));
}

/// E03-REQ-103.3: what comes to a section by itself, as the end of a search, with something to say and with
/// nothing: the keys pressed before it was in sight go, but Ctrl+C, and later ones do not.
#[test]
fn keys_typed_before_what_came_by_itself() {
    let _turn = speaking("en");
    let notice = |text: &str| Notice {
        title: "Told".to_owned(),
        text: text.to_owned(),
    };
    for told in [&[][..], &["first"], &["first", "second"]] {
        let mut on = Loop::new("app-came").unwrap();
        on.bench.turn().unwrap();
        on.bench.drawn();
        let came = told.iter().map(|text| notice(text)).collect();
        on.bench.seen.borrow_mut().came = Some(Came(came));
        // (the first one goes to what was in sight)
        let keys = [typed('a'), typed('x'), ENTER, ESC, typed('y')];
        let keys = keys.map(|code| Event::Key(key(code)));
        on.bench.window.keys.extend(keys);
        assert_eq!(on.bench.turn().unwrap(), None);
        assert_eq!(on.bench.drawn(), 1, "{told:?}");
        assert!(on.bench.window.keys.is_empty(), "{told:?}");
        assert!(on.has("<a>"), "{told:?}");
        for text in told {
            assert!(on.has(&format!("│ {text}")), "{text} of {told:?}");
            on.bench.press(ENTER).unwrap();
        }
        assert!(!on.has("Got it"), "{told:?}");
        on.bench.press(typed('z')).unwrap();
        assert!(on.has("<az>"), "{told:?}");
        assert_eq!(on.bench.told(), ["No session: entered"]);

        on.bench.seen.borrow_mut().came = Some(Came::default());
        let keys = [Event::Key(key(typed('b'))), ctrl_c()];
        on.bench.window.keys.extend(keys);
        assert_eq!(on.bench.until_over().unwrap(), Over::Left, "{told:?}");
    }
}

/// E03-REQ-84.4: what opens under a notice is in sight only as that one closes, whose keys it leaves.
#[test]
fn keys_typed_before_what_is_under_a_notice() {
    // (in its box: the section says it too)
    const NOTICE: &str = "│ made-up refusal";
    let _turn = speaking("en");
    for under in ["question", "progress", "notice"] {
        let mut on = Loop::within("app-under", SURVEY).unwrap();
        on.flows.sends(denied("made-up refusal")).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has(NOTICE));
        let mut answer = None;
        let shows = match under {
            "question" => {
                answer = Some(on.flows.asks(QUESTIONS[3].asks).unwrap());
                QUESTIONS[3].shows
            }
            "progress" => {
                on.flows.sends(going("Searching…")).unwrap();
                "Searching…"
            }
            _ => {
                on.flows.sends(denied("another one")).unwrap();
                "│ another one"
            }
        };
        // (it comes with the first key; the second one is the notice's)
        let keys = [KeyCode::F(12), ENTER, ESC, ENTER].map(|code| Event::Key(key(code)));
        on.bench.window.keys.extend(keys);
        on.bench.turn().unwrap();
        assert!(on.has(NOTICE), "{under}");
        assert_eq!(on.bench.window.keys.len(), 3, "{under}");
        on.bench.turn().unwrap();
        assert!(!on.has(NOTICE) && on.has(shows), "{under}");
        assert!(on.bench.window.keys.is_empty(), "{under}");
        on.bench.turn().unwrap();
        assert!(on.has(shows) && !on.has("Stopping…"), "{under}");
        if let Some(answer) = answer {
            assert!(answer.try_recv().is_err());
            // One that was in sight before the notice takes the keys that come after the notice's.
            on.bench.seen.borrow_mut().panics.push_back("tick");
            on.bench.turn().unwrap();
            assert!(on.has("Unexpected error") && !on.has(shows));
            let keys = [ENTER, ENTER].map(|code| Event::Key(key(code)));
            on.bench.window.keys.extend(keys);
            on.bench.turn().unwrap();
            on.bench.turn().unwrap();
            let answer = answer.recv_timeout(stage::PATIENT).unwrap();
            assert_eq!(answer, QUESTIONS[3].enter);
        }
    }
}

// -- what each command gives ---------------------------------------------------------------------

/// How a command ends.
type Ends = fn(&Flows) -> R<()>;

/// What a command that was left says before its end, a `Snapshot` last.
fn late(asking: &Asking<'_>) {
    asking.send(What::Reading(reading(2.0)));
    asking.send(What::Failure(Failure {
        error: refused(Refusal::Refused),
        when: 2.0,
        ends: true,
    }));
    asking.send(What::Over);
    asking.send(What::Data(Data::Devices(Vec::new())));
    asking.send(going("Late…"));
    asking.send(What::Connected(Connected {
        name: "late".to_owned(),
        model: String::new(),
        firmware: String::new(),
        address: String::new(),
        user: String::new(),
        flavor: Flavor::V6,
        is_ap: false,
        airview: None,
    }));
    asking.send(What::Snapshot(snapshot(7)));
}

impl Loop {
    /// What it says is not drawn, nor given to a section; but what it holds of the session is the last.
    fn draws_nothing_late(&mut self) -> R<()> {
        let got = self.bench.got();
        self.bench.drawn();
        self.flows.does(late)?;
        self.bench.turn()?;
        assert_eq!(self.bench.drawn(), 0);
        assert_eq!(self.bench.got(), got);
        let held = self.bench.app.snapshot().map(|snapshot| &snapshot.status);
        assert_eq!(held, Some(&snapshot(7).status));
        Ok(())
    }
}

/// E03-REQ-88, 88.1, 88.3, 88.7: left with a form open, or between two readings; and each end.
#[test]
fn a_command_that_was_left_says_nothing() {
    let _turn = speaking("en");
    let ends: [(Ends, bool); 6] = [
        (|flows| flows.ends(End::Stay), false),
        (|flows| flows.ends(End::Failed(no_answer())), false),
        (
            |flows| flows.ends(End::Failed(refused(Refusal::Refused))),
            false,
        ),
        (|flows| flows.ends(End::Switch("192.0.2.9".into())), false),
        (|flows| flows.ends(End::Failed(bug())), true),
        (Flows::panics, true),
    ];
    for (end, told) in ends {
        for asked in [false, true] {
            let mut on = Loop::within("app-left", STATUS).unwrap();
            on.flows.reads(1.0).unwrap();
            on.bench.turn().unwrap();
            if asked {
                // (in a small window, Tab goes from the form to the panel, and there to another section)
                let _answer = on.flows.asks(QUESTIONS[2].asks).unwrap();
                on.bench.hears(Event::Resize(60, 18)).unwrap();
                assert!(on.has(QUESTIONS[2].shows));
                on.bench.press(KeyCode::Tab).unwrap();
                on.bench.press(KeyCode::Down).unwrap();
                on.bench.press(KeyCode::Tab).unwrap();
                assert!(on.has("[Graphs]") && !on.has(QUESTIONS[2].shows));
                on.bench.press(KeyCode::Tab).unwrap();
            } else {
                on.bench.press(ESC).unwrap();
            }
            on.draws_nothing_late().unwrap();

            // Its end lets the next one go on.
            let ran = on.flows.ran().len();
            on.bench.enters(GRAPHS).unwrap();
            assert_eq!(on.flows.ran().len(), ran);
            end(&on.flows).unwrap();
            patiently("the next one", || on.flows.ran().len() > ran).unwrap();
            on.flows.reads(3.0).unwrap();
            on.bench
                .until("the next one", |bench| bench.got().len() == 2)
                .unwrap();
            assert_eq!(on.has("Unexpected error"), told);
            if told {
                assert!(on.bench.keys().contains("Enter close"));
                on.bench.press(ENTER).unwrap();
            }
            assert_eq!(on.bench.got(), ["reading 1", "reading 3"]);
            for text in [
                "made-up",
                "Error",
                "error",
                "Access denied",
                "Late…",
                "late",
            ] {
                assert!(!on.has(text), "{text}");
            }
            assert_eq!(on.flows.started(), 1);
        }
    }

    // With a box open, which only leaving the antenna leaves.
    for progress in [false, true] {
        let mut on = Loop::within("app-left", STATUS).unwrap();
        if progress {
            on.flows.sends(going("Working…")).unwrap();
        } else {
            let _answer = on.flows.asks(QUESTIONS[0].asks).unwrap();
        }
        let shows = if progress {
            "Working…"
        } else {
            QUESTIONS[0].shows
        };
        on.bench.turn().unwrap();
        assert!(on.has(shows));
        on.bench.hears(ctrl_c()).unwrap();
        assert!(!on.has(shows) && on.has("Disconnecting…"));
        on.draws_nothing_late().unwrap();
    }
}

/// E03-REQ-88.2: a question that was on its way as its section was left.
#[test]
fn a_question_that_comes_late_is_cancelled() {
    let _turn = speaking("en");
    for asks in &QUESTIONS {
        let mut on = Loop::within("app-late", STATUS).unwrap();
        let answer = on.flows.asks(asks.asks).unwrap();
        on.bench.press(ESC).unwrap(); // (before it was in sight: it leaves the section)
        let answer = answer.recv_timeout(stage::PATIENT).unwrap();
        assert_eq!(answer, asks.escape, "{}", asks.name);
        on.bench.turn().unwrap();
        assert!(!on.has(asks.shows), "{}", asks.name);
        assert!(on.bench.keys().contains("section"));
    }
    // One of a command that was stopped is not seen either.
    for asks in &QUESTIONS {
        let mut on = Loop::within("app-late", PING).unwrap();
        on.flows.sends(going("Waiting…")).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("Waiting…"), "{}", asks.name);
        let answer = on.flows.asks(asks.asks).unwrap();
        on.bench.press(ESC).unwrap();
        assert!(on.has("Stopping…"), "{}", asks.name);
        assert!(!on.has(asks.shows), "{}", asks.name);
        let answer = answer.recv_timeout(stage::PATIENT).unwrap();
        assert_eq!(answer, asks.escape, "{}", asks.name);
        on.flows.ends(End::Stay).unwrap();
        on.bench.until_shown("Stopping…", false).unwrap();
        assert!(!on.has(asks.shows) && on.has("[Ping]"), "{}", asks.name);
        assert!(on.bench.keys().contains("F6 keys of Ping"), "{}", asks.name);
    }
}

/// E03-REQ-88.4 to 88.6, 49.19: a progress that Esc stops, a tool that its section stops, and a
/// `Connect`.
#[test]
fn a_command_that_was_stopped_ends_first() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-stopped", SURVEY).unwrap();
    on.flows.sends(going("Searching…")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.bench.keys().contains("Esc stop"));
    on.bench.press(ESC).unwrap();
    assert!(on.has("Stopping…") && !on.has("Searching…"));
    assert!(!on.bench.keys().contains("Esc"));
    on.bench.press(ESC).unwrap();
    on.bench.press(typed('x')).unwrap();
    assert!(on.has("Stopping…") && !on.has("<x>"));
    on.flows
        .sends(What::Data(Data::AccessPoints(vec![serde_json::Map::new()])))
        .unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    assert!(on.has("access points 1") && !on.has("Searching…"));
    assert_eq!(on.bench.got(), ["access points 1", "ended Stay"]);

    // One that ends by itself: its list takes the progress' place at once.
    on.bench.press(ESC).unwrap();
    on.enters(SURVEY).unwrap();
    on.flows.sends(going("Searching…")).unwrap();
    on.bench.turn().unwrap();
    on.flows
        .sends(What::Data(Data::AccessPoints(Vec::new())))
        .unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("access points 0") && !on.has("Searching…"));
    on.flows.ends(End::Stay).unwrap();

    // A ping, which had no progress.
    on.bench.press(ESC).unwrap();
    on.enters(PING).unwrap();
    on.flows.reads(5.0).unwrap();
    on.bench.press(KeyCode::F(2)).unwrap();
    assert!(on.has("Stopping…"));
    on.flows.reads(6.0).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    let got = on.bench.got();
    assert_eq!(got[got.len() - 2..], ["reading 6", "ended Stay"]);

    // `Connect`, with no session at its end.
    let mut on = Loop::new("app-stopped").unwrap();
    let to = connect("192.0.2.1", &on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    on.flows.sends(going("Connecting…")).unwrap();
    on.bench.turn().unwrap();
    on.bench.press(ESC).unwrap();
    assert!(on.has("Stopping…"));
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    assert!(on.has(START) && !on.bench.app.is_connected());
    patiently("its end", || on.flows.alive() == 0).unwrap();
}

/// E03-REQ-49.18, 84.2: a question closes with no key once its flow does not wait.
#[test]
fn a_question_that_its_flow_closes() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-closed", STATUS).unwrap();
    let decides = |asking: &Asking<'_>| asking.decide(decision(Some(10.0)), None);
    let answer = on.flows.asks(decides).unwrap();
    on.bench.turn().unwrap();
    on.clock.pass(9.9);
    on.bench.turn().unwrap();
    assert!(on.has("Asked to decide"));
    on.bench.drawn();
    on.clock.pass(0.2);
    let answer = answer.recv_timeout(stage::PATIENT).unwrap();
    assert_eq!(answer, Decided::TimedOut);
    on.bench.turn().unwrap();
    assert!(!on.has("Asked to decide"));
    assert_eq!(on.bench.drawn(), 1);
    // (its flow says nothing for a while, and then goes on)
    on.clock.pass(2.0);
    on.bench.turn().unwrap();
    on.flows.reads(12.0).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("reading 12"));

    // One that panics while its decision reads.
    let panics = |asking: &Asking<'_>| {
        let mut reads = || -> Result<Data, Error> {
            std::panic::resume_unwind(Box::new("made-up trouble as it reads"))
        };
        asking.decide(decision(None), Some(&mut reads));
    };
    on.flows.asks(panics).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Asked to decide"));
    on.clock.pass(1.0);
    on.bench.until_shown("Asked to decide", false).unwrap();
    on.bench.until_shown("Unexpected error", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert!(on.has("[Status]"));
}

/// E03-REQ-49.19, 49.20, 49.25.
#[test]
fn a_progress_comes_back_with_its_seconds() {
    let _turn = speaking("en");
    let mut on = Loop::new("app-progress").unwrap();
    let to = connect("192.0.2.1", &on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    on.clock.pass(5.0);
    on.flows.sends(going("Connecting…")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Connecting…") && on.has("0 s"));
    on.clock.pass(2.0);
    let decides = |asking: &Asking<'_>| asking.decide(decision(None), None);
    let answer = on.flows.asks(decides).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Asked to decide") && !on.has("Connecting…"));
    on.bench.press(ENTER).unwrap();
    assert!(on.has("Connecting…") && on.has("2 s"));
    let answer = answer.recv_timeout(stage::PATIENT).unwrap();
    assert_eq!(answer, Decided::Button(1));
    on.clock.pass(3.0);
    on.bench.turn().unwrap();
    assert!(on.has("5 s"));
    on.flows.sends(going("Logging in…")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Logging in…") && on.has("0 s") && !on.has("Connecting…"));
    // (again with the same text, as one that says how much is done: it goes on counting)
    on.clock.pass(4.0);
    on.flows.sends(going("Logging in…")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("4 s"));
    on.flows.ends(End::Stay).unwrap();
    on.bench.arrives().unwrap();
    assert!(!on.has("Logging in…"));

    // One in sight has the keys pressed while it says more: each time is not another box.
    on.enters(SURVEY).unwrap();
    on.flows.sends(going("Searching…")).unwrap();
    on.bench.turn().unwrap();
    on.flows.sends(going("Searching more…")).unwrap();
    let keys = [typed('x'), ESC].map(|code| Event::Key(key(code)));
    on.bench.window.keys.extend(keys);
    on.bench.turn().unwrap();
    assert!(on.has("Searching more…"));
    on.bench.turn().unwrap();
    assert!(on.has("Stopping…"));
    on.flows.ends(End::Stay).unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    on.bench.press(ESC).unwrap();

    on.enters(STATUS).unwrap();
    on.flows.sends(going("Reading…")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Reading…"));
    on.flows.reads(14.0).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("reading 14") && !on.has("Reading…"));
    // (a failure takes its place too)
    on.flows.sends(going("Reading…")).unwrap();
    let error = no_answer();
    let failure = move |ends| Failure {
        error: error.clone(),
        when: 1.0,
        ends,
    };
    on.flows.sends(What::Failure(failure(false))).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("failure made-up silence") && !on.has("Reading…"));
}

/// E03-REQ-49.24: a question has the focus, in a small window too, and the help goes away.
#[test]
fn a_question_takes_the_focus() {
    let _turn = speaking("en");
    for (i, asks) in QUESTIONS.iter().enumerate() {
        let mut on = Loop::within("app-focus", STATUS).unwrap();
        if i % 2 == 0 {
            on.bench.hears(Event::Resize(60, 18)).unwrap();
        }
        on.bench.press(typed('?')).unwrap();
        assert!(on.has("The help of Status."));
        let answer = on.flows.asks(asks.asks).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has(asks.shows), "{}", asks.name);
        on.bench.press(typed('x')).unwrap();
        on.bench.press(ENTER).unwrap();
        let answer = answer.recv_timeout(stage::PATIENT).unwrap();
        assert_eq!(answer, asks.letter, "{}", asks.name);
        on.bench.turn().unwrap();
        assert!(on.has("[Status]"), "{}", asks.name);
    }
}

/// E03-REQ-49.13, 49.16: another round of a form has what was typed, passwords included, and a
/// question between both does not lose it.
#[test]
fn a_form_comes_back_as_it_was_typed() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-rounds", STATUS).unwrap();
    let asks = |asking: &Asking<'_>| {
        let password = Field::new("Password", Kind::Password(String::new()));
        let mut rounds = 0;
        let mut checks = |_: &[Held]| {
            rounds += 1;
            if rounds == 1 {
                asking.tell(Notice {
                    title: "Meanwhile".to_owned(),
                    text: "It takes a while.".to_owned(),
                });
            }
            let problem = |level, text: &str| Problem {
                level,
                text: text.to_owned(),
                fields: vec![0],
            };
            match rounds {
                1 => vec![problem(Level::Error, "not that one")],
                2 => vec![problem(Level::Warning, "a weak one")],
                _ => Vec::new(),
            }
        };
        said(asking.fill(form(vec![password, word()]), &mut checks))
    };
    let answer = on.flows.asks(asks).unwrap();
    on.bench.turn().unwrap();
    for code in [
        typed('p'),
        typed('q'),
        KeyCode::Down,
        typed('w'),
        ENTER, // (the last field's accepts)
    ] {
        on.bench.press(code).unwrap();
    }
    on.bench.until_shown("Meanwhile", true).unwrap();
    on.bench.press(ENTER).unwrap();
    on.bench.until_shown("not that one", true).unwrap();
    // (the focus is on the field of the error)
    for code in [typed('r'), KeyCode::Down, ENTER] {
        on.bench.press(code).unwrap();
    }
    on.bench.until_shown("a weak one", true).unwrap();
    assert!(on.has("Use this value anyway?"));
    on.bench.press(KeyCode::Left).unwrap();
    on.bench.press(ENTER).unwrap();
    let answer = answer.recv_timeout(stage::PATIENT).unwrap();
    assert_eq!(answer, "(pqr,w)");
}

/// E03-REQ-49.13: a round that comes in the turn of the key that answered the last one.
#[test]
fn a_form_comes_back_in_the_turn_of_its_answer() {
    let _turn = speaking("en");
    let clock = Arc::<Hours>::default();
    let flows = Flows::new(&clock);
    // (the interface gets each event of the thread as the test passes it)
    let relay = Rc::new(RefCell::new(None::<(Receiver<Sent>, Sender<Sent>)>));
    let (mut starts, held) = (flows.starts(), Rc::clone(&relay));
    let relayed = move || {
        let Running { orders, events } = starts()?;
        let (sends, events_passed) = channel();
        *held.borrow_mut() = Some((events, sends));
        Ok(Running {
            orders,
            events: events_passed,
        })
    };
    let its = Rc::clone(&relay);
    let passes = move || {
        let relay = its.borrow();
        let (events, sends) = relay.as_ref().unwrap();
        let event = events.recv_timeout(stage::PATIENT).unwrap();
        let command = event.command;
        sends.send(event).unwrap();
        command
    };
    let mut bench = Bench::new("app-relay", |_| Box::new(relayed), clock).unwrap();
    let to = connect("192.0.2.1", &bench.data);
    bench.runs(Command::Connect(to)).unwrap();
    flows.ends(End::Stay).unwrap();
    passes();
    bench.arrives().unwrap();
    bench.enters(STATUS).unwrap();
    let asks = |asking: &Asking<'_>| {
        let password = Field::new("Password", Kind::Password(String::new()));
        let mut rounds = 0;
        let mut checks = |_: &[Held]| {
            rounds += 1;
            let wrong = Problem {
                level: Level::Error,
                text: "not that one".to_owned(),
                fields: vec![0],
            };
            if rounds == 1 { vec![wrong] } else { Vec::new() }
        };
        said(asking.fill(form(vec![password, word()]), &mut checks))
    };
    let answer = flows.asks(asks).unwrap();
    let command = passes();
    bench.turn().unwrap();
    for code in [typed('p'), typed('q'), KeyCode::Down, typed('w')] {
        bench.press(code).unwrap();
    }

    // A reading is there before the key, and the next round comes while the section takes it.
    let sends = relay.borrow().as_ref().unwrap().1.clone();
    let what = What::Reading(reading(1.0));
    sends.send(Sent { command, what }).unwrap();
    bench.seen.borrow_mut().meanwhile = Some(Box::new(move || {
        passes();
    }));
    bench.press(ENTER).unwrap();
    assert_eq!(bench.got(), ["reading 1"]);
    assert!(bench.shown().has("not that one") && bench.shown().has(" •• "));
    for code in [typed('r'), KeyCode::Down, ENTER] {
        bench.press(code).unwrap();
    }
    let answer = answer.recv_timeout(stage::PATIENT).unwrap();
    assert_eq!(answer, "(pqr,w)");
}

/// E03-REQ-78.22, 78.29: in a small window, with a form open and the focus in the panel, the keys row and
/// the letters are the panel's.
#[test]
fn the_panel_over_a_form_has_its_keys() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-panel-keys", STATUS).unwrap();
    let _answer = on.flows.asks(QUESTIONS[2].asks).unwrap();
    on.bench.hears(Event::Resize(60, 18)).unwrap();
    assert!(on.bench.keys().contains("type to change it") && !on.bench.keys().contains("help"));
    on.bench.press(KeyCode::Tab).unwrap();
    let keys = on.bench.keys();
    assert!(!keys.contains("type to change it"), "{keys}");
    assert!(
        keys.contains("section") && keys.contains("? help"),
        "{keys}"
    );
    let settings = on.bench.data.path().join("settings.json");
    on.bench.press(typed('c')).unwrap();
    assert!(settings.exists());
    on.bench.press(typed('?')).unwrap();
    assert!(on.has("The help of Status."));
    on.bench.press(ESC).unwrap();
    // (and back in the form, they are its own)
    on.bench.press(KeyCode::Tab).unwrap();
    on.bench.press(typed('?')).unwrap();
    assert!(on.has(QUESTIONS[2].shows) && on.has(" ? "));
}

/// E03-REQ-78.30: with no session there is no panel for Tab, also with the login's form open.
#[test]
fn tab_with_no_session_does_nothing() {
    let _turn = speaking("en");
    for (width, height) in [(98, 30), (60, 18)] {
        let mut on = Loop::new("app-tab").unwrap();
        on.bench.hears(Event::Resize(width, height)).unwrap();
        assert!(!on.bench.keys().contains("Tab"), "{}", on.bench.keys());
        on.bench.drawn();
        on.bench.press(KeyCode::Tab).unwrap();
        assert_eq!(on.bench.drawn(), 0);
        assert!(on.has(START));
        let to = connect("192.0.2.1", &on.bench.data);
        on.bench.runs(Command::Connect(to)).unwrap();
        let _answer = on.flows.asks(QUESTIONS[2].asks).unwrap();
        on.bench.turn().unwrap();
        assert!(!on.bench.keys().contains("Tab"), "{}", on.bench.keys());
        on.bench.press(KeyCode::Tab).unwrap();
        assert!(on.has(QUESTIONS[2].shows));
    }
}

/// E03-REQ-84: ↑ in the first section and ↓ in the last one change nothing.
#[test]
fn an_end_of_the_panel_draws_nothing() {
    let _turn = speaking("en");
    let mut on = Loop::connected("app-panel-ends").unwrap();
    on.bench.drawn();
    on.bench.press(KeyCode::Up).unwrap();
    assert_eq!(on.bench.drawn(), 0);
    for _ in 0..PING {
        on.bench.press(KeyCode::Down).unwrap();
    }
    assert_eq!(on.bench.drawn(), PING);
    assert!(on.has("[Ping]"));
    on.bench.press(KeyCode::Down).unwrap();
    assert_eq!(on.bench.drawn(), 0);
}

/// What opens by itself with the help open is in sight, and the help is not.
#[test]
fn what_opens_closes_the_help() {
    let _turn = speaking("en");
    for (what, shows) in [
        (denied("made-up refusal"), "Access denied"),
        (going("Reading…"), "Reading…"),
    ] {
        let mut on = Loop::within("app-help", STATUS).unwrap();
        on.bench.press(typed('?')).unwrap();
        assert!(on.has("The help of Status."));
        on.flows.sends(what).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has(shows) && !on.has("The help of Status."), "{shows}");
    }
    // So is what it waits for: another antenna; and leaving, with the help opened over it.
    let mut on = Loop::within("app-help", STATUS).unwrap();
    on.bench.press(typed('?')).unwrap();
    assert!(on.has("The help of Status."));
    on.flows.ends(End::Switch("192.0.2.7".into())).unwrap();
    on.bench.until_shown("Disconnecting…", true).unwrap();
    assert!(!on.has("The help of Status."));
    on.bench.press(typed('?')).unwrap();
    assert!(on.has("The help of Status."));
    assert_eq!(on.bench.hears(ctrl_c()).unwrap(), None);
    assert!(on.has("Disconnecting…") && !on.has("The help of Status."));
}

/// E03-REQ-53, 53.2: the interface gone with a question of each kind open: its command is stopped.
#[test]
fn with_the_interface_gone_every_question_is_cancelled() {
    let _turn = speaking("en");
    for asks in &QUESTIONS {
        let mut on = Loop::within("app-gone", STATUS).unwrap();
        let (says, stopped) = channel();
        let answer = on.flows.asks(asks.asks).unwrap();
        on.flows
            .ends_with(move |asking| {
                let _ = says.send(asking.stopped() && !asking.progress(stoppable()));
                End::Stay
            })
            .unwrap();
        on.bench.turn().unwrap();
        assert!(on.has(asks.shows), "{}", asks.name);
        let Loop { bench, flows, .. } = on;
        drop(bench);
        let answer = answer.recv_timeout(stage::PATIENT).unwrap();
        assert_eq!(answer, asks.escape, "{}", asks.name);
        assert!(stopped.recv_timeout(stage::PATIENT).unwrap());
        patiently("its end", || flows.alive() == 0).unwrap();
    }
}

fn stoppable() -> Progress {
    Progress {
        doing: "Nobody sees it".to_owned(),
        done: None,
        stoppable: true,
    }
}

// -- disconnecting and leaving -------------------------------------------------------------------

/// E03-REQ-89.1, 90: what waits for the last session's end, each while a read is under way.
#[test]
fn what_waits_for_the_last_session() {
    let _turn = speaking("en");
    for next in ["connect", "search", "leave", "disconnect"] {
        let mut on = Loop::within("app-waits", STATUS).unwrap();
        on.flows.reads(1.0).unwrap();
        on.bench.turn().unwrap();
        let to = connect("192.0.2.2", &on.bench.data);
        match next {
            "connect" => on.bench.runs(Command::Connect(to)).unwrap(),
            "search" => on.bench.press(KeyCode::F(3)).unwrap(),
            "leave" => on.bench.press(KeyCode::F(4)).unwrap(),
            _ => on.bench.runs(Command::Disconnect).unwrap(),
        };
        // (at once, and with no key but Ctrl+C)
        assert!(on.has("Disconnecting…"), "{next}");
        assert!(!on.bench.keys().contains("Esc"), "{next}");
        on.clock.pass(2.0);
        for code in [ESC, ENTER, typed('x'), KeyCode::F(3)] {
            assert_eq!(on.bench.press(code).unwrap(), None);
        }
        assert!(on.has("Disconnecting…") && on.has("2 s"), "{next}");
        assert_eq!(on.flows.ran(), ["connect 192.0.2.1", "enter Status"]);
        on.flows.ends(End::Stay).unwrap(); // (its read)
        patiently("it", || on.flows.ran().len() == 3).unwrap();
        assert_eq!(on.flows.ran()[2], "disconnect");
        assert_eq!(on.bench.turn().unwrap(), None);
        assert!(on.has("Disconnecting…"), "{next}");
        assert_eq!((on.flows.started(), on.flows.alive()), (1, 1), "{next}");
        assert_eq!(on.bench.seen.borrow().searches, 0, "{next}");

        on.flows.ends(End::NotConnected).unwrap();
        if next == "leave" {
            assert_eq!(on.bench.until_over().unwrap(), Over::Left);
        } else {
            on.bench.until_shown("Disconnecting…", false).unwrap();
            assert!(on.has(START), "{next}");
            assert!(!on.bench.app.is_connected() && on.bench.app.snapshot().is_none());
        }
        if next == "connect" {
            patiently("it", || on.flows.ran().len() == 4).unwrap();
            assert_eq!(on.flows.ran()[3], "connect 192.0.2.2");
            assert_eq!((on.flows.started(), on.flows.alive()), (2, 1));
        } else {
            patiently("its end", || on.flows.alive() == 0).unwrap();
            assert_eq!(on.flows.started(), 1, "{next}");
        }
        let searches = on.bench.seen.borrow().searches;
        assert_eq!(searches, usize::from(next == "search"), "{next}");
    }
    // Two things: what waits for the session is the last one, and leaving does not go away.
    for again in [false, true] {
        let mut on = Loop::within("app-waits", STATUS).unwrap();
        let to = connect("192.0.2.2", &on.bench.data);
        on.bench.runs(Command::Connect(to)).unwrap();
        assert!(on.has("Disconnecting…"));
        assert_eq!(on.bench.hears(ctrl_c()).unwrap(), None);
        assert!(on.has("Disconnecting…"));
        if again {
            assert_eq!(on.bench.hears(ctrl_c()).unwrap(), Some(Over::Left));
        } else {
            on.flows.ends(End::Stay).unwrap();
            on.flows.ends(End::NotConnected).unwrap();
            assert_eq!(on.bench.until_over().unwrap(), Over::Left);
            assert_eq!(on.flows.ran().last().unwrap(), "disconnect");
        }
        assert_eq!(on.flows.started(), 1);
    }
    // Nor for a connection asked for later, once the last one ended and its thread did not.
    let (starts, threads) = held_threads();
    let mut bench = Bench::new("app-waits", |_| starts, Arc::<Hours>::default()).unwrap();
    let to = connect("192.0.2.1", &bench.data);
    bench.runs(Command::Connect(to.clone())).unwrap();
    let (orders, events) = threads.borrow_mut().pop_front().unwrap();
    let command = orders.recv().unwrap().number;
    let what = What::Ended(End::NotConnected);
    events.send(Sent { command, what }).unwrap();
    bench.turn().unwrap();
    assert_eq!(bench.hears(ctrl_c()).unwrap(), None);
    assert_eq!(bench.runs(Command::Connect(to)).unwrap(), None);
    drop(events);
    assert_eq!(bench.turn().unwrap(), Some(Over::Left));
    assert!(threads.borrow().is_empty());
    // With no session nothing waits.
    let mut on = Loop::new("app-waits").unwrap();
    on.bench.press(KeyCode::F(3)).unwrap();
    assert_eq!(on.bench.seen.borrow().searches, 1);
    assert_eq!(on.bench.press(KeyCode::F(4)).unwrap(), Some(Over::Left));
}

/// E03-REQ-90.2.
#[test]
fn another_antenna_after_this_one() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-switch", SURVEY).unwrap();
    on.flows.ends(End::Switch("192.0.2.7".into())).unwrap();
    on.bench.until_shown("Disconnecting…", true).unwrap();
    assert_eq!(on.flows.started(), 1);
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until("it", |_| on.flows.ran().len() == 4).unwrap();
    let ran = [
        "connect 192.0.2.1",
        "run SiteSurvey",
        "disconnect",
        "connect 192.0.2.7",
    ];
    assert_eq!(on.flows.ran(), ran);
    assert_eq!((on.flows.started(), on.flows.alive()), (2, 1));

    // One that was on its way as its command was stopped is not followed: the session goes on.
    let mut on = Loop::within("app-switch", PING).unwrap();
    on.bench.press(KeyCode::F(2)).unwrap();
    assert!(on.has("Stopping…"));
    on.flows.ends(End::Switch("192.0.2.7".into())).unwrap();
    on.bench.until_shown("Stopping…", false).unwrap();
    assert!(on.has("[Ping]") && !on.has("Disconnecting…"));
    assert!(on.bench.app.is_connected());
    assert_eq!(on.bench.got(), ["ended Switch(\"192.0.2.7\")"]);
    assert_eq!(on.flows.ran().last().unwrap(), "run Ping");
}

/// E03-REQ-90.1: the user leaves while it connects, or stops it, and it does not connect.
#[test]
fn a_connect_that_was_left() {
    let _turn = speaking("en");
    for leaves in [true, false] {
        let mut on = Loop::new("app-connects").unwrap();
        let to = connect("192.0.2.1", &on.bench.data);
        on.bench.runs(Command::Connect(to)).unwrap();
        on.flows.sends(going("Connecting…")).unwrap();
        on.bench.turn().unwrap();
        let key = if leaves {
            ctrl_c()
        } else {
            Event::Key(key(ESC))
        };
        assert_eq!(on.bench.hears(key).unwrap(), None);
        for _ in 0..5 {
            assert!(on.has("Stopping…") && !on.has("Connecting…"));
            assert_eq!(on.bench.turn().unwrap(), None);
        }
        on.flows.ends(End::NotConnected).unwrap();
        if leaves {
            assert_eq!(on.bench.until_over().unwrap(), Over::Left);
        } else {
            on.bench.until_shown("Stopping…", false).unwrap();
            assert!(on.has(START));
        }
        patiently("its thread", || on.flows.alive() == 0).unwrap();
        assert_eq!(on.flows.ran().len(), 1);
    }
}

/// E03-REQ-90.4: one that connects all the same, its end in the same wait as the key.
#[test]
fn a_connect_that_was_left_and_connects() {
    let _turn = speaking("en");
    for leaves in [true, false] {
        let (starts, threads) = held_threads();
        let mut bench = Bench::new("app-stays", |_| starts, Arc::<Hours>::default()).unwrap();
        let to = connect("192.0.2.1", &bench.data);
        bench.runs(Command::Connect(to)).unwrap();
        let (orders, events) = threads.borrow_mut().pop_front().unwrap();
        let connects = orders.recv().unwrap();
        let says = |command, what| events.send(Sent { command, what }).unwrap();
        says(connects.number, going("Connecting…"));
        bench.turn().unwrap();
        assert!(bench.shown().has("Connecting…"));

        says(connects.number, What::Snapshot(snapshot(1)));
        says(connects.number, What::Ended(End::Stay));
        let key = if leaves {
            ctrl_c()
        } else {
            Event::Key(key(ESC))
        };
        assert_eq!(bench.hears(key).unwrap(), None);
        assert!(bench.shown().has("Disconnecting…"));
        let disconnects = orders.recv().unwrap();
        assert!(matches!(disconnects.command, Command::Disconnect));
        says(disconnects.number, What::Ended(End::NotConnected));
        drop(events);
        if leaves {
            assert_eq!(bench.turn().unwrap(), Some(Over::Left));
        } else {
            assert_eq!(bench.turn().unwrap(), None);
            assert!(bench.shown().has(START) && !bench.shown().has("Disconnecting…"));
            assert!(bench.app.snapshot().is_none());
        }
        assert!(orders.recv().is_err() && threads.borrow().is_empty());
    }
}

/// E03-REQ-90.3: a second Ctrl+C does not wait.
#[test]
fn ctrl_c_again_leaves_at_once() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-again", STATUS).unwrap();
    assert_eq!(on.bench.hears(ctrl_c()).unwrap(), None);
    assert!(on.has("Disconnecting…"));
    assert_eq!(on.bench.hears(ctrl_c()).unwrap(), Some(Over::Left));
}

/// E03-REQ-88.3, 90.3, 91, 93: a panic or a bug of the last command, or of `Disconnect`, once the user
/// leaves: the program waits for its notice, but not for one that was there as they left.
#[test]
fn what_goes_wrong_as_the_user_leaves_is_told() {
    let _turn = speaking("en");
    let leaves = || {
        let mut on = Loop::within("app-wrong-end", STATUS).unwrap();
        on.flows.sends(denied("made-up refusal")).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("Access denied"));
        assert_eq!(on.bench.hears(ctrl_c()).unwrap(), None);
        assert!(on.has("Disconnecting…") && !on.has("Access denied"));
        on
    };
    let wrong: [(&str, Ends); 2] = [
        ("panic", Flows::panics),
        ("bug", |flows| flows.ends(End::Failed(bug()))),
    ];
    for (name, wrong) in wrong {
        for (case, last, disconnects) in [
            (
                "the last command",
                wrong,
                (|flows| flows.ends(End::NotConnected)) as Ends,
            ),
            ("Disconnect", |flows| flows.ends(End::Stay), wrong),
        ] {
            for closes in [Event::Key(key(ENTER)), ctrl_c()] {
                let mut on = leaves();
                last(&on.flows).unwrap();
                disconnects(&on.flows).unwrap();
                on.bench
                    .until("no session", |bench| !bench.app.is_connected())
                    .unwrap();
                for _ in 0..3 {
                    assert_eq!(on.bench.turn().unwrap(), None, "{name}, {case}");
                }
                assert!(on.has("Unexpected error"), "{name}, {case}");
                assert_eq!(on.bench.hears(closes).unwrap(), Some(Over::Left));
            }
        }
        // Closed while the session still ends, which the program then waits for.
        let mut on = leaves();
        wrong(&on.flows).unwrap();
        on.bench.until_shown("Unexpected error", true).unwrap();
        assert_eq!(on.bench.press(ENTER).unwrap(), None, "{name}");
        assert!(on.has("Disconnecting…") && !on.has("Unexpected error"));
        on.flows.ends(End::NotConnected).unwrap();
        assert_eq!(on.bench.until_over().unwrap(), Over::Left, "{name}");
    }
    // With nothing wrong, it leaves by itself.
    let mut on = leaves();
    on.flows.ends(End::Stay).unwrap();
    on.flows.ends(End::NotConnected).unwrap();
    assert_eq!(on.bench.until_over().unwrap(), Over::Left);
}

/// E03-REQ-95, 95.1: Ctrl+C leaves from anywhere, where `c` does what it did.
#[test]
fn ctrl_c_leaves_from_anywhere() {
    let _turn = speaking("en");
    type Opens = fn(&mut Loop) -> R<()>;
    let places: [(&str, Opens, bool); 11] = [
        ("panel", |on| on.bench.press(ESC).map(|_| ()), true),
        ("section", |_| Ok(()), true),
        ("choose", |on| opens(on, 0), true),
        ("value box", |on| opens(on, 1), false),
        ("form", |on| opens(on, 2), false),
        ("decide", |on| opens(on, 3), true),
        ("tell", |on| opens(on, 4), true),
        (
            "a form's list",
            |on| {
                let asks = |asking: &Asking<'_>| {
                    let fields = vec![Field::new("Sure", Kind::YesNo(true)), word()];
                    said(asking.fill(form(fields), &mut |_| Vec::new()))
                };
                on.flows.asks(asks)?;
                on.bench.turn()?;
                on.bench.press(ENTER)?;
                assert!(on.has("Yes") && on.has("No"));
                Ok(())
            },
            true,
        ),
        (
            "progress",
            |on| {
                let progress = Progress {
                    stoppable: false,
                    ..stoppable()
                };
                on.flows.sends(What::Progress(progress, None))?;
                on.bench.turn().map(|_| ())
            },
            true,
        ),
        ("help", |on| on.bench.press(typed('?')).map(|_| ()), true),
        (
            "too small",
            |on| on.bench.hears(Event::Resize(50, 10)).map(|_| ()),
            false,
        ),
    ];
    fn opens(on: &mut Loop, question: usize) -> R<()> {
        on.flows.asks(QUESTIONS[question].asks)?;
        on.bench.turn()?;
        assert!(on.has(QUESTIONS[question].shows));
        Ok(())
    }
    for (place, opens, colors) in places {
        let mut on = Loop::within("app-ctrl-c", STATUS).unwrap();
        opens(&mut on).unwrap();
        let settings = on.bench.data.path().join("settings.json");
        assert_eq!(on.bench.press(typed('c')).unwrap(), None);
        assert_eq!(settings.exists(), colors, "{place}");
        assert!(!on.has("Disconnecting…"), "{place}");
        assert_eq!(on.bench.hears(ctrl_c()).unwrap(), None, "{place}");
        let told = on.has("Disconnecting…");
        assert_eq!(told, place != "too small", "{place}");
        // (its command is stopped: it ends, and then its session)
        on.flows.ends(End::Stay).unwrap();
        on.flows.ends(End::NotConnected).unwrap();
        assert_eq!(on.bench.until_over().unwrap(), Over::Left, "{place}");
    }
}

// -- what goes wrong -----------------------------------------------------------------------------

/// From now on, a panic is reported in `data`, and told as any test's: the hook is one for the process,
/// where each test has its turn (`speaking`).
fn reporting(data: &DataDir) {
    let _ = std::panic::take_hook();
    let told = std::panic::take_hook();
    panic::install(data.clone());
    let reports = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        reports(info);
        told(info);
    }));
}

fn report(data: &DataDir) -> String {
    std::fs::read_to_string(data.path().join(ERROR_FILE)).unwrap_or_default()
}

/// The window's text with no box around it, in one line.
fn text(on: &Loop) -> String {
    let rows = on.bench.shown().rows().join(" ");
    let words = rows.split(['│', ' ']).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

/// E03-REQ-91, 91.1, 93 to 93.2, INV-9: how each command that goes wrong is told, and the next one.
#[test]
fn a_command_that_goes_wrong_is_told() {
    let wrong_there = "Something went wrong in this program. The details are in";
    let wrong_aqui = "Algo ha fallado en este programa. Los detalles están en";
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let spoken = |en: &'static str, es: &'static str| if language == "es" { es } else { en };
        for written in [true, false] {
            for (says, ends) in [
                (
                    "made-up trouble of the test",
                    (|flows| flows.ends_with(|_| panic!("made-up trouble of the test"))) as Ends,
                ),
                ("KeyError: 'made-up'", |flows| {
                    flows.ends(End::Failed(bug()))
                }),
            ] {
                let mut on = Loop::within("app-wrong", STATUS).unwrap();
                reporting(&on.bench.data);
                let file = on.bench.data.path().join(ERROR_FILE);
                if !written {
                    std::fs::create_dir_all(&file).unwrap();
                }
                ends(&on.flows).unwrap();
                let title = spoken("Unexpected error", "Error inesperado");
                on.bench.until_shown(title, true).unwrap();
                let text = text(&on).replace(' ', "");
                let place = if written {
                    file.display().to_string()
                } else {
                    "-".to_owned()
                };
                let expected = format!("{} {place}.", spoken(wrong_there, wrong_aqui));
                let expected = expected.replace(' ', "");
                assert!(text.contains(&expected), "{expected}\n{text}");
                let report = report(&on.bench.data);
                assert_eq!(report.matches(says).count(), usize::from(written));
                // The next one works.
                on.bench.press(ENTER).unwrap();
                assert!(on.bench.app.is_connected());
                on.bench.press(ESC).unwrap();
                on.enters(PING).unwrap();
                on.flows.reads(1.0).unwrap();
                on.bench.until_shown("reading 1", true).unwrap();
            }
        }
        let denied = spoken("Access denied", "Acceso denegado");
        for (error, title) in [
            (no_answer(), "Error"),
            (refused(Refusal::Refused), denied),
            (refused(Refusal::Rejected), denied),
        ] {
            let mut on = Loop::within("app-wrong", STATUS).unwrap();
            let said = error.to_string();
            on.flows.ends(End::Failed(error)).unwrap();
            on.bench.until_shown(&said, true).unwrap();
            assert!(on.has(&format!("─ {title} ─")), "{}", text(&on));
            assert!(!on.bench.data.path().join(ERROR_FILE).exists());
            on.bench.press(ENTER).unwrap();
            assert!(on.has("[Status]"));
        }
    }
}

/// E03-REQ-93.3: a refusal that ends a live section is told, once; one that does not is not, nor any
/// other error.
#[test]
fn a_refusal_in_a_live_section_is_told() {
    let _turn = speaking("en");
    for (error, ends, told) in [
        (refused(Refusal::Refused), true, true),
        (refused(Refusal::Refused), false, false),
        (refused(Refusal::Rejected), true, false),
        (no_answer(), true, false),
    ] {
        let mut on = Loop::within("app-refused", STATUS).unwrap();
        let line = format!("failure {error}");
        let failure = Failure {
            error,
            when: 1.0,
            ends,
        };
        on.flows.sends(What::Failure(failure)).unwrap();
        on.flows.ends(End::Stay).unwrap();
        on.bench
            .until("its end", |bench| bench.got().len() == 2)
            .unwrap();
        assert_eq!(on.has("─ Access denied ─"), told);
        if told {
            on.bench.press(ENTER).unwrap();
        }
        assert!(!on.has("Access denied"));
        assert!(on.has(&line));
    }
}

/// The other ends of a session's thread, which the test holds.
type Ordered = (Receiver<Order>, Sender<Sent>);
type Threads = Rc<RefCell<VecDeque<Ordered>>>;

fn held_threads() -> (Starts, Threads) {
    let threads = Threads::default();
    let held = Rc::clone(&threads);
    let starts = move || {
        let (orders, ordered) = channel();
        let (sends, events) = channel();
        held.borrow_mut().push_back((ordered, sends));
        Ok(Running { orders, events })
    };
    (Box::new(starts), threads)
}

/// E03-REQ-91.2, 91.3: the thread goes with no `Ended`, in a command and with none under way, also
/// while something waits for it.
#[test]
fn a_thread_that_goes_is_told() {
    let _turn = speaking("en");
    for case in ["connecting", "in a command", "with none", "leaving"] {
        let (starts, threads) = held_threads();
        let clock = Arc::<Hours>::default();
        let mut bench = Bench::new("app-thread", |_| starts, clock).unwrap();
        reporting(&bench.data);
        let to = connect("192.0.2.1", &bench.data);
        bench.runs(Command::Connect(to)).unwrap();
        let (orders, events) = threads.borrow_mut().pop_front().unwrap();
        if case != "connecting" {
            let number = orders.recv().unwrap().number;
            let what = What::Ended(End::Stay);
            let ended = Sent {
                command: number,
                what,
            };
            events.send(ended).unwrap();
            bench.arrives().unwrap();
        }
        if case == "in a command" || case == "leaving" {
            bench.enters(STATUS).unwrap();
        }
        if case == "leaving" {
            assert_eq!(bench.hears(ctrl_c()).unwrap(), None);
            assert!(bench.shown().has("Disconnecting…"));
        }
        drop((orders, events));
        assert_eq!(bench.turn().unwrap(), None, "{case}");
        assert!(bench.shown().has("Unexpected error"), "{case}");
        assert!(!bench.app.is_connected(), "{case}");
        let over = bench.press(ENTER).unwrap();
        if case == "leaving" {
            assert_eq!(over, Some(Over::Left));
            continue;
        }
        assert!(bench.shown().has(START), "{case}");
        // (the focus is there, also from the panel)
        assert!(!bench.keys().contains("disconnect"), "{case}");
        bench.press(typed('x')).unwrap();
        assert!(bench.shown().has("<x>"), "{case}");
        // (and leaving waits for nothing)
        assert_eq!(bench.hears(ctrl_c()).unwrap(), Some(Over::Left), "{case}");
        assert!(threads.borrow().is_empty(), "{case}");
    }

    // A thread that cannot start.
    let starts = |_: &DataDir| -> Starts {
        Box::new(|| Err(std::io::Error::other("made-up lack of threads")))
    };
    let mut bench = Bench::new("app-thread", starts, Arc::<Hours>::default()).unwrap();
    let to = connect("192.0.2.1", &bench.data);
    bench.runs(Command::Connect(to)).unwrap();
    assert!(bench.shown().has("made-up lack of threads"));
    bench.press(ENTER).unwrap();
    assert_eq!(bench.hears(ctrl_c()).unwrap(), Some(Over::Left));
}

/// E03-REQ-91.3: a thread that ends as it should is not told as one that goes.
#[test]
fn a_thread_that_ends_is_not_told() {
    let _turn = speaking("en");
    for case in ["disconnected", "stopped", "cancelled", "failed"] {
        let (starts, threads) = held_threads();
        let mut bench = Bench::new("app-ends", |_| starts, Arc::<Hours>::default()).unwrap();
        let to = connect("192.0.2.1", &bench.data);
        bench.runs(Command::Connect(to)).unwrap();
        let (orders, events) = threads.borrow_mut().pop_front().unwrap();
        let connects = orders.recv().unwrap().number;
        let says = |command, what| events.send(Sent { command, what }).unwrap();
        match case {
            "disconnected" => {
                says(connects, What::Ended(End::Stay));
                bench.arrives().unwrap();
                bench.enters(QUIET).unwrap();
                bench.runs(Command::Disconnect).unwrap();
                let disconnects = orders.recv().unwrap().number;
                says(disconnects, What::Ended(End::NotConnected));
            }
            "stopped" => {
                says(connects, going("Connecting…"));
                bench.turn().unwrap();
                bench.press(ESC).unwrap();
                assert!(bench.shown().has("Stopping…"));
                says(connects, What::Ended(End::NotConnected));
            }
            "cancelled" => says(connects, What::Ended(End::NotConnected)),
            _ => says(connects, What::Ended(End::Failed(no_answer()))),
        }
        drop(events);
        bench.turn().unwrap();
        assert!(!bench.shown().has("Unexpected error"), "{case}");
        if case == "failed" {
            assert!(bench.shown().has("made-up silence"));
            bench.press(ENTER).unwrap();
            assert!(!bench.shown().has("Unexpected error"));
        }
        assert!(bench.shown().has(START), "{case}");
        // (there is no thread any more)
        assert_eq!(bench.hears(ctrl_c()).unwrap(), Some(Over::Left), "{case}");
    }
}

/// E03-REQ-91.4: with the notice of an error open, that of a panic goes over it.
#[test]
fn a_panic_is_told_before_an_error() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-two", STATUS).unwrap();
    on.flows.sends(denied("made-up refusal")).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Access denied"));
    on.bench.seen.borrow_mut().panics.push_back("event");
    on.flows.reads(1.0).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("Unexpected error") && !on.has("Access denied"));
    on.bench.press(ENTER).unwrap();
    assert!(!on.has("Unexpected error") && on.has("Access denied"));
    on.bench.press(ENTER).unwrap();
    assert!(!on.has("Access denied") && on.has("[Status]"));
}

/// E03-REQ-91.4, 92: a section that panics again and again, with a drawing between each two, is told once
/// until that notice is closed.
#[test]
fn a_panic_that_comes_again_is_told_once() {
    let _turn = speaking("en");
    for at in ["event", "tick"] {
        let mut on = Loop::within("app-slips", STATUS).unwrap();
        for _ in 0..2 {
            for n in 0..5 {
                on.bench.seen.borrow_mut().panics.push_back(at);
                if at == "event" {
                    on.flows.reads(f64::from(n)).unwrap();
                }
                assert_eq!(on.bench.turn().unwrap(), None, "{at}");
                assert!(on.has("Unexpected error"), "{at}");
                assert!(on.bench.seen.borrow().panics.is_empty(), "{at}");
            }
            on.bench.press(ENTER).unwrap();
            assert!(!on.has("Unexpected error"), "{at}");
        }
    }
}

/// E03-REQ-91.4, 92, 92.1: a panic at a key, at an event and at a drawing, each over what it held; two
/// with a drawing between both; and one at each drawing. (`ends.rs` has them in a terminal.)
#[test]
fn a_panic_of_the_interface_is_told_over_what_it_held() {
    let _turn = speaking("en");
    for at in ["key", "event", "drawing"] {
        let mut on = Loop::within("app-panics", STATUS).unwrap();
        reporting(&on.bench.data);
        on.bench.press(typed('x')).unwrap();
        // (twice, with a drawing between both)
        for _ in 0..2 {
            on.bench.seen.borrow_mut().panics.push_back(at);
            let answer = match at {
                "event" => {
                    on.flows.reads(1.0).unwrap();
                    None
                }
                "drawing" => Some(on.flows.asks(QUESTIONS[3].asks).unwrap()),
                _ => None,
            };
            assert_eq!(on.bench.press(typed('y')).unwrap(), None, "{at}");
            assert!(on.has("Unexpected error"), "{at}");
            let report = report(&on.bench.data);
            assert!(report.contains(&format!("made-up trouble at a {at}")));
            on.bench.press(ENTER).unwrap();
            assert!(!on.has("Unexpected error"), "{at}");
            if let Some(answer) = answer {
                // (the question under it still answers)
                assert!(on.has("Asked to decide"));
                on.bench.press(ENTER).unwrap();
                let answer = answer.recv_timeout(stage::PATIENT).unwrap();
                assert_eq!(answer, "Button(1)");
                on.bench.turn().unwrap();
            }
            assert!(on.has("[Status]") && on.has("<x"), "{at}");
        }
        // Its command goes on.
        on.flows.reads(9.0).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("reading 9"), "{at}");
    }

    let mut on = Loop::within("app-panics", ALIGNMENT).unwrap();
    reporting(&on.bench.data);
    on.bench.seen.borrow_mut().never_draws = true;
    assert_eq!(
        on.bench.press(typed('x')).unwrap(),
        Some(Over::Panicked),
        "a panic at each drawing"
    );
}

/// E03-REQ-99.9, 100: what there is with no session is entered as the program opens, under the bar of no
/// antenna.
#[test]
fn it_opens_in_what_there_is_with_no_session() {
    let _turn = speaking("en");
    let mut on = Loop::new("app-opens").unwrap();
    on.bench.turn().unwrap();
    assert_eq!(on.bench.told(), ["No session: entered"]);
    assert!(no_antenna(&on), "{}", on.bench.shown().row(0));
}

/// Whether the bar is that of no antenna.
fn no_antenna(on: &Loop) -> bool {
    let bar = on.bench.shown().row(0);
    let program = concat!(" airos-tui ", env!("CARGO_PKG_VERSION"), "  ");
    bar.starts_with(program) && bar.trim_end().ends_with("  not connected")
}

/// E03-REQ-116 to 116.4: the panel and the bar come with the login, under what comes over them, and the
/// first section is entered once there is a session; with none, both go.
#[test]
fn the_panel_comes_with_the_login() {
    let _turn = speaking("en");
    for connects in [true, false] {
        let mut on = Loop::new("app-login").unwrap();
        let to = connect("192.0.2.1", &on.bench.data);
        on.bench.runs(Command::Connect(to)).unwrap();
        on.flows.sends(going("Connecting…")).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("Connecting…") && !on.has("Graphs") && no_antenna(&on));
        on.bench.told();
        on.flows.sends(What::Refused).unwrap();
        on.bench.turn().unwrap();
        assert_eq!(on.bench.told(), ["refused"]);

        on.flows.sends(What::Connected(tower())).unwrap();
        on.flows.sends(going("Reading…")).unwrap();
        on.bench.turn().unwrap();
        assert!(on.has("Reading…") && on.has("[Quiet]") && on.has("Graphs"));
        assert!(on.bench.shown().row(0).starts_with(" Tower  NanoBeam"));
        assert!(on.bench.told().is_empty() && !on.bench.app.is_connected());
        on.flows.sends(What::Snapshot(snapshot(1))).unwrap();
        on.bench.turn().unwrap();
        assert_eq!(on.bench.told(), ["Quiet: snapshot 1"]);

        if connects {
            on.flows.ends(End::Stay).unwrap();
            on.bench
                .until("a session", |bench| bench.app.is_connected())
                .unwrap();
            assert_eq!(on.bench.told(), ["connected Tower ubnt", "Quiet: entered"]);
            assert!(on.bench.keys().contains("F6 keys of Quiet"));
            // (what comes later has the last snapshot)
            on.bench.press(ESC).unwrap();
            on.bench.enters(GRAPHS).unwrap();
            let told = on.bench.told();
            assert!(told.contains(&"Graphs: snapshot 1".to_owned()), "{told:?}");
        } else {
            on.flows.ends(End::Failed(no_answer())).unwrap();
            on.bench.until_shown(START, true).unwrap();
            assert_eq!(on.bench.told(), ["No session: entered"]);
            assert!(!on.has("Graphs") && no_antenna(&on));
            assert!(on.bench.app.snapshot().is_none());
        }
    }
}

/// A section is open while the focus is in it, also as Tab moves it in a small window.
#[test]
fn a_section_knows_whether_it_is_open() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-open", STATUS).unwrap();
    on.bench.told();
    on.bench.press(KeyCode::Tab).unwrap(); // (beside it, the panel hides)
    on.bench.press(KeyCode::Tab).unwrap();
    assert!(on.bench.told().is_empty());
    on.bench.hears(Event::Resize(60, 18)).unwrap();
    on.bench.press(KeyCode::Tab).unwrap();
    assert_eq!(on.bench.told(), ["Status: left"]);
    assert!(on.bench.keys().contains("section"));
    on.flows.ends(End::Stay).unwrap(); // (it was left)
    let ran = on.flows.ran().len();
    on.bench.press(KeyCode::Tab).unwrap();
    assert_eq!(on.bench.told(), ["Status: entered"]);
    patiently("it", || on.flows.ran().len() > ran).unwrap();
    on.bench.press(ESC).unwrap();
    assert_eq!(on.bench.told(), ["Status: left"]);
    // What its command asks, and that it was answered.
    on.flows.ends(End::Stay).unwrap();
    on.enters(SURVEY).unwrap();
    on.bench.told();
    let _answer = on.flows.asks(QUESTIONS[0].asks).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(on.bench.told(), ["Survey: asked"]);
    on.bench.press(ENTER).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(on.bench.told(), ["Survey: answered"]);
}

/// E03-REQ-121: the panel is of the antenna that its `Connected` says, and of nobody's if none came.
#[test]
fn the_panel_is_of_its_antenna() {
    let _turn = speaking("en");
    for (says, whose) in [(true, "Tower"), (false, "nobody")] {
        let mut on = Loop::new("app-panel").unwrap();
        let to = connect("192.0.2.1", &on.bench.data);
        on.bench.runs(Command::Connect(to)).unwrap();
        if says {
            on.flows.sends(What::Connected(tower())).unwrap();
        }
        on.flows.ends(End::Stay).unwrap();
        on.bench.arrives().unwrap();
        assert_eq!(on.bench.seen.borrow().panels, [whose]);
    }
}

/// E03-REQ-124.3: a section that wants the panel's columns hides it each time that it is entered, whatever
/// the window's size; Tab and the focus bring it back.
#[test]
fn a_section_that_hides_the_panel() {
    let _turn = speaking("en");
    let mut on = Loop::within("app-hides", STATUS).unwrap();
    on.bench.seen.borrow_mut().hides = Some("Graphs");
    assert!(on.has("Alignment")); // (the panel)
    on.bench.press(ESC).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.press(KeyCode::Down).unwrap();
    assert!(on.has("[Graphs]") && on.has("Alignment")); // (seen beside it)
    on.enters(GRAPHS).unwrap();
    assert!(on.has("[Graphs]") && !on.has("Alignment"));
    // Tab shows it, with the focus still in the section, and hides it.
    on.bench.told();
    for shown in [true, false, true] {
        on.bench.press(KeyCode::Tab).unwrap();
        assert_eq!(on.has("Alignment"), shown);
    }
    assert!(on.bench.told().is_empty());
    // Esc, with it in sight or not.
    for hidden in [false, true] {
        assert_eq!(on.has("Alignment"), !hidden);
        on.bench.press(ESC).unwrap();
        assert!(on.has("Alignment"), "{hidden}");
        assert!(on.bench.keys().contains("section"));
        on.flows.ends(End::Stay).unwrap();
        on.enters(GRAPHS).unwrap();
        assert!(!on.has("Alignment"), "{hidden}");
    }
    // In a window that was small as it was entered, and grows.
    on.bench.press(ESC).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.hears(Event::Resize(60, 18)).unwrap();
    on.enters(GRAPHS).unwrap();
    on.bench.hears(Event::Resize(120, 40)).unwrap();
    on.bench.turn().unwrap();
    assert!(on.has("[Graphs]") && !on.has("Alignment"));
    // Another section, which does not want them, is beside it.
    on.bench.press(ESC).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.press(KeyCode::Up).unwrap();
    on.enters(STATUS).unwrap();
    assert!(on.has("[Status]") && on.has("Alignment"));
}

/// E03-REQ-123.5, 125.4: a section with nothing to show once its command ended gives the focus back to the
/// panel, under the notice of what went wrong; the others stay open, and one that was left is not asked.
#[test]
fn a_section_that_ends_by_itself() {
    let _turn = speaking("en");
    for (is_over, fails) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut on = Loop::within("app-over", STATUS).unwrap();
        on.bench.seen.borrow_mut().is_over = is_over;
        on.bench.told();
        let end = if fails {
            End::Failed(no_answer())
        } else {
            End::Stay
        };
        on.flows.ends(end).unwrap();
        on.bench
            .until("its end", |bench| !bench.got().is_empty())
            .unwrap();
        assert_eq!(on.has("made-up silence"), fails);
        let told = on.bench.told();
        assert_eq!(
            told,
            if is_over {
                vec!["Status: left"]
            } else {
                vec![]
            }
        );
        if fails {
            on.bench.press(ENTER).unwrap();
        }
        assert_eq!(on.bench.keys().contains("section"), is_over);
        assert!(on.has("[Status]"));
        // (and it can be entered again)
        if is_over {
            on.enters(STATUS).unwrap();
            assert_eq!(on.bench.told(), ["Status: entered"]);
        }
    }
    let mut on = Loop::within("app-over-left", STATUS).unwrap();
    on.bench.seen.borrow_mut().is_over = true;
    on.bench.press(ESC).unwrap();
    on.bench.press(KeyCode::Down).unwrap();
    on.bench.press(ENTER).unwrap();
    on.bench.told();
    on.flows.ends(End::Stay).unwrap(); // (Status')
    patiently("Graphs", || on.flows.ran().len() > 2).unwrap();
    on.bench.turn().unwrap();
    assert!(on.bench.told().is_empty());
    assert!(!on.bench.keys().contains("section"));
}

/// E03-REQ-117 to 117.2: Esc in the panel asks, the focus on "Stay", and only "Disconnect" does it.
#[test]
fn esc_in_the_panel_asks_whether_to_disconnect() {
    const ASKS: &str = "Disconnect from Tower?";
    const RIGHT: KeyCode = KeyCode::Right;
    const LEFT: KeyCode = KeyCode::Left;
    let _turn = speaking("en");
    let mut on = Loop::new("app-parting").unwrap();
    let to = connect("192.0.2.1", &on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    on.flows.sends(What::Connected(tower())).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.arrives().unwrap();
    for section in [QUIET, PING] {
        for _ in 0..section {
            on.bench.press(KeyCode::Down).unwrap();
        }
        on.bench.told();
        let before = on.bench.shown().rows();
        let stays: [&[KeyCode]; 4] = [&[ENTER], &[ESC], &[LEFT, RIGHT, ENTER], &[LEFT, ESC]];
        for keys in stays {
            on.bench.press(ESC).unwrap();
            assert!(on.has(ASKS), "{keys:?}");
            let shown = on.bench.shown();
            let stay = shown.find("Stay").unwrap();
            assert_eq!(
                shown.cell(stay.0, stay.1).bg,
                shown.look.color(Token::Accent)
            );
            for code in [KeyCode::Tab, typed('x')] {
                on.bench.press(code).unwrap();
            }
            assert!(on.has(ASKS));
            for code in keys {
                on.bench.press(*code).unwrap();
            }
            assert_eq!(on.bench.shown().rows(), before, "{keys:?}");
        }
        assert!(on.bench.told().is_empty() && on.bench.app.is_connected());
        assert_eq!(on.flows.ran().len(), 1);
    }
    for code in [ESC, LEFT, ENTER] {
        on.bench.press(code).unwrap();
    }
    assert!(!on.has(ASKS) && on.has("Disconnecting…"));
    patiently("it", || on.flows.ran().len() == 2).unwrap();
    assert_eq!(on.flows.ran()[1], "disconnect");
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_shown(START, true).unwrap();
    assert_eq!(on.bench.told(), ["No session: entered"]);
    assert!(no_antenna(&on) && !on.has("Ping"));

    // The session goes meanwhile: so does the question.
    let (starts, threads) = held_threads();
    let mut bench = Bench::new("app-parting", |_| starts, Arc::<Hours>::default()).unwrap();
    reporting(&bench.data);
    let to = connect("192.0.2.1", &bench.data);
    bench.runs(Command::Connect(to)).unwrap();
    let (orders, events) = threads.borrow_mut().pop_front().unwrap();
    let command = orders.recv().unwrap().number;
    let what = What::Ended(End::Stay);
    events.send(Sent { command, what }).unwrap();
    bench.arrives().unwrap();
    bench.press(ESC).unwrap();
    assert!(bench.shown().has("Disconnect from"));
    drop((orders, events));
    bench.turn().unwrap();
    assert!(bench.shown().has("Unexpected error"));
    bench.press(ENTER).unwrap();
    assert!(bench.shown().has(START) && !bench.shown().has("Disconnect from"));
}

/// What the bar says of the antenna, and a section entered with no command.
#[test]
fn what_stands_in_the_window() {
    let _turn = speaking("en");
    let mut on = Loop::new("app-window").unwrap();
    let to = connect("192.0.2.1", &on.bench.data);
    on.bench.runs(Command::Connect(to)).unwrap();
    on.flows.sends(What::Connected(tower())).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench.arrives().unwrap();
    assert!(on.has("Tower  NanoBeam · airOS v8.7.19 · http://192.0.2.1"));
    assert!(on.bench.keys().contains("Esc disconnect"));
    on.bench.enters(QUIET).unwrap();
    on.bench.press(typed('x')).unwrap();
    assert!(on.has("[Quiet]") && on.has("<x>"));
    assert_eq!(on.flows.ran().len(), 1);
    // From one section to another, a command each.
    for (section, name) in [(STATUS, "enter Status"), (SURVEY, "run SiteSurvey")] {
        on.bench.press(ESC).unwrap();
        let ran = on.flows.ran().len();
        on.bench.enters(section).unwrap();
        patiently("it", || on.flows.ran().len() > ran).unwrap();
        assert_eq!(on.flows.ran().last().unwrap(), name);
        on.flows.ends(End::Stay).unwrap();
    }
    // (what a section sends takes the place of its last command)
    let run = Command::Run(Tool::Ping);
    on.bench.runs(run).unwrap();
    on.bench.runs(Command::Enter(Section::Graphs)).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.bench
        .until("it", |_| on.flows.ran().last().unwrap() == "enter Graphs")
        .unwrap();
    // The bar goes with the session.
    on.bench.runs(Command::Disconnect).unwrap();
    on.flows.ends(End::Stay).unwrap();
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_shown(START, true).unwrap();
    assert!(!on.has("Tower"));
}
