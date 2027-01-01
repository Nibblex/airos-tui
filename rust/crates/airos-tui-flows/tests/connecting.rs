//! `Session::connect` by itself, with the test as the interface (E03-REQ-40 to 45; INV-4, INV-9): its
//! form, what ends it, what it gives and keeps, and a stop at every step. `connect.rs` has what it
//! does beside the Python. Every user, password and session here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{install, set_language, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{Connect, Given, What};
use airos_tui_flows::look::has_airview;
use airos_tui_flows::prompt::{Held, Kind, Level, Problem};
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::Tools;
use airos_tui_io::clock::{Clock as _, Stop};
use airos_tui_io::data::DataDir;
use airos_tui_io::error::Error;
use airos_tui_io::panic::ERROR_FILE;
use airos_tui_io::recent::RECENT_FILE;
use airos_tui_testing::{Scratch, catalog, python};
use common::{R, Web, data_dir, outside};
use face::{
    FIRMWARE, Face, Hands, Log, NONE, Site, USER, agent, api, api_with, asked, configuration,
    connect_to, locked, login_page, ok, only, page_of, refused, requests, status, testing, to,
    too_deep, web,
};
use serde_json::{Value, json};

/// An antenna of a test, alone at its address, and the Data folder of who connects to it.
struct Stand {
    log: Log,
    web: Web,
    scratch: Scratch,
}

impl Stand {
    /// `then` is called with each request, before its answer.
    fn new(name: &str, at: &str, site: Site, then: impl Fn(&str) + Send + 'static) -> R<Self> {
        let log = Log::default();
        Ok(Self {
            web: web(&format!("{at}:0"), &Arc::new(vec![site]), &log, then)?,
            scratch: Scratch::new(name)?,
            log,
        })
    }

    fn data(&self) -> DataDir {
        data_dir(&self.scratch.path(""))
    }

    fn face(&self) -> Face {
        Face::new(&self.log, &self.data())
    }

    fn remembers(&self) -> bool {
        self.data().path().join(RECENT_FILE).exists()
    }

    /// Connecting to it with that login known. Its address says that it has only HTTP.
    fn to(&self, login: [Option<&str>; 2]) -> Connect {
        let target = format!("http://{}", self.web.at);
        connect_to(&target, login, &agent("rust", "en", 0), &self.data())
    }
}

/// The login of `USER`, known.
const KNOWN: [Option<&str>; 2] = [Some(USER[0]), Some(USER[1])];

fn connects(face: &Face, to: Connect) -> Result<Option<Session>, Error> {
    face.connects(1, to, Some)
}

fn nothing(_: &str) {}

/// The kinds of the entries of a log.
fn kinds(log: &[Value]) -> Vec<&str> {
    log.iter().filter_map(|entry| entry[0].as_str()).collect()
}

/// E03-REQ-40.1 to 40.4, 47.3: what is asked, by what is known, on the first try.
#[test]
fn the_login_form() {
    let login = |known: [Option<&str>; 2]| {
        let site = Site::v8();
        let stand = Stand::new("login-form", "127.0.0.170", site, nothing).unwrap();
        let mut face = stand.face();
        face.logins = vec![["given".to_owned(), "made-up".to_owned()]].into();
        let mut to = stand.to(known);
        to.suggested = "suggested".to_owned();
        let target = to.target.clone();
        assert!(connects(&face, to).unwrap().is_some());
        let log = stand.log.take();
        let auth = log.iter().find(|entry| asked(entry) == "POST /api/auth");
        let sent = auth.unwrap()[1].as_str().unwrap().rsplit("\r\n").next();
        let sent = sent.unwrap().to_owned();
        let forms = face.forms.take();
        let Some((form, problems)) = forms.first() else {
            return (sent, None);
        };
        assert_eq!((forms.len(), problems.len()), (1, 0));
        // (asked once its web was found, and that it needs no setup)
        let order = ["progress", "request", "request", "form", "progress"];
        assert_eq!(kinds(&log)[..5], order);
        assert_eq!(form.title, format!("Connect to {target}"));
        assert_eq!(
            (form.accept.as_str(), form.back.as_str()),
            ("Connect", "Back")
        );
        assert!(form.enter_accepts && form.text.is_empty());
        let [user, password] = &form.fields[..] else {
            panic!("{} fields", form.fields.len());
        };
        assert_eq!(
            (user.label.as_str(), password.label.as_str()),
            ("User", "Password")
        );
        for field in &form.fields {
            let help = "The password is asked on screen or taken from AIROS_PASSWORD.";
            assert_eq!((field.help.as_str(), &field.reason), (help, &None));
        }
        let wrong = |text: &str| user.problem(&Held::Text(text.to_owned()));
        assert_eq!(wrong("").as_deref(), Some("User is required"));
        assert_eq!(wrong("a"), None);
        assert_eq!(password.problem(&Held::Text(String::new())), None);
        let (Kind::Text(user), Kind::Password(password)) = (&user.kind, &password.kind) else {
            panic!("other fields");
        };
        (sent, Some((user.clone(), password.clone(), form.focus)))
    };
    let asked = |user: &str, password: &str, focus| {
        let sent = "username=given&password=made-up".to_owned();
        (sent, Some((user.to_owned(), password.to_owned(), focus)))
    };
    let sent = |form: &str| (form.to_owned(), None);
    let p = "made-up-password";
    assert_eq!(
        login(KNOWN),
        sent("username=ubnt&password=made-up-password")
    );
    assert_eq!(
        login([Some("ubnt"), Some("")]),
        sent("username=ubnt&password=")
    );
    assert_eq!(login([Some("ubnt"), None]), asked("ubnt", "", 1));
    assert_eq!(login([None, Some(p)]), asked("suggested", p, 0));
    assert_eq!(login([None, None]), asked("suggested", "", 0));
    // (an empty user is none, and an empty password is one)
    assert_eq!(login([Some(""), Some(p)]), asked("suggested", p, 0));
    assert_eq!(login([None, Some("")]), asked("suggested", "", 0));
}

