//! What the tests of the flows share, beside the webs of `airos-tui-io`'s: a `Clock` that goes by at
//! once, with what the user does at each time; a web of written answers, by page; and the interface
//! of a connection, which writes in one log, in their order, the requests that the web got, what the
//! flow asked and told, and the changes of `recent.json`.
//!
//! Every user, password and session here is made up. The helpers return errors rather than panic:
//! clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{
    Command, Connect, Connected, Event, Filled, Given, Order, Question, Snapshot, What,
};
use airos_tui_flows::prompt::{Decision, Form, Held, Kind, Problem, Progress};
use airos_tui_flows::session::Session;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::recent::RECENT_FILE;
use serde_json::{Value, json};

use crate::common::{PATIENT, R, Web, header_of, page, path_of};

pub fn locked<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the user does at a time.
type Act = Box<dyn FnOnce() + Send>;

/// A clock that waits for nothing: a sleep moves it, and does on its way what the user does meanwhile.
/// Its `now` goes back, as a computer's may.
#[derive(Default)]
pub struct Hands {
    time: Mutex<f64>,
    acts: Mutex<Vec<(f64, Act)>>,
}

impl Hands {
    /// The user does that `seconds` from now.
    pub fn after(&self, seconds: f64, act: impl FnOnce() + Send + 'static) {
        let at = self.monotonic() + seconds;
        locked(&self.acts).push((at, Box::new(act)));
    }

    /// Those seconds go by, with nothing to end them.
    pub fn pass(&self, seconds: f64) {
        self.sleep(seconds, &Stop::new());
    }

    /// The first thing that the user does by `until`, and when.
    fn next(&self, until: f64) -> Option<(f64, Act)> {
        let mut acts = locked(&self.acts);
        let due = acts.iter().enumerate().filter(|(_, (at, _))| *at <= until);
        let first = due.min_by(|(_, (a, _)), (_, (b, _))| a.total_cmp(b));
        let first = first.map(|(i, _)| i)?;
        Some(acts.remove(first))
    }
}

impl Clock for Hands {
    fn now(&self) -> f64 {
        -self.monotonic()
    }

    fn monotonic(&self) -> f64 {
        *locked(&self.time)
    }

    /// One with no end, where the user does nothing more, ends as if its flag were set: the flow would
    /// wait for ever.
    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        let until = self.monotonic() + seconds.max(0.0);
        while !stop.is_set() {
            let Some((at, act)) = self.next(until) else {
                if until.is_finite() {
                    *locked(&self.time) = until;
                } else {
                    stop.set();
                }
                break;
            };
            *locked(&self.time) = at.max(self.monotonic());
            act();
        }
        stop.is_set()
    }
}

/// What happened, in its order: each entry is a list, and its first text says what it is.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<Vec<Value>>>);

impl Log {
    pub fn add(&self, entry: Value) {
        locked(&self.0).push(entry);
    }

    /// What it has since the last time.
    pub fn take(&self) -> Vec<Value> {
        std::mem::take(&mut locked(&self.0))
    }

    pub fn len(&self) -> usize {
        locked(&self.0).len()
    }
}

/// The entries of that kind.
pub fn only<'a>(log: &'a [Value], kind: &str) -> Vec<&'a Value> {
    log.iter().filter(|entry| entry[0] == kind).collect()
}

/// A request of the log as its method and its path: `GET /status.cgi`.
pub fn asked(entry: &Value) -> &str {
    let request = entry[1].as_str().filter(|_| entry[0] == "request");
    let line = request.and_then(|request| request.split(" HTTP/").next());
    line.unwrap_or_default()
}

/// The requests of a log, by their methods and their paths.
pub fn requests(log: &[Value]) -> Vec<&str> {
    let requests = log.iter().map(asked);
    requests.filter(|asked| !asked.is_empty()).collect()
}

/// No answer at all: the web closes the connection.
pub const NONE: &[u8] = b"";

pub fn ok(body: impl AsRef<[u8]>) -> Vec<u8> {
    page(200, "", body)
}

/// An answer with that status and nothing else.
pub fn page_of(status: u16) -> Vec<u8> {
    page(status, "", "")
}

