//! The `Prompt` that asks through events (AD-51; E03-REQ-47 to 49.1, 52 to 53.1, 62; INV-4), with the
//! test as the interface and a `Clock` that waits for nothing. Every password here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;

use std::cell::{Cell, RefCell};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread;

use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{
    Command, Connect, Event, Filled, Order, Question, Reply, Snapshot, What,
};
use airos_tui_flows::live::Data;
use airos_tui_flows::prompt::{
    Choice, Decided, Decision, Field, Form, Held, Kind, Level, Notice, Problem, Progress, Prompt,
};
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::{SpeedTest, Tools};
use airos_tui_io::clock::{Clock, Stop, SystemClock};
use airos_tui_io::error::Error;
use airos_tui_testing::Scratch;
use common::data_dir;
use face::{Face, Hands, Log, Site, USER, agent, connect_to, locked, page_of, web};

fn choice() -> Choice {
    Choice {
        title: "a title".to_owned(),
        text: "a text".to_owned(),
        rows: ["one", "two", "three"].map(str::to_owned).to_vec(),
        focus: 1,
        filtered: false,
    }
}

fn form(fields: Vec<Field>) -> Form {
    Form {
        title: "a title".to_owned(),
        text: String::new(),
        fields,
        accept: "Accept".to_owned(),
        back: "Cancel".to_owned(),
        focus: 0,
        enter_accepts: false,
    }
}

fn text_field(label: &str) -> Field {
    Field::new(label, Kind::Text(String::new()))
}

fn decision(limit: Option<f64>) -> Decision {
    Decision {
        title: "a title".to_owned(),
        text: "a text".to_owned(),
        warns: false,
        warnings: vec!["a warning".to_owned()],
        buttons: ["Keep", "Back", "Later"].map(str::to_owned).to_vec(),
        focus: 1,
        limit,
    }
}

fn notice() -> Notice {
    Notice {
        title: "a title".to_owned(),
        text: "a text".to_owned(),
    }
}

fn progress(stoppable: bool) -> Progress {
    Progress {
        doing: "doing".to_owned(),
        done: Some((1, 4)),
        stoppable,
    }
}

fn texts(values: &[&str]) -> Vec<Held> {
    let held = |value: &&str| Held::Text((*value).to_owned());
    values.iter().map(held).collect()
}

/// The texts of a form's values.
fn given(values: Option<Vec<Held>>) -> Option<Vec<String>> {
    values.map(|values| values.iter().map(|value| value.text().to_owned()).collect())
}

fn no_check(_: &[Held]) -> Vec<Problem> {
    Vec::new()
}

