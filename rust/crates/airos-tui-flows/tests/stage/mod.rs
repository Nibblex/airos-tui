//! What the tests of the live sections and of the tools share, beside `face`'s: a web whose answers
//! take their time on the test's clock, a `Session` already connected to it, and the log of what its
//! command sends and gives, each with its time.
//!
//! Every user, password and session here is made up. The helpers return errors rather than panic:
//! clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{Ordering, fence};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_airview::port::session::{AIRVIEW_VIEWS, AirviewSession, airview_text};
use airos_tui_device_status::port::rows::Group;
use airos_tui_device_status::port::value::Fields;
use airos_tui_device_tools::port::network::{ping_text, trace_text};
use airos_tui_device_tools::port::speedtest::speedtest_text;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{Event, Filled, Question, What};
use airos_tui_flows::live::{AirView, Aligned, Data, Ends, Figures, Listed};
use airos_tui_flows::look::{Alignment, Charted, LinkGraphs, alignment, charts};
use airos_tui_flows::prompt::Held;
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::Tools;
use airos_tui_io::airos::AirOS;
use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::error::{Error, Refusal};
use serde_json::{Value, json};

use crate::common::{PATIENT, R, Web, page, path_of};
use crate::face::{Hands, Log, USER, locked};

/// What an answer has in the place of the ticket of its request.
pub const TICKET: &str = "<ticket>";

/// The answers of an antenna, by the method and the path of the request, without its query, each with
/// the seconds that it takes: the first request of a page gets its first answer, and those after the
/// last one, the last.
#[derive(Clone, Default)]
pub struct Antenna {
    pages: HashMap<&'static str, Vec<(f64, Vec<u8>)>>,
    pub beside: Option<&'static str>,
}

/// A page that gives that JSON.
pub fn json_page(body: &Value) -> Vec<u8> {
    page(200, "", body.to_string())
}

impl Antenna {
    #[must_use]
    pub fn with(
        mut self,
        page: &'static str,
        answers: impl IntoIterator<Item = (f64, Vec<u8>)>,
    ) -> Self {
        self.pages.insert(page, answers.into_iter().collect());
        self
    }

    /// With the answers of a page that is asked beside the others, from another thread: it takes no
    /// time, and it is not among them in the log.
    #[must_use]
    pub fn with_beside(
        self,
        page: &'static str,
        answers: impl IntoIterator<Item = Vec<u8>>,
    ) -> Self {
        let answers = answers.into_iter().map(|answer| (0.0, answer));
        let beside = Some(page);
        Self {
            beside,
            ..self.with(page, answers)
        }
    }

    /// The seconds of each answer, by page.
    pub fn takes(&self) -> Value {
        let seconds = |answers: &Vec<(f64, Vec<u8>)>| -> Vec<f64> {
            answers.iter().map(|(takes, _)| *takes).collect()
        };
        let pages = self.pages.iter();
        pages.map(|(page, all)| (*page, seconds(all))).collect()
    }

    /// The answer to the `n`th request of a page, from 0.
    fn answer(&self, page: &str, n: usize) -> (f64, Vec<u8>) {
        let answers = self.pages.get(page);
        let answer = answers.and_then(|all| all.get(n).or(all.last()));
        let missing = || (0.0, crate::common::page(404, "", "<h1>404</h1>"));
        answer.cloned().unwrap_or_else(missing)
    }
}

/// A small spectrum of airView, whose samples grow with `n`.
pub fn spectrum(n: i64) -> Vec<u8> {
    let row = |k: i64| json!([10 * k + n, 7 * k, 40 + k]);
    json_page(&json!({
        "stFreqGridNumPts": 3, "stPowrMin": -125, "stPowrDel": 2, "stPowrNum": 3,
        "stFreqGridLabels": [50_956_250, 50_968_750, 52_981_250],
        "pwrHistogram": [row(3), row(2), row(1)], "totalSamples": [60 + 3 * n, 42, 126],
        "latestPower": [5 + n % 7, 12, 30], "instantPower": [[4, 9, 28], [6, 15, 22], [n, 2, 3]],
        "mediumAnze": [[5, 11, 26], [0, 0, 0], [15, 19, 22]], "latestAnze": [[3, 20, 30]],
    }))
}

/// What a status says of its airView and of its management radio: -1 is off.
pub fn airing(airview: i64, radio: i64) -> Value {
    let radio = json!({"status": radio, "timeout": 125});
    json!({"services": {"airview": airview}, "provmode": radio})
}