/// E03-REQ-40.4 to 40.6, 47.3, 47.4: an empty user is sent back, and a refused login asks again, with
/// its reason, which does not stop an empty password.
#[test]
fn the_login_form_again() {
    let site = Site::v8().with("POST /api/auth", [refused(), api(1)]);
    let stand = Stand::new("login-again", "127.0.0.170", site, nothing).unwrap();
    let face = stand.face();
    let logins = [["", "made-up"], ["admin", "made-up"], ["admin", ""]];
    face.logins
        .replace(logins.map(|l| l.map(str::to_owned)).into());
    let session = connects(&face, stand.to([None, None])).unwrap().unwrap();
    assert_eq!(
        (session.device.username.as_str(), &*session.device.host),
        ("admin", "127.0.0.170")
    );
    let forms = face.forms.take();
    let [(first, none), (same, problems), (second, no_more)] = &forms[..] else {
        panic!("{} forms", forms.len());
    };
    assert!(Arc::ptr_eq(first, same) && none.is_empty() && no_more.is_empty());
    let required = Problem {
        level: Level::Error,
        text: "User is required".to_owned(),
        fields: vec![0],
    };
    assert_eq!(problems, &[required]);
    assert_eq!(
        (&second.title, &second.accept),
        (&first.title, &first.accept)
    );
    assert_eq!((second.focus, second.enter_accepts), (1, true));
    let [user, password] = &second.fields[..] else {
        panic!("{} fields", second.fields.len());
    };
    assert!(matches!(&user.kind, Kind::Text(start) if start == "admin"));
    assert!(matches!(&password.kind, Kind::Password(start) if start.is_empty()));
    let reason = "Wrong user or password (Invalid credentials.).";
    assert_eq!(
        (&user.reason, password.reason.as_deref()),
        (&None, Some(reason))
    );
    // From the probe again, with a client of its own: nothing of the first one's session.
    let log = stand.log.take();
    let tries = ["GET /", "GET /api/info/public", "POST /api/auth"];
    let pages = |path: &str| path.split('?').next().unwrap_or_default().to_owned();
    let sent: Vec<String> = requests(&log).into_iter().map(pages).collect();
    assert_eq!(
        (&sent[..3], &sent[3..6]),
        (&tries.map(str::to_owned)[..], &tries.map(str::to_owned)[..])
    );
    assert_eq!(
        kinds(&log).iter().filter(|kind| **kind == "recent").count(),
        1
    );
}