/// An `Asking` of the command 5, whose events go to `takes`.
fn with_asking<T>(
    clock: &Arc<Hands>,
    stop: &Stop,
    takes: &dyn Fn(What) -> bool,
    run: impl FnOnce(&Asking<'_>) -> T,
) -> T {
    let events = |event: Event| {
        assert_eq!(event.command, 5);
        takes(event.what)
    };
    run(&Asking::new(5, stop.clone(), clock.clone(), &events))
}

/// E03-REQ-47, 47.1: each call gives each answer that C17 has for it, with one event.
#[test]
fn each_call() {
    /// What the interface does with a question.
    #[derive(Clone, Copy, PartialEq)]
    enum Does {
        Answers(usize),
        Cancels,
    }
    let clock = Arc::<Hands>::default();
    let events = Cell::new(0);
    // (what `run` gives, with a new `Stop`, which only a stopped progress sets)
    let run = |does: Does, run: &dyn Fn(&Asking<'_>) -> String| {
        let stop = Stop::new();
        let takes = |what: What| {
            events.set(events.get() + 1);
            match (what, does) {
                (What::Question(Question::Choose(asked, reply)), Does::Answers(row)) => {
                    assert!(asked == choice());
                    reply.give(row);
                }
                (What::Question(Question::Choose(_, reply)), _) => reply.cancel(),
                (What::Question(Question::Fill(asked, problems, reply)), Does::Answers(_)) => {
                    assert_eq!((asked.fields.len(), problems.len()), (3, 0));
                    let one = Held::Text(String::new());
                    let values = vec![one, Held::Row(2), Held::Is(true)];
                    reply.give(Filled::Values(values));
                }
                (What::Question(Question::Fill(_, _, reply)), _) => reply.cancel(),
                (What::Question(Question::Decide(asked, reply)), Does::Answers(button)) => {
                    assert!(asked == decision(None));
                    reply.give(button);
                }
                (What::Question(Question::Decide(_, reply)), _) => reply.cancel(),
                (What::Question(Question::Tell(asked, reply)), Does::Answers(_)) => {
                    assert!(asked == notice());
                    reply.give(());
                }
                (What::Question(Question::Tell(_, reply)), _) => reply.cancel(),
                (What::Progress(shown, way), does) => {
                    assert_eq!(way.is_some(), shown.stoppable);
                    if let (Does::Cancels, Some(way)) = (does, way) {
                        way.set();
                    }
                }
                _ => panic!("another event"),
            }
            true
        };
        let said = with_asking(&clock, &stop, &takes, run);
        assert_eq!(events.replace(0), 1, "one event");
        (said, stop.is_set())
    };
    let kept = |said: &str| (said.to_owned(), false);
    let rows = || ["a", "b", "c"].map(str::to_owned).to_vec();
    let fields = || {
        let one_of = Kind::OneOf {
            rows: rows(),
            start: 0,
        };
        vec![
            text_field("a"),
            Field::new("b", one_of),
            Field::new("c", Kind::YesNo(false)),
        ]
    };
    let choose = |asking: &Asking<'_>| format!("{:?}", asking.choose(choice()));
    assert_eq!(run(Does::Answers(0), &choose), kept("Some(0)"));
    assert_eq!(run(Does::Answers(2), &choose), kept("Some(2)"));
    assert_eq!(run(Does::Cancels, &choose), kept("None"));
    let fill = |asking: &Asking<'_>| {
        let values = asking.fill(form(fields()), &mut no_check);
        let empty = Held::Text(String::new()); // (a text, and not a cancel)
        let right = [empty, Held::Row(2), Held::Is(true)];
        let right = values.map(|values| values == right);
        format!("{right:?}")
    };
    assert_eq!(run(Does::Answers(0), &fill), kept("Some(true)"));
    assert_eq!(run(Does::Cancels, &fill), kept("None"));
    let decide = |asking: &Asking<'_>| format!("{:?}", asking.decide(decision(None), None));
    assert_eq!(run(Does::Answers(0), &decide), kept("Button(0)"));
    assert_eq!(run(Does::Answers(2), &decide), kept("Button(2)"));
    assert_eq!(run(Does::Cancels, &decide), kept("Cancelled"));
    let tell = |asking: &Asking<'_>| format!("{:?}", asking.tell(notice()));
    assert_eq!(run(Does::Answers(0), &tell), kept("()"));
    assert_eq!(run(Does::Cancels, &tell), kept("()"));
    let show = |asking: &Asking<'_>| asking.progress(progress(true)).to_string();
    assert_eq!(run(Does::Answers(0), &show), kept("true"));
    assert_eq!(run(Does::Cancels, &show), ("false".to_owned(), true));
    let show = |asking: &Asking<'_>| asking.progress(progress(false)).to_string();
    assert_eq!(
        run(Does::Cancels, &show),
        kept("true"),
        "it cannot be stopped"
    );
}

/// The same with two threads and the computer's clock, as the program has them: an answer comes while
/// the flow sleeps, and an interface that ends drops what it had.
#[test]
fn another_thread_answers() {
    let (say, heard) = channel::<Event>();
    let interface = thread::spawn(move || {
        let mut seen = 0;
        for event in &heard {
            seen += 1;
            match event.what {
                What::Question(Question::Choose(_, reply)) => {
                    // (time for the flow to fall asleep)
                    thread::sleep(std::time::Duration::from_millis(50));
                    reply.give(2);
                }
                What::Question(Question::Tell(_, reply)) => reply.give(()),
                _ => break,
            }
        }
        seen
    });
    let stop = Stop::new();
    let events = |event: Event| say.send(event).is_ok();
    let asking = Asking::new(1, stop.clone(), Arc::new(SystemClock), &events);
    assert_eq!(asking.choose(choice()), Some(2));
    asking.tell(notice());
    assert!(!stop.is_set());
    // (it ends with this one, which it does not answer: it is cancelled long before its limit)
    assert!(asking.decide(decision(Some(20.0)), None) == Decided::Cancelled);
    assert!(stop.is_set());
    assert_eq!(interface.join().unwrap(), 3);
    assert!(!asking.progress(progress(true)));
    assert_eq!(asking.choose(choice()), None);
}