/// A read of a scan with those signals; one of 1 dBm is none.
pub fn scan(goes_on: bool, signals: &[i64]) -> Vec<u8> {
    let found = signals.iter().zip(1..).map(|(signal, n): (_, i64)| {
        let mut ap = json!({"mac": format!("02:00:00:00:01:{n:02}"), "essid": format!("ap-{n}"),
                            "hostname": "tower", "ieee_mode": "11acvht80", "airmax_ie": "enabled",
                            "mode": "Master", "airmax_mode": "ptmp", "htcap": 1,
                            "signal_level": signal, "noise_level": -90, "encryption": "wpa2",
                            "auth_suites": "PSK", "frequency": 5500, "center1": 5530});
        if *signal == 1 {
            ap["signal_level"] = Value::Null;
        }
        ap
    });
    let state = if goes_on { "scanning" } else { "idle" };
    json_page(&json!({"scan_status": state, "scan_data": found.collect::<Vec<_>>()}))
}

/// What the antenna answers of the figures, in that state and after those seconds.
pub fn figures(state: Value, seconds: Value) -> Vec<u8> {
    json_page(&json!({
        "ticket": TICKET, "state": state, "duration": seconds, "avg_rx": 51.5, "avg_tx": 40.25,
        "max_rx": 60, "max_tx": 44.4, "min_rx": 1, "min_tx": 2, "rx_speed": [50, 52.25],
        "tx_speed": [39, 41.125],
    }))
}

/// With the ticket as a number, as the antenna writes it.
pub fn numbered(answer: Vec<u8>) -> Vec<u8> {
    let text = String::from_utf8_lossy(&answer);
    text.replace(&format!("\"{TICKET}\""), TICKET).into_bytes()
}

/// An answer with the ticket of its request.
fn with_ticket(answer: Vec<u8>, path: &str) -> Vec<u8> {
    let text = String::from_utf8_lossy(&answer);
    let Some((_, body)) = text
        .split_once("\r\n\r\n")
        .filter(|_| text.contains(TICKET))
    else {
        return answer;
    };
    page(200, "", body.replace(TICKET, field(path, "ticket")))
}

/// A field of the query of a path, as it is written there.
pub fn field<'a>(path: &'a str, name: &str) -> &'a str {
    let query = path.split_once('?').map_or("", |(_, query)| query);
    let mut fields = query.split('&').filter_map(|field| field.split_once('='));
    let found = fields.find(|(key, _)| *key == name);
    found.map(|(_, value)| value).unwrap_or_default()
}

/// A web with those answers. It writes each request in the log, with the time when it came. With a
/// clock, that is the clock's, which each answer moves; without one, the time is null.
pub fn serve(at: &str, antenna: Antenna, clock: Option<Arc<Hands>>, log: &Log) -> R<Web> {
    let (log, came) = (log.clone(), RefCell::new(HashMap::<String, usize>::new()));
    Web::of_requests(at, move |request| {
        let path = path_of(request);
        let method = request.split(' ').next().unwrap_or_default();
        let page = format!("{method} {}", path.split('?').next().unwrap_or_default());
        let body = request.split_once("\r\n\r\n").map_or("", |(_, body)| body);
        let mut came = came.borrow_mut();
        let n = came.entry(page.clone()).or_default();
        let (takes, answer) = antenna.answer(&page, *n);
        *n += 1;
        let beside = antenna.beside == Some(page.as_str());
        let kind = if beside { "beside" } else { "request" };
        let when = clock.as_ref().map(|clock| clock.monotonic());
        log.add(json!([kind, when, format!("{method} {path}"), body]));
        if let Some(clock) = clock.as_ref().filter(|_| !beside) {
            clock.pass(takes);
        }
        with_ticket(answer, path)
    })
}

/// What the user does with the question of the password, or with that of the station.
#[derive(Clone)]
pub enum Reaction {
    Gives(&'static str),
    /// Chooses that row.
    Chooses(usize),
    Cancels,
    /// Leaves the command.
    Leaves,
}

/// The test's clock, whose sleeps wait first for the helper thread of a command, if it has one: what
/// it did is then the same each time.
struct Paced {
    hands: Arc<Hands>,
    device: Arc<AirOS>,
    helped: bool,
    slept: Arc<Mutex<bool>>,
    works: f64,
}

impl Clock for Paced {
    fn now(&self) -> f64 {
        if self.works > 0.0 {
            self.hands.sleep(self.works, &Stop::new());
        }
        self.hands.now()
    }