/// E03-REQ-114.3: it says that the password that it was given was refused, each time that it is, and
/// nothing of another one that was typed.
#[test]
fn the_password_given_is_refused() {
    let given = "made-up-given";
    let known = [Some("ubnt"), Some(given)];
    let unknown = [None, Some(given)];
    // What the user types each time that the form comes, and how many refusals of the given one.
    type Case<'a> = ([Option<&'a str>; 2], &'a [&'a str], usize);
    let cases: [Case<'_>; 7] = [
        (known, &[], 1),
        (known, &["made-up-other"], 1),
        (known, &[given], 2),
        (unknown, &[given], 1),
        (unknown, &["made-up-other"], 0),
        ([Some("ubnt"), Some("")], &[], 1),
        ([Some("ubnt"), None], &[""], 0),
    ];
    for (login, typed, refusals) in cases {
        let site = Site::v8().with("POST /api/auth", [refused()]);
        let stand = Stand::new("given", "127.0.0.170", site, nothing).unwrap();
        let face = stand.face();
        let logins = typed.iter().map(|p| ["ubnt", p].map(str::to_owned));
        face.logins.replace(logins.collect());
        assert!(connects(&face, stand.to(login)).unwrap().is_none());
        assert_eq!(face.refusals.get(), refusals, "{login:?}, {typed:?}");
    }
    // One that is taken, a page that fails and a slip are no refusal.
    for login in [api(1), NONE.to_vec(), page_of(500), too_deep()] {
        let site = Site::v8().with("POST /api/auth", [login]);
        let stand = Stand::new("given", "127.0.0.170", site, nothing).unwrap();
        let face = stand.face();
        let _ = connects(&face, stand.to(known));
        assert_eq!(face.refusals.get(), 0);
    }
    // Nor is a status that is rejected after a good login, whose reason the form says.
    let site = Site::v8().with("GET /status.cgi", [page_of(403)]);
    let stand = Stand::new("given", "127.0.0.170", site, nothing).unwrap();
    let face = stand.face();
    face.logins.take();
    assert!(connects(&face, stand.to(known)).unwrap().is_none());
    assert_eq!((face.refusals.get(), face.forms.borrow().len()), (0, 1));
    // The user stops it while the antenna answers: it is said all the same.
    let stop = Arc::<Mutex<Option<Stop>>>::default();
    let stops = Arc::clone(&stop);
    let then = move |request: &str| {
        if request.starts_with("POST /api/auth") {
            locked(&stops).iter().for_each(Stop::set);
        }
    };
    let site = Site::v8().with("POST /api/auth", [refused()]);
    let stand = Stand::new("given", "127.0.0.170", site, then).unwrap();
    let mut face = stand.face();
    face.at_event = Box::new(move |event| {
        if let What::Progress(_, Some(progress)) = &event.what {
            *locked(&stop) = Some(progress.clone());
        }
        true
    });
    assert!(connects(&face, stand.to(known)).unwrap().is_none());
    assert_eq!((face.refusals.get(), face.forms.borrow().len()), (1, 0));
}

/// E03-REQ-40.14: a cancel ends it, with nothing more sent, on the first try and on the second.
#[test]
fn a_cancel_ends_it() {
    let site = Site::v8().with("POST /api/auth", [refused()]);
    for (tries, sent) in [(0, 2), (1, 5)] {
        let stand = Stand::new("login-cancel", "127.0.0.170", site.clone(), nothing).unwrap();
        let face = stand.face();
        face.logins.borrow_mut().truncate(tries);
        assert!(connects(&face, stand.to([None, None])).unwrap().is_none());
        let log = stand.log.take();
        assert_eq!(
            (requests(&log).len(), log.last().unwrap()[0].as_str()),
            (sent, Some("form"))
        );
        assert!(only(&log, "notice").is_empty() && !stand.remembers());
    }
}

/// E03-REQ-41 to 41.2, 40.14: "Do not connect", and Esc.
#[test]
fn no_means_nothing_more() {
    for answer in [Some(1), None] {
        let stand = Stand::new("no-http", "127.0.0.171", Site::v8(), nothing).unwrap();
        let mut face = stand.face();
        face.http = answer;
        for known in [KNOWN, [None, None]] {
            let mut to = stand.to(known);
            to.target = stand.web.at.to_string();
            assert!(connects(&face, to).unwrap().is_none());
            let log = stand.log.take();
            assert_eq!(kinds(&log), ["progress", "request", "decide"]);
            assert_eq!(requests(&log), ["GET /"]);
        }
        let decisions = face.decisions.take();
        let decision = decisions.first().unwrap();
        assert_eq!(decision.buttons, ["Connect over HTTP", "Do not connect"]);
        assert_eq!((decision.focus, decision.limit), (1, None));
        // (E03-REQ-110.1: a warning, with its whole text in its order)
        assert!(decision.warns);
        assert!(
            decision
                .text
                .ends_with("(With http:// before the address, or --http, this is not asked.)")
        );
        assert!(decision.warnings.is_empty() && !stand.remembers());
    }
}

