//! airOS 6 (E01-REQ-28, E01-REQ-33 to 33.6): the rows of story 1.9's matrix, in-process; and one
//! list of requests sent to the Rust simulator and to the Python's `make_server(6, …)`, whose
//! answers and devices must stay equal after each one.
//!
//! No assertion depends on how fast the machine is: a device restarts in 0 s, or in 1,000 s that
//! the test ends by moving the device's own times.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::thread::{scope, sleep};
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::config::Cfg;
use airos_tui_sim::device::{Device, Session as Kept};
use airos_tui_sim::server::Make;
use airos_tui_sim::shared::Shared;
use common::*;
use regex::Regex;
use serde_json::{Value, json};

/// This suite's port, on addresses that the crate's other suites use with theirs.
const PORT6: i64 = 18762;
const COOKIE: &str = "AIROS_68D79A98FBFF";
const FORM: &str = "application/x-www-form-urlencoded";

/// An airOS 6 at `bind` whose restarts take no time.
fn make6(bind: &str) -> Make<'_> {
    Make {
        version: 6,
        port: PORT6,
        restart: 0.0,
        ..make(bind)
    }
}

/// The headers after `Server` and `Date`, in their order.
fn own_headers(reply: &Reply) -> Vec<(&str, &str)> {
    reply.headers[2..]
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect()
}

/// The id of the session cookie that an answer sets.
fn cookie_of(reply: &Reply) -> R<String> {
    let set = reply.header("Set-Cookie").ok_or("no Set-Cookie")?;
    let id = set
        .strip_prefix(&format!("{COOKIE}="))
        .and_then(|rest| rest.strip_suffix("; Path=/"))
        .filter(|id| id.len() == 32 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
    id.map(str::to_owned).ok_or(format!("a bad cookie: {set}"))
}

/// A logged-in session's id and its form token.
fn login6(at: &str) -> R<Session> {
    let sid = cookie_of(&request(at, "GET", "/login.cgi", "", None)?)?;
    let session = Session(sid, String::new());
    let form = "username=ubnt&password=ubnt";
    let reply = request(at, "POST", "/login.cgi", form, Some(&session))?;
    if reply.status != 302 {
        return Err(reply.body);
    }
    let page = request(at, "GET", "/reboot.cgi", "", Some(&session))?.body;
    let token = page.split('"').nth(7).ok_or("no token")?.to_owned();
    Ok(Session(session.0, token))
}

/// `/system.cgi`'s form: its fields, and a configuration as its `cfgfile`.
fn system_form(fields: &[(&str, &str)], config: Option<&[u8]>) -> (String, Vec<u8>) {
    let boundary = "----airos-tui-web6";
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .into_bytes(),
        );
    }
    if let Some(config) = config {
        body.extend(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"cfgfile\"; \
                 filename=\"config.cfg\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .into_bytes(),
        );
        body.extend(config);
        body.extend(b"\r\n");
    }
    body.extend(format!("--{boundary}--\r\n").into_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// A configuration's text with `changes` made: a value, or `None` to leave the key out.
fn changed(config: &str, changes: &[(&str, Option<&str>)]) -> String {
    let mut lines: Vec<String> = config.lines().map(str::to_owned).collect();
    for (key, value) in changes {
        lines.retain(|line| !line.starts_with(&format!("{key}=")));
        lines.extend(value.map(|value| format!("{key}={value}")));
    }
    lines.join("\n") + "\n"
}

// -- the matrix's rows ---------------------------------------------------------------------------

#[test]
fn a_client_without_a_known_session_gets_one() -> R<()> {
    let (shared, address) = start(make6("127.0.0.160"))?;
    let at = address.to_string();
    // E01-REQ-33.2, 33.4: the cookie before the address
    let first = request(&at, "GET", "/status.cgi?x=1", "", None)?;
    assert_eq!(first.status_line, "HTTP/1.0 302 Found");
    assert_eq!(first.body, "");
    let sid = cookie_of(&first)?;
    let set = format!("{COOKIE}={sid}; Path=/");
    assert_eq!(
        own_headers(&first),
        [
            ("Content-Type", "text/html"),
            ("Content-Length", "0"),
            ("Set-Cookie", set.as_str()),
            ("Location", "/cookiechecker?uri=/status.cgi"),
        ]
    );
    let poll = request(&at, "GET", "/poll.cgi", "", None)?;
    assert_eq!((poll.status, poll.body.as_str()), (200, ""));
    let form = request(&at, "GET", "/login.cgi", "", None)?;
    assert_eq!(form.status, 200);
    assert!(form.body.contains("<input name=\"username\">"));
    let unknown = Session("0".repeat(32), String::new());
    let other = request(&at, "GET", "/", "", Some(&unknown))?;
    assert_eq!(other.header("Location"), Some("/cookiechecker?uri=/"));
    let mut ids = vec![
        sid.clone(),
        cookie_of(&poll)?,
        cookie_of(&form)?,
        cookie_of(&other)?,
    ];
    // each its own session, not logged in, its token another one
    let sessions = shared.device().sessions.clone();
    assert!(sessions.keys().eq(&ids));
    for session in sessions.values() {
        let Kept::V6 { auth, token } = session else {
            return Err(format!("{session:?}"));
        };
        assert!(!auth && token.len() == 32);
        ids.push(token.clone());
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8);
    // E01-REQ-33.6: known, not logged in
    let known = Session(sid, String::new());
    let reply = request(&at, "GET", "/status.cgi", "", Some(&known))?;
    assert_eq!(reply.status, 302);
    assert_eq!(
        own_headers(&reply),
        [
            ("Content-Type", "text/html"),
            ("Content-Length", "0"),
            ("Location", "/login.cgi?uri=/status.cgi"),
        ]
    );
    for path in ["/poll.cgi", "/login.cgi"] {
        let reply = request(&at, "GET", path, "", Some(&known))?;
        assert_eq!((reply.status, reply.header("Set-Cookie")), (200, None));
    }
    assert_eq!(shared.device().sessions.len(), 4);
    Ok(())
}

#[test]
fn a_login_goes_to_its_uri() -> R<()> {
    let (shared, address) = start(make6("127.0.0.161"))?;
    let at = address.to_string();
    let sid = cookie_of(&request(&at, "GET", "/login.cgi", "", None)?)?;
    let session = Session(sid.clone(), String::new());
    let login = |form: &str| request(&at, "POST", "/login.cgi", form, Some(&session));
    let bad = login("username=ubnt&password=x&uri=/status.cgi")?;
    assert_eq!((bad.status, bad.header("Location")), (200, None));
    assert!(bad.body.contains("<div>Invalid credentials.</div>"));
    let page = |path: &str| request(&at, "GET", path, "", Some(&session));
    assert_eq!(page("/status.cgi")?.status, 302);
    let good = "username=ubnt&password=ubnt";
    let reply = login(&format!("{good}&uri=/status.cgi"))?;
    assert_eq!(reply.status, 302);
    assert_eq!(reply.header("Location"), Some("/status.cgi"));
    assert_eq!(reply.header("Set-Cookie"), None);
    assert_eq!(login(good)?.header("Location"), Some("/index.cgi"));
    assert_eq!(page("/status.cgi")?.status, 200);
    let missing = page("/nothing")?;
    assert_eq!((missing.status, missing.body.as_str()), (404, "not found"));

    // with no cookie: a session is made and logged in, and its cookie never told
    let reply = request(&at, "POST", "/login.cgi", good, None)?;
    assert_eq!(reply.status, 302);
    assert_eq!(reply.header("Location"), Some("/index.cgi"));
    assert_eq!(reply.header("Set-Cookie"), None);
    let auth = |n: usize| match shared.device().sessions.get_index(n) {
        Some((_, Kept::V6 { auth, .. })) => Some(*auth),
        _ => None,
    };
    assert_eq!((auth(1), auth(2)), (Some(true), None));

    // a `uri` past latin-1 cannot be written: no answer, though it has logged in
    let sid = cookie_of(&request(&at, "GET", "/login.cgi", "", None)?)?;
    let body = format!("{good}&uri=/%E4%B8%AD");
    let raw = format!(
        "POST /login.cgi HTTP/1.1\r\nCookie: {COOKIE}={sid}\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    assert_eq!(exchange(&at, raw.as_bytes()), Ok(Vec::new()));
    assert_eq!(auth(2), Some(true));
    Ok(())
}

/// `-v`'s lines (E01-REQ-28.3) go to the process's standard error: the test runs itself in
/// another process, which makes the requests, and reads what that one wrote.
#[test]
fn an_answer_whose_header_cannot_be_written_is_logged_before_its_failure() -> R<()> {
    const CHILD: &str = "AIROS_TUI_SIM_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let (_, address) = start(Make {
            verbose: true,
            ..make6("127.0.0.169")
        })?;
        let at = address.to_string();
        let session = login6(&at)?;
        let form = "username=ubnt&password=ubnt&uri=/%E4%B8%AD";
        // (neither is answered: the header fails, then the handler itself)
        assert!(request(&at, "POST", "/login.cgi", form, Some(&session)).is_err());
        let path = "/regdomain_by_country.cgi?chanbw=x";
        assert!(request(&at, "GET", path, "", Some(&session)).is_err());
        return Ok(());
    }
    let name = "an_answer_whose_header_cannot_be_written_is_logged_before_its_failure";
    let output = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
        .args(["--exact", name])
        .env(CHILD, "1")
        .output()
        .map_err(|e| e.to_string())?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let lines: Vec<&str> = stderr
        .lines()
        .map(|line| match line.split_once(" failed: ") {
            Some((peer, error)) if peer.starts_with("The request from ") => error,
            _ => line,
        })
        .collect();
    assert_eq!(
        lines,
        [
            // the session's login
            "[sim] \"GET /login.cgi HTTP/1.1\" 200 -",
            "[sim] \"POST /login.cgi HTTP/1.1\" 302 -",
            "[sim] \"GET /reboot.cgi HTTP/1.1\" 200 -",
            // the header that fails, after its answer's line; the handler that raises, with none
            "[sim] \"POST /login.cgi HTTP/1.1\" 302 -",
            "UnicodeEncodeError: 'latin-1' codec can't encode character '\\u4e2d' in position 11: \
             ordinal not in range(256)",
            "ValueError: invalid literal for int() with base 10: 'x'",
        ]
    );
    Ok(())
}

