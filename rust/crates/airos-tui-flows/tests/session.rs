//! What a `Session` does once connected: the password asked again (E03-REQ-54 to 56.1) and the
//! settings of the web's tools (E03-REQ-63 to 63.2). Every user, password and session here is made up.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;

use std::sync::{Arc, Mutex};

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::prompt::Kind;
use airos_tui_flows::session::Session;
use airos_tui_flows::settings::{Ping, SpeedTest, Tools, Traceroute};
use airos_tui_io::clock::Stop;
use airos_tui_io::error::{Error, Refusal};
use airos_tui_testing::{Scratch, catalog};
use common::{R, Web, data_dir, outside, python};
use face::{
    Face, Log, NONE, Site, USER, agent, api, configuration, connect_to, locked, ok, only, page_of,
    refused, requests, to, web,
};
use serde_json::{Value, json};

/// The password of a user who leaves the command while it logs in with it.
const LEAVES: &str = "made-up-leaves";

/// An antenna with a session on it.
struct Connected {
    session: Session,
    face: Face,
    log: Log,
    /// The requests of its login.
    login: Vec<String>,
    /// The `Stop` of the last command.
    stop: Arc<Mutex<Stop>>,
    _web: Web,
    _scratch: Scratch,
}

impl Connected {
    fn new(at: &str, site: Site) -> R<Self> {
        let log = Log::default();
        let stop = Arc::<Mutex<Stop>>::default();
        let kept = Arc::clone(&stop);
        let leaves = move |request: &str| {
            if request.ends_with(LEAVES) {
                locked(&kept).set();
            }
        };
        let web = web(at, &Arc::new(vec![site]), &log, leaves)?;
        let scratch = Scratch::new(&format!("session-{}", web.at))?;
        let data = data_dir(&scratch.path(""));
        let face = Face::new(&log, &data);
        let target = format!("http://{}", web.at);
        let to = connect_to(&target, USER.map(Some), &agent("rust", "en", 0), &data);
        let session = face.connects(1, to, Some);
        let session = session
            .map_err(|error| error.to_string())?
            .ok_or("no session")?;
        let log_ = log.take();
        let sent = requests(&log_).into_iter().map(str::to_owned);
        let login = sent.skip_while(|asked| asked != "POST /api/auth");
        Ok(Self {
            login: login
                .take_while(|asked| asked != "GET /status.cgi")
                .collect(),
            stop,
            session,
            face,
            log,
            _web: web,
            _scratch: scratch,
        })
    }

    /// A command of two requests, whose user gives that password each time that it is asked, or none.
    /// It gives the second one's value, and leaves what it asked and sent in the log.
    fn command(&self, password: Option<&str>) -> Result<String, Error> {
        let password = password.map(|password| [String::new(), password.to_owned()]);
        self.face
            .logins
            .replace(password.into_iter().cycle().take(3).collect());
        let events = |event| self.face.takes(event);
        let stop = Stop::new();
        locked(&self.stop).clone_from(&stop);
        let asking = Asking::new(2, stop, self.face.clock.clone(), &events);
        self.session.request(&asking, |device| device.status())?;
        self.session.request(&asking, |device| device.get_config())
    }

    /// What was sent since the last time, and how many times something was asked.
    fn sent(&self) -> (Vec<String>, usize) {
        let log = self.log.take();
        let sent = requests(&log).into_iter().map(str::to_owned).collect();
        let asked = log.iter().filter(|entry| entry[0] != "request").count();
        assert_eq!(asked, only(&log, "form").len(), "{log:?}");
        (sent, asked)
    }
}

fn cfg() -> Vec<u8> {
    ok(configuration(""))
}

fn lost() -> Vec<u8> {
    to(302, "/login.cgi")
}