/// E03-REQ-47.2: connecting as the command 7, and then a request as the 8, whose password is asked.
#[test]
fn each_event_has_its_number() {
    let site = Site::v8()
        .with(
            "POST /api/auth",
            [face::api(1), face::refused(), face::api(2)],
        )
        .with(
            "GET /test_mode.cgi",
            [face::ok("{}"), page_of(403), face::ok("{}")],
        );
    let log = Log::default();
    let web = web("127.0.0.160:0", &Arc::new(vec![site]), &log, |_| {}).unwrap();
    let scratch = Scratch::new("flows-number").unwrap();
    let data = data_dir(&scratch.path(""));
    let face = Face::new(&log, &data);
    let target = format!("http://{}", web.at);
    let to = connect_to(&target, [None, None], &agent("rust", "en", 0), &data);
    let session = face.connects(7, to, Some).unwrap().unwrap();
    let numbers = face.commands.take();
    assert!(
        numbers.len() > 5 && numbers.iter().all(|&n| n == 7),
        "{numbers:?}"
    );

    face.logins.replace(vec![USER.map(str::to_owned)]);
    let events = |event: Event| face.takes(event);
    let asking = Asking::new(8, Stop::new(), face.clock.clone(), &events);
    let info = session.request(&asking, |device| device.test_mode_info());
    assert!(!info.unwrap().unwrap().active);
    asking.send(What::Over);
    assert_eq!(face.commands.take(), [8, 8]);
}

fn problem(level: Level, text: &str, fields: &[usize]) -> Problem {
    Problem {
        level,
        text: text.to_owned(),
        fields: fields.to_vec(),
    }
}

/// What the interface was asked of a form: the problems, each time.
type Rounds = RefCell<Vec<Vec<Problem>>>;

/// Fills a form whose interface answers with each of `answers`, while no value was given before the
/// last one. It gives the values, and the problems of each round.
fn filled(
    fields: Vec<Field>,
    answers: Vec<Filled>,
    check: &mut dyn FnMut(&[Held]) -> Vec<Problem>,
) -> (Option<Vec<String>>, Vec<Vec<Problem>>) {
    let clock = Arc::<Hands>::default();
    let rounds = Rounds::default();
    let answers = RefCell::new(answers.into_iter());
    let takes = |what: What| {
        let What::Question(Question::Fill(_, problems, reply)) = what else {
            return false; // (another event: it ends there)
        };
        rounds.borrow_mut().push(problems);
        if let Some(answer) = answers.borrow_mut().next() {
            reply.give(answer);
        }
        true
    };
    let values = with_asking(&clock, &Stop::new(), &takes, |asking| {
        asking.fill(form(fields), check)
    });
    assert_eq!(answers.borrow().len(), 0, "every answer was needed");
    (given(values), rounds.take())
}

/// E03-REQ-48 to 48.2: accepted five times, it gives its values the fifth.
#[test]
fn a_form_waits() {
    let short = |text: &str| (text.len() > 3).then(|| "too long".to_owned());
    let range = Kind::Number {
        start: "5".to_owned(),
        from: 1,
        to: 9,
    };
    // (the last one applies only with a first one that is "x")
    let fields = vec![
        text_field("a").with_check(short),
        Field::new("b", range),
        text_field("c")
            .with_check(|_| Some("never right".to_owned()))
            .only_if(|values| values[0].text() == "x"),
    ];
    let answers = [
        ["long", "10"],
        ["1", "1"],
        ["2", "2"],
        ["3", "3"],
        ["4", "4"],
    ];
    let mut answers: Vec<Filled> = (answers.iter())
        .map(|[a, b]| Filled::Values(texts(&[a, b, ""])))
        .collect();
    let (one, other) = (
        problem(Level::Error, "one", &[1, 0]),
        problem(Level::Error, "other", &[0]),
    );
    let warning = problem(Level::Warning, "careful", &[1]);
    let checked = RefCell::new(Vec::new());
    let mut check = |values: &[Held]| {
        checked.borrow_mut().push(values[0].text().to_owned());
        match values[0].text() {
            "1" => vec![one.clone(), other.clone()],
            "2" => vec![other.clone()],
            "3" => vec![warning.clone(), one.clone()],
            _ => Vec::new(),
        }
    };
    // (a yes to an error is no answer: it is asked again)
    answers.insert(3, Filled::Anyway);
    let (values, rounds) = filled(fields.clone(), answers, &mut check);
    assert_eq!(values.unwrap(), ["4", "4", ""]);
    let number = "\"10\" is not valid: type a whole number from 1 to 9.";
    let own = [
        problem(Level::Error, "too long", &[0]),
        problem(Level::Error, number, &[1]),
    ];
    let expected = [
        vec![],
        own.to_vec(),
        vec![one.clone(), other.clone()],
        vec![other.clone()],
        vec![other.clone()],
        vec![one.clone()], // (and no warning)
    ];
    assert_eq!(rounds, expected);
    // (all together only once each one is right)
    assert_eq!(checked.take(), ["1", "2", "3", "4"]);

    // A field that applies is checked, and a cancel gives none of the values.
    let answers = vec![Filled::Values(texts(&["x", "1", "a"]))];
    let (values, rounds) = filled(fields, answers, &mut no_check);
    assert_eq!(values, None, "nobody answered the second time");
    let never = problem(Level::Error, "never right", &[2]);
    assert_eq!(rounds, [vec![], vec![never]]);
}