#[test]
fn an_uploaded_configuration_is_applied_tested_or_discarded() -> R<()> {
    let (shared, address) = start(make6("127.0.0.162"))?;
    let at = address.to_string();
    let session = login6(&at)?;
    let token = session.1.clone();
    let get = |path: &str| request(&at, "GET", path, "", Some(&session));
    let post = |path: &str, form: &str| request(&at, "POST", path, form, Some(&session));
    let upload = |token: &str, config: &str| {
        let fields = [("token", token), ("cfgupload", "Upload")];
        let (ctype, body) = system_form(&fields, Some(config.as_bytes()));
        send(&at, "POST", "/system.cgi", &body, &ctype, Some(&session))
    };
    let ssid = || {
        let dev = shared.device();
        [&dev.system, &dev.running, &dev.saved].map(|c| c["wireless.1.ssid"].clone())
    };
    let events = || shared.device().events.clone();
    let config = get("/cfg.cgi")?;
    let ctype = config.header("Content-Type");
    assert_eq!(ctype, Some("application/force-download"));
    let with = |ssid: &str| changed(&config.body, &[("wireless.1.ssid", Some(ssid))]);

    assert!(!get("/system.cgi")?.body.contains("var testmode"));
    // no token, or its radio off: nothing changes
    assert_eq!(upload("x", &with("No"))?.status, 200);
    let off = changed(&config.body, &[("radio.1.status", Some("disabled"))]);
    let reply = upload(&token, &off)?.body;
    assert!(reply.contains("<div id=\"error\">Invalid configuration file structure</div>"));
    assert!(!shared.device().modified);
    assert_eq!(ssid(), ["North-Tower"; 3]);

    // uploaded, then applied
    let reply = upload(&token, &with("South"))?.body;
    assert!(reply.contains("<script>var testmode = '';\nvar testtime_left = 0;</script>"));
    assert_eq!(ssid(), ["South", "North-Tower", "North-Tower"]);
    let reply = post("/apply.cgi", "apply=yes")?;
    assert_eq!((reply.status, reply.body.as_str()), (200, ""));
    assert!(events().is_empty());
    post("/apply.cgi", &format!("token={token}"))?;
    assert_eq!(ssid(), ["South"; 3]);
    assert_eq!(events(), ["saved"]);
    {
        // what `pppinfo.cgi` reads is the configuration of before, up to 2 s after the restart
        let dev = shared.device();
        assert!((dev.running_cfg_at - dev.down_until - 2.0).abs() < 1e-3);
        let before = dev
            .prev_running
            .as_ref()
            .ok_or("no configuration of before")?;
        assert_eq!(before["wireless.1.ssid"], "North-Tower");
    }

    // uploaded, then discarded
    upload(&token, &with("East"))?;
    assert_eq!(get("/discard.cgi")?.body, "OK");
    assert_eq!(ssid(), ["East", "South", "South"]);
    assert_eq!(post("/discard.cgi", &format!("token={token}"))?.body, "OK");
    assert_eq!(ssid(), ["South"; 3]);

    // the test mode: confirmed, discarded, or over
    let test = || -> R<()> {
        let before = clock::now();
        post("/apply.cgi", &format!("token={token}&testmode=yes"))?;
        let until = shared.device().test_until.ok_or("no test mode")?;
        if until < before + 180.0 || until > clock::now() + 180.0 {
            return Err(format!("the test mode ends at {until}, from {before}"));
        }
        let page = get("/system.cgi")?.body;
        let script = "<script>var testmode = 'on';\nvar testtime_left = 180;</script>";
        if page.contains(script) {
            Ok(())
        } else {
            Err(page)
        }
    };
    upload(&token, &with("East"))?;
    test()?;
    assert_eq!(ssid(), ["East", "East", "South"]);
    post("/apply.cgi", &format!("token={token}"))?;
    assert_eq!(ssid(), ["East"; 3]);
    upload(&token, &with("West"))?;
    test()?;
    post("/discard.cgi", &format!("token={token}&testmode=yes"))?;
    assert_eq!(ssid(), ["East"; 3]);
    upload(&token, &with("West"))?;
    test()?;
    shared.device().test_until = Some(1.0);
    assert!(!get("/system.cgi")?.body.contains("var testmode"));
    assert_eq!(ssid(), ["East"; 3]);
    assert_eq!(
        events()[1..],
        [
            "test-start",
            "test-confirmed",
            "test-start",
            "test-discarded",
            "test-start",
            "test-expired"
        ]
    );

    // the reboot takes the sessions with it
    let reply = post("/reboot.cgi", &format!("token={token}"))?;
    assert_eq!(reply.body, "<html>Rebooting...</html>");
    let reply = get("/cfg.cgi")?;
    assert_eq!(
        reply.header("Location"),
        Some("/cookiechecker?uri=/cfg.cgi")
    );
    assert_eq!(events().last().map(String::as_str), Some("reboot"));
    Ok(())
}