/// E03-REQ-54 to 54.2, 55: in a namespace, for the usual port, and a process of its own, whose
/// language it changes.
#[test]
fn the_password_is_asked_again() {
    if outside("the_password_is_asked_again").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    // (the login of connecting, the one that is refused, and the one with the new password)
    let v8 = Site::v8()
        .with("POST /api/auth", [api(1), refused(), api(2)])
        .with("GET /getcfg.cgi", [cfg(), lost(), cfg()]);
    let index = || to(302, "/index.cgi");
    let v6 = Site::v6()
        .with("POST /login.cgi", [index(), page_of(200), index()])
        .with("GET /cfg.cgi", [cfg(), lost(), cfg()]);
    let ports = [(80, "127.0.0.180"), (8080, "127.0.0.180:8080")];
    for (n, (language, port, target)) in ["en", "es"]
        .into_iter()
        .flat_map(|language| ports.map(|(port, target)| (language, port, target)))
        .enumerate()
    {
        assert_eq!(set_language(language), language);
        for (site, page) in [(&v8, "GET /getcfg.cgi"), (&v6, "GET /cfg.cgi")] {
            // (each web at an address of its own, as they stay; shown as the first one's)
            let version = if site.is_v8() { 8 } else { 6 };
            let host = format!("127.0.{}.{version}", n + 1);
            let there = Connected::new(&format!("{host}:{port}"), site.clone()).unwrap();
            let text = there.command(Some("made-up-new")).unwrap();
            assert_eq!(text, configuration(""));

            let forms = there.face.forms.take();
            let [(form, problems)] = &forms[..] else {
                panic!("{} forms", forms.len());
            };
            let target = target.replace("127.0.0.180", &host);
            let [title, question, accept, back] = if language == "en" {
                let question = format!("Password of ubnt on {target}:");
                ["Could not log in", &question, "Accept", "Cancel"].map(str::to_owned)
            } else {
                let question = format!("Contraseña de ubnt en {target}:");
                ["No se pudo entrar", &question, "Aceptar", "Cancelar"].map(str::to_owned)
            };
            assert_eq!((&form.title, &form.text), (&title, &String::new()));
            assert_eq!((&form.accept, &form.back), (&accept, &back));
            assert!(form.enter_accepts && form.focus == 0 && problems.is_empty());
            let [field] = &form.fields[..] else {
                panic!("{} fields", form.fields.len());
            };
            assert_eq!(
                (&field.label, &field.reason, field.help.as_str()),
                (&question, &None, "")
            );
            assert!(matches!(&field.kind, Kind::Password(start) if start.is_empty()));

            // The command's two requests, the login that is refused, and then the login of connecting
            // with the new password and the second request alone.
            let log = there.log.take();
            let form = log.iter().position(|entry| entry[0] == "form").unwrap();
            let before = requests(&log[..form]);
            assert_eq!(before[..2], ["GET /status.cgi", page]);
            let after = requests(&log[form..]);
            assert_eq!(after[..after.len() - 1], there.login);
            assert_eq!(after.last(), Some(&page));
            let secret = |entry: &Value| {
                let request = entry[1].as_str().unwrap_or_default();
                request.contains("password=made-up-new")
            };
            assert!(log[form..].iter().any(secret), "{log:?}");
            assert!(!log[..form].iter().any(secret));

            // And from then on that is its password.
            assert!(there.command(None).is_ok());
            assert_eq!(
                there.sent(),
                (vec!["GET /status.cgi".to_owned(), page.to_owned()], 0)
            );
        }
    }
}

/// Whether an error is of a kind.
type Is<'a> = &'a dyn Fn(&Error) -> bool;