/// E03-REQ-49, 49.1: with a warning, a no, which the interface keeps to itself, other values, and a yes.
#[test]
fn a_warning_waits() {
    let warnings = |values: &[Held]| {
        let text = format!("careful with {}", values[0].text());
        vec![problem(Level::Warning, &text, &[0])]
    };
    let answers = vec![
        Filled::Anyway, // (to nothing yet)
        Filled::Values(texts(&["first"])),
        Filled::Values(texts(&["last"])),
        Filled::Anyway,
    ];
    let (values, rounds) = filled(vec![text_field("a")], answers, &mut { warnings });
    assert_eq!(values.unwrap(), ["last"]);
    let careful = |with: &str| {
        let text = format!("careful with {with}");
        vec![problem(Level::Warning, &text, &[0])]
    };
    let expected = [vec![], vec![], careful("first"), careful("last")];
    assert_eq!(rounds, expected);

    // And after the no, nothing more: no value.
    let answers = vec![Filled::Values(texts(&["first"]))];
    let (values, rounds) = filled(vec![text_field("a")], answers, &mut { warnings });
    assert_eq!((values, rounds.len()), (None, 2));
}

/// E03-REQ-53.1: a command that is left while its form's check of all goes on, which finds nothing
/// wrong, gets no value.
#[test]
fn a_form_left_while_it_is_checked() {
    let (clock, stop) = (Arc::<Hands>::default(), Stop::new());
    let takes = |what: What| {
        if let What::Question(Question::Fill(_, _, reply)) = what {
            reply.give(Filled::Values(texts(&["a"])));
        }
        true
    };
    let mut check = |_: &[Held]| {
        stop.set();
        Vec::new()
    };
    let values = with_asking(&clock, &stop, &takes, |asking| {
        asking.fill(form(vec![text_field("a")]), &mut check)
    });
    assert_eq!(given(values), None);
}

/// What a decision open that long gives, with a reading that takes `takes(n)` seconds and gives
/// `reads(n)`: the times of the events, and which ones are failures.
fn decided(
    limit: Option<f64>,
    open: f64,
    takes: impl Fn(usize) -> f64,
    reads: impl Fn(usize) -> Result<Data, Error>,
) -> (Decided, Vec<(f64, bool)>, f64) {
    let clock = Arc::<Hands>::default();
    clock.pass(100.0);
    let (start, here) = (clock.monotonic(), thread::current().id());
    let events = RefCell::new(Vec::new());
    let event = |what: What| {
        match what {
            What::Question(Question::Decide(_, reply)) => {
                if open.is_finite() {
                    clock.after(open, move || reply.give(1));
                } else {
                    std::mem::forget(reply); // (still open)
                }
            }
            What::Reading(reading) => events.borrow_mut().push((reading.when - start, false)),
            What::Failure(failure) => {
                assert!(!failure.ends);
                assert_eq!(failure.error, Error::AirOS("no answer".to_owned()));
                events.borrow_mut().push((failure.when - start, true));
            }
            _ => return false, // (another event: it stops the command)
        }
        true
    };
    let count = Cell::new(0);
    let mut read = || {
        assert_eq!(thread::current().id(), here);
        clock.pass(takes(count.get()));
        count.set(count.get() + 1);
        reads(count.get() - 1)
    };
    let stop = Stop::new();
    let decided = with_asking(&clock, &stop, &event, |asking| {
        asking.decide(decision(limit), Some(&mut read))
    });
    assert!(!stop.is_set());
    (decided, events.take(), clock.monotonic() - start)
}

