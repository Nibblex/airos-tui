//! What the tests of the interface's loop share (E03-REQ-84 to 95): a window whose keys are the test's
//! and that counts its drawings, a clock that moves only when the test says so, a section that writes
//! down what it gets, and a session's thread whose commands do what the test tells them.
//!
//! The helpers return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use airos_tui::app::link::Starts;
use airos_tui::app::run::Window;
use airos_tui::app::section::{Act, Came, Gives, Owner, Section};
use airos_tui::app::state::{App, Over};
use airos_tui::ui::text::put;
use airos_tui::ui::theme::{Look, Part};
use airos_tui::ui::widget::{Draw, Hint, plain, written};
use airos_tui_core_config::port::config::Flavor;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{self, Command, Connect, Connected, End, Tool, What};
use airos_tui_flows::live::{Data, Reading};
use airos_tui_flows::runner::start_with;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::data::DataDir;
use airos_tui_io::settings::colors;
use airos_tui_testing::Scratch;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent};
use ratatui::layout::{Position, Rect};

use crate::screens::{DARK, Drawn, checked, key};

pub type R<T> = Result<T, String>;

/// The longest that a test waits for another thread.
pub const PATIENT: Duration = Duration::from_secs(30);

pub fn locked<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn told<T, E: std::fmt::Display>(result: Result<T, E>) -> R<T> {
    result.map_err(|error| error.to_string())
}

// -- the clock -----------------------------------------------------------------------------------

/// A clock that moves only when the test says so. A sleep waits for that, or for its flag.
#[derive(Default)]
pub struct Hours {
    time: Mutex<f64>,
    sleeps: AtomicUsize,
}

impl Hours {
    /// Those seconds go by.
    pub fn pass(&self, seconds: f64) {
        *locked(&self.time) += seconds;
    }

    /// How many sleeps started.
    pub fn sleeps(&self) -> usize {
        self.sleeps.load(Ordering::SeqCst)
    }
}

impl Clock for Hours {
    fn now(&self) -> f64 {
        -self.monotonic()
    }

    fn monotonic(&self) -> f64 {
        *locked(&self.time)
    }

    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        let until = self.monotonic() + seconds;
        self.sleeps.fetch_add(1, Ordering::SeqCst);
        while !stop.is_set() && self.monotonic() < until {
            thread::sleep(Duration::from_millis(1));
        }
        stop.is_set()
    }
}

// -- the window ----------------------------------------------------------------------------------

/// The window of a test: the keys that it still has to read, one for each wait.
pub struct Keys {
    terminal: Terminal<TestBackend>,
    pub keys: VecDeque<Event>,
    pub waits: Vec<Duration>,
    pub drawings: usize,
}

impl Keys {
    pub fn new(size: (u16, u16)) -> Self {
        let Ok(terminal) = Terminal::new(TestBackend::new(size.0, size.1));
        Self {
            terminal,
            keys: VecDeque::new(),
            waits: Vec::new(),
            drawings: 0,
        }
    }
}

impl Window for Keys {
    fn wait(&mut self, longest: Duration) -> io::Result<Option<Event>> {
        self.waits.push(longest);
        let next = self.keys.pop_front();
        if let Some(Event::Resize(width, height)) = next {
            self.terminal.backend_mut().resize(width, height);
        }
        Ok(next)
    }