/// E03-REQ-42, 42.1.
#[test]
fn a_first_setup_is_told() {
    let v8 = |info: Value| Site::v8().with("GET /api/info/public", [ok(info.to_string())]);
    let v6 = |page: &str| Site::v6().with("GET /login.cgi", [login_page(page)]);
    let sites = [
        v8(json!({"setup_data": {"rd_countries": []}})),
        v8(json!({"setup_complete": true, "default_password": true})),
        v6("var x = { first_login : true, y: 1 };"),
        v6(r#"<input type="password" name="password2" id="p2">"#),
    ];
    for site in sites {
        for known in [KNOWN, [None, None]] {
            let stand = Stand::new("first-setup", "127.0.0.172", site.clone(), nothing).unwrap();
            let to = stand.to(known);
            let text = format!(
                "{} waits for its first setup. This version cannot do it yet: use its web, or \
                 airos-tui 2.x.",
                to.target
            );
            assert!(connects(&stand.face(), to).unwrap().is_none());
            let log = stand.log.take();
            let notice = json!(["notice", "Please Set Up Your Device", text]);
            assert_eq!(log.last(), Some(&notice));
            let told: Vec<&str> = kinds(&log)
                .into_iter()
                .filter(|kind| *kind != "request")
                .collect();
            assert_eq!(told, ["progress", "notice"]);
            assert!(
                requests(&log).iter().all(|asked| asked.starts_with("GET ")),
                "{log:?}"
            );
            assert!(!stand.remembers());
        }
    }
    // (one that did it already has nothing to say)
    let done = v8(json!({"setup_data": {}, "setup_complete": true}));
    let stand = Stand::new("first-setup", "127.0.0.172", done, nothing).unwrap();
    assert!(connects(&stand.face(), stand.to(KNOWN)).unwrap().is_some());
}

/// E03-REQ-43.3: with each step that a slip of the program ends, and what it sent and told up to then.
#[test]
fn a_slip_ends_it() {
    let good = || ok(status("v8.7.19").to_string());
    let sites = [
        (
            Site::v8().with("GET /status.cgi", [too_deep()]),
            "GET /status.cgi",
            false,
        ),
        (
            Site::v8().with("GET /status.cgi", [good(), too_deep()]),
            "GET /status.cgi",
            true,
        ),
        // (one with everything to say, but for what comes after)
        (
            Site::with_everything().with("GET /api/warnings", [too_deep()]),
            "GET /api/warnings",
            true,
        ),
        // (the limits: the board's page loses the session, and the new login is what is too deep)
        (
            Site::v6()
                .with("GET /getboardinfo.sh", [to(302, "/login.cgi")])
                .with("POST /api/auth", [page_of(404), too_deep()]),
            "POST /api/auth",
            true,
        ),
    ];
    for (site, last, remembered) in sites {
        let stand = Stand::new("slip", "127.0.0.173", site, nothing).unwrap();
        let error = connects(&stand.face(), stand.to(KNOWN)).err().unwrap();
        assert!(matches!(&error, Error::Bug { class, .. } if class == "RecursionError"));
        let log = stand.log.take();
        assert_eq!(asked(log.last().unwrap()), last);
        let told = only(&log, "notice");
        assert!(
            told.iter().all(|notice| notice[1] != "Unexpected error"),
            "{told:?}"
        );
        assert_eq!(told.len(), if last == "GET /api/warnings" { 4 } else { 0 });
        assert_eq!(stand.remembers(), remembered);
        // (who gets the error reports it)
        assert!(!stand.data().path().join(ERROR_FILE).exists());
    }
}

/// Each request takes 10 s of that clock before its answer.
fn slowly(clock: &Arc<Hands>) -> impl Fn(&str) + Send + 'static {
    let clock = Arc::clone(clock);
    move |_| clock.pass(10.0)
}

/// E03-REQ-40, 40.8 to 40.10: the events, in order, each `Snapshot`, and what the `Session` holds.
#[test]
fn the_events_and_the_session() {
    let clock = Arc::<Hands>::default();
    let everything = Site::with_everything();
    let stand = Stand::new("events", "127.0.0.174", everything, slowly(&clock)).unwrap();
    let mut face = stand.face();
    face.clock = Arc::clone(&clock);
    let session = connects(&face, stand.to(KNOWN)).unwrap().unwrap();
    let log = stand.log.take();
    let told: Vec<&str> = kinds(&log)
        .into_iter()
        .filter(|kind| *kind != "request")
        .collect();
    let expected = [
        "progress",
        "progress",
        "recent",
        "connected",
        "progress",
        "snapshot",
        "notice",
        "notice",
        "notice",
        "notice",
        "notice",
        "notice",
        "snapshot",
    ];
    assert_eq!(told, expected);
    let mut before = status("v7.1.4");
    let cfg = configuration("wireless.1.ssid=one\nwireless.1.ssid=other\n");
    let working = configuration("wireless.1.ssid=other\n");
    let board = json!({"radio.1.txpower.max": "25", "radio.1.chanbw": "10,20,40"});
    let snapshots = face.snapshots.take();
    // (the second status is the fifth request, and the test's, the eighth)
    for (n, when) in [(0, 40.0), (1, 70.0)] {
        let snapshot = &snapshots[n];
        assert_eq!(Value::Object((*snapshot.status).clone()), before);
        assert_eq!(snapshot.when, when);
        assert_eq!(snapshot.config.text(None), working);
        assert_eq!(Value::Object((*snapshot.board).clone()), board);
        assert_eq!(snapshot.flavor, Flavor::V8);
        assert_eq!(snapshot.full_version, FIRMWARE);
        before["wireless"]["frequency"] = json!(5500);
    }
    assert_eq!(cfg.lines().count(), working.lines().count() + 1);
    let last = &snapshots[1];
    assert!(Arc::ptr_eq(&session.status, &last.status) && session.when == last.when);
    assert!(Arc::ptr_eq(&session.original, &last.config));
    assert_eq!(session.original.repeated.len(), 1);
    assert_eq!(session.working.text(None), working);
    assert!(session.limits.is_some());
    assert_eq!(session.warnings.get("emergReasonCode"), Some(&json!(2)));
    assert!(session.tools == Tools::default());
    assert_eq!(session.device.username, USER[0]);
    assert_eq!(face.connected.borrow()[0].user, USER[0]);

    // With no test, one `Snapshot`; and with no limits, no board.
    for (site, notices, board) in [
        (Site::v8(), 0, board),
        (
            Site::v6().with("GET /getboardinfo.sh", [face::NONE.to_vec()]),
            0,
            json!({}),
        ),
    ] {
        let stand = Stand::new("events", "127.0.0.174", site, nothing).unwrap();
        let face = stand.face();
        let session = connects(&face, stand.to(KNOWN)).unwrap().unwrap();
        let log = stand.log.take();
        assert_eq!(only(&log, "notice").len(), notices);
        assert_eq!(
            (
                only(&log, "snapshot").len(),
                kinds(&log).contains(&"recent")
            ),
            (1, true)
        );
        assert_eq!(
            Value::Object((*face.snapshots.borrow()[0].board).clone()),
            board
        );
        assert_eq!(session.limits.is_none(), board == json!({}));
        let snapshot = &face.snapshots.borrow()[0];
        let login = (snapshot.flavor, snapshot.full_version.as_str());
        let expected = [(Flavor::V8, FIRMWARE), (Flavor::V6, "")];
        assert_eq!(login, expected[usize::from(session.limits.is_none())]);
        assert!(session.warnings.is_empty());
    }
}