    fn monotonic(&self) -> f64 {
        self.hands.monotonic()
    }

    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        // (its session has one, and this clock another)
        for _ in 0..PATIENT.as_millis() {
            if !self.helped || Arc::strong_count(&self.device) <= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        fence(Ordering::Acquire);
        *locked(&self.slept) = true;
        self.hands.sleep(seconds, stop)
    }
}

/// What writes an event in the log: its entries.
pub type Shows = Box<dyn FnMut(&What) -> Vec<Value>>;

/// A session on a web of written answers, and its user.
pub struct Stage {
    pub session: Session,
    pub clock: Arc<Hands>,
    pub log: Log,
    /// The `Stop` of the next command.
    pub stop: Stop,
    /// What the user does each time that something is asked, and how many seconds later. After the last
    /// one, they cancel at once.
    pub reactions: RefCell<Vec<(f64, Reaction)>>,
    pub shows: RefCell<Shows>,
    /// Whether the helper thread of the commands ends before any pause of theirs.
    pub helped: bool,
    /// Whether the last command has slept.
    pub slept: Arc<Mutex<bool>>,
    /// The seconds that go by each time that a command asks the hour, as airView's does to work out each
    /// spectrum.
    pub works: f64,
    pub web: Web,
}

impl Stage {
    /// An antenna at `at` with that airOS, whose session starts at 0 s with an empty status.
    pub fn new(at: &str, flavor: Flavor, antenna: Antenna) -> R<Self> {
        let (clock, log) = (Arc::<Hands>::default(), Log::default());
        let web = serve(at, antenna, Some(Arc::clone(&clock)), &log)?;
        let session = session(&format!("http://{}", web.at), flavor)?;
        Ok(Self {
            session,
            clock,
            log,
            stop: Stop::new(),
            reactions: RefCell::default(),
            shows: RefCell::new(Box::new(|what| vec![entry(what)])),
            helped: false,
            slept: Arc::default(),
            works: 0.0,
            web,
        })
    }

    /// The user leaves the next command that many seconds from now.
    pub fn leaves_after(&self, seconds: f64) {
        let stop = self.stop.clone();
        self.clock.after(seconds, move || stop.set());
    }

    /// Runs a command as the session's thread would, and gives how it ended: what it sent and gave is
    /// in the log.
    pub fn runs<T>(
        &mut self,
        command: impl FnOnce(&mut Session, &Asking<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let stop = std::mem::take(&mut self.stop);
        *locked(&self.slept) = false;
        let clock = Arc::new(Paced {
            hands: Arc::clone(&self.clock),
            device: Arc::clone(&self.session.device),
            helped: self.helped,
            slept: Arc::clone(&self.slept),
            works: self.works,
        });
        let user = User {
            clock: &self.clock,
            log: &self.log,
            stop: &stop,
            reactions: &self.reactions,
            shows: &self.shows,
        };
        let events = |event: Event| user.takes(event);
        let asking = Asking::new(1, stop.clone(), clock, &events);
        command(&mut self.session, &asking)
    }
}

/// A session as connecting leaves it, but for what these flows do not read.
pub fn session(target: &str, flavor: Flavor) -> R<Session> {
    let [user, password] = USER;
    let device = AirOS::new(target, user, password, "airos-tui/0", None, PATIENT);
    let mut device = device.map_err(|error| error.to_string())?;
    device.flavor = Some(flavor);
    let config = Config::new("", flavor);
    Ok(Session {
        device: Arc::new(device),
        status: Arc::default(),
        when: 0.0,
        working: config.copy(),
        original: Arc::new(config),
        limits: None,
        warnings: Fields::new(),
        tools: Tools::default(),
        asks_first: false,
    })
}

/// Who takes the events of a command.
struct User<'a> {
    clock: &'a Hands,
    log: &'a Log,
    stop: &'a Stop,
    reactions: &'a RefCell<Vec<(f64, Reaction)>>,
    shows: &'a RefCell<Shows>,
}

impl User<'_> {
    fn takes(&self, event: Event) -> bool {
        for entry in (self.shows.borrow_mut())(&event.what) {
            self.log.add(entry);
        }
        match event.what {
            What::Question(Question::Fill(_, _, reply)) => {
                self.log.add(json!(["form", self.clock.monotonic()]));
                let mut reactions = self.reactions.borrow_mut();
                if reactions.is_empty() {
                    reply.cancel();
                    return true;
                }
                let (after, reaction) = reactions.remove(0);
                let stop = self.stop.clone();
                self.clock.after(after, move || match reaction {
                    Reaction::Gives(password) => {
                        reply.give(Filled::Values(vec![Held::Text(password.to_owned())]));
                    }
                    Reaction::Cancels | Reaction::Chooses(_) => reply.cancel(),
                    Reaction::Leaves => stop.set(),
                });
            }
            What::Question(Question::Choose(choice, reply)) => {
                let when = self.clock.monotonic();
                let (title, text, rows) = (choice.title, choice.text, choice.rows);
                self.log.add(json!(["choose", when, title, text, rows]));
                let mut reactions = self.reactions.borrow_mut();
                if reactions.is_empty() {
                    reply.cancel();
                    return true;
                }
                let (after, reaction) = reactions.remove(0);
                let stop = self.stop.clone();
                self.clock.after(after, move || match reaction {
                    Reaction::Chooses(row) => reply.give(row),
                    Reaction::Leaves => stop.set(),
                    Reaction::Cancels | Reaction::Gives(_) => reply.cancel(),
                });
            }
            What::Question(Question::Tell(notice, reply)) => {
                self.log.add(json!(["box", notice.title, notice.text]));
                reply.give(());
            }
            _ => {}
        }
        true
    }
}