    fn draw(&mut self, draws: &mut dyn FnMut(&mut ratatui::Frame<'_>)) -> io::Result<()> {
        let Ok(_) = self.terminal.draw(|screen| draws(screen));
        self.drawings += 1;
        Ok(())
    }
}

// -- what stands in the interface ----------------------------------------------------------------

/// The command that a section sends as it is entered.
type Enters = fn() -> Command;

/// The sections of a session, by their names. The first one, which is entered as there is a session,
/// sends nothing.
const SECTIONS: [(&str, Option<Enters>); 7] = [
    ("Quiet", None),
    ("Status", Some(|| Command::Enter(channel::Section::Status))),
    ("Graphs", Some(|| Command::Enter(channel::Section::Graphs))),
    (
        "Alignment",
        Some(|| Command::Enter(channel::Section::Alignment)),
    ),
    (
        "airView",
        Some(|| Command::Enter(channel::Section::AirView)),
    ),
    ("Survey", Some(|| Command::Run(Tool::SiteSurvey))),
    ("Ping", Some(|| Command::Run(Tool::Ping))),
];

pub const QUIET: usize = 0;
pub const STATUS: usize = 1;
pub const GRAPHS: usize = 2;
pub const ALIGNMENT: usize = 3;
pub const SURVEY: usize = 5;
pub const PING: usize = 6;

/// The name of what there is with no session.
pub const START: &str = "No session";

/// What the sections of a test got, and what they do.
#[derive(Default)]
pub struct Seen {
    /// What each one took, as a line.
    pub got: Vec<String>,
    /// What else happened to them: entered, left, and given what is no command's own.
    pub told: Vec<String>,
    /// Whose panels were asked for.
    pub panels: Vec<String>,
    /// What F1 sends.
    pub next: VecDeque<Command>,
    /// What `Switch` connects with, but for its address.
    pub to: Option<Connect>,
    /// How many searches F3 did.
    pub searches: usize,
    /// Whether they count their seconds.
    pub counts: bool,
    /// What happens as the next event reaches a section, before it is taken.
    pub meanwhile: Option<Box<dyn FnOnce()>>,
    /// Where they panic: "key", "event", "tick" or "drawing", each once, in their order. A "drawn" first is
    /// one that goes well.
    pub panics: VecDeque<&'static str>,
    /// How many drawings go well after F8, which draws once itself.
    pub skips: usize,
    /// Whether every drawing panics.
    pub never_draws: bool,
    /// What comes to the section by itself, at the next turn.
    pub came: Option<Came>,
    /// The section that wants the panel's columns.
    pub hides: Option<&'static str>,
    /// Whether they have nothing to show once their command ended.
    pub is_over: bool,
}

pub type Shared = Rc<RefCell<Seen>>;

/// Gives the sections of a test.
pub struct Stands(pub Shared);

impl Stands {
    fn stand(&self, name: &'static str, enters: Option<fn() -> Command>) -> Box<dyn Section> {
        Box::new(Stand {
            seen: Rc::clone(&self.0),
            name,
            enters,
            letters: String::new(),
            counts: None,
        })
    }
}

impl Owner for Stands {
    fn start(&mut self) -> Box<dyn Section> {
        self.stand(START, None)
    }

    fn panel(&mut self, of: Option<&Connected>) -> Vec<Vec<String>> {
        let of = of.map_or("nobody", |of| &of.name);
        self.0.borrow_mut().panels.push(of.to_owned());
        let names = |sections: &[(&str, _)]| {
            let names = sections.iter().map(|(name, _)| (*name).to_owned());
            names.collect()
        };
        vec![names(&SECTIONS[..5]), names(&SECTIONS[5..])]
    }

    fn section(&mut self, at: usize) -> Box<dyn Section> {
        let (name, enters) = SECTIONS.get(at).copied().unwrap_or(("None", None));
        self.stand(name, enters)
    }

    fn connect_to(&mut self, address: &str) -> Connect {
        let to = self.0.borrow().to.clone();
        let mut to = to.unwrap_or_else(|| connect(address, &DataDir::at("/nonexistent")));
        address.clone_into(&mut to.target);
        to
    }

    fn connected(&mut self, to: &Connected) {
        let line = format!("connected {} {}", to.name, to.user);
        self.0.borrow_mut().told.push(line);
    }