/// E03-REQ-121.6, 121.9, 121.10: whether the board has airView, as the Python's `airview_offered` says of
/// what the login gave: known as it is connected, or with the first `Snapshot`, once it is read; and with
/// no request more for it.
#[test]
fn whether_the_board_has_airview() {
    const OFFERED: &str = "
from airos_tui.device.client import AirOS
from airos_tui.device.system import airview_offered
for given, page in lines():
    device = AirOS('192.0.2.1', 'made-up', 'made-up')
    device.flavor = 'v8'
    device.login_info = {'boardinfo': given}
    device._req = lambda method, path: (200, {}, page.encode())
    say(airview_offered(device.board_info()))
";
    let gen2 = json!({"radio.1.chains": 2, "radio.2.web_exclude": 1});
    let page = "radio.1.chains=2\nradio.2.web_exclude=1\n";
    // What the login gives of its board, what its page says, and whether that one is asked.
    let cases = [
        (gen2.clone(), page, false),
        (json!({"radio.2.web_exclude": "0"}), page, false),
        (json!({"radio.2.web_exclude": ""}), page, false),
        (json!({"radio.2.web_exclude": null}), page, false),
        (json!({"radio.1.chains": "2"}), page, false),
        (
            json!({"radio.2.web_exclude": 1, "feature.g3": "1"}),
            page,
            false,
        ),
        (json!({}), page, false),
        (json!(page), "radio.1.chains=2\n", false),
        (json!("radio.1.chains=2"), page, false),
        (json!(null), page, true),
        (json!("none"), page, true),
        (json!(["made-up"]), "radio.1.chains=2\n", true),
        (json!(null), "feature.g3=1\nradio.2.web_exclude=1\n", true),
        (json!(null), "nothing", true),
    ];
    let lines: Vec<Value> = cases
        .iter()
        .map(|(given, page, _)| json!([given, page]))
        .collect();
    let theirs = python(OFFERED, &lines);
    assert_eq!(theirs.iter().filter(|has| **has == true).count(), 6);
    let told = |site: Site| {
        let stand = Stand::new("airview", "127.0.0.174", site, nothing).unwrap();
        let face = stand.face();
        assert!(connects(&face, stand.to(KNOWN)).unwrap().is_some());
        let connected = face.connected.borrow()[0].airview;
        let board = Arc::clone(&face.snapshots.borrow()[0].board);
        let sent = face::pages(&stand.log);
        (connected, has_airview(&board), sent)
    };
    let mut plain = told(Site::v8()).2;
    for ((given, page, asked), has) in cases.iter().zip(theirs) {
        let site = Site::v8()
            .with("POST /api/auth", [api_with(1, given)])
            .with("GET /getboardinfo.sh", [ok(page)]);
        let (connected, read, sent) = told(site);
        let name = format!("{given}, {page:?}");
        assert_eq!(connected, (!asked).then_some(read), "{name}");
        assert_eq!(read, has, "{name}");
        // (the page of the board and, where it has one, that of its radio, as always)
        let more = ["GET /getboardinfo.sh", "GET /system.cgi"];
        let (more, same): (Vec<_>, Vec<_>) = sent
            .into_iter()
            .partition(|page| more.contains(&page.as_str()));
        assert_eq!((same, !more.is_empty()), (plain.clone(), *asked), "{name}");
    }
    // airOS 6's login gives none.
    plain = told(Site::v6()).2;
    let site = Site::v6().with("GET /getboardinfo.sh", [ok(page)]);
    assert_eq!(told(site), (None, true, plain));
}