pub fn to(status: u16, location: &str) -> Vec<u8> {
    page(status, &format!("Location: {location}\r\n"), "")
}

/// JSON nested deeper than Python reads it.
pub fn too_deep() -> Vec<u8> {
    ok("[".repeat(1_001))
}

/// The answers of a web, by the method and the path of the request, without its query: the first
/// request of a page gets its first answer, and those after the last one, the last.
#[derive(Clone, Default)]
pub struct Site(HashMap<&'static str, Vec<Vec<u8>>>);

pub const FIRMWARE: &str = "WA.ar934x.v8.7.19.48279.250811.0636";
/// The user and the password that the tests log in with.
pub const USER: [&str; 2] = ["ubnt", "made-up-password"];

/// The status of an antenna with that firmware.
pub fn status(firmware: &str) -> Value {
    json!({"host": {"hostname": "Tower ñ", "devmodel": "NanoBeam", "fwversion": firmware},
           "wireless": {"essid": "made-up", "frequency": 5180, "chanbw": 20, "count": 1}})
}

/// The lines of a configuration, enough to be one, and those.
pub fn configuration(more: &str) -> String {
    let lines: String = (0..10).map(|n| format!("radio.1.k{n}=v{n}\n")).collect();
    lines + more
}

/// airOS 8's answer to a login that it takes, with the session `n`.
pub fn api(n: u8) -> Vec<u8> {
    let board = json!({"radio.1.txpower.max": 25, "radio.1.chanbw": "10,20,40"});
    api_with(n, &board)
}

/// The same, with that board.
pub fn api_with(n: u8, board: &Value) -> Vec<u8> {
    let session = format!(
        "X-CSRF-ID: made-up-token-{n}\r\nSet-Cookie: AIROS_{n}=made-up-cookie-{n}; Path=/\r\n"
    );
    let info = json!({"boardinfo": board, "fullVersion": FIRMWARE});
    page(200, &session, info.to_string())
}

/// airOS 8's configuration, of a backup that waits.
pub fn waiting(configuration: &str) -> Vec<u8> {
    page(200, "X-Cfg-Modified: 1\r\n", configuration)
}

/// airOS 8's answer while a test goes on.
pub fn testing(time_left: Value) -> Vec<u8> {
    ok(json!({"active": 1, "time_left": time_left}).to_string())
}

/// A login that airOS 8 refuses.
pub fn refused() -> Vec<u8> {
    page(403, "", r#"{"error": "Invalid credentials."}"#)
}

/// airOS 6's login page, with its session.
pub fn login_page(body: &str) -> Vec<u8> {
    page(
        200,
        "Set-Cookie: AIROS_6=made-up-cookie-6; Path=/\r\n",
        body,
    )
}

impl Site {
    /// An airOS 8 with nothing to say.
    pub fn v8() -> Self {
        Self::default()
            .with("GET /", [ok("<html>")])
            .with("GET /api/info/public", [ok(r#"{"ui_lang": "en_US"}"#)])
            .with("POST /api/auth", [api(1)])
            .status(&status("v8.7.19"))
            .with("GET /getcfg.cgi", [ok(configuration(""))])
            .with("GET /test_mode.cgi", [ok(r#"{"active": 0}"#)])
            .with("GET /api/warnings", [ok("{}")])
    }

    /// An airOS 6 with nothing to say.
    pub fn v6() -> Self {
        let board = "board.name=NanoStation\nradio.1.txpower.max=27\nradio.1.chanbw=10,20,40\n";
        Self::default()
            .with("GET /", [ok("<html>")])
            .with("GET /login.cgi", [login_page("first_login : false")])
            .with("POST /login.cgi", [to(302, "/index.cgi")])
            .with("GET /index.cgi", [ok("<html>")])
            .status(&status("v6.3.26"))
            .with("GET /cfg.cgi", [ok(configuration(""))])
            .with("GET /getboardinfo.sh", [ok(board)])
            .with(
                "GET /system.cgi",
                [ok("var radio_caps = 2;\nvar testmode = '';")],
            )
    }

    /// With those answers to a page, in place of the ones that it had.
    #[must_use]
    pub fn with<const N: usize>(self, page: &'static str, answers: [Vec<u8>; N]) -> Self {
        self.with_all(page, answers.into())
    }

    /// The same, with as many as there are.
    #[must_use]
    pub fn with_all(mut self, page: &'static str, answers: Vec<Vec<u8>>) -> Self {
        self.0.insert(page, answers);
        self
    }

    /// With that status, always.
    #[must_use]
    pub fn status(self, status: &Value) -> Self {
        self.with("GET /status.cgi", [ok(status.to_string())])
    }

    pub fn is_v8(&self) -> bool {
        self.0.contains_key("POST /api/auth")
    }

    /// Whose login works once.
    #[must_use]
    pub fn with_one_login(self) -> Self {
        if self.is_v8() {
            self.with("POST /api/auth", [api(1), refused()])
        } else {
            self.with("POST /login.cgi", [to(302, "/index.cgi"), page_of(200)])
        }
    }

    /// An airOS 7 with everything to say: repeated keys, a test, a backup, a crash and a firmware. Its
    /// status changes with the third one, which the test asks for.
    pub fn with_everything() -> Self {
        let firmware = json!({"uploaded": true, "version": "WA.v8.7.19"});
        let warnings = json!({"emergReasonCode": 2, "firmware": firmware});
        let cfg = configuration("wireless.1.ssid=one\nwireless.1.ssid=other\n");
        let before = status("v7.1.4");
        let mut now = before.clone();
        now["wireless"]["frequency"] = json!(5500);
        let [before, now] = [before, now].map(|status| ok(status.to_string()));
        Self::v8()
            .with("GET /status.cgi", [before.clone(), before, now])
            .with("GET /getcfg.cgi", [waiting(&cfg)])
            .with("GET /test_mode.cgi", [testing(json!(120))])
            .with("GET /api/warnings", [ok(warnings.to_string())])
    }

    /// The answer to the `n`th request of a page, from 0.
    fn answer(&self, page: &str, n: usize) -> Vec<u8> {
        let missing = || crate::common::page(404, "", "<h1>404</h1>");
        let answers = self.0.get(page);
        let answer = answers.and_then(|all| all.get(n).or(all.last()));
        answer.cloned().unwrap_or_else(missing)
    }
}

/// Who asks in the case `n`: the web gives it the answers of its site.
pub fn agent(program: &str, language: &str, n: usize) -> String {
    format!("{program}/0 {language} {n}")
}

/// A web at that address, which answers each `agent` as the site of its number, and writes each request
/// in the log, before its answer. `then` is called with each one, after it is written.
pub fn web(
    at: &str,
    sites: &Arc<Vec<Site>>,
    log: &Log,
    then: impl Fn(&str) + Send + 'static,
) -> R<Web> {
    let (sites, log) = (Arc::clone(sites), log.clone());
    let came = RefCell::new(HashMap::<(String, String), usize>::new());
    Web::of_requests(at, move |request| {
        let agent = header_of(request, "User-Agent");
        let page = path_of(request).split('?').next().unwrap_or_default();
        let method = request.split(' ').next().unwrap_or_default();
        let page = format!("{method} {page}");
        let mut came = came.borrow_mut();
        let n = came.entry((agent.to_owned(), page.clone())).or_default();
        // (the program itself, whose agent has no number, gets the first one)
        let site = agent.rsplit(' ').next().and_then(|n| n.parse().ok());
        let site = sites.get(site.unwrap_or(0));
        let answer = site.map(|site| site.answer(&page, *n)).unwrap_or_default();
        *n += 1;
        log.add(json!(["request", request]));
        then(request);
        answer
    })
}

/// What a web was asked since the last time, by the method and the path of each request, without its query.
pub fn pages(log: &Log) -> Vec<String> {
    let log = log.take();
    let requests = requests(&log).into_iter();
    let page = |line: &str| line.split('?').next().unwrap_or_default().to_owned();
    requests.map(page).collect()
}

/// A web that keeps each answer, while the test says so, until it lets it go.
pub struct Holding {
    pub web: Web,
    pub log: Log,
    holds: Arc<AtomicBool>,
    came: Receiver<()>,
    go: Sender<()>,
}

impl Holding {
    pub fn new(at: &str, site: Site) -> R<Self> {
        let (log, holds) = (Log::default(), Arc::<AtomicBool>::default());
        let (says, came) = channel();
        let (go, goes) = channel();
        let held = Arc::clone(&holds);
        let then = move |_: &str| {
            if held.load(Ordering::SeqCst) {
                let _ = says.send(());
                let _ = goes.recv_timeout(PATIENT);
            }
        };
        let web = web(at, &Arc::new(vec![site]), &log, then)?;
        Ok(Self {
            web,
            log,
            holds,
            came,
            go,
        })
    }

    pub fn connect(&self, data: &DataDir) -> Connect {
        let login = USER.map(Some);
        let target = format!("http://{}", self.web.at);
        connect_to(&target, login, &agent("held", "en", 0), data)
    }

    /// The next request is kept.
    pub fn hold(&self) {
        self.holds.store(true, Ordering::SeqCst);
    }

    pub fn wait(&self) -> R<()> {
        self.came
            .recv_timeout(PATIENT)
            .map_err(|_| "nothing was asked".to_owned())
    }

    /// Whether one is kept, or comes in a moment.
    pub fn wait_a_little(&self) -> bool {
        self.came.recv_timeout(Duration::from_millis(20)).is_ok()
    }

    /// The one kept is answered, and the next one is kept too.
    pub fn let_one_go(&self) -> R<()> {
        self.go.send(()).map_err(|error| error.to_string())
    }

    /// The one kept is answered, and those after it at once.
    pub fn let_go(&self) -> R<()> {
        self.holds.store(false, Ordering::SeqCst);
        self.let_one_go()
    }
}

/// The Python's `App.title`, from what the bar shows.
fn title(bar: &Connected) -> String {
    if bar.model.is_empty() {
        bar.name.clone()
    } else {
        format!("{} · {} · airOS {}", bar.name, bar.model, bar.firmware)
    }
}

/// What the user does with a connection, and the interface that writes it down.
pub struct Face {
    pub log: Log,
    pub clock: Arc<Hands>,
    /// The user and the password that they give each time that they are asked; then, Esc.
    pub logins: RefCell<Vec<[String; 2]>>,
    /// The button that they press when they are asked for HTTP; with none, Esc.
    pub http: Option<usize>,
    /// How long they take to see a notice.
    pub sees_after: f64,
    /// What is done at each event, before it is written and answered. It gives whether somebody is
    /// still there.
    pub at_event: Box<dyn Fn(&Event) -> bool>,
    recent: PathBuf,
    /// `recent.json`, as it was last seen.
    remembered: RefCell<Option<String>>,
    pub connected: RefCell<Vec<Connected>>,
    /// How many times it was told that the password that it gave was refused.
    pub refusals: Cell<usize>,
    pub snapshots: RefCell<Vec<Snapshot>>,
    /// Each time that a form was shown, with the problems beside its fields.
    pub forms: RefCell<Vec<(Arc<Form>, Vec<Problem>)>>,
    pub decisions: RefCell<Vec<Decision>>,
    /// Each progress, with what stops it.
    pub progresses: RefCell<Vec<(Progress, Option<Stop>)>>,
    /// The numbers of the commands of the events.
    pub commands: RefCell<Vec<u64>>,
}

impl Face {
    /// That of a user who takes HTTP, gives `USER`'s login once and sees each notice at once.
    pub fn new(log: &Log, data: &DataDir) -> Self {
        let recent = data.path().join(RECENT_FILE);
        Self {
            log: log.clone(),
            clock: Arc::default(),
            logins: RefCell::new(vec![USER.map(str::to_owned)]),
            http: Some(0),
            sees_after: 0.0,
            at_event: Box::new(|_| true),
            remembered: RefCell::new(fs::read_to_string(&recent).ok()),
            recent,
            connected: RefCell::default(),
            refusals: Cell::new(0),
            snapshots: RefCell::default(),
            forms: RefCell::default(),
            decisions: RefCell::default(),
            progresses: RefCell::default(),
            commands: RefCell::default(),
        }
    }

    /// Writes a change of `recent.json` in the log.
    pub fn look(&self) {
        let now = fs::read_to_string(&self.recent).ok();
        if now != *self.remembered.borrow() {
            self.log.add(json!(["recent", now]));
            self.remembered.replace(now);
        }
    }

    /// Takes an event: false if nobody is there.
    pub fn takes(&self, event: Event) -> bool {
        self.look();
        if !(self.at_event)(&event) {
            return false;
        }
        self.commands.borrow_mut().push(event.command);
        match event.what {
            What::Refused => self.refusals.set(self.refusals.get() + 1),
            What::Connected(bar) => {
                self.log.add(json!(["connected", title(&bar), bar.address]));
                self.connected.borrow_mut().push(bar);
            }
            What::Snapshot(snapshot) => {
                let Snapshot {
                    status,
                    config,
                    board,
                    ..
                } = &snapshot;
                let shown = json!(["snapshot", **status, config.text(None), **board]);
                self.log.add(shown);
                self.snapshots.borrow_mut().push(snapshot);
            }
            What::Progress(progress, stop) => {
                self.log.add(json!(["progress", progress.doing]));
                self.progresses.borrow_mut().push((progress, stop));
            }
            What::Question(question) => self.answers(question),
            _ => self.log.add(json!(["another event"])),
        }
        true
    }

    fn answers(&self, question: Question) {
        match question {
            Question::Choose(choice, reply) => {
                self.log.add(json!(["choose", choice.title]));
                reply.cancel();
            }
            Question::Decide(decision, reply) => {
                let shown = json!(["decide", decision.title, decision.text, decision.focus]);
                self.log.add(shown);
                self.decisions.borrow_mut().push(decision);
                match self.http {
                    Some(button) => reply.give(button),
                    None => reply.cancel(),
                }
            }
            Question::Tell(notice, reply) => {
                self.log.add(json!(["notice", notice.title, notice.text]));
                let log = self.log.clone();
                let late = self.sees_after > 0.0;
                self.clock.after(self.sees_after, move || {
                    if late {
                        log.add(json!(["seen"]));
                    }
                    reply.give(());
                });
            }
            Question::Fill(form, problems, reply) => {
                let starts = form.fields.iter().find_map(|field| match &field.kind {
                    Kind::Text(start) => Some(start.clone()),
                    _ => None,
                });
                let reason = form.fields.iter().find_map(|field| field.reason.clone());
                self.log.add(json!(["form", starts, reason]));
                let mut logins = self.logins.borrow_mut();
                if logins.is_empty() {
                    reply.cancel();
                } else {
                    let values = logins.remove(0).map(Held::Text);
                    // (the box of a password alone)
                    let values = values.into_iter().skip(2 - form.fields.len().min(2));
                    reply.give(Filled::Values(values.collect()));
                }
                self.forms.borrow_mut().push((form, problems));
            }
        }
    }

    /// Connects as that command, as the session's thread would. `with` gets the command as the
    /// interface keeps it, before it starts.
    pub fn connects(
        &self,
        number: u64,
        to: Connect,
        with: impl FnOnce(Given) -> Option<Given>,
    ) -> Result<Option<Session>, Error> {
        let (order, given) = Order::new(number, Command::Connect(to.clone()));
        let _given = with(given);
        let events = |event: Event| self.takes(event);
        let asking = Asking::new(order.number, order.stop, self.clock.clone(), &events);
        let session = Session::connect(&to, &asking);
        self.look();
        session
    }
}

/// What connecting to `target` takes, with that login known.
pub fn connect_to(target: &str, login: [Option<&str>; 2], agent: &str, data: &DataDir) -> Connect {
    let [user, password] = login.map(|given| given.map(str::to_owned));
    Connect {
        target: target.to_owned(),
        user,
        password,
        suggested: "ubnt".to_owned(),
        scheme: None,
        user_agent: agent.to_owned(),
        data: data.clone(),
    }
}