#[test]
fn the_channels_of_a_country() -> R<()> {
    let (_, address) = start(make6("127.0.0.163"))?;
    let at = address.to_string();
    let session = login6(&at)?;
    let get = |query: &str| {
        let path = format!("/regdomain_by_country.cgi?{query}");
        request(&at, "GET", &path, "", Some(&session))
    };
    let spain = get("chanbw=40&country=724")?;
    assert_eq!(spain.header("Content-Type"), Some("application/json"));
    let spain = spain.json()?;
    assert_eq!(spain[0], "Spain (ES), 0x0, 724");
    assert_eq!(spain[1], "5180 36 A 40 23.0 3 1 1");
    assert_eq!(get("chanbw=20&country=999")?.body, "[\"\", \"\"]");
    let wide = get(&format!("chanbw={}", "9".repeat(30)))?;
    assert_eq!(wide.body, "[\"Mexico (MX), 0x0, 484\", \"\"]");
    let raw = format!(
        "GET /regdomain_by_country.cgi?chanbw=x HTTP/1.1\r\nCookie: {COOKIE}={}\r\n\r\n",
        session.0
    );
    assert_eq!(exchange(&at, raw.as_bytes()), Ok(Vec::new()));
    Ok(())
}

// -- the command line ----------------------------------------------------------------------------

/// What the Python's command line prints as it starts: its server closed instead of serving.
const BANNER: &str = r#"
import json
import airos_simulator.cli as C
real = C.make_server
def made(*args, **kwargs):
    srv = real(*args, **kwargs)
    srv.serve_forever = srv.server_close
    return srv
C.make_server = made
C.main(json.loads(sys.stdin.read()))
"#;