/// E03-REQ-40.11.
#[test]
fn the_progress() {
    for tries in [1, 2] {
        let site = if tries == 1 {
            Site::v8()
        } else {
            Site::v8().with("POST /api/auth", [refused(), api(1)])
        };
        let stand = Stand::new("progress", "127.0.0.175", site, nothing).unwrap();
        let face = stand.face();
        let to = stand.to(KNOWN);
        let connecting = format!("Connecting to {}…", to.target);
        assert!(connects(&face, to).unwrap().is_some());
        let mut expected = [connecting.as_str(), "Logging in as ubnt…"].repeat(tries);
        expected.push("Reading the device's status and configuration…");
        let progresses = face.progresses.take();
        let doing = progresses
            .iter()
            .map(|(progress, _)| progress.doing.as_str());
        assert_eq!(doing.collect::<Vec<_>>(), expected);
        for (progress, stop) in &progresses {
            assert!(progress.stoppable && progress.done.is_none() && stop.is_some());
        }
        // Each one goes before what it says: the probe, the login and the second status.
        let log = stand.log.take();
        let next: Vec<&str> = (log.windows(2))
            .filter(|pair| pair[0][0] == "progress")
            .map(|pair| asked(&pair[1]))
            .collect();
        let mut before = ["GET /", "POST /api/auth"].repeat(tries);
        before.push("GET /status.cgi");
        assert_eq!(next, before);
    }
}

/// E03-REQ-45.4: each notice seen 5 s later, and nothing meanwhile.
#[test]
fn a_notice_waits() {
    let site = Site::with_everything();
    let stand = Stand::new("waits", "127.0.0.176", site, nothing).unwrap();
    let mut face = stand.face();
    face.sees_after = 5.0;
    assert!(connects(&face, stand.to(KNOWN)).unwrap().is_some());
    assert_eq!(face.clock.monotonic(), 30.0);
    let log = stand.log.take();
    let after = log.windows(2).filter(|pair| pair[0][0] == "notice");
    let after: Vec<&Value> = after.map(|pair| &pair[1][0]).collect();
    assert_eq!(after, ["seen"; 6]);
}

/// How a connection is left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The user stops its progress.
    Stopped,
    /// The interface stops the command.
    Left,
    /// The interface ends: it takes no more events, and what it had is dropped.
    Gone,
}

/// What leaves a connection, once there is one, and when.
#[derive(Default)]
struct Leaving {
    progress: Mutex<Option<Stop>>,
    given: Mutex<Option<Given>>,
    /// The number of the entry where it is left, and how.
    at: Option<(usize, Way)>,
}

impl Leaving {
    /// Leaves it, if it is the time. It gives whether the interface is still there.
    fn look(&self, entry: usize) -> bool {
        let Some((_, way)) = self.at.filter(|(at, _)| *at == entry) else {
            return true;
        };
        match way {
            Way::Stopped => locked(&self.progress).iter().for_each(Stop::set),
            Way::Left => locked(&self.given).iter().for_each(Given::stop),
            Way::Gone => drop(locked(&self.given).take()),
        }
        way != Way::Gone
    }
}

/// Connects to that antenna and leaves it at that entry of its log. It gives the log, whether
/// `recent.json` is there, and whether there was a session. `name` is the test's own.
fn left(name: &str, site: &Site, at: Option<(usize, Way)>) -> R<(Vec<Value>, bool, bool)> {
    let leaving = Arc::new(Leaving {
        at,
        ..Leaving::default()
    });
    // The number of the entry that comes now.
    let count = Arc::new(Mutex::new(0));
    let entry = |count: &Arc<Mutex<usize>>| {
        let mut count = locked(count);
        *count += 1;
        *count - 1
    };
    let then = {
        let (leaving, count) = (Arc::clone(&leaving), Arc::clone(&count));
        move |_: &str| {
            leaving.look(entry(&count));
        }
    };
    let stand = Stand::new(name, "127.0.0.177", site.clone(), then)?;
    let mut face = stand.face();
    let kept = Arc::clone(&leaving);
    face.at_event = Box::new(move |event| {
        if let What::Progress(_, Some(stop)) = &event.what {
            *locked(&kept.progress) = Some(stop.clone());
        }
        kept.look(entry(&count))
    });
    let keep = |given| {
        *locked(&leaving.given) = Some(given);
        None
    };
    let session = face.connects(1, stand.to([None, None]), keep);
    let session = session.map_err(|error| error.to_string())?;
    Ok((stand.log.take(), stand.remembers(), session.is_some()))
}

/// How many requests go on after each one, until the client's call under way ends.
fn under_way(site: &Site) -> &'static [usize] {
    if site.is_v8() {
        // (the probe, `/api/info/public`, the login with its status, and one each)
        &[0, 0, 1, 0, 0, 0, 0, 0, 0]
    } else {
        // (the probe, the two pages of before, the login with its status; the status, the
        // configuration, the two pages of the limits, and the test's)
        &[0, 0, 0, 4, 3, 2, 1, 0, 0, 0, 1, 0, 0, 0]
    }
}