    fn refused(&mut self) {
        self.0.borrow_mut().told.push("refused".to_owned());
    }
}

/// An antenna as its `Connected` says it.
pub fn tower() -> Connected {
    Connected {
        name: "Tower".to_owned(),
        model: "NanoBeam".to_owned(),
        firmware: "v8.7.19".to_owned(),
        address: "http://192.0.2.1".to_owned(),
        user: "ubnt".to_owned(),
        flavor: Flavor::V8,
        is_ap: true,
        airview: Some(true),
    }
}

/// What connecting to `target` takes, for flows that look at nothing else.
pub fn connect(target: &str, data: &DataDir) -> Connect {
    Connect {
        target: target.to_owned(),
        user: None,
        password: None,
        suggested: "ubnt".to_owned(),
        scheme: None,
        user_agent: "airos-tui/0".to_owned(),
        data: data.clone(),
    }
}

/// A section of a test. A letter is written in it, F1 sends the next command, F2 stops it, F3 does a
/// search, F4 leaves the program, and Esc goes back. F5 panics; so does the next event after F7, a
/// drawing after F8, and each one after F9: the last three write their number.
struct Stand {
    seen: Shared,
    name: &'static str,
    enters: Option<fn() -> Command>,
    letters: String,
    /// When it started to count, and the seconds since then.
    counts: Option<(f64, u64)>,
}

impl Stand {
    fn tells(&self, what: &str) {
        let line = format!("{}: {what}", self.name);
        self.seen.borrow_mut().told.push(line);
    }

    /// Panics, if it is what comes next.
    fn slips(&self, at: &str) {
        let mut seen = self.seen.borrow_mut();
        let next = seen.panics.front().copied();
        let slips = next == Some(at);
        if slips || (at == "drawing" && next == Some("drawn")) {
            seen.panics.pop_front();
        }
        let slips = slips || (at == "drawing" && seen.never_draws);
        drop(seen);
        assert!(!slips, "made-up trouble at a {at}");
    }
}

impl Draw for Stand {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        let seconds = self.counts.map_or(0, |(_, seconds)| seconds);
        let mut lines = vec![
            format!("[{}] t={seconds}", self.name),
            format!("<{}>", self.letters),
        ];
        {
            let seen = self.seen.borrow();
            let last = seen.got.len().saturating_sub(5);
            lines.extend(seen.got[last..].iter().cloned());
        }
        for (line, y) in lines.iter().zip(area.top()..area.bottom()) {
            let at = (area.x, y);
            put(buf, at, line, area.width, look.style(Part::Plain), look);
        }
        self.slips("drawing"); // (half way)
        None
    }
}

impl Section for Stand {
    fn enter(&mut self) -> Option<Command> {
        self.tells("entered");
        self.enters.map(|command| command())
    }

    fn hides_panel(&self) -> bool {
        self.seen.borrow().hides == Some(self.name)
    }

    fn is_over(&self) -> bool {
        self.seen.borrow().is_over
    }

    fn leaves(&mut self) {
        self.tells("left");
    }

    fn key(&mut self, event: &KeyEvent) -> Act {
        self.slips("key");
        if let Some(letter) = written(event) {
            self.letters.push(letter);
            return Act::Going;
        }
        match plain(event) {
            Some(KeyCode::Esc) => Act::Back,
            Some(KeyCode::F(1)) => {
                let next = self.seen.borrow_mut().next.pop_front();
                next.map_or(Act::Ignored, Act::Runs)
            }
            Some(KeyCode::F(2)) => Act::Stops,
            Some(KeyCode::F(3)) => {
                let seen = Rc::clone(&self.seen);
                Act::Searches(Box::new(move || seen.borrow_mut().searches += 1))
            }
            Some(KeyCode::F(4)) => Act::Leaves,
            Some(KeyCode::F(5)) => {
                self.seen.borrow_mut().panics.push_front("key");
                self.slips("key");
                Act::Ignored
            }
            Some(KeyCode::F(n @ 7..=9)) => {
                let mut seen = self.seen.borrow_mut();
                match n {
                    7 => seen.panics.push_back("event"),
                    8 => {
                        let drawn = 1 + seen.skips;
                        seen.panics.extend(vec!["drawn"; drawn]);
                        seen.panics.push_back("drawing");
                    }
                    _ => seen.never_draws = true,
                }
                self.letters.push(char::from(b'0' + n));
                Act::Going
            }
            _ => Act::Ignored,
        }
    }

