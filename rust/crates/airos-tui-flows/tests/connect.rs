//! Connecting beside the Python's (E03-REQ-40 to 46; INV-1, INV-8, INV-9): `_run` of
//! `airos_tui/cli.py`, with a scripted UI, and `Session::connect`, with the test as the interface, get
//! the same answers from a web and from the user, in both languages. Each leaves one log, in order, of
//! its requests, questions, notices, progress and changes of `recent.json`. Every user, password and
//! session here is made up.
//!
//! Each test runs alone, in a namespace and a process of its own, whose language it changes.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::{Arg, install, set_language, tr};
use airos_tui_io::airos::Scheme;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::panic::ERROR_FILE;
use airos_tui_io::recent::RECENT_FILE;
use airos_tui_testing::{Scratch, catalog};
use common::{
    Front, R, Web, data_dir, header_of, journal, mode, outside, python, simulator, without_session,
};
use face::{
    Face, Log, NONE, Site, USER, agent, api, configuration, connect_to, ok, only, page_of, refused,
    requests, status, testing, to, waiting, web,
};
use serde_json::{Value, json};

/// Where the Python says what its UI got, so that it is in one log with its requests.
const SAY: &str = "127.0.0.199:99";

/// Connects as each line of its input says, up to the main menu, or to the question for an address.
/// Its user answers "Apply" and "Update", which do nothing here: until then, those questions come back.
const CONNECT: &str = r#"
import argparse, contextlib, http.client, io, os
from airos_tui import cli
from airos_tui.core.i18n import set_language, tr
from airos_tui.device import client
from airos_tui.screens.app import App

def tell(*entry):
    """Writes in the test's log, and goes on once it is there."""
    log = http.client.HTTPConnection("127.0.0.199", 99, timeout=30)
    log.request("SAY", "/", body=json.dumps(entry))
    log.getresponse().read()
    log.close()

def snapshot(app):
    tell("snapshot", app.status, app.original.text(), app.limits.board if app.limits else {})
    app.shown = app.status

class Hands:
    """A UI, and the user of a case. Its two boxes of a login are one form, with the reason why the
    last one was refused."""
    def __init__(self, case):
        self.logins, self.http, self.user = case["logins"], case["http"], case["login"][0]
        self.reason = self.password = self.app = None
        self.ended = False

    def clear(self):
        pass

    def infobox(self, title, text):
        tell("progress", text)

    def ask(self, title, text, default_no=False):
        tell("decide", title, text, int(default_no))
        return self.http

    def form(self, user):
        tell("form", user, self.reason)
        self.reason = None
        return self.logins.pop(0) if self.logins else (None, None)

    def inputbox(self, title, text, init=""):
        assert text == tr("User:")
        user, self.password = self.form(init)
        return user

    def passwordbox(self, title, text):
        if self.password is None:
            _, self.password = self.form(self.user)
        password, self.password = self.password, None
        return password

    def msgbox(self, title, text):
        if title == tr("Could not log in"):
            self.reason, self.password = text, None
        elif title != tr("Not confirmed"):
            tell("notice", title, text)

    def yesno(self, title, text, **options):
        tell("notice", title, text)
        return 2 if title == tr("Test mode") else 0

    def menu(self, title, text, items, default=None, ok=None, cancel=None):
        if cancel != tr("Exit"):
            tell("notice", title, text)
            return None
        app = self.app
        if app.status is not app.shown:
            snapshot(app)
        self.end("main", app.dev.base, app.dev.username, len(app.changes()), app.status,
                 app.limits is None)

    def end(self, *entry):
        self.ended = True
        tell(*entry)
        raise KeyboardInterrupt

# (a text of the main menu that an odd status breaks, and is no part of connecting)
App._stations_label = lambda app: ""
App._apply_uploaded = App._update_firmware = lambda app, *args: None
connect, remember, warn = client.AirOS.connect, cli.remember_device, App._warn_repeated

def connected(dev):
    dev.first = connect(dev)
    return dev.first

def remembered(dev):
    before = recent()
    remember(dev)
    if recent() != before:
        tell("recent", recent())
    app = App(None, dev)
    app.status = dev.first
    try:
        title = app.title()
    except AttributeError:      # (the main menu raises it, once all is read and told)
        return
    tell("connected", title, dev.base)

def loaded(app):
    app.ui.app = app
    snapshot(app)
    warn(app)

client.AirOS.connect, cli.remember_device, App._warn_repeated = connected, remembered, loaded

def recent():
    try:
        with open(cli.RECENT_FILE, encoding="utf-8") as f:
            return f.read()
    except FileNotFoundError:
        return None