/// E03-REQ-40.12, 40.13, 53, 53.1.
#[test]
fn a_stop_at_every_step() {
    let v6 = "var testmode = 'on';\nvar testtime_left = 90;\nvar radio_caps = 2;";
    let v6 = Site::v6().with("GET /system.cgi", [ok(v6)]);
    for site in [Site::with_everything(), v6] {
        let (whole, remembered, session) = left("left", &site, None).unwrap();
        assert!(remembered && session);
        // (`recent.json` is no step: nobody is told of it)
        let recent = kinds(&whole)
            .iter()
            .position(|kind| *kind == "recent")
            .unwrap();
        let steps: Vec<Value> = whole
            .iter()
            .filter(|entry| entry[0] != "recent")
            .cloned()
            .collect();
        let plain = |log: &[Value]| -> Vec<Value> {
            let port = |entry: &Value| match asked(entry) {
                "" if entry[0] == "snapshot" => entry.clone(),
                "" => entry[0].clone(),
                asked => asked.into(),
            };
            log.iter().map(port).collect()
        };
        let mut sent = under_way(&site).iter();
        for (n, step) in steps.iter().enumerate() {
            let is_request = step[0] == "request";
            let more = if is_request { *sent.next().unwrap() } else { 0 };
            for way in [Way::Stopped, Way::Left, Way::Gone] {
                let (log, remembered, session) = left("left", &site, Some((n, way))).unwrap();
                let name = format!("{way:?} at {n}, {}", plain(&steps)[n]);
                assert!(!session, "{name}");
                // (an event that nobody takes is not in the log)
                let last = n + more + usize::from(is_request || way != Way::Gone);
                let had = log
                    .iter()
                    .filter(|entry| entry[0] != "recent")
                    .cloned()
                    .collect::<Vec<_>>();
                assert_eq!(plain(&had), plain(&steps[..last]), "{name}");
                // Left while it logs in, or before, there is no trace of it.
                assert_eq!(remembered, n >= recent, "{name}");
                assert_eq!(kinds(&log).contains(&"recent"), remembered, "{name}");
            }
        }
        assert_eq!(sent.count(), 0, "a request that was not left");
    }
}

/// E03-REQ-40.12: stopped while a read gets no answer, it says nothing of that.
#[test]
fn a_stop_wins_over_an_error() {
    let (whole, ..) = left("left-failing", &Site::v8(), None).unwrap();
    let steps = whole.iter().filter(|entry| entry[0] != "recent");
    let steps: Vec<&str> = steps.map(asked).collect();
    let good = ok(status("v8.7.19").to_string());
    let (read, cfg) = ("GET /status.cgi", "GET /getcfg.cgi");
    for (last, site) in [
        (read, Site::v8().with(read, [good, NONE.to_vec()])),
        (cfg, Site::v8().with(cfg, [NONE.to_vec()])),
    ] {
        let at = steps.iter().rposition(|asked| *asked == last).unwrap();
        for way in [Way::Stopped, Way::Left, Way::Gone] {
            // (`left` fails with an error of the connection)
            let (log, _, session) = left("left-failing", &site, Some((at, way))).unwrap();
            assert!(
                !session && only(&log, "notice").is_empty(),
                "{way:?}: {log:?}"
            );
            assert_eq!(asked(log.last().unwrap()), last, "{way:?}");
        }
    }
}

/// Every file under a folder.
fn files(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            all.extend(files(&path)?);
        } else {
            all.push(fs::read_to_string(&path)?);
        }
    }
    Ok(all)
}

/// INV-4: a connection with a wrong password, a report of a slip of the program, and the password asked
/// again.
#[test]
fn no_file_has_the_password() {
    let mut odd = status("v8.7.19");
    odd["wireless"] = json!(["odd"]);
    let lost = to(302, "/login.cgi");
    let cfg = || ok(configuration(""));
    let site = Site::v8()
        .with("POST /api/auth", [refused(), api(1), refused(), api(2)])
        .with("GET /test_mode.cgi", [testing(json!(60))])
        .with(
            "GET /status.cgi",
            [ok(status("v8.7.19").to_string()), ok(odd.to_string())],
        )
        .with("GET /getcfg.cgi", [cfg(), lost, cfg()]);
    let stand = Stand::new("no-secret", "127.0.0.178", site, nothing).unwrap();
    let face = stand.face();
    let logins = ["made-up-1", "made-up-2", "made-up-3"].map(|p| ["ubnt", p].map(str::to_owned));
    face.logins.replace(logins.into());
    let session = connects(&face, stand.to([None, None])).unwrap().unwrap();
    let events = |event| face.takes(event);
    let asking = Asking::new(2, Stop::new(), face.clock.clone(), &events);
    session
        .request(&asking, |device| device.get_config())
        .unwrap();
    assert!(face.logins.borrow().is_empty(), "each password was used");
    let files = files(&stand.scratch.0).unwrap();
    let has = |text: &str| files.iter().any(|file| file.contains(text));
    assert!(
        files.len() == 2 && has("\"user\": \"ubnt\"") && has("AttributeError"),
        "{files:?}"
    );
    assert!(!has("made-up"), "{files:?}");
}