    fn takes(&mut self, gives: Gives) {
        match gives {
            Gives::Snapshot(snapshot) => return self.tells(&format!("snapshot {}", snapshot.when)),
            Gives::Asked => return self.tells("asked"),
            Gives::Answered => return self.tells("answered"),
            _ => {}
        }
        let meanwhile = self.seen.borrow_mut().meanwhile.take();
        if let Some(meanwhile) = meanwhile {
            meanwhile();
        }
        self.slips("event");
        let line = match gives {
            Gives::Reading(reading) => format!("reading {}", reading.when),
            Gives::Failure(failure) => format!("failure {}", failure.error),
            Gives::Over => "over".to_owned(),
            Gives::Data(Data::AccessPoints(found)) => format!("access points {}", found.len()),
            Gives::Data(_) => "data".to_owned(),
            Gives::Ended(end) => format!("ended {end:?}"),
            Gives::Snapshot(_) | Gives::Asked | Gives::Answered => return, // (above)
        };
        self.seen.borrow_mut().got.push(line);
    }

    fn hints(&self) -> Vec<Hint> {
        vec![Hint::new("F6", format!("keys of {}", self.name))]
    }

    fn help(&self) -> String {
        format!("The help of {}.", self.name)
    }

    fn tick(&mut self, now: f64) -> bool {
        self.slips("tick");
        if !self.seen.borrow().counts {
            return false;
        }
        let (since, before) = self.counts.unwrap_or((now, 0));
        let seconds = (now - since).max(0.0) as u64;
        self.counts = Some((since, seconds));
        seconds != before
    }

    fn came(&mut self) -> Option<Came> {
        self.seen.borrow_mut().came.take()
    }
}

// -- the flows -----------------------------------------------------------------------------------