fn read(_: usize) -> Result<Data, Error> {
    Ok(Data::Status(Arc::default()))
}

/// Whether both have the same times, but for what floats lose.
fn same_times(events: &[(f64, bool)], expected: &[(f64, bool)]) -> bool {
    let near = |(a, b): (&(f64, bool), &(f64, bool))| (a.0 - b.0).abs() < 1e-6 && a.1 == b.1;
    events.len() == expected.len() && events.iter().zip(expected).all(near)
}

/// E03-REQ-52 to 52.2, 62.
#[test]
fn a_decision_reads() {
    let started = std::time::Instant::now();
    let good = |times: &[f64]| times.iter().map(|&at| (at, false)).collect::<Vec<_>>();
    // 5 s, and the last reading ends after the answer
    let (decided_, events, end) = decided(None, 5.2, |_| 0.4, read);
    assert!(
        same_times(&events, &good(&[1.0, 2.0, 3.0, 4.0, 5.0])),
        "{events:?}"
    );
    assert_eq!(decided_, Decided::Button(1));
    assert!((end - 5.4).abs() < 1e-6, "{end}");
    // a first one of 3 s: the second one is late, and goes at once
    let first = |n: usize| if n == 0 { 3.0 } else { 0.0 };
    let (decided_, events, end) = decided(None, 8.2, first, read);
    let expected = good(&[1.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    assert!(same_times(&events, &expected), "{events:?}");
    assert_eq!(decided_, Decided::Button(1));
    assert!((end - 8.2).abs() < 1e-6, "{end}");
    // one that fails, and the decision goes on
    let fails = |n: usize| {
        if n == 1 {
            Err(Error::AirOS("no answer".to_owned()))
        } else {
            read(n)
        }
    };
    let (decided_, events, _) = decided(None, 3.5, |_| 0.1, fails);
    let expected = [(1.0, false), (2.0, true), (3.0, false)];
    assert!(same_times(&events, &expected), "{events:?}");
    assert_eq!(decided_, Decided::Button(1));
    // (answered before the first one)
    let (decided_, events, _) = decided(None, 0.9, |_| 0.1, read);
    assert_eq!((decided_, events.len()), (Decided::Button(1), 0));
    // (17 s of the test's `Clock`)
    assert!(
        started.elapsed().as_secs() < 8,
        "it waited for real seconds"
    );
}

/// E03-REQ-52.3, 62: at its limit, also while it reads; and an answer in time wins.
#[test]
fn a_decision_ends() {
    let forever = f64::INFINITY;
    let (decided_, events, end) = decided(Some(10.0), forever, |_| 0.4, read);
    assert_eq!((decided_, events.len()), (Decided::TimedOut, 9));
    assert!((end - 10.0).abs() < 1e-6, "{end}");
    let (decided_, events, end) = decided(Some(10.0), forever, |_| 30.0, read);
    assert_eq!((decided_, events.len()), (Decided::TimedOut, 1));
    assert!((end - 31.0).abs() < 1e-6, "{end}");
    let (decided_, _, _) = decided(Some(10.0), 9.9, |_| 0.4, read);
    assert_eq!(decided_, Decided::Button(1));
    // Answered while a reading goes on past the limit: what counts is when.
    for (at, expected) in [(5.0, Decided::Button(1)), (15.0, Decided::TimedOut)] {
        let (decided_, events, end) = decided(Some(10.0), at, |_| 30.0, read);
        assert_eq!((decided_, events.len()), (expected, 1), "at {at}");
        assert!((end - 31.0).abs() < 1e-6, "{end}");
    }

    // With no reading. The answer that comes later, and the interface that drops it, stop nothing.
    let (clock, stop) = (Arc::<Hands>::default(), Stop::new());
    let late: RefCell<Vec<Reply<usize>>> = RefCell::default();
    let takes = |what: What| {
        if let What::Question(Question::Decide(asked, reply)) = what {
            assert_eq!(asked.limit, Some(10.0));
            late.borrow_mut().push(reply);
        }
        true
    };
    for _ in 0..2 {
        let start = clock.monotonic();
        let decided = with_asking(&clock, &stop, &takes, |asking| {
            asking.decide(decision(Some(10.0)), None)
        });
        assert_eq!(decided, Decided::TimedOut);
        assert!((clock.monotonic() - start - 10.0).abs() < 1e-6);
    }
    late.borrow_mut().remove(0).give(0);
    drop(late.take());
    assert!(!stop.is_set());
}

/// One of `Prompt`'s calls, and what it gives as a text.
type Call<'a> = &'a dyn Fn(&Asking<'_>) -> String;

/// E03-REQ-53, 53.1: each call open when the interface goes, and when its command's `Stop` is set; and
/// each call made after that.
#[test]
fn each_call_is_cancelled() {
    /// How the command is left, two seconds after the question.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum How {
        /// What the interface had of the question is dropped.
        Dropped,
        Stopped,
        /// The interface was not there for the question.
        Nobody,
    }
    let calls: [(&str, Call<'_>); 5] = [
        ("None", &|a| format!("{:?}", a.choose(choice()))),
        ("None", &|a| {
            format!(
                "{:?}",
                given(a.fill(form(vec![text_field("a")]), &mut no_check))
            )
        }),
        ("Cancelled", &|a| {
            format!("{:?}", a.decide(decision(None), None))
        }),
        ("()", &|a| format!("{:?}", a.tell(notice()))),
        ("false", &|a| a.progress(progress(true)).to_string()),
    ];
    for how in [How::Dropped, How::Stopped, How::Nobody] {
        for (expected, call) in calls {
            let is_progress = expected == "false";
            let clock = Arc::<Hands>::default();
            let stop = Stop::new();
            let count = Cell::new(0);
            let takes = |what: What| {
                count.set(count.get() + 1);
                let held = Arc::new(Mutex::new(Some(what)));
                match how {
                    How::Nobody => return false,
                    // (a progress is no question: nothing is open)
                    How::Dropped | How::Stopped if is_progress => stop.set(),
                    How::Dropped => clock.after(2.0, move || drop(locked(&held).take())),
                    How::Stopped => {
                        let stop = stop.clone();
                        clock.after(2.0, move || stop.set());
                        // (the interface still has it)
                        clock.after(60.0, move || drop(locked(&held).take()));
                    }
                }
                true
            };
            let said = with_asking(&clock, &stop, &takes, call);
            assert_eq!(said, expected, "{how:?}");
            let waited = if how == How::Nobody || is_progress {
                0.0
            } else {
                2.0
            };
            assert_eq!(clock.monotonic(), waited, "{how:?} {expected}");
            assert!(stop.is_set());
            // (and the next one, at once and with no event)
            assert_eq!(count.get(), 1);
            assert_eq!(with_asking(&clock, &stop, &takes, call), expected);
            assert_eq!((count.get(), clock.monotonic()), (1, waited));
        }
    }

    // An answer that comes with the stop is no answer.
    let (clock, stop) = (Arc::<Hands>::default(), Stop::new());
    let takes = |what: What| {
        if let What::Question(Question::Choose(_, reply)) = what {
            reply.give(1);
            stop.set();
        }
        true
    };
    let chosen = with_asking(&clock, &stop, &takes, |asking| asking.choose(choice()));
    assert_eq!(chosen, None);
}

/// AD-50: what the interface keeps of a command stops it, when it says so and when it is dropped.
#[test]
fn a_command_that_is_left_stops() {
    let (order, kept) = Order::new(3, Command::Disconnect);
    assert_eq!((order.number, kept.number), (3, 3));
    assert!(!order.stop.is_set());
    kept.stop();
    assert!(order.stop.is_set());
    let (order, kept) = Order::new(4, Command::Disconnect);
    drop(kept);
    assert!(order.stop.is_set());
}

/// E03-REQ-47.5: what can hold a password has no `Debug`. With one, `hidden` could be either trait's,
/// and this does not compile.
#[test]
fn no_secret_can_be_shown() {
    trait Hidden<A> {
        fn hidden() {}
    }
    struct Shown;
    impl<T: ?Sized> Hidden<()> for T {}
    impl<T: ?Sized + std::fmt::Debug> Hidden<Shown> for T {}
    macro_rules! hidden {
        ($($secret:ty),+) => { $(<$secret as Hidden<_>>::hidden();)+ };
    }
    hidden!(
        Command, Connect, Order, Event, What, Question, Filled, Held, Kind, Field, Form, Session,
        Tools, SpeedTest, Notice, Snapshot
    );
    hidden!(Reply<Filled>, Asking<'_>);
}