def visit(case):
    set_language(case["language"])
    client.USER_AGENT = case["agent"]
    user, password = case["login"]
    os.environ.pop("AIROS_PASSWORD", None)
    if password is not None:
        os.environ["AIROS_PASSWORD"] = password
    if not case["keeps"] and recent() is not None:
        os.unlink(cli.RECENT_FILE)
    tell("case", case["name"])
    hands = Hands(case)
    cli.UI = lambda: hands
    cli.ask_target = lambda *args: hands.end("list")
    args = argparse.Namespace(device=case["target"], user=user, http=case["scheme"] == "http",
                              https=case["scheme"] == "https", wait=None, target=None, ports=None)
    said = io.StringIO()
    try:
        with contextlib.redirect_stderr(said):
            code = cli._run(args)
    except Exception as e:
        tell("raised", type(e).__name__, str(e))
    else:
        if code:
            tell("failed", said.getvalue().removesuffix("\n"))
        elif not hands.ended:
            tell("list")

for case in lines():
    visit(case)
    say(case["name"])
"#;

/// A connection: who is asked, as whom, what the user does and what the web answers.
struct Case {
    name: String,
    target: String,
    scheme: Option<Scheme>,
    /// The user and the password that are known.
    login: [Option<&'static str>; 2],
    logins: Vec<[&'static str; 2]>,
    http: bool,
    /// Whether `recent.json` stays from the case before.
    keeps: bool,
    site: Site,
    /// How it ends, and with how many notices: what the comparison alone would not tell.
    ends: (&'static str, usize),
}

/// The web in the clear, on its usual port; the one that sends to its HTTPS, which is on the next
/// address's usual port and answers as the first one.
const PLAIN: &str = "127.0.0.160";
const SENDS: &str = "127.0.0.161";

/// To an antenna with only HTTP, whose address says so, with the login known, and with nothing to say.
fn case(name: &str, site: Site) -> Case {
    Case {
        name: name.to_owned(),
        target: format!("http://{PLAIN}"),
        scheme: None,
        login: USER.map(Some),
        logins: Vec::new(),
        http: true,
        keeps: false,
        site,
        ends: ("main", 0),
    }
}

impl Case {
    fn to(self, target: &str) -> Self {
        let target = target.to_owned();
        Self { target, ..self }
    }

    /// Nothing is known, and those are given.
    fn asks<const N: usize>(self, logins: [[&'static str; 2]; N]) -> Self {
        let logins = logins.to_vec();
        Self {
            login: [None, None],
            logins,
            ..self
        }
    }

    fn tells(self, notices: usize) -> Self {
        let ends = ("main", notices);
        Self { ends, ..self }
    }

    fn ends(self, end: &'static str, notices: usize) -> Self {
        let ends = (end, notices);
        Self { ends, ..self }
    }

    /// The line that `CONNECT` reads.
    fn line(&self, language: &str, n: usize) -> Value {
        let (login, logins) = (&self.login, &self.logins);
        json!({"name": self.name, "language": language, "agent": agent("python", language, n),
               "target": self.target, "scheme": self.scheme.map(Scheme::as_str), "login": login,
               "logins": logins, "http": self.http, "keeps": self.keeps})
    }

    /// `Session::connect` of it: its log.
    fn made(&self, language: &str, n: usize, data: &DataDir, log: &Log) -> R<Vec<Value>> {
        let recent = data.path().join(RECENT_FILE);
        if !self.keeps && recent.exists() {
            fs::remove_file(recent).map_err(|error| error.to_string())?;
        }
        let mut face = Face::new(log, data);
        face.http = self.http.then_some(0);
        let logins = self.logins.iter().map(|login| login.map(str::to_owned));
        face.logins.replace(logins.collect());
        let agent = agent("rust", language, n);
        let mut to = connect_to(&self.target, self.login, &agent, data);
        to.scheme = self.scheme;
        log.add(match face.connects(1, to, Some) {
            Ok(Some(session)) => {
                let changes = session.original.diff(&session.working).len();
                let device = &session.device;
                let none = session.limits.is_none();
                json!([
                    "main",
                    device.base(),
                    device.username,
                    changes,
                    *session.status,
                    none
                ])
            }
            Ok(None) => json!(["list"]),
            Err(Error::Bug { class, message }) => json!(["raised", class, message]),
            Err(error) => json!(["failed", format!("Error: {error}")]),
        });
        Ok(log.take())
    }
}

/// Writes in the log what the Python says.
fn hears(log: &Log) -> R<Web> {
    let log = log.clone();
    Web::of_requests(SAY, move |said| {
        let entry = said.split_once("\r\n\r\n").map(|(_, entry)| entry);
        let entry = entry.and_then(|entry| serde_json::from_str(entry).ok());
        log.add(entry.unwrap_or_else(|| json!(["not said", said])));
        ok("")
    })
}

/// The two programs' webs, with the answers of the cases, and what they write.
struct Beside {
    log: Log,
    _webs: [Web; 4],
    _front: Front,
    scratch: Scratch,
}

impl Beside {
    fn new(name: &str, cases: &[Case]) -> R<Self> {
        let log = Log::default();
        let sites = Arc::new(cases.iter().map(|case| case.site.clone()).collect());
        let answering = |at: &str| web(at, &sites, &log, |_| {});
        let webs = [
            answering(&format!("{PLAIN}:80"))?,
            // (the same one on another port, which is also the HTTPS of the next one)
            answering(&format!("{PLAIN}:8080"))?,
            Web::of_requests(&format!("{SENDS}:80"), {
                let log = log.clone();
                move |request| {
                    log.add(json!(["request", request]));
                    to(302, &format!("https://{SENDS}/"))
                }
            })?,
            hears(&log)?,
        ];
        let https = format!("{SENDS}:443");
        let front = Front::start(&format!("{name}-front"), &https, webs[1].at, &[])?;
        let scratch = Scratch::new(name)?;
        Ok(Self {
            log,
            _webs: webs,
            _front: front,
            scratch,
        })
    }

    /// The logs of the Python's connections, in that language.
    fn pythons(&self, language: &str, cases: &[Case]) -> R<Vec<Vec<Value>>> {
        let lines = cases.iter().enumerate();
        let lines: Vec<Value> = lines.map(|(n, case)| case.line(language, n)).collect();
        python(CONNECT, &self.home("python", language), &lines)?;
        let log = self.log.take();
        let logs = log.split(|entry| entry[0] == "case").skip(1);
        Ok(logs.map(<[Value]>::to_vec).collect())
    }

    fn home(&self, program: &str, language: &str) -> PathBuf {
        self.scratch.path(&format!("{program}-{language}"))
    }

    fn data(&self, program: &str, language: &str) -> DataDir {
        data_dir(&self.home(program, language))
    }
}

/// The Python's sentences about its buttons, and what this version says in their place.
const REPLACED: [[&str; 2]; 3] = [
    [
        "\"Keep\" saves them; \"Revert\" goes back to the saved configuration.\nIf you choose nothing, \
         the device reverts by itself.",
        "This version cannot keep or revert it yet: if nobody keeps it in its web, the antenna goes \
         back by itself when the time is over.",
    ],
    [
        "Apply: the device uses it and saves it right away, without test mode (as its web does). \
         Discard: it keeps the configuration it has.",
        USE_ITS_WEB,
    ],
    [
        "Until you dismiss it, its web shows it each time, and so does airos-tui.",
        "Its web shows it each time until it is dismissed there, and so does this program.",
    ],
];
const USE_ITS_WEB: &str = "This version cannot apply or discard it yet: use its web.";

/// The Python's log as this program's would be: but for its daily check, for the question of HTTP
/// asked again, and for what its notices say of their buttons and of a slip of the program, whose
/// report is at `report`.
fn as_ours(mut log: Vec<Value>, report: &Path) -> Vec<Value> {
    let mut asked = false;
    log.retain(|entry| {
        let again = entry[0] == "decide" && std::mem::replace(&mut asked, true);
        !again && !requests(std::slice::from_ref(entry)).contains(&"POST /api/fw/update-check")
    });
    for entry in &mut log {
        let Some(text) = entry[2].as_str().filter(|_| entry[0] == "notice") else {
            continue;
        };
        let mut text = text.to_owned();
        for [theirs, ours] in REPLACED {
            text = text.replace(&tr(theirs, &[]), &tr(ours, &[]));
        }
        if entry[1] == tr("Firmware Update", &[]) {
            text = [text, tr(USE_ITS_WEB, &[])].join("\n\n");
        }
        if entry[1] == tr("Unexpected error", &[]) {
            let path = [("path", Arg::Str(&report.display().to_string()))];
            let ours = "Something went wrong in this program. The details are in {path}.";
            text = tr(ours, &path);
        }
        entry[2] = without_reason(&text).into();
    }
    log
}

/// A notice's text without the reason of each TLS error, which each library words in its own way.
fn without_reason(text: &str) -> String {
    let mark = tr(
        "TLS error with {host}: {reason}",
        &[("host", Arg::Str("")), ("reason", Arg::Str(""))],
    );
    let mark = mark.trim_end_matches([':', ' ']);
    let line = |line: &str| match line.split_once(mark) {
        Some((before, _)) => format!("{before}{mark}"),
        None => line.to_owned(),
    };
    text.split('\n').map(line).collect::<Vec<_>>().join("\n")
}

/// This program's log without what the Python does not show: that it logs in.
fn as_theirs(mut log: Vec<Value>, language: &str, n: usize) -> R<Vec<Value>> {
    let logging_in = tr("Logging in as {user}…", &[("user", Arg::Str(""))]);
    let logging_in = logging_in.trim_end_matches('…');
    log.retain(|entry| {
        let text = entry[1].as_str().unwrap_or_default();
        !(entry[0] == "progress" && text.starts_with(logging_in))
    });
    for entry in &mut log {
        let Some(text) = entry[1].as_str().filter(|_| entry[0] == "request") else {
            continue;
        };
        let ours = agent("rust", language, n);
        if header_of(text, "User-Agent") != ours {
            return Err(format!("not from {ours}: {text}"));
        }
        entry[1] = text.replace(&ours, &agent("python", language, n)).into();
    }
    for entry in log.iter_mut().filter(|entry| entry[0] == "notice") {
        entry[2] = without_reason(entry[2].as_str().unwrap_or_default()).into();
    }
    Ok(log)
}

/// Connects with both as each case says, in both languages, and compares their logs; then `look` gets
/// this program's, and both programs' Data folders, after each case of this one.
fn compare(name: &str, cases: &[Case], look: impl Fn(&str, &Case, &[Value], &DataDir)) -> R<()> {
    assert!(install(&catalog()));
    let beside = Beside::new(name, cases)?;
    for language in ["en", "es"] {
        assert_eq!(set_language(language), language);
        let theirs = beside.pythons(language, cases)?;
        assert_eq!(theirs.len(), cases.len());
        let data = beside.data("rust", language);
        let report = data.path().join(ERROR_FILE);
        for ((n, case), theirs) in cases.iter().enumerate().zip(theirs) {
            let name = format!("{} ({language})", case.name);
            let ours = case.made(language, n, &data, &beside.log)?;
            let whole = ours.clone();
            let ours = as_theirs(ours, language, n)?;
            let theirs = as_ours(theirs, &report);
            for (n, (ours, theirs)) in ours.iter().zip(&theirs).enumerate() {
                assert_eq!(ours, theirs, "{name}, entry {n}");
            }
            assert_eq!(ours.len(), theirs.len(), "{name}: {ours:#?} {theirs:#?}");
            let end = ours.last().and_then(|entry| entry[0].as_str());
            let end = end.unwrap_or_default();
            assert_eq!(
                (end, only(&ours, "notice").len()),
                case.ends,
                "{name}: {ours:#?}"
            );
            look(language, case, &whole, &data);
        }
    }
    Ok(())
}

/// The login's failures, and the ones of before it (E03-REQ-40.5, 40.6, 41, 41.1, 41.3, 43.1, 43.2).
fn logins() -> Vec<Case> {
    let wrong = [
        ["ubnt", "made-up-1"],
        ["ubnt", "made-up-2"],
        ["admin", "made-up-3"],
        USER,
    ];
    let no = || refused();
    let status_of = |answers: [Vec<u8>; 3]| Site::v8().with("GET /status.cgi", answers);
    let good = || ok(status("v8.7.19").to_string());
    let v6_no = || page_of(200);
    let tries = [v6_no(), v6_no(), v6_no(), to(302, "/index.cgi")];
    let failed = |name: &str, site: Site| case(name, site).asks([USER]).ends("list", 1);
    let mut asked_for = case("HTTP asked for", Site::v8()).to(PLAIN).asks([USER]);
    asked_for.scheme = Some(Scheme::Http);
    let mut https = failed("HTTPS asked for", Site::v8()).to(&format!("{PLAIN}:8080"));
    https.scheme = Some(Scheme::Https);
    let mut no_http = case("HTTP is not taken", Site::v8())
        .to(PLAIN)
        .ends("list", 0);
    no_http.http = false;
    let mut only_user = case("the user is known", Site::v8()).asks([USER]);
    only_user.login = [Some("ubnt"), None];
    let mut only_password = case("the password is known", Site::v8()).asks([USER]);
    only_password.login = [None, Some(USER[1])];
    vec![
        case(
            "four tries on airOS 8",
            Site::v8().with("POST /api/auth", [no(), no(), no(), api(1)]),
        )
        .to(PLAIN)
        .asks(wrong),
        case(
            "four tries on airOS 6",
            Site::v6().with("POST /login.cgi", tries),
        )
        .to(PLAIN)
        .asks(wrong),
        case(
            "two tries behind HTTPS",
            Site::v8().with("POST /api/auth", [no(), no(), api(1)]),
        )
        .to(SENDS)
        .asks([wrong[0], wrong[1], USER])
        .tells(0),
        case(
            "one note",
            Site::v8().with("POST /api/auth", [no(), api(1)]),
        )
        .to(&format!("http://{SENDS}"))
        .asks([wrong[0], USER])
        .tells(1),
        case(
            "a rejected status",
            status_of([page_of(403), page_of(403), good()]),
        )
        .asks([USER, USER]),
        case(
            "a status that is always rejected",
            status_of([page_of(403), page_of(403), page_of(403)]),
        )
        .asks([USER, USER])
        .ends("list", 0),
        case("a bare address", Site::v8()).to(PLAIN).asks([USER]),
        case("a port", Site::v6())
            .to(&format!("{PLAIN}:8080"))
            .asks([USER]),
        case("http:// before it", Site::v6()).asks([USER]),
        asked_for,
        no_http,
        only_user,
        only_password,
        failed("a closed port", Site::v8()).to("127.0.0.162:9"),
        https,
        failed("no address", Site::v8()).to(" "),
        failed("no host", Site::v8()).to("http://"),
        failed("another scheme", Site::v8()).to(&format!("ftp://{PLAIN}")),
        failed("a wrong port", Site::v8()).to(&format!("{PLAIN}:99999")),
        failed(
            "a login with no answer",
            Site::v8().with("POST /api/auth", [NONE.to_vec()]),
        ),
        failed(
            "no session cookie",
            Site::v6().with("GET /login.cgi", [ok("<html>")]),
        ),
        failed(
            "a first status with no answer",
            Site::v8().with("GET /status.cgi", [NONE.to_vec()]),
        ),
        failed(
            "a first status with a 500",
            Site::v8().with("GET /status.cgi", [page_of(500)]),
        ),
    ]
}

/// The four failures of a read after the login, of `path`, once it was well answered as `first` says
/// (E03-REQ-43, 44, 44.1).
fn failures(site: &Site, path: &'static str, first: Option<Vec<u8>>) -> [(String, Site); 4] {
    let answers = |bad: Vec<u8>| [first.clone().unwrap_or(bad.clone()), bad];
    let lost = || to(302, "/login.cgi");
    let of = |what: &str| format!("{path}: {what}");
    [
        (
            of("no answer"),
            site.clone().with(path, answers(NONE.to_vec())),
        ),
        (of("500"), site.clone().with(path, answers(page_of(500)))),
        (
            of("rejected"),
            site.clone().with(path, answers(page_of(403))),
        ),
        (
            of("refused"),
            site.clone().with_one_login().with(path, answers(lost())),
        ),
    ]
}

/// What fails once logged in (E03-REQ-43, 44 to 44.4).
fn reads() -> Vec<Case> {
    let mut cases = Vec::new();
    let good = ok(status("v8.7.19").to_string());
    let (v8, v6) = (Site::v8(), Site::v6());
    // The status and the configuration end it: with no notice.
    for (path, first) in [("GET /status.cgi", Some(good)), ("GET /getcfg.cgi", None)] {
        for (name, site) in failures(&v8, path, first) {
            cases.push(case(&name, site).ends("failed", 0));
        }
    }
    // The limits, only on airOS 6: with no notice either.
    for (name, site) in failures(&v6, "GET /getboardinfo.sh", None) {
        cases.push(case(&name, site));
    }
    // Test mode: each but the 500, which is as no test.
    for (site, path) in [(&v8, "GET /test_mode.cgi"), (&v6, "GET /system.cgi")] {
        for (n, (name, site)) in failures(site, path, None).into_iter().enumerate() {
            cases.push(case(&name, site).tells(usize::from(n != 1)));
        }
    }
    for (name, site) in failures(&v8, "GET /api/warnings", None) {
        cases.push(case(&name, site));
    }
    // A test whose status fails, and one whose text cannot be made.
    let test = |third: Vec<u8>| {
        let good = ok(status("v8.7.19").to_string());
        Site::v8()
            .with("GET /test_mode.cgi", [testing(json!(60))])
            .with("GET /status.cgi", [good.clone(), good, third])
            .with("GET /getcfg.cgi", [waiting(&configuration(""))])
    };
    cases.push(case("a test with no status", test(page_of(500))).tells(2));
    let mut odd = status("v8.7.19");
    odd["wireless"] = json!(["made-up"]);
    cases.push(case(ODD_TEST, test(ok(odd.to_string()))).tells(2));
    // A firmware that waits, whose text cannot be made.
    let good = ok(status("v8.7.19").to_string());
    let warnings =
        json!({"emergReasonCode": 0, "firmware": {"uploaded": true, "version": "WA.v9"}});
    let site = Site::v8()
        .with("GET /status.cgi", [good, ok(odd.to_string())])
        .with("GET /api/warnings", [ok(warnings.to_string())]);
    cases.push(case(ODD_FIRMWARE, site).tells(2));
    cases
}

const ODD_TEST: &str = "a test with an odd wireless";
const ODD_FIRMWARE: &str = "a firmware with an odd wireless";

/// Each notice (E03-REQ-45 to 45.3, 45.5).
fn notices() -> Vec<Case> {
    let mut cases = vec![
        case("everything", Site::with_everything())
            .to(&format!("http://{SENDS}"))
            .tells(6),
    ];
    let keys = |count: usize| -> String {
        let key = |n| format!("made.up.{n}=a\nmade.up.{n}=b\n");
        (0..count).map(key).collect()
    };
    for (name, more) in [
        (
            "one repeated key",
            "wireless.1.ssid=1\nwireless.1.ssid=2\nwireless.1.ssid=1\n".to_owned(),
        ),
        (
            "a protected one",
            "users.1.password=made-up-a\nusers.1.password=made-up-b\n".to_owned(),
        ),
        ("eight", keys(8)),
        ("nine", keys(9)),
    ] {
        let cfg = ok(configuration(&more));
        let site = Site::v8().with("GET /getcfg.cgi", [cfg]);
        cases.push(case(name, site).tells(1));
    }
    let first = format!("{}radio.1.k0=again\n", configuration(""));
    let site = Site::v6().with("GET /cfg.cgi", [ok(first)]);
    cases.push(case("the first entry of airOS 6", site).tells(1));

    let mut elsewhere = status("v8.7.19");
    elsewhere["wireless"]["frequency"] = json!(5745);
    let [same, elsewhere] = [status("v8.7.19"), elsewhere].map(|status| ok(status.to_string()));
    let test = |left: Value| Site::v8().with("GET /test_mode.cgi", [testing(left)]);
    let on_another = test(json!(30)).with("GET /status.cgi", [same.clone(), same, elsewhere]);
    let v6 = "var testmode = 'on';\nvar testtime_left = 90;";
    for (name, site) in [
        ("a test", test(json!(150))),
        ("a test at its end", test(json!(0))),
        ("a test with no time", test(Value::Null)),
        ("a test on another frequency", on_another),
        (
            "a test on airOS 6",
            Site::v6().with("GET /system.cgi", [ok(v6)]),
        ),
        (
            "a backup",
            Site::v8().with("GET /getcfg.cgi", [waiting(&configuration(""))]),
        ),
    ] {
        cases.push(case(name, site).tells(1));
    }

    let warned = |warnings: Value| Site::v8().with("GET /api/warnings", [ok(warnings.to_string())]);
    for (code, tells) in [
        (json!(-1), 0),
        (json!(0), 1),
        (json!(1), 1),
        (json!(2), 1),
        (json!(3), 1),
        (json!(4), 1),
        (json!("2"), 1),
        (json!("x"), 0),
    ] {
        let site = warned(json!({"emergReasonCode": code}));
        cases.push(case(&format!("the emergency {code}"), site).tells(tells));
    }
    cases.extend(firmwares());
    cases
}

/// What waits as a firmware.
fn firmwares() -> Vec<Case> {
    let with = |firmware: Value, status: Value| {
        let warnings = json!({"firmware": firmware}).to_string();
        let site = Site::v8().status(&status);
        site.with("GET /api/warnings", [ok(warnings)])
    };
    let mut wide = status("v8.7.19");
    wide["wireless"]["chanbw"] = json!(30);
    let is = || status("v8.7.19");
    let mut bare = is();
    bare["host"] = json!({"hostname": "Tower"});
    let firmwares = [
        (
            "another",
            json!({"uploaded": 1, "version": "WA.v8.7.11"}),
            is(),
            1,
        ),
        (
            "a third party's",
            json!({"uploaded": true, "version": "x", "isThirdParty": true}),
            is(),
            1,
        ),
        (
            "the same",
            json!({"uploaded": true, "version": "WA.v8.7.19"}),
            is(),
            1,
        ),
        ("no version", json!({"uploaded": true}), is(), 1),
        // (the same one, for its web too; and the note of a firmware that is not recognized)
        (
            "the same as none",
            json!({"uploaded": true, "version": "WA."}),
            bare,
            2,
        ),
        (
            "too old for 30 MHz",
            json!({"uploaded": true, "version": "WA.v7.1.4"}),
            wide,
            1,
        ),
        (
            "not uploaded",
            json!({"uploaded": false, "version": "WA.v8.7.11"}),
            is(),
            0,
        ),
        ("no object", json!(["uploaded"]), is(), 0),
    ];
    let cases = firmwares.map(|(name, firmware, status, tells)| {
        case(&format!("a firmware: {name}"), with(firmware, status)).tells(tells)
    });
    cases.into()
}

/// E03-REQ-40, 40.5 to 40.8, 41, 41.1, 41.3, 43 to 43.2, 44 to 44.4 and 45 to 45.3, 45.5.
#[test]
fn both_connect_alike() {
    if outside("both_connect_alike").unwrap() {
        return;
    }
    let mut cases = logins();
    cases.extend(reads());
    cases.extend(notices());
    cases.push(case("nothing to say, airOS 8", Site::v8()));
    cases.push(case("nothing to say, airOS 6", Site::v6()));
    compare("both-connect", &cases, |_, case, log, data| {
        let report = data.path().join(ERROR_FILE);
        if ![ODD_TEST, ODD_FIRMWARE].contains(&case.name.as_str()) {
            assert!(!report.exists(), "{}", case.name);
            return;
        }
        // E03-REQ-44.3, 44.4: the Python's error, for its user alone.
        let slip = "AttributeError: 'list' object has no attribute 'get'\n";
        assert!(fs::read_to_string(&report).unwrap().ends_with(slip));
        assert_eq!(mode(&report).unwrap(), 0o600);
        fs::remove_file(&report).unwrap();
        let told = tr("Unexpected error", &[]);
        let told = only(log, "notice").iter().filter(|n| n[1] == told).count();
        assert_eq!(told, 1);
    })
    .unwrap();
}

/// E03-REQ-40.7: `recent.json` after one connection and the next, with the address typed in each way,
/// and with another user in the second try.
#[test]
fn both_remember_the_same() {
    if outside("both_remember_the_same").unwrap() {
        return;
    }
    let twice = Site::v8().with("POST /api/auth", [refused(), api(1)]);
    let mut cases = vec![
        case("http:// before it", Site::v8()),
        case("a port", Site::v8()).to(&format!("{PLAIN}:8080")),
        case("behind HTTPS", Site::v8()).to(SENDS),
        case("a name", Site::v8()).to("localhost:8080"),
        case("another user", twice)
            .to(PLAIN)
            .asks([["ubnt", "made-up-1"], ["ñandú", "made-up-2"]]),
        case("again", Site::v8()).to(&format!("http://{PLAIN}:8080")),
    ];
    for case in &mut cases {
        case.keeps = true;
    }
    let sites = Arc::new(cases.iter().map(|case| case.site.clone()).collect());
    let _here = web("127.0.0.1:8080", &sites, &Log::default(), |_| {}).unwrap();
    let addresses = RefCell::new(Vec::new());
    compare("both-remember", &cases, |language, _, log, _| {
        let recent = only(log, "recent");
        assert_eq!(recent.len(), 1);
        let recent: Value = serde_json::from_str(recent[0][1].as_str().unwrap()).unwrap();
        if language == "es" {
            addresses.replace(recent.as_array().unwrap().clone());
        }
    })
    .unwrap();
    let expected = json!([
        {"target": "127.0.0.160:8080", "user": "ubnt"},
        {"target": "127.0.0.160", "user": "ñandú"},
        {"target": "localhost:8080", "user": "ubnt"},
        {"target": "127.0.0.161", "user": "ubnt"},
    ]);
    assert_eq!(Value::from(addresses.take()), expected);
}

/// A status with that `host`.
fn hosted(host: Value) -> Site {
    let mut status = status("v8.7.19");
    status["host"] = host;
    Site::v8().status(&status)
}

/// E03-REQ-40.8: the name, the model, the firmware and the address, as the Python's `title` and `base`
/// give them.
#[test]
fn both_name_it_alike() {
    if outside("both_name_it_alike").unwrap() {
        return;
    }
    let fw = "v8.7.19";
    let cases = [
        case(
            "a name and a model",
            hosted(json!({"hostname": "Tower", "devmodel": "NanoBeam", "fwversion": fw})),
        ),
        case("neither", hosted(json!({"fwversion": fw}))).to(&format!("{PLAIN}:8080")),
        case(
            "empty ones",
            hosted(json!({"hostname": "", "devmodel": "", "fwversion": fw})),
        )
        .to(SENDS),
        case(
            "spaces",
            hosted(json!({"hostname": " Tower ", "devmodel": "  NanoBeam 5AC ", "fwversion": fw})),
        ),
        case("no host", hosted(json!({}))).tells(1),
    ];
    let named = RefCell::new(Vec::new());
    compare("both-name", &cases, |language, case, log, _| {
        if let Some(entry) = only(log, "connected").first().filter(|_| language == "en") {
            named
                .borrow_mut()
                .push((case.name.clone(), entry[1].clone(), entry[2].clone()));
        }
    })
    .unwrap();
    let expected = [
        (
            "a name and a model",
            "Tower · NanoBeam · airOS v8.7.19",
            "http://127.0.0.160",
        ),
        ("neither", PLAIN, "http://127.0.0.160:8080"),
        ("empty ones", SENDS, "https://127.0.0.161"),
        (
            "spaces",
            " Tower  · NanoBeam 5AC · airOS v8.7.19",
            "http://127.0.0.160",
        ),
        ("no host", PLAIN, "http://127.0.0.160"),
    ];
    let expected = expected.map(|(case, title, at)| (case.to_owned(), title.into(), at.into()));
    assert_eq!(named.take(), expected);
}

/// E03-REQ-40.8: a `host` that is no object is as none, and so is a `devmodel` that is no text. The
/// Python ends with an error in its main menu (`docs/design.md`): up to there, both do the same.
#[test]
fn an_odd_host_or_model_is_as_none() {
    if outside("an_odd_host_or_model_is_as_none").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    // (with an odd host, one note: that its firmware was not recognized)
    let hosts = [json!(["made-up"]), json!("made-up"), json!(5)];
    let hosts = hosts.map(|host| case(&host.to_string(), hosted(host)).tells(1));
    let models = [json!(5), json!(["made-up"]), json!({"made": "up"})].map(|model| {
        let host = json!({"hostname": "Tower", "devmodel": model, "fwversion": "v8.7.19"});
        case(&host.to_string(), hosted(host))
    });
    // (and a firmware that waits, whose text needs that host: an unexpected error in its place)
    let firmware = json!({"firmware": {"uploaded": true, "version": "WA.v9"}}).to_string();
    let site = hosted(json!(["made-up"])).with("GET /api/warnings", [ok(firmware)]);
    let waiting = case("a firmware with an odd host", site).tells(2);
    let names = [PLAIN, PLAIN, PLAIN, "Tower", "Tower", "Tower", PLAIN];
    let cases = hosts.into_iter().chain(models).chain([waiting]);
    let cases: Vec<Case> = cases.collect();
    let beside = Beside::new("odd-host", &cases).unwrap();
    let theirs = beside.pythons("en", &cases).unwrap();
    assert_eq!(theirs.len(), cases.len());
    let data = beside.data("rust", "en");
    for (n, (case, theirs)) in cases.iter().zip(theirs).enumerate() {
        let mut theirs = as_ours(theirs, &data.path().join(ERROR_FILE));
        let ended = theirs.pop().unwrap();
        assert_eq!(
            (&ended[0], &ended[1]),
            (&json!("raised"), &json!("AttributeError")),
            "{}",
            case.name
        );
        let ours = case.made("en", n, &data, &beside.log).unwrap();
        let mut ours = as_theirs(ours, "en", n).unwrap();
        let connected = json!(["connected", names[n], "http://127.0.0.160"]);
        assert_eq!(only(&ours, "connected"), [&connected], "{}", case.name);
        assert_eq!(only(&ours, "snapshot").len(), 1, "{}", case.name);
        assert_eq!(only(&ours, "notice").len(), case.ends.1, "{}", case.name);
        assert_eq!(ours.pop().unwrap()[0], case.ends.0, "{}", case.name);
        ours.retain(|entry| entry[0] != "connected");
        assert_eq!(ours, theirs, "{}", case.name);
    }
}

/// E03-REQ-40, 46: a connection to the simulator, over HTTP and behind TLS, but for the Python's daily
/// check, which is its last request.
#[test]
fn both_leave_the_same_journal() {
    if outside("both_leave_the_same_journal").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    let scratch = Scratch::new("both-journal").unwrap();
    let log = Log::default();
    let _hears = hears(&log).unwrap();
    for (version, requests, check) in [(8, 8, 1), (6, 13, 0)] {
        let path = scratch.path(&format!("{version}.jsonl"));
        let (plain, behind) = (
            format!("127.0.0.16{version}"),
            format!("127.0.0.17{version}"),
        );
        let web = simulator(version, &plain, 80, Some(&path)).unwrap();
        let name = format!("both-journal-{version}");
        let _front = Front::start(&name, &format!("{behind}:443"), web, &[]).unwrap();
        let mut seen = 0;
        let mut journal = || {
            let mut new = journal(&path).unwrap().split_off(seen);
            seen += new.len();
            for entry in &mut new {
                without_session(entry);
                let headers = entry["headers"].as_array_mut().unwrap();
                headers.retain(|header| header[0] != "User-Agent"); // (it says which program)
            }
            new
        };
        for target in [format!("http://{plain}"), behind] {
            let mut case = case("the simulator", Site::default()).to(&target);
            case.login = [Some("ubnt"); 2];
            python(CONNECT, &scratch.path("python"), &[case.line("en", 0)]).unwrap();
            assert_eq!(log.take().last().unwrap()[0], "main", "airOS {version}");
            let mut theirs = journal();
            let ours = case
                .made("en", 0, &data_dir(&scratch.path("rust")), &log)
                .unwrap();
            assert_eq!(
                ours.last().unwrap()[0],
                "main",
                "airOS {version}: {ours:#?}"
            );
            let ours = journal();
            for daily in theirs.split_off(theirs.len() - check) {
                assert_eq!(
                    (&daily["method"], &daily["path"]),
                    (&json!("POST"), &json!("/api/fw/update-check"))
                );
            }
            for (ours, theirs) in ours.iter().zip(&theirs) {
                assert_eq!(ours.to_string(), theirs.to_string(), "airOS {version}");
            }
            let counts = (ours.len(), theirs.len());
            assert_eq!(counts, (requests, requests), "airOS {version}");
        }
    }
}