/// E03-REQ-54.3.
#[test]
fn other_errors_ask_nothing() {
    let rejected =
        |error: &Error| matches!(error, Error::Auth { which, .. } if *which == Refusal::Rejected);
    let of_antenna = |error: &Error| matches!(error, Error::AirOS(_) | Error::Io { .. });
    let kinds: [(Vec<u8>, Is<'_>, usize); 3] = [
        // (with a good login between the two)
        (page_of(403), &rejected, 4),
        (NONE.to_vec(), &of_antenna, 2),
        (page_of(500), &of_antenna, 2),
    ];
    for (bad, is, count) in kinds {
        let site = Site::v8().with("GET /getcfg.cgi", [cfg(), bad]);
        let there = Connected::new("127.0.0.179:0", site).unwrap();
        let error = there.command(Some("made-up-new")).unwrap_err();
        assert!(is(&error), "{error:?}");
        let (sent, asked) = there.sent();
        assert_eq!((sent.len(), asked), (count, 0), "{sent:?}");
    }
}

/// The error of a login that is refused.
fn refusal() -> Error {
    Error::Auth {
        message: "Wrong user or password (Invalid credentials.).".to_owned(),
        detail: "Invalid credentials.".to_owned(),
        which: Refusal::Refused,
    }
}

/// E03-REQ-53.1, 56: left while it logs in with the new password, whatever that login gives.
#[test]
fn left_while_it_logs_in_again() {
    for login in [api(2), refused(), NONE.to_vec()] {
        let site = Site::v8()
            .with("POST /api/auth", [api(1), refused(), login])
            .with("GET /getcfg.cgi", [cfg(), lost(), cfg()]);
        let there = Connected::new("127.0.0.179:0", site).unwrap();
        assert_eq!(there.command(Some(LEAVES)).unwrap_err(), refusal());
        assert!(locked(&there.stop).is_set());
        let (sent, asked) = there.sent();
        let login = "POST /api/auth";
        let expected = ["GET /status.cgi", "GET /getcfg.cgi", login, login];
        assert_eq!((sent, asked), (expected.map(str::to_owned).into(), 1));
    }
}

/// E03-REQ-56, 56.1.
#[test]
fn refused_again() {
    let refusal = refusal();
    let site = |logins: [Vec<u8>; 4]| {
        Site::v8()
            .with("POST /api/auth", logins)
            .with("GET /getcfg.cgi", [cfg(), lost(), lost(), cfg()])
    };
    let command = ["GET /status.cgi", "GET /getcfg.cgi", "POST /api/auth"];

    // Cancelled: nothing after it; and the next command asks again, and works.
    let there = Connected::new(
        "127.0.0.179:0",
        site([api(1), refused(), refused(), api(2)]),
    )
    .unwrap();
    assert_eq!(there.command(None).unwrap_err(), refusal);
    assert_eq!(there.log.take().last().unwrap()[0], "form");
    assert!(there.command(Some("made-up-new")).is_ok());
    let (sent, asked) = there.sent();
    assert_eq!(
        (&sent[..3], &sent[3..]),
        (
            &command.map(str::to_owned)[..],
            &["POST /api/auth", "GET /getcfg.cgi"].map(str::to_owned)[..]
        )
    );
    assert_eq!(asked, 1);

    // A wrong one: its error, with no second question; and the next command asks again.
    let logins = [api(1), refused(), refused(), refused()];
    let there = Connected::new("127.0.0.179:0", site(logins)).unwrap();
    for _ in 0..2 {
        assert_eq!(there.command(Some("made-up-wrong")).unwrap_err(), refusal);
        let (sent, asked) = there.sent();
        assert_eq!(
            (sent.len(), sent.last().unwrap().as_str(), asked),
            (4, "POST /api/auth", 1)
        );
    }

    // A right one whose login gets no answer: the client keeps it, and the next command asks nothing.
    let logins = [api(1), refused(), NONE.to_vec(), api(2)];
    let there = Connected::new("127.0.0.179:0", site(logins)).unwrap();
    let error = there.command(Some("made-up-new")).unwrap_err();
    assert!(
        matches!(error, Error::AirOS(_) | Error::Io { .. }),
        "{error:?}"
    );
    assert_eq!(there.sent().1, 1);
    assert!(there.command(None).is_ok());
    let log = there.log.take();
    let logins = log
        .iter()
        .filter(|entry| face::asked(entry) == "POST /api/auth");
    let sent: Vec<&str> = logins.filter_map(|entry| entry[1].as_str()).collect();
    assert!(
        sent.len() == 1 && sent[0].ends_with("&password=made-up-new"),
        "{sent:?}"
    );
    assert!(only(&log, "form").is_empty());
}

/// Opens each tool on an airOS 8, gives it the settings of the line, and leaves it: what each one had
/// at first, and what the program kept.
const TOOLS: &str = r#"
import types
from airos_tui.screens.app import App

class Hands:
    def menu(self, *args, **options):
        first[name] = dict(app.tools[name])
        app.tools[name].update(given[name])

for given in lines():
    app, first = App(Hands(), types.SimpleNamespace(flavor="v8")), {}
    for name in ("ping", "traceroute", "speedtest"):
        getattr(app, f"{name}_tool")()
    say([first, app.tools])
"#;

/// The settings as the Python has them.
fn as_the_pythons(tools: &Tools) -> Value {
    let Tools {
        ping,
        traceroute,
        speed_test: test,
    } = tools;
    json!({
        "ping": {"ip": ping.ip, "count": ping.count, "size": ping.size},
        "traceroute": {"host": traceroute.host, "resolve": traceroute.resolve},
        "speedtest": {"ip": test.ip, "port": test.port, "user": test.user,
                      "password": test.password, "direction": test.direction,
                      "duration": test.duration, "remember": test.remember},
    })
}

/// Other settings than the first ones, each of them.
fn others(remember: bool) -> Tools {
    let text = str::to_owned;
    Tools {
        ping: Ping {
            ip: text("192.168.1.21"),
            count: 7,
            size: 100,
        },
        traceroute: Traceroute {
            host: text("made-up.example"),
            resolve: true,
        },
        speed_test: SpeedTest {
            ip: text("192.168.1.22"),
            port: text("8080"),
            user: text("ubnt"),
            password: text("made-up-other"),
            direction: text("tx"),
            duration: 15,
            remember,
        },
    }
}

/// E03-REQ-63, 63.1: at first, once they are changed, and in another `Session`.
#[test]
fn the_tools_beside_the_pythons() {
    let there = || Connected::new("127.0.0.179:0", Site::v8()).unwrap();
    let (mut session, another) = (there().session, there().session);
    let scratch = Scratch::new("tools").unwrap();
    for remember in [false, true] {
        let given = others(remember);
        let theirs = python(TOOLS, &scratch.0, &[as_the_pythons(&given)]).unwrap();
        session.tools = Tools::default();
        assert_eq!(as_the_pythons(&session.tools), theirs[0][0]);
        session.tools = given;
        session.tools.speed_test.leave();
        assert_eq!(as_the_pythons(&session.tools), theirs[0][1]);
        assert_eq!(as_the_pythons(&another.tools), theirs[0][0]);
    }
}

/// E03-REQ-63.2.
#[test]
fn the_speed_test_forgets() {
    let (mut left, mut kept) = (others(false).speed_test, others(true).speed_test);
    left.leave();
    assert_eq!((left.user.as_str(), left.password.as_str()), ("", ""));
    let rest = SpeedTest {
        user: "ubnt".to_owned(),
        password: "made-up-other".to_owned(),
        ..left
    };
    assert!(rest == others(false).speed_test);
    kept.leave();
    assert!(kept == others(true).speed_test);
}