/// E03-REQ-44.4: where the report cannot be written, the notice says so, and it goes on.
#[test]
fn a_report_that_cannot_be_written() {
    let mut odd = status("v8.7.19");
    odd["wireless"] = json!(["odd"]);
    let good = ok(status("v8.7.19").to_string());
    let site = Site::v8()
        .with("GET /test_mode.cgi", [testing(json!(60))])
        .with("GET /status.cgi", [good, ok(odd.to_string())]);
    let stand = Stand::new("no-report", "127.0.0.178", site, nothing).unwrap();
    let report = stand.data().path().join(ERROR_FILE);
    fs::create_dir_all(&report).unwrap();
    assert!(connects(&stand.face(), stand.to(KNOWN)).unwrap().is_some());
    let text = "Something went wrong in this program. The details are in -.";
    let notice = json!(["notice", "Unexpected error", text]);
    assert_eq!(only(&stand.log.take(), "notice"), [&notice]);
    assert!(report.is_dir());
}

/// What the interface gets in Spanish of a connection over HTTP, with no user first and then with a
/// refused login, and of a first setup.
fn in_spanish() -> R<()> {
    let site = Site::v8().with("POST /api/auth", [refused(), api(1)]);
    let stand = Stand::new("spanish", "127.0.0.179", site, nothing)?;
    let face = stand.face();
    let logins = [["", "made-up"], ["ubnt", "made-up"], USER];
    face.logins
        .replace(logins.map(|l| l.map(str::to_owned)).into());
    let mut to = stand.to([None, None]);
    to.target = stand.web.at.to_string();
    let title = format!("Conectar con {}", to.target);
    let session = connects(&face, to).map_err(|error| error.to_string())?;
    assert!(session.is_some());
    let decisions = face.decisions.take();
    assert_eq!(decisions[0].buttons, ["Conectar por HTTP", "No conectar"]);
    let forms = face.forms.take();
    assert_eq!(forms.len(), 3);
    for (form, _) in &forms {
        assert_eq!(form.title, title);
        assert_eq!([&form.accept, &form.back], ["Conectar", "Volver"]);
        let labels: Vec<&str> = form.fields.iter().map(|f| f.label.as_str()).collect();
        assert_eq!(labels, ["Usuario", "Contraseña"]);
        let help = "La contraseña se pide en pantalla o se toma de AIROS_PASSWORD.";
        assert!(form.fields.iter().all(|field| field.help == help));
    }
    assert_eq!(forms[1].1[0].text, "El usuario es obligatorio");
    let progresses = face.progresses.take();
    assert_eq!(progresses[1].0.doing, "Entrando como ubnt…");

    let info = json!({"default_password": true}).to_string();
    let site = Site::v8().with("GET /api/info/public", [ok(info)]);
    let stand = Stand::new("spanish", "127.0.0.179", site, nothing)?;
    let to = stand.to(KNOWN);
    let text = format!(
        "{} espera su primera configuración. Esta versión todavía no la hace: usa su web, o \
         airos-tui 2.x.",
        to.target
    );
    let session = connects(&stand.face(), to).map_err(|error| error.to_string())?;
    assert!(session.is_none());
    let notice = json!(["notice", "Configura tu equipo", text]);
    assert_eq!(only(&stand.log.take(), "notice"), [&notice]);
    Ok(())
}

/// INV-9: in the catalog, and in what the interface gets; in a process of its own, whose language it
/// changes.
#[test]
fn the_new_texts() {
    if outside("the_new_texts").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    assert_eq!(set_language("es"), "es");
    // (`{target}` and `{user}` stay: they are given none)
    for (text, spanish) in [
        ("Connect over HTTP", "Conectar por HTTP"),
        ("Do not connect", "No conectar"),
        ("Connect to {target}", "Conectar con {target}"),
        ("Password", "Contraseña"),
        ("Got it", "Entendido"),
        ("Logging in as {user}…", "Entrando como {user}…"),
        (
            "{target} waits for its first setup. This version cannot do it yet: use its web, or \
             airos-tui 2.x.",
            "{target} espera su primera configuración. Esta versión todavía no la hace: usa su web, o \
             airos-tui 2.x.",
        ),
        (
            "This version cannot keep or revert it yet: if nobody keeps it in its web, the antenna \
             goes back by itself when the time is over.",
            "Esta versión todavía no puede mantenerlos ni deshacerlos: si nadie los mantiene en su \
             web, la antena vuelve sola a lo de antes cuando se acabe el tiempo.",
        ),
        (
            "This version cannot apply or discard it yet: use its web.",
            "Esta versión todavía no puede aplicarlo ni descartarlo: usa su web.",
        ),
        (
            "Its web shows it each time until it is dismissed there, and so does this program.",
            "Su web lo muestra cada vez hasta que se descarta allí, y este programa también.",
        ),
    ] {
        assert_eq!(tr(text, &[]), spanish);
    }
    in_spanish().unwrap();
}