/// What kind of error it is.
fn kind(error: &Error) -> &'static str {
    match error {
        Error::Auth { which, .. } => match which {
            Refusal::Refused => "refused",
            Refusal::Rejected => "rejected",
        },
        Error::Bug { .. } => "bug",
        _ => "error",
    }
}

/// How a command ended, for a comparison.
pub fn ended<T>(end: &Result<T, Error>) -> &'static str {
    end.as_ref().err().map_or("well", kind)
}

/// An event in the log. A question has its own entry, from who answers it.
pub fn entry(what: &What) -> Value {
    match what {
        What::Reading(reading) => json!(["reading", reading.when, name(&reading.data)]),
        What::Failure(failure) => {
            let (error, ends) = (&failure.error, failure.ends);
            json!(["failure", failure.when, kind(error), ends])
        }
        What::Refused => json!(["refused"]),
        What::Over => json!(["over"]),
        What::Data(data) => json!(["data", name(data)]),
        What::Snapshot(snapshot) => json!(["snapshot", snapshot.when, *snapshot.status]),
        What::Progress(progress, stop) => {
            json!([
                "progress",
                progress.doing,
                progress.stoppable && stop.is_some()
            ])
        }
        What::Question(_) => json!(["question"]),
        What::Connected(_) | What::Ended(_) => json!(["another event"]),
    }
}

fn name(data: &Data) -> &'static str {
    match data {
        Data::Status(_) => "status",
        Data::Stations { .. } => "stations",
        Data::Graphs { .. } => "graphs",
        Data::Alignment { .. } => "alignment",
        Data::AirView(AirView::Runs(_)) => "airview runs",
        Data::AirView(AirView::Off(_)) => "airview off",
        Data::AirView(AirView::Status(_)) => "airview status",
        Data::AirView(AirView::Views(_)) => "airview",
        Data::AccessPoints(_) => "access points",
        Data::Devices(_) => "devices",
        Data::Ping(_) => "ping",
        Data::Traceroute(_) => "traceroute",
        Data::SpeedTest(_) => "speed test",
    }
}

/// What `graphs_screen` shows of the graphs of those ends, from the lines that the interface is given.
pub fn graphs_text(graphs: &LinkGraphs, of: &Ends) -> R<String> {
    let line = |line: &Charted| format!("{:<15}{}  {}", line.label, line.sparks[0], line.value);
    let drawn = charts(graphs, of)?;
    let mut lines = vec![tr("── This device ──", &[])];
    lines.extend(drawn.local.iter().map(line));
    if let Some((name, other)) = &drawn.other {
        let name = [("name", Arg::Str(name))];
        lines.push(String::new());
        lines.push(tr("── The other end: {name} ──", &name));
        lines.extend(other.iter().map(line));
    }
    lines.push(String::new());
    lines.push(tr(
        concat!(
            "The last {seconds} s, as its web: a point per read, from the third one; capacity and ",
            "throughput share the scale of each direction."
        ),
        &[("seconds", Arg::Str("120"))],
    ));
    Ok(lines.join("\n"))
}