/// An output that another thread reads.
#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Output {
    fn text(&self) -> String {
        let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        out.extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_airos_flag_serves_airos_6_with_the_pythons_banner() -> R<()> {
    let host = "127.0.0.164";
    let port = PORT6.to_string();
    let args = [
        "--airos",
        "6",
        "--mode",
        "router",
        "--lang",
        "es",
        "--mgmt-ip",
        host,
        "--port",
        &port,
    ]
    .map(str::to_owned);
    // (first the Python's, which takes the same address and leaves it)
    let theirs = python(BANNER, &json!(args).to_string())?;
    let out = Output::default();
    let mut ours = out.clone();
    std::thread::spawn(move || {
        let env = |_: &str| None;
        airos_tui_sim::cli::run(
            "airos-tui-simulator",
            &args,
            &env,
            &mut ours,
            &mut Vec::new(),
        )
    });
    let at = format!("{host}:{port}");
    let mut reply = request(&at, "GET", "/", "", None);
    for _ in 0..1200 {
        if reply.is_ok() {
            break;
        }
        sleep(Duration::from_millis(25));
        reply = request(&at, "GET", "/", "", None);
    }
    assert_eq!(reply?.header("Location"), Some("/cookiechecker?uri=/"));
    assert_eq!(out.text(), theirs);
    assert!(
        theirs.contains("airOS 6") && theirs.contains("PPPoE"),
        "{theirs}"
    );
    let session = login6(&at)?;
    let status = request(&at, "GET", "/status.cgi", "", Some(&session))?.json()?;
    assert_eq!(status["host"]["devmodel"], "NanoStation M5 (simulated) ");
    assert_eq!(status["host"]["netrole"], "router");
    Ok(())
}

// -- the same requests to both -------------------------------------------------------------------

/// The Python simulator's airOS 6 at `BIND PORT`, `MODE` and station or not. Each line it reads
/// changes the device (its fields; its times, from now; keys of the configuration in use), and it
/// answers with the device's state, as `state` gives it here.
const PYTHON6: &str = r#"
import json, threading, time
from airos_simulator.server import make_server
bind, port, mode, station = sys.argv[2:]
srv = make_server(6, int(port), restart=1000.0, bind=bind, mode=mode, station=station == "station")
srv.handle_error = lambda request, address: None      # (a request it cannot answer)
threading.Thread(target=srv.serve_forever, daemon=True).start()
dev = srv.dev
for line in sys.stdin:
    change = json.loads(line)
    with dev.lock:
        for key, value in change.get("set", {}).items():
            setattr(dev, key, value)
        for key, value in change.get("at", {}).items():
            setattr(dev, key, time.time() + value)
        for key, value in change.get("running", {}).items():
            if value is None:
                dev.running.pop(key, None)
            else:
                dev.running[key] = value
        now = time.time()
        print(json.dumps({
            "events": dev.events, "modified": dev.modified, "testing": dev.test_until is not None,
            "running": list(dev.running.items()), "saved": list(dev.saved.items()),
            "system": list(dev.system.items()),
            "before": list((dev.prev_running or {}).items()),
            "logged in": [session["auth"] for session in dev.sessions.values()],
            "down": now < dev.down_until, "copying": now < dev.running_cfg_at,
            "ppp": now - dev.ppp_up_at < 1000}), flush=True)
"#;

fn state(dev: &Device) -> Value {
    let items = |c: &Cfg| json!(c.iter().collect::<Vec<_>>());
    let auth = |session: &Kept| matches!(session, Kept::V6 { auth: true, .. });
    let now = clock::now();
    json!({
        "events": dev.events, "modified": dev.modified, "testing": dev.test_until.is_some(),
        "running": items(&dev.running), "saved": items(&dev.saved), "system": items(&dev.system),
        "before": dev.prev_running.as_ref().map_or(json!([]), items),
        "logged in": dev.sessions.values().map(auth).collect::<Vec<_>>(),
        "down": now < dev.down_until, "copying": now < dev.running_cfg_at,
        "ppp": now - dev.ppp_up_at < 1000.0,
    })
}

/// `PYTHON6`'s changes, made to the Rust device.
fn change(dev: &mut Device, change: &Value) -> R<()> {
    let pairs = |name: &str| change[name].as_object().cloned().unwrap_or_default();
    let text = |value: &Value| value.as_str().map(str::to_owned);
    for (key, value) in pairs("set") {
        match key.as_str() {
            "password" => dev.password = text(&value),
            "ui_lang" => dev.ui_lang = text(&value).ok_or("no language")?,
            "radio_caps" => dev.radio_caps = value.as_i64().ok_or("no number")?,
            _ => return Err(format!("no field {key}")),
        }
    }
    for (key, value) in pairs("at") {
        let at = clock::now() + value.as_f64().ok_or("no time")?;
        match key.as_str() {
            "down_until" => dev.down_until = at,
            "running_cfg_at" => dev.running_cfg_at = at,
            "ppp_up_at" => dev.ppp_up_at = at,
            "test_until" => dev.test_until = Some(at),
            _ => return Err(format!("no time {key}")),
        }
    }
    for (key, value) in pairs("running") {
        match text(&value) {
            Some(value) => dev.running.insert(key, value),
            None => dev.running.shift_remove(&key),
        };
    }
    Ok(())
}

/// The session cookie a request carries.
enum Cookie {
    /// The one of the last answer that set it.
    Own,
    Nothing,
    Other(&'static str),
}

/// A request for both; `{token}` in its body is each one's form token.
struct Ask {
    method: &'static str,
    path: String,
    cookie: Cookie,
    ctype: String,
    body: Vec<u8>,
}

fn get(path: &str) -> Ask {
    Ask {
        method: "GET",
        path: path.to_owned(),
        cookie: Cookie::Own,
        ctype: FORM.to_owned(),
        body: Vec::new(),
    }
}

fn post(path: &str, form: &str) -> Ask {
    Ask {
        method: "POST",
        body: form.as_bytes().to_vec(),
        ..get(path)
    }
}

fn upload6(fields: &[(&str, &str)], config: Option<&[u8]>) -> Ask {
    let (ctype, body) = system_form(fields, config);
    Ask {
        method: "POST",
        ctype,
        body,
        ..get("/system.cgi")
    }
}

/// An upload as the web's, with its token.
fn uploaded(config: &str) -> Ask {
    let fields = [("token", "{token}"), ("cfgupload", "Upload")];
    upload6(&fields, Some(config.as_bytes()))
}

impl Ask {
    fn with(self, cookie: Cookie) -> Ask {
        Ask { cookie, ..self }
    }
}

/// What one simulator's client knows: where it is, its cookie and form token, and every id seen,
/// in order.
struct Client {
    at: String,
    sid: String,
    token: String,
    ids: Vec<String>,
}

static SERVER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\r\nServer: [^\r]*\r\nDate: [^\r]*\r\n").ok());
static CLOCK: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"("uptime": )\d+|\d\d:\d\d:\d\d(</td>)"#).ok());
static ID: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\b[0-9a-f]{32}\b").ok());

impl Client {
    fn new(at: String) -> Client {
        Client {
            at,
            sid: String::new(),
            token: "{token}".to_owned(),
            ids: Vec::new(),
        }
    }

    /// The whole answer to `ask`, as latin-1, with its ids, its clock values, `Server` and `Date`
    /// normalized; empty when there was none.
    fn ask(&mut self, ask: &Ask) -> R<String> {
        let mut raw = format!(
            "{} {} HTTP/1.1\r\nHost: {}\r\n",
            ask.method, ask.path, self.at
        );
        match &ask.cookie {
            Cookie::Own => raw.push_str(&format!("Cookie: ok=1; {COOKIE}={}\r\n", self.sid)),
            Cookie::Nothing => {}
            Cookie::Other(value) => raw.push_str(&format!("Cookie: {COOKIE}={value}\r\n")),
        }
        // (a body may hold any byte: as latin-1 while the token goes in)
        let body: String = ask.body.iter().map(|&b| char::from(b)).collect();
        let body = body.replace("{token}", &self.token);
        if ask.method == "POST" {
            let length = body.chars().count();
            raw.push_str(&format!(
                "Content-Type: {}\r\nContent-Length: {length}\r\n",
                ask.ctype
            ));
        }
        raw.push_str("\r\n");
        raw.push_str(&body);
        let raw: Vec<u8> = raw
            .chars()
            .map(|c| u8::try_from(u32::from(c)).map_err(|e| e.to_string()))
            .collect::<R<_>>()?;
        let bytes = match exchange(&self.at, &raw) {
            Ok(bytes) => bytes,
            // closed with the request's body unread
            Err(e) if e.contains("reset") || e.contains("Broken pipe") => Vec::new(),
            Err(e) => return Err(format!("{}: {e}", self.at)),
        };
        let text: String = bytes.iter().map(|&b| char::from(b)).collect();
        if let Some((_, rest)) = text.split_once(&format!("Set-Cookie: {COOKIE}=")) {
            self.sid = rest.chars().take(32).collect();
        }
        if let Some((_, rest)) = text.split_once("name=\"token\" value=\"") {
            self.token = rest.chars().take(32).collect();
        }
        let (server, clock, id) = match (&*SERVER, &*CLOCK, &*ID) {
            (Some(server), Some(clock), Some(id)) => (server, clock, id),
            _ => return Err("a pattern does not compile".to_owned()),
        };
        let text = server.replace(&text, "\r\n<Server, Date>\r\n");
        let text = clock.replace_all(&text, "$1<time>$2");
        let text = id.replace_all(&text, |found: &regex::Captures<'_>| {
            let known = self.ids.iter().position(|id| *id == found[0]);
            let n = known.unwrap_or_else(|| {
                self.ids.push(found[0].to_owned());
                self.ids.len() - 1
            });
            format!("<id {n}>")
        });
        Ok(text.into_owned())
    }
}

/// The Rust and the Python airOS 6, side by side.
struct Both {
    shared: Arc<Shared>,
    ours: Client,
    theirs: Client,
    child: Child,
    commands: ChildStdin,
    states: BufReader<ChildStdout>,
    asked: usize,
}

impl Drop for Both {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Both {
    fn start(ours: &str, theirs: &str, mode: &str, station: bool) -> R<Both> {
        let (shared, address) = start(Make {
            restart: 1000.0,
            mode,
            station,
            ..make6(ours)
        })?;
        let port = PORT6.to_string();
        let role = if station { "station" } else { "ap" };
        let mut child = python_process(PYTHON6, &[theirs, &port, mode, role])?;
        let commands = child.stdin.take().ok_or("python3 has no standard input")?;
        let states = child.stdout.take().ok_or("python3 has no output")?;
        let mut both = Both {
            shared,
            ours: Client::new(address.to_string()),
            theirs: Client::new(format!("{theirs}:{port}")),
            child,
            commands,
            states: BufReader::new(states),
            asked: 0,
        };
        // (it answers once its server listens)
        both.change(&json!({}))?;
        Ok(both)
    }

    /// Makes a change to both devices, and checks that they are equal.
    fn change(&mut self, what: &Value) -> R<()> {
        writeln!(self.commands, "{what}").map_err(|e| format!("python3: {e}"))?;
        let mut line = String::new();
        let read = self.states.read_line(&mut line);
        read.map_err(|e| format!("python3: {e}"))?;
        let theirs: Value = serde_json::from_str(&line).map_err(|e| format!("{e}: {line:?}"))?;
        let mut dev = self.shared.device();
        change(&mut dev, what)?;
        let ours = state(&dev);
        for (key, ours) in ours.as_object().ok_or("no state")? {
            if *ours != theirs[key] {
                let theirs = &theirs[key];
                return Err(format!("{key} differs: {ours}\nPython's: {theirs}"));
            }
        }
        Ok(())
    }

    /// The answer both give to a request; an error when they differ, or their devices after it.
    fn ask(&mut self, ask: Ask) -> R<String> {
        let (ours, theirs) = (&mut self.ours, &mut self.theirs);
        let (ours, theirs) = scope(|both| {
            let theirs = both.spawn(|| theirs.ask(&ask));
            (ours.ask(&ask), theirs.join())
        });
        let (ours, theirs) = (ours?, theirs.map_err(|_| "a thread panicked")??);
        let body = String::from_utf8_lossy(&ask.body);
        let body: String = body.chars().take(200).collect();
        let what = format!("{} {} {body}", ask.method, ask.path);
        if ours != theirs {
            return Err(format!("{what}:\n{ours}\nPython's:\n{theirs}"));
        }
        self.asked += 1;
        self.change(&json!({}))
            .map_err(|e| format!("after {what}: {e}"))?;
        Ok(ours)
    }

    /// The restart that an answer began: no answer, until it is over.
    fn restarted(&mut self) -> R<()> {
        for ask in [get("/status.cgi"), post("/apply.cgi", "token={token}")] {
            let reply = self.ask(ask)?;
            if !reply.is_empty() {
                return Err(format!("an answer while it restarts: {reply}"));
            }
        }
        self.change(&json!({"at": {"down_until": -1.0}}))
    }
}

/// Without a session, with one, and the login.
fn sessions(both: &mut Both) -> R<()> {
    let first = both.ask(get("/status.cgi").with(Cookie::Nothing))?;
    assert!(first.contains("Set-Cookie: AIROS_68D79A98FBFF=<id 0>; Path=/\r\nLocation: "));
    for path in [
        "/",
        "/index.cgi?a=1&b",
        "/a\u{f1}o",
        "/login.cgi/x",
        "/apply.cgi",
    ] {
        both.ask(get(path).with(Cookie::Nothing))?;
        both.ask(post(path, "token=x").with(Cookie::Nothing))?;
    }
    for path in ["/poll.cgi", "/login.cgi", "/login.cgi?uri=/status.cgi"] {
        both.ask(get(path).with(Cookie::Nothing))?;
    }
    both.ask(post("/poll.cgi", "a=1").with(Cookie::Nothing))?;
    for value in ["", "x", "0123456789abcdef0123456789abcdef", "\"\""] {
        both.ask(get("/status.cgi").with(Cookie::Other(value)))?;
    }
    let good = "username=ubnt&password=ubnt";
    for form in ["username=ubnt&password=x", good, "", "password=ubnt"] {
        let reply = both.ask(post("/login.cgi", form).with(Cookie::Nothing))?;
        assert!(!reply.contains("Set-Cookie"), "{reply}");
    }

    // a known session, not logged in
    both.ask(get("/login.cgi").with(Cookie::Nothing))?;
    for path in [
        "/",
        "/status.cgi?x=1",
        "/poll.cgi",
        "/login.cgi",
        "/nothing",
        "/a\u{f1}o",
    ] {
        let reply = both.ask(get(path))?;
        assert!(!reply.contains("Set-Cookie"), "{reply}");
    }
    both.ask(post("/apply.cgi", "token={token}"))?;
    for form in [
        "",
        "username=ubnt",
        "password=ubnt",
        "username=ubnt&password=x&uri=/status.cgi",
        "username=x&password=ubnt",
        "username=ubnt&password=ubnt&password=",
        "username=UBNT&password=ubnt",
    ] {
        assert!(both.ask(post("/login.cgi", form))?.contains("Invalid"));
    }
    assert!(both.ask(get("/status.cgi"))?.contains("/login.cgi?uri="));
    // an unknown password (none) equals a missing field
    both.change(&json!({"set": {"password": null}}))?;
    both.ask(post("/login.cgi", good))?;
    assert!(
        both.ask(post("/login.cgi", "username=ubnt"))?
            .contains(" 302 ")
    );
    both.change(&json!({"set": {"password": "ubnt"}}))?;

    for uri in [
        "/status.cgi",
        "",
        "status.cgi",
        "http://192.0.2.1/",
        "/a%C3%B1o+b",
        "/%FF",
        "/%E4%B8%AD%E6%96%87",
        "%F0%9F%98%80",
        "/x%0D%0AX-Test:%201",
    ] {
        both.ask(get("/login.cgi").with(Cookie::Nothing))?;
        let reply = both.ask(post("/login.cgi", &format!("{good}&uri={uri}")))?;
        // (past latin-1, the replacement char of `%FF` too: no answer, and logged in)
        let past = uri.contains("%E4") || uri.contains("%F");
        assert_eq!(reply.is_empty(), past, "{uri}");
        assert!(both.ask(get("/index.cgi"))?.contains("airOS 6 (simulated)"));
    }
    let (ctype, body) = system_form(&[("username", "ubnt"), ("password", "ubnt")], None);
    let form = post("/login.cgi", "");
    let reply = both.ask(Ask {
        ctype,
        body,
        ..form
    })?;
    assert!(reply.contains("Location: /index.cgi\r\n"));
    Ok(())
}

/// Every page, by GET, and by POST with no token and with another one.
fn pages(both: &mut Both) -> R<()> {
    for path in [
        "/",
        "/index.cgi",
        "/status.cgi",
        "/cfg.cgi",
        "/getboardinfo.sh",
        "/regdomain_by_country.cgi",
        "/cc_change.cgi",
        "/system.cgi",
        "/apply.cgi",
        "/discard.cgi",
        "/reboot.cgi",
        "/pppinfo.cgi",
        "/poll.cgi",
        "/login.cgi",
        "/nothing",
        "/api/auth",
        "/status.cgi/",
    ] {
        assert!(!both.ask(get(path))?.is_empty());
        let form = "action=restartppp&testmode=yes&cfgupload=1";
        both.ask(post(path, form))?;
        both.ask(post(path, &format!("{form}&token=x")))?;
        both.ask(get(&format!("{path}?token={}&{form}", "0".repeat(32))))?;
    }
    both.change(&json!({"set": {"radio_caps": 0}}))?;
    assert!(
        both.ask(get("/system.cgi"))?
            .contains("var radio_caps = 0;")
    );
    both.change(&json!({"set": {"radio_caps": 8192}}))
}

/// The channels by country and width.
fn countries(both: &mut Both) -> R<()> {
    let big = "9".repeat(30);
    let widths = [
        "",
        "5",
        "20",
        "40",
        "80",
        "+20",
        "%2020%20",
        "2_0",
        "%D9%A2%D9%A0",
        "-1",
        &big,
    ];
    for country in ["", "484", "840", "724", "999", "0", "x", "%20724", &big] {
        for width in widths {
            let query = format!("chanbw={width}&country={country}");
            let reply = both.ask(get(&format!("/regdomain_by_country.cgi?{query}")))?;
            assert!(reply.contains("application/json"), "{query}");
        }
    }
    for width in ["x", "20.0", "%C2%B2", "2__0", "%00"] {
        let reply = both.ask(get(&format!("/regdomain_by_country.cgi?chanbw={width}")))?;
        assert!(reply.is_empty(), "{width}: {reply}");
    }
    for country in [
        json!("724"),
        json!(""),
        json!("x"),
        json!(null),
        json!("484"),
    ] {
        both.change(&json!({"running": {"radio.countrycode": country}}))?;
        both.ask(get("/regdomain_by_country.cgi?chanbw=40"))?;
    }
    Ok(())
}

/// `status.cgi` of other configurations.
fn status(both: &mut Both) -> R<()> {
    let before = state(&both.shared.device())["running"].clone();
    let before: Vec<(String, String)> =
        serde_json::from_value(before).map_err(|e| e.to_string())?;
    let big = "9".repeat(30);
    for (key, values) in [
        (
            "radio.1.freq",
            vec![None, Some(""), Some("5180"), Some("x")],
        ),
        (
            "radio.1.mode",
            vec![None, Some(""), Some("Master"), Some("managed")],
        ),
        (
            "radio.1.ieee_mode",
            vec![None, Some(""), Some("11naht40plus")],
        ),
        (
            "radio.1.chanbw",
            vec![None, Some(""), Some("40"), Some("x"), Some(big.as_str())],
        ),
        (
            "radio.1.txpower",
            vec![None, Some("-5"), Some("99"), Some("x")],
        ),
        ("radio.1.obey", vec![None, Some("disabled")]),
        ("radio.1.reg_obey", vec![None, Some("disabled")]),
        ("radio.countrycode", vec![None, Some("724"), Some("999")]),
        (
            "resolv.host.1.name",
            vec![None, Some(""), Some("Torre \u{f1}\u{4e2d}\"\\")],
        ),
        ("wireless.1.ssid", vec![None, Some(""), Some("\u{1f600}")]),
        ("netmode", vec![None, Some(""), Some("soho")]),
        ("netconf.2.up", vec![None, Some("disabled")]),
        ("netconf.4.devname", vec![Some("eth1")]),
    ] {
        for value in values {
            both.change(&json!({"running": {key: value}}))?;
            let reply = both.ask(get("/status.cgi"))?;
            // (`chanbw` is read whatever the rest; `freq` and `txpower` to cap the power)
            assert_eq!(
                reply.is_empty(),
                value == Some("x"),
                "{key}={value:?}: {reply}"
            );
        }
        let old = before.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        both.change(&json!({"running": {key: old}}))?;
    }
    Ok(())
}

/// Uploads, apply, test mode and discard.
fn changes(both: &mut Both) -> R<()> {
    let page = both.ask(get("/cfg.cgi"))?;
    let (_, config) = page.split_once("\r\n\r\n").ok_or("no configuration")?;
    let with = |ssid: &str| changed(config, &[("wireless.1.ssid", Some(ssid))]);
    let waits = "<script>var testmode = '';\nvar testtime_left = 0;</script>";
    both.ask(get("/system.cgi"))?; // (its token)

    // uploads that change nothing
    let (token, button) = (("token", "{token}"), ("cfgupload", "Upload"));
    let south = with("South");
    for (fields, file) in [
        (vec![], Some(south.as_bytes())),
        (vec![button], Some(south.as_bytes())),
        (vec![("token", "x"), button], Some(south.as_bytes())),
        (vec![token], Some(south.as_bytes())),
        (vec![token, ("cfgupload", "")], Some(south.as_bytes())),
        (vec![token, button], None),
        (vec![token, button, ("cfgfile", &south)], None),
        (vec![token, button], Some(b"")),
        (vec![token, button], Some(b"radio.status=enabled\n")),
        (vec![token, button], Some(b"radio.1.status=enabled\n")),
        (vec![token, button], Some(b"\xff\xfe=")),
    ] {
        let reply = both.ask(upload6(&fields, file))?;
        assert!(!reply.contains("var testmode"), "{fields:?}");
    }
    both.ask(post("/system.cgi", "token={token}&cfgupload=1&cfgfile=x"))?;

    // the same configuration in another order is the same one: no restart
    let reversed: Vec<&str> = config.lines().rev().collect();
    assert!(both.ask(uploaded(&reversed.join("\n")))?.contains(waits));
    both.ask(post("/apply.cgi", "token={token}"))?;
    assert!(!both.ask(get("/system.cgi"))?.contains("var testmode"));

    // odd bytes, a comment and other line endings
    let mut odd = b"# comment\r\n\r\nradio.status=enabled\r\nradio.1.status = enabled\n".to_vec();
    odd.extend(b"radio.1.status=enabled\nwireless.1.ssid=A\xf1o \xe4\xb8\nno value\n=x\na=b=c\n");
    both.ask(upload6(&[token, button], Some(&odd)))?;
    both.ask(get("/cfg.cgi"))?;
    both.ask(post("/discard.cgi", "token={token}"))?;
    both.ask(get("/cfg.cgi"))?;

    // applied, and its user renamed, which its login does not take
    let renamed = changed(&south, &[("users.1.name", Some("other"))]);
    both.ask(uploaded(&renamed))?;
    both.ask(get("/apply.cgi?token={token}"))?;
    both.ask(post("/apply.cgi", "token={token}&testmode="))?;
    both.restarted()?;
    both.ask(get("/status.cgi"))?;
    for user in ["other", "ubnt"] {
        both.ask(post(
            "/login.cgi",
            &format!("username={user}&password=ubnt"),
        ))?;
    }
    both.ask(post("/apply.cgi", "token={token}"))?; // (nothing to apply: no restart)
    both.ask(uploaded(&south))?;
    both.ask(post("/apply.cgi", "token={token}"))?;
    both.restarted()?;

    // the test mode: confirmed; tested again and discarded; over; discarded without its field
    let on = "<script>var testmode = 'on';\nvar testtime_left = 180;</script>";
    let test = |both: &mut Both, ssid: &str| -> R<()> {
        both.ask(uploaded(&with(ssid)))?;
        both.ask(post("/apply.cgi", "token={token}&testmode=yes"))?;
        both.restarted()?;
        assert!(both.ask(get("/system.cgi"))?.contains(on));
        Ok(())
    };
    test(both, "East")?;
    both.ask(post("/apply.cgi", "token={token}"))?;
    both.ask(get("/system.cgi"))?;
    test(both, "West")?;
    test(both, "West again")?;
    both.ask(post("/discard.cgi", "testmode=yes"))?;
    both.ask(post("/discard.cgi", "token={token}&testmode=yes"))?;
    both.restarted()?;
    test(both, "West")?;
    both.change(&json!({"at": {"test_until": -1.0}}))?;
    both.restarted()?;
    assert!(!both.ask(get("/system.cgi"))?.contains("var testmode"));
    test(both, "West")?;
    both.ask(post("/discard.cgi", "token={token}"))?;
    assert!(both.ask(get("/system.cgi"))?.contains(on));
    both.ask(post("/apply.cgi", "token={token}"))?;
    both.ask(post("/discard.cgi", "token={token}&testmode=1"))?; // (with no test: a restart)
    both.restarted()
}

/// `pppinfo.cgi`, through a configuration with PPPoE.
fn pppoe(both: &mut Both) -> R<()> {
    let page = both.ask(get("/cfg.cgi"))?;
    let (_, config) = page.split_once("\r\n\r\n").ok_or("no configuration")?;
    let on = [
        ("ppp.status", Some("enabled")),
        ("ppp.1.status", Some("enabled")),
        ("ppp.1.name", Some("customer")),
        ("ppp.1.password", Some("secret")),
    ];
    let restart = "token={token}&action=restartppp";
    assert!(
        both.ask(get("/pppinfo.cgi"))?
            .contains("PPPoE is not enabled.")
    );
    both.ask(uploaded(&changed(config, &on)))?;
    both.ask(post("/apply.cgi", "token={token}"))?;
    both.restarted()?;
    // the page still reads the configuration of before, then finds no session yet
    assert!(
        both.ask(get("/pppinfo.cgi"))?
            .contains("PPPoE is not enabled.")
    );
    both.change(&json!({"at": {"running_cfg_at": -1.0}}))?;
    assert!(both.ask(get("/pppinfo.cgi"))?.contains("Not Connected"));
    for (up, time) in [
        (-7200.0, "<td><time></td>"),
        (-90_000.0, "<td>1 day <time></td>"),
        (-180_000.0, "<td>2 days <time></td>"),
    ] {
        both.change(&json!({"at": {"ppp_up_at": up}}))?;
        for lang in ["es", "fr", "en"] {
            both.change(&json!({"set": {"ui_lang": lang}}))?;
            let reply = both.ask(get("/pppinfo.cgi"))?;
            assert!(reply.contains(time), "{reply}");
        }
    }
    assert!(
        both.ask(get("/status.cgi"))?
            .contains("\"ifname\": \"ppp0\"")
    );
    both.ask(get("/pppinfo.cgi?action=restartppp"))?;
    both.ask(post("/pppinfo.cgi", "token=x&action=restartppp"))?;
    both.ask(post("/pppinfo.cgi", "token={token}&action=other"))?;
    for (key, value) in [
        ("ppp.1.require.mppe128", "enabled"),
        ("ppp.1.password", "x"),
    ] {
        both.change(&json!({"running": {key: value}}))?;
        assert!(both.ask(get("/pppinfo.cgi"))?.contains("Not Connected"));
    }
    // (the restart with a session the provider refuses: its page is the same whenever it ends)
    let reply = both.ask(post("/pppinfo.cgi", restart))?;
    assert!(reply.contains("Not Connected"));
    let restarts = state(&both.shared.device())["events"].clone();
    assert_eq!(
        restarts.as_array().and_then(|e| e.last()),
        Some(&json!("pppoe-restart"))
    );
    Ok(())
}

/// The reboot: what was not saved is lost, the sessions too.
fn reboot(both: &mut Both) -> R<()> {
    both.ask(uploaded("radio.status=enabled\nradio.1.status=enabled\n"))?;
    both.ask(get("/reboot.cgi?token={token}"))?;
    let reply = both.ask(post("/reboot.cgi", "token={token}"))?;
    assert!(reply.ends_with("<html>Rebooting...</html>"), "{reply}");
    both.restarted()?;
    assert!(
        both.ask(get("/cfg.cgi"))?
            .contains("Location: /cookiechecker?uri=/cfg.cgi")
    );
    both.ask(post("/login.cgi", "username=ubnt&password=ubnt"))?;
    both.ask(get("/cfg.cgi"))?;
    Ok(())
}

/// Every list above, to a device of each simulator at these addresses.
fn every_request(ours: &str, theirs: &str, mode: &str, station: bool) -> R<()> {
    let mut both = Both::start(ours, theirs, mode, station)?;
    sessions(&mut both)?;
    pages(&mut both)?;
    countries(&mut both)?;
    status(&mut both)?;
    changes(&mut both)?;
    pppoe(&mut both)?;
    reboot(&mut both)?;
    assert!(both.asked > 300, "{} requests", both.asked);
    Ok(())
}

#[test]
fn every_request_to_a_bridge_is_answered_as_the_pythons() -> R<()> {
    every_request("127.0.0.165", "127.0.0.166", "bridge", false)
}

#[test]
fn every_request_to_a_routers_station_is_answered_as_the_pythons() -> R<()> {
    every_request("127.0.0.167", "127.0.0.168", "router", true)
}