/// What the command under way does next, on its thread: how it ends, if it does.
type Step = Box<dyn FnOnce(&Asking<'_>) -> Option<End> + Send>;

/// The session's threads of a test: each command does the steps that the test gives, until one ends
/// it.
pub struct Flows {
    clock: Arc<Hours>,
    steps: Sender<Step>,
    taken: Arc<Mutex<Receiver<Step>>>,
    /// The commands that ran, by their names, in their order.
    ran: Arc<Mutex<Vec<String>>>,
    /// What each `Connect` of them took.
    tos: Arc<Mutex<Vec<Connect>>>,
    /// How many threads started.
    started: Arc<AtomicUsize>,
    /// How many there are.
    alive: Arc<AtomicUsize>,
}

/// One of the threads, while it is there.
struct Alive(Arc<AtomicUsize>);

impl Alive {
    fn new(alive: &Arc<AtomicUsize>) -> Self {
        alive.fetch_add(1, Ordering::SeqCst);
        Self(Arc::clone(alive))
    }
}

impl Drop for Alive {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Flows {
    pub fn new(clock: &Arc<Hours>) -> Self {
        let (steps, taken) = channel();
        Self {
            clock: Arc::clone(clock),
            steps,
            taken: Arc::new(Mutex::new(taken)),
            ran: Arc::default(),
            tos: Arc::default(),
            started: Arc::default(),
            alive: Arc::default(),
        }
    }

    /// What the interface starts them with.
    pub fn starts(&self) -> Starts {
        let clock = Arc::clone(&self.clock);
        let (taken, ran) = (Arc::clone(&self.taken), Arc::clone(&self.ran));
        let tos = Arc::clone(&self.tos);
        let (started, alive) = (Arc::clone(&self.started), Arc::clone(&self.alive));
        Box::new(move || {
            started.fetch_add(1, Ordering::SeqCst);
            let (taken, ran, alive) = (Arc::clone(&taken), Arc::clone(&ran), Alive::new(&alive));
            let tos = Arc::clone(&tos);
            start_with(clock.clone(), move |command, _, asking| {
                let _alive = &alive;
                if let Command::Connect(to) = &command {
                    locked(&tos).push(to.clone());
                }
                locked(&ran).push(name(&command));
                loop {
                    let step = locked(&taken).recv();
                    let Ok(step) = step else {
                        return End::NotConnected; // (the test is over)
                    };
                    if let Some(end) = step(asking) {
                        return end;
                    }
                }
            })
        })
    }

    pub fn ran(&self) -> Vec<String> {
        locked(&self.ran).clone()
    }

    /// What the last `Connect` that ran took.
    pub fn to(&self) -> R<Connect> {
        let last = locked(&self.tos).last().cloned();
        last.ok_or_else(|| "nothing connected".to_owned())
    }

    pub fn started(&self) -> usize {
        self.started.load(Ordering::SeqCst)
    }

    /// How many threads there are now.
    pub fn alive(&self) -> usize {
        self.alive.load(Ordering::SeqCst)
    }

    /// The command under way does that: what it sent is there once this returns.
    pub fn does(&self, does: impl FnOnce(&Asking<'_>) + Send + 'static) -> R<()> {
        let (says, did) = channel();
        let step = move |asking: &Asking<'_>| {
            does(asking);
            let _ = says.send(());
            None
        };
        told(self.steps.send(Box::new(step)))?;
        told(did.recv_timeout(PATIENT))
    }

    /// It sends that.
    pub fn sends(&self, what: What) -> R<()> {
        self.does(move |asking| asking.send(what))
    }

    /// It gives a reading of that time.
    pub fn reads(&self, when: f64) -> R<()> {
        self.sends(What::Reading(reading(when)))
    }

    /// It asks something, which is there once this returns; what it was answered comes where this says.
    pub fn asks<T: Send + 'static>(
        &self,
        asks: impl FnOnce(&Asking<'_>) -> T + Send + 'static,
    ) -> R<Receiver<T>> {
        let (says, answer) = channel();
        let before = self.clock.sleeps();
        let step = move |asking: &Asking<'_>| {
            let _ = says.send(asks(asking));
            None
        };
        told(self.steps.send(Box::new(step)))?;
        patiently("a question", || self.clock.sleeps() > before)?;
        Ok(answer)
    }

    /// The command under way ends so.
    pub fn ends(&self, end: End) -> R<()> {
        self.ends_with(|_| end)
    }

    /// It ends as that gives, once what it was asked is answered.
    pub fn ends_with(&self, ends: impl FnOnce(&Asking<'_>) -> End + Send + 'static) -> R<()> {
        told(self.steps.send(Box::new(|asking| Some(ends(asking)))))
    }

    /// The command under way panics.
    pub fn panics(&self) -> R<()> {
        self.ends_with(|_| std::panic::resume_unwind(Box::new("made-up trouble of a command")))
    }
}

/// A reading with nothing in it but its time.
pub fn reading(when: f64) -> Reading {
    Reading {
        data: Data::Devices(Vec::new()),
        when,
    }
}

fn name(command: &Command) -> String {
    match command {
        Command::Connect(to) => format!("connect {}", to.target),
        Command::Enter(section) => format!("enter {section:?}"),
        Command::Run(tool) => format!("run {tool:?}"),
        Command::SwitchTo(address) => format!("switch {address}"),
        Command::Disconnect => "disconnect".to_owned(),
    }
}

/// Waits until `done`, while other threads go on.
pub fn patiently(what: &str, mut done: impl FnMut() -> bool) -> R<()> {
    let until = Instant::now() + PATIENT;
    while !done() {
        if Instant::now() > until {
            return Err(format!("{what} never came"));
        }
        thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

// -- the interface -------------------------------------------------------------------------------

/// An interface, with its window and what its sections got.
pub struct Bench {
    pub app: App,
    pub window: Keys,
    pub seen: Shared,
    pub data: DataDir,
    look: Look,
    _scratch: Scratch,
}

/// What gives the sections of a bench: it may write in the Data folder first.
pub type Owns<'a> = &'a dyn Fn(&Shared, &DataDir) -> R<Box<dyn Owner>>;

impl Bench {
    /// With the sections of a test. `starts` gives what starts its session's threads, with that Data
    /// folder.
    pub fn new(
        name: &str,
        starts: impl FnOnce(&DataDir) -> Starts,
        clock: Arc<dyn Clock>,
    ) -> R<Self> {
        let stands: Owns<'_> = &|seen, _| Ok(Box::new(Stands(Rc::clone(seen))));
        Self::with(name, starts, clock, ((98, 30), DARK), stands)
    }

    /// With those that `owner` gives, in a window of that size and look.
    pub fn with(
        name: &str,
        starts: impl FnOnce(&DataDir) -> Starts,
        clock: Arc<dyn Clock>,
        (size, look): ((u16, u16), Look),
        owner: Owns<'_>,
    ) -> R<Self> {
        static LAST: AtomicUsize = AtomicUsize::new(0);
        let n = LAST.fetch_add(1, Ordering::SeqCst);
        let scratch = Scratch::new(&format!("{name}-{n}"))?;
        let data = DataDir::at(scratch.path("airos-tui"));
        let seen = Shared::default();
        let owner = owner(&seen, &data)?;
        Ok(Self {
            app: App::new(owner, starts(&data), clock, look, data.clone()),
            window: Keys::new(size),
            seen,
            data,
            look,
            _scratch: scratch,
        })
    }

    /// One turn of its loop.
    pub fn turn(&mut self) -> R<Option<Over>> {
        told(self.app.turn(&mut self.window))
    }

    /// A key, and its turn.
    pub fn press(&mut self, code: KeyCode) -> R<Option<Over>> {
        self.hears(Event::Key(key(code)))
    }

    /// Several keys, one in each turn.
    pub fn presses(&mut self, codes: &[KeyCode]) -> R<()> {
        codes
            .iter()
            .try_for_each(|code| self.press(*code).map(|_| ()))
    }

    /// Each character of `text`, as it is typed.
    pub fn types(&mut self, text: &str) -> R<()> {
        text.chars()
            .try_for_each(|c| self.press(KeyCode::Char(c)).map(|_| ()))
    }

    pub fn hears(&mut self, event: Event) -> R<Option<Over>> {
        self.window.keys.push_back(event);
        self.turn()
    }

    /// Turns until `done`, while other threads go on.
    pub fn until(&mut self, what: &str, mut done: impl FnMut(&Self) -> bool) -> R<()> {
        let until = Instant::now() + PATIENT;
        while !done(self) {
            if Instant::now() > until {
                let rows = self.shown().rows().join("\n");
                return Err(format!("{what} never came:\n{rows}"));
            }
            self.turn()?;
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }

    /// Turns until that text is in the window, or until it is not.
    pub fn until_shown(&mut self, text: &str, shown: bool) -> R<()> {
        self.until(text, |bench| bench.shown().has(text) == shown)
    }

    /// Turns until it is over.
    pub fn until_over(&mut self) -> R<Over> {
        let until = Instant::now() + PATIENT;
        loop {
            if let Some(over) = self.turn()? {
                return Ok(over);
            }
            if Instant::now() > until {
                return Err(format!("it goes on:\n{}", self.shown().rows().join("\n")));
            }
            thread::sleep(Duration::from_millis(1));
        }
    }

    /// The window, as it was last drawn, and how many drawings there were since the last time.
    pub fn drawn(&mut self) -> usize {
        std::mem::take(&mut self.window.drawings)
    }

    pub fn shown(&self) -> Drawn {
        let backend = self.window.terminal.backend();
        Drawn {
            buffer: backend.buffer().clone(),
            cursor: None,
            look: self.look(),
        }
    }

    /// The window, with each symbol and each background checked (E03-REQ-79).
    pub fn checked(&self) -> Drawn {
        let shown = self.shown();
        checked(&shown.buffer, &shown.look);
        shown
    }

    /// Its look, with the colors that it was changed to.
    fn look(&self) -> Look {
        let kept = std::fs::read_to_string(self.data.path().join("settings.json"));
        let changed = kept.is_ok_and(|kept| kept.contains("colors"));
        let colors = changed.then(|| colors(&self.data));
        Look {
            colors: colors.unwrap_or(self.look.colors),
            ..self.look
        }
    }

    /// Turns until no session's thread is there: what it gave was taken, and there is what there is with no
    /// session.
    pub fn until_idle(&mut self) -> R<()> {
        self.until("its end", |bench| !bench.app.is_busy())
    }

    /// The last row: the keys that do something now.
    pub fn keys(&self) -> String {
        let rows = self.shown().rows();
        rows.last().cloned().unwrap_or_default()
    }

    /// What happened to its sections since the last time.
    pub fn told(&self) -> Vec<String> {
        std::mem::take(&mut self.seen.borrow_mut().told)
    }

    pub fn got(&self) -> Vec<String> {
        self.seen.borrow().got.clone()
    }

    /// F1, with that command.
    pub fn runs(&mut self, command: Command) -> R<Option<Over>> {
        self.seen.borrow_mut().next.push_back(command);
        self.press(KeyCode::F(1))
    }

    /// Connects, on `flows`, and goes to the panel.
    pub fn connects(&mut self, flows: &Flows) -> R<()> {
        let to = connect("192.0.2.1", &self.data);
        self.runs(Command::Connect(to))?;
        flows.ends(End::Stay)?;
        self.arrives()
    }

    /// Turns until there is a session, whose first section it leaves for the panel.
    pub fn arrives(&mut self) -> R<()> {
        self.until("a session", |bench| bench.app.is_connected())?;
        self.press(KeyCode::Esc).map(|_| ())
    }

    /// From the panel, to the section at that place, and enters it.
    pub fn enters(&mut self, section: usize) -> R<()> {
        for _ in 0..SECTIONS.len() {
            self.press(KeyCode::Up)?;
        }
        for _ in 0..section {
            self.press(KeyCode::Down)?;
        }
        self.press(KeyCode::Enter)?;
        Ok(())
    }
}

/// An interface on `Flows`.
pub struct Loop {
    pub bench: Bench,
    pub flows: Flows,
    pub clock: Arc<Hours>,
}

impl Loop {
    pub fn new(name: &str) -> R<Self> {
        let clock = Arc::<Hours>::default();
        let flows = Flows::new(&clock);
        let bench = Bench::new(name, |_| flows.starts(), clock.clone())?;
        Ok(Self {
            bench,
            flows,
            clock,
        })
    }

    /// Connected, the focus in the panel.
    pub fn connected(name: &str) -> R<Self> {
        let mut new = Self::new(name)?;
        new.bench.connects(&new.flows)?;
        Ok(new)
    }

    /// In a section, whose command is under way.
    pub fn within(name: &str, section: usize) -> R<Self> {
        let mut new = Self::connected(name)?;
        new.enters(section)?;
        Ok(new)
    }

    pub fn enters(&mut self, section: usize) -> R<()> {
        let before = self.flows.ran().len();
        self.bench.enters(section)?;
        patiently("a command", || self.flows.ran().len() > before)?;
        self.bench.drawn();
        Ok(())
    }

    /// Whether `text` is in the window.
    pub fn has(&self, text: &str) -> bool {
        self.bench.shown().has(text)
    }
}