/// Each station of a list by its MAC, with what `station_text` says of it, from its groups.
pub fn stations_text(stations: &[Listed]) -> Value {
    let text = |groups: &[Group]| {
        let rows = groups.iter().flat_map(|group| &group.rows);
        let width = rows.map(|row| row.label.chars().count()).max().unwrap_or(0);
        let mut lines = Vec::new();
        for group in groups {
            if !group.heading.is_empty() {
                lines.extend([String::new(), group.heading.clone()]);
            }
            let rows = group.rows.iter();
            lines.extend(rows.map(|row| format!("{:<width$}  {}", row.label, row.text())));
        }
        lines.join("\n")
    };
    let all = stations.iter();
    all.map(|listed| json!([listed.station.mac, text(&listed.groups)]))
        .collect()
}

/// The text of the Python's alignment, from the parts that the interface is given.
pub fn alignment_text(of: &Aligned) -> R<String> {
    let (title, sides, warnings, last) = match alignment(of)? {
        Alignment::NoLink(why) => return Ok(why),
        Alignment::Link {
            title,
            sides,
            warnings,
            last,
        } => (title, sides, warnings, last),
    };
    let mut lines = vec![title, String::new()];
    for of in &sides {
        let full = (of.side.percent as f64 / 5.0).round_ties_even() as usize;
        let bar = "█".repeat(full) + &"░".repeat(20 - full);
        lines.push(format!(
            "{:<16}{:>9}  {bar}  {}",
            of.name, of.figure, of.best
        ));
        lines.extend(of.chains.iter().map(|chains| format!("  {chains}")));
    }
    if !last.is_empty() {
        lines.extend([String::new(), last]);
    }
    if !warnings.is_empty() {
        lines.push(String::new());
        lines.extend(warnings.iter().map(|warning| format!("⚠ {warning}")));
    }
    Ok(lines.join("\n").trim_matches('\n').to_owned())
}

/// The time that the views of the noise are drawn at, in UTC: the Python's test has the same.
pub const NOW: i64 = 1_789_000_123;

/// airView's four views, the waveform first: it shows another frame each time.
pub fn views(session: &mut AirviewSession) -> R<Value> {
    let utc = |t: i64| {
        let (hour, minute) = (t.rem_euclid(86400) / 3600, t.rem_euclid(3600) / 60);
        Ok((hour as u8, minute as u8))
    };
    let mut text = |view| airview_text(session, view, 80, 24, NOW as f64, &utc);
    let texts: Vec<String> = AIRVIEW_VIEWS.into_iter().map(&mut text).collect::<R<_>>()?;
    Ok(texts.into())
}

fn maps(results: &[Arc<Fields>]) -> Vec<&Fields> {
    results.iter().map(|fields| &**fields).collect()
}

pub fn pings_text(results: &[Arc<Fields>]) -> R<String> {
    ping_text(&maps(results))
}

pub fn hops_text(rows: &[Arc<Fields>], error: Option<&str>) -> R<String> {
    trace_text(&maps(rows), error)
}

pub fn figures_text(figures: &Figures, stage: &str) -> R<String> {
    let Figures {
        values,
        direction,
        ping,
        elapsed_ms,
    } = figures;
    speedtest_text(values, direction, *ping, stage, *elapsed_ms)
}

/// The entries of that kind.
pub fn only(log: &[Value], kind: &str) -> Vec<Value> {
    let of_kind = log.iter().filter(|entry| entry[0] == kind);
    of_kind.cloned().collect()
}

/// The times of those entries, to the microsecond.
pub fn times(entries: &[Value]) -> Vec<f64> {
    let times = entries.iter().filter_map(|entry| entry[1].as_f64());
    times.map(rounded).collect()
}

pub fn rounded(time: f64) -> f64 {
    (time * 1e6).round() / 1e6
}

/// The times when that page was asked, to the microsecond.
pub fn asked(log: &[Value], page: &str) -> Vec<f64> {
    let asked = requests(log).into_iter().filter(|(asked, _)| asked == page);
    asked.map(|(_, when)| when).collect()
}

/// The requests, each as its method, its path without the query, and when it came.
pub fn requests(log: &[Value]) -> Vec<(String, f64)> {
    let page = |entry: &Value| {
        let line = entry[2].as_str().unwrap_or_default();
        let page = line.split('?').next().unwrap_or_default().to_owned();
        (page, entry[1].as_f64().map_or(f64::NAN, rounded))
    };
    only(log, "request").iter().map(page).collect()
}
