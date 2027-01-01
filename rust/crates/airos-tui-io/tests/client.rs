//! What `AirOS` does with an antenna, beside the Python's (E03-REQ-29 to 31.3, 33 to 34.1, 35.4;
//! INV-1, INV-4, INV-9): connecting, each read and each tool, on the simulator and on a web of
//! written answers, which gives both the same ones, good, odd or none. Every user, password and
//! session here is made up.

mod common;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::slice::from_ref;
use std::sync::Arc;
use std::time::Duration;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{install, set_language, tr};
use airos_tui_device_limits::port::regdomain::Channel;
use airos_tui_io::airos::{AirOS, WEB_PORTS, WebSession, reachable};
use airos_tui_io::debug;
use airos_tui_io::error::{Error, Refusal};
use airos_tui_testing::{Scratch, catalog, command, left_out, run};
use common::{
    Front, PATIENT, R, Web, data_dir, debug_entries, header_of, journal, outside, page, python,
    simulator, without_session,
};
use serde_json::{Value, json};

/// Asks each client of its input what its line says, one call after another: what each call gives,
/// and what the client knows after it.
const VISIT: &str = r#"
import types
from airos_tui.core.i18n import set_language
from airos_tui.device import client

METHODS = """_session_lost _req connect set_firmware login _login_api public_info _login_page
             v6_first_login_info _login_cgi _has_session_cookie status get_config board_info
             regdomain device_limits test_mode_info airview_data site_survey warnings
             device_discovery ip_scan ping_once traceroute_hop speed_test full_version""".split()

def code_of(name):
    method = client.AirOS.__dict__[name]
    return getattr(method, "fget", None) or getattr(method, "__func__", method)

def lines_of(code):
    """The lines of a function, and of the functions inside it, but for its `def`."""
    inner = [lines_of(c) for c in code.co_consts if isinstance(c, types.CodeType)]
    own = {line for _, _, line in code.co_lines() if line and line != code.co_firstlineno}
    return own.union(*inner)

def every_line(functions):
    lines = sorted(set().union(*(lines_of(f.__code__) for f in functions)))
    return watched("airos_tui/device/client.py", ", ".join(map(str, lines)))

def plain(v):
    """A value as `ask` gives it: a channel, as any tuple, is a list."""
    return [plain(x) for x in v] if isinstance(v, (list, tuple)) else back(v)

def ask(dev, name, *args):
    if name == "device_limits":
        limits = dev.device_limits()
        return [limits.tx_range(), limits.supported_bw(),
                [limits.channels(cc, bw) for cc, bw in args]]
    if name == "new_password":
        dev.password, = args
        return dev.login()
    if name == "full_version":
        return dev.full_version
    if name == "v6_first_login_info":
        info = dev.v6_first_login_info()
        return info and {key: info[key] for key in ("first", "new_password")}
    return getattr(dev, name)(*([dict(args)] if name == "speed_test" else args))

def visit(case):
    set_language(case["language"])
    client.USER_AGENT = case["agent"]
    dev = client.AirOS(case["target"], *case["user"], timeout=30)
    dev.flavor = case["flavor"]
    for name, *args in case["calls"]:
        try:
            said = ["ok", plain(ask(dev, name, *args))]
        except Exception as e:
            said = [type(e).__name__, str(e), getattr(e, "detail", None)]
        yield [said, [list(pair) for pair in dev.cookies.items()], dev.csrf, dev.flavor, dev.fw,
               back(dev.fw_major), dev.notes, dev.backup_loaded, dev.username]
"#;

/// A client's visit: who is asked, what, and as whom.
struct Visit<'a> {
    target: String,
    user: [&'a str; 2],
    /// Known already, for what is not asked after `connect`.
    flavor: Option<Flavor>,
    calls: &'a [Value],
}

impl Visit<'_> {
    /// The line that `VISIT` reads.
    fn line(&self, language: &str, agent: &str) -> Value {
        let flavor = self.flavor.map(name_of);
        json!({"language": language, "agent": agent, "target": self.target, "user": self.user,
               "flavor": flavor, "calls": self.calls})
    }

    /// What `VISIT` says of it, but asked to the Rust client, in the language that is set.
    fn made(&self, agent: &str) -> R<Vec<Value>> {
        let [user, password] = self.user;
        let dev = AirOS::new(&self.target, user, password, agent, None, PATIENT);
        let mut dev = dev.map_err(|error| error.to_string())?;
        dev.flavor = self.flavor;
        let mut dev = Arc::new(dev);
        let each = |call: &Value| -> R<Value> {
            let said = ask(&mut dev, call)?;
            let said = said.map_or_else(|error| told(&error), |said| json!(["ok", said]));
            let WebSession { cookies, csrf } = dev.session();
            let flavor = dev.flavor.map(name_of);
            let (fw, major, notes) = (&dev.fw, dev.fw_major, &dev.notes);
            let backup = dev.backup_loaded();
            Ok(json!([
                said,
                cookies,
                csrf,
                flavor,
                fw,
                major,
                notes,
                backup,
                dev.username
            ]))
        };
        self.calls.iter().map(each).collect()
    }
}

fn name_of(flavor: Flavor) -> &'static str {
    match flavor {
        Flavor::V8 => "v8",
        Flavor::V6 => "v6",
    }
}

fn channels(channels: Option<Vec<Channel>>) -> Value {
    let channel = |c: Channel| {
        json!([
            c.band, c.bw, c.control, c.center, c.eirp, c.dfs, c.obey_ok, c.ext
        ])
    };
    channels.map_or(Value::Null, |all| all.into_iter().map(channel).collect())
}

/// The call of a line's `calls`, asked to the client. The error outside is the test's.
fn ask(dev: &mut Arc<AirOS>, call: &Value) -> R<Result<Value, Error>> {
    let text = |n: usize| call[n].as_str().ok_or_else(|| format!("no text: {call}"));
    let number = |n: usize| call[n].as_i64().ok_or_else(|| format!("no number: {call}"));
    let is = |n: usize| call[n] == true;
    Ok(match text(0)? {
        "connect" => {
            let dev = Arc::get_mut(dev).ok_or("the client is shared")?;
            dev.connect().map(Value::Object)
        }
        "login" => dev.login().map(Value::from),
        "new_password" => dev.new_password(text(1)?).map(Value::from),
        "public_info" => dev.public_info().map(Value::from),
        "v6_first_login_info" => dev.v6_first_login_info().map(|info| {
            let asked = info.map(|i| json!({"first": i.first, "new_password": i.new_password}));
            asked.into()
        }),
        "status" => dev.status().map(Value::Object),
        "get_config" => dev.get_config().map(Value::from),
        "board_info" => dev.board_info().map(Value::Object),
        "regdomain" => dev.regdomain(number(1)?, number(2)?).map(channels),
        "device_limits" => match dev.device_limits() {
            Err(error) => Err(error),
            Ok(mut limits) => {
                let pairs = call.as_array().into_iter().flatten().skip(1);
                let pairs = pairs.filter_map(|pair| Some((pair[0].as_i64()?, pair[1].as_i64()?)));
                let known: R<Vec<Value>> = pairs
                    .map(|(cc, bw)| limits.channels(cc, bw).map(channels))
                    .collect();
                Ok(json!([limits.tx_range()?, limits.supported_bw()?, known?]))
            }
        },
        "test_mode_info" => dev.test_mode_info().map(|info| {
            let info = info.map(|i| json!({"active": i.active, "time_left": i.time_left}));
            info.into()
        }),
        "warnings" => dev.warnings().map(Value::Object),
        "full_version" => Ok(dev.full_version().into()),
        "airview_data" => dev.airview_data().map(Value::Object),
        "site_survey" => dev.site_survey(is(1)).map(Value::Object),
        "device_discovery" => {
            let duration = u32::try_from(number(1)?).map_err(|error| error.to_string())?;
            let found = dev.device_discovery(duration);
            found.map(|found| found.into_iter().map(Value::Object).collect())
        }
        "ip_scan" => dev.ip_scan().map(Value::from),
        "ping_once" => dev.ping_once(text(1)?, number(2)?).map(Value::Object),
        "traceroute_hop" => {
            let hop = dev.traceroute_hop(text(1)?, number(2)?, is(3));
            hop.map(Value::Object)
        }
        "speed_test" => {
            let fields = call.as_array().into_iter().flatten().skip(1);
            let fields = fields.filter_map(|pair| Some((pair[0].as_str()?, pair[1].as_str()?)));
            let fields: Vec<(&str, &str)> = fields.collect();
            dev.speed_test(&fields).map(Value::Object)
        }
        other => return Err(format!("no method {other}")),
    })
}

/// An error as `VISIT` says one: its class in the Python, its message and its `detail`.
fn told(error: &Error) -> Value {
    match error {
        Error::AirOS(message) | Error::Io { message, .. } => json!(["AirOSError", message, null]),
        Error::Auth {
            message,
            detail,
            which,
        } => {
            // (E03-REQ-34: the Python has no field for it)
            let rejected = tr("The device rejected the request (read-only user?).", &[]);
            let expected = if *message == rejected {
                Refusal::Rejected
            } else {
                Refusal::Refused
            };
            assert_eq!(*which, expected, "{message}");
            json!(["AuthError", message, detail])
        }
        Error::SetupRefused(message) => json!(["SetupRefused", message, null]),
        Error::Bug { class, message } => json!([class, message, null]),
    }
}

/// What a web is told to answer, to a visit's requests in their order: after the last one, it closes
/// each connection with no answer.
struct Case {
    user: [&'static str; 2],
    flavor: Option<Flavor>,
    calls: Vec<Value>,
    answers: Vec<Vec<u8>>,
}

/// The calls of `calls`, a JSON list.
fn case(flavor: Option<Flavor>, calls: Value, answers: &[&[u8]]) -> Case {
    let answers = answers.iter().map(|answer| answer.to_vec()).collect();
    let calls = match calls {
        Value::Array(calls) => calls,
        other => vec![other],
    };
    let user = ["ubnt", "made-up-password"];
    Case {
        user,
        flavor,
        calls,
        answers,
    }
}

const V8: Option<Flavor> = Some(Flavor::V8);
const V6: Option<Flavor> = Some(Flavor::V6);
/// No answer at all: the web closes the connection.
const NONE: &[u8] = b"";
/// The marks of airOS 6's login page.
const FIRST: &str = "var x = { first_login : true, y: 1 };";
const FACTORY: &str = r#"<input type="password" name="password2" id="p2">"#;

fn ok(body: impl AsRef<[u8]>) -> Vec<u8> {
    page(200, "", body)
}

fn to(status: u16, location: &str) -> Vec<u8> {
    page(status, &format!("Location: {location}\r\n"), "")
}

/// airOS 8's answer to a login, which this program takes, with the session `n`.
fn api(n: u8, info: &Value) -> Vec<u8> {
    let session = format!(
        "X-CSRF-ID: made-up-token-{n}\r\nSet-Cookie: AIROS_{n}=made-up-cookie-{n}; Path=/\r\n"
    );
    page(200, &session, info.to_string())
}

/// airOS 6's login page, with its session.
fn login_page(body: &str) -> Vec<u8> {
    let cookie = "Set-Cookie: AIROS_6=made-up-cookie-6; Path=/\r\n";
    page(200, cookie, body)
}

/// airOS 6's answers to a login that it takes: it has no `/api/auth`.
fn cgi() -> [Vec<u8>; 4] {
    let page_of = "first_login : false";
    let missing = page(404, "", "<h1>404</h1>");
    [
        missing,
        login_page(page_of),
        to(302, "/index.cgi"),
        ok("<html>"),
    ]
}

/// What comes before a login, and airOS 8's (E03-REQ-30, 31, 34.1).
fn api_logins() -> Vec<Case> {
    let mut cases = Vec::new();
    let info = json!({"setup_data": {"rd_countries": []}, "default_password": true}).to_string();
    for answer in [
        ok(&info),
        ok("[1]"),
        ok("<html>"),
        page(404, "", &info),
        page(500, "", &info),
        NONE.to_vec(),
        // (a dict that reads like a marker of the bridge's)
        ok(r#"{"$num": "NaN"}"#),
        ok(r#"{"$object": {"a": 1}}"#),
    ] {
        cases.push(case(None, json!([["public_info"]]), &[&answer]));
    }
    let token = "X-CSRF-ID: made-up-token\r\n";
    let bodies = [
        r#"{"error": "Session <limit> {reached}"}"#,
        r#"{"message": "Invalid credentials."}"#,
        r#"{"error": "", "message": "ñandú"}"#,
        r#"{"error": "one", "message": "two"}"#,
        r#"{"error": 5}"#,
        r#"{"error": -1.50}"#,
        r#"{"error": true}"#,
        r#"{"error": ["it's", null]}"#,
        r#"{"error": {"a": "b"}}"#,
        r#"{"error": 0, "message": false}"#,
        r#"{"error": null}"#,
        "{}",
        "[]",
        r#""error""#,
        "<h1>Forbidden</h1>",
        "",
    ];
    for body in bodies {
        for status in [200, 401, 403, 404, 500] {
            for headers in [token, ""] {
                let answer = page(status, headers, body);
                cases.push(case(None, json!([["login"], ["full_version"]]), &[&answer]));
            }
        }
    }
    let empty = page(200, "X-CSRF-ID: \r\n", "{}");
    cases.push(case(None, json!([["login"]]), &[&empty]));
    cases.push(case(None, json!([["login"]]), &[NONE]));
    cases
}

/// airOS 6's login, and what its page asks before anything else (E03-REQ-29.1, 30, 31).
fn cgi_logins() -> Vec<Case> {
    let mut cases = Vec::new();
    let marks = [
        String::new(),
        FIRST.to_owned(),
        FACTORY.to_owned(),
        format!("{FACTORY}\n{FIRST}"),
        "first_login\t:\n true".to_owned(),
        // (a space of a text and not of its bytes)
        "first_login\u{a0}: true".to_owned(),
        "first_login\u{1c}: true".to_owned(),
        "first_login : True name='password2'".to_owned(),
    ];
    let missing = page(404, "", "");
    let refusals = [
        ok("<html>"),
        to(302, "/login.cgi?again=1"),
        to(303, "http://127.0.0.180/LOGIN.CGI"),
        to(307, "/index.cgi"),
        page(500, "", ""),
        NONE.to_vec(),
    ];
    for mark in &marks {
        let form = login_page(mark);
        for refusal in &refusals {
            let answers: [&[u8]; 3] = [&missing, &form, refusal];
            cases.push(case(None, json!([["login"]]), &answers));
        }
        let asks = json!([["v6_first_login_info"]]);
        cases.push(case(None, asks.clone(), &[&form]));
        // (the cookie comes with `/`, and the page after it is the one that counts)
        let late = [&ok(FIRST)[..], &login_page(""), &ok(mark)];
        cases.push(case(None, asks, &late));
        let answers: Vec<&[u8]> = [&missing[..]].into_iter().chain(late).collect();
        cases.push(case(None, json!([["login"]]), &answers));
    }
    let asks = json!([["v6_first_login_info"]]);
    for answers in [
        &[&ok(FIRST)[..], &ok(FACTORY), &ok(FIRST)][..], // (no cookie)
        &[NONE],
        &[&ok(FIRST), NONE],
        &[&ok(FIRST), &login_page(""), NONE],
        // (another cookie, and one that is taken away)
        &[
            &page(200, "Set-Cookie: ui=1\r\n", FIRST),
            &page(200, "Set-Cookie: AIROS_6=deleted\r\n", FIRST),
        ],
        &[&login_page("first_login : \u{fffd}true")],
        // (bytes that are no text)
        &[&page(
            200,
            "Set-Cookie: AIROS_6=1\r\n",
            b"\xff\xc2 first_login:true",
        )],
    ] {
        cases.push(case(None, asks.clone(), answers));
        let login: Vec<&[u8]> = [&missing[..]]
            .into_iter()
            .chain(answers.iter().copied())
            .collect();
        cases.push(case(None, json!([["login"]]), &login));
    }
    // (taken, and what its first page says then)
    let form = login_page("");
    for taken in [to(301, "/index.cgi"), to(302, "/"), page(303, "", "")] {
        for index in [
            ok("<html>"),
            page(500, "", ""),
            to(302, "/login.cgi?uri=/index.cgi"),
            to(302, "/cookiechecker?uri=/index.cgi"),
            page(403, "", ""),
            NONE.to_vec(),
        ] {
            let answers: [&[u8]; 4] = [&missing, &form, &taken, &index];
            cases.push(case(None, json!([["login"]]), &answers));
        }
    }
    cases
}

/// Each firmware, after each login (E03-REQ-35.4).
fn firmwares() -> Vec<Case> {
    let host = |version: &str| json!({"host": {"fwversion": version}});
    let versions = [
        "v8.7.19",
        "v7.2",
        "v6.3.26",
        "v5.6.15",
        "x",
        "x'y",
        "v\u{668}.7",
        "8.7",
        "v0.1",
        "v007",
        " v8",
        "",
    ];
    let odd = [
        json!({}),
        json!({"host": "v8.7.19"}),
        json!({"host": null}),
        json!({"host": {"fwversion": 8.5}}),
        json!({"host": {"fwversion": ["v8"]}}),
        json!({"host": {"fwversion": null, "x": 1}}),
        json!({"host": {"fwversion": false}}),
    ];
    let home = ok("<html>");
    let mut cases = Vec::new();
    for status in versions.map(host).into_iter().chain(odd) {
        let status = ok(status.to_string());
        // (which web it has is seen in the path of its configuration too)
        let calls = json!([["connect"], ["get_config"]]);
        let v8 = [&home[..], &api(1, &json!({})), &status];
        cases.push(case(None, calls.clone(), &v8));
        let login = cgi();
        let v6 = [&home[..]]
            .into_iter()
            .chain(login.iter().map(Vec::as_slice));
        let v6: Vec<&[u8]> = v6.chain([&status[..]]).collect();
        cases.push(case(None, calls, &v6));
    }
    // (what stops it on its way)
    let calls = json!([["connect"]]);
    let refused = page(403, "", "{}");
    cases.push(case(None, calls.clone(), &[]));
    cases.push(case(None, calls.clone(), &[&home, &refused]));
    cases.push(case(
        None,
        calls,
        &[&home, &api(1, &json!({})), &page(500, "", "{}")],
    ));
    cases
}

/// The lines of a configuration, enough to be one.
fn configuration() -> String {
    let lines = (0..10).map(|n| format!("radio.1.key{n}=ñ {n}\n"));
    lines.collect()
}

const CHANNELS: [&str; 5] = [
    "5180 5180  36 A 20 36.0   1",
    "5500 5510 100 A 40 30.5 129",
    "2412 2412   1 G 20 0.0",
    "x",
    "5180 5180 36 A 20 high",
];
const CHANNELS_V6: [&str; 4] = [
    "5180 36 A 20 36.0 1 1 1",
    "5500 100 A 40 30.5 9 1 0",
    "2412 1 G",
    "",
];
const BOARD: &str = "board.name=NanoBeam\nradio.1.txpower.max=25\nradio.1.txpower.min=-4\n\
                     radio.1.chanbw=10,20,40\nno line\nradio.1.x = y=z\r\n";

/// The board, a country's channels and the limits that ask for them (E03-REQ-29.3 to 31).
fn boards() -> Vec<Case> {
    let mut cases = Vec::new();
    let asks = json!([
        ["login"],
        ["board_info"],
        ["regdomain", 840, 20],
        ["regdomain", 724, 40],
        ["device_limits", [840, 20], [724, 40], [724, 40]],
        ["full_version"]
    ]);
    let board = json!({"radio.1.txpower.max": 25, "a": true, "b": null, "c": [1, "x"], "d": 1.5});
    let country = ok(json!({"data": CHANNELS}).to_string());
    let object = json!([{"control": 5180, "center": 5190, "bw": 40, "maxEirp": 36, "dfs": 1},
                        {"control": 5180}, 7]);
    for info in [
        json!({"boardinfo": board, "rd": CHANNELS, "ccode": 840, "fullVersion": "WA.v8.7.19"}),
        json!({"boardinfo": BOARD, "rd": object, "ccode": "840", "fullVersion": 8}),
        json!({"boardinfo": {}, "rd": ["x"], "ccode": 840.9, "fullVersion": ""}),
        json!({"boardinfo": "none", "rd": CHANNELS, "ccode": "ES", "fullVersion": null}),
        json!({"boardinfo": "", "rd": "text", "ccode": 724}),
        json!({"boardinfo": [1], "rd": {"a": 1}, "ccode": 724, "fullVersion": ["x"]}),
        json!({"boardinfo": null, "rd": [], "ccode": 840}),
        json!({"rd": CHANNELS}),
        json!({}),
    ] {
        let login = api(1, &info);
        let good = [&login[..], &country, &country, &country, &country];
        cases.push(case(V8, asks.clone(), &good));
        // (with a board of airOS 6's, which it asks for when it has none)
        let asked = [&login[..], &ok(BOARD), &ok("no caps"), &country, &country];
        cases.push(case(V8, asks.clone(), &asked));
        cases.push(case(V8, asks.clone(), &[&login]));
    }
    for answer in [
        json!({"data": []}),
        json!({"data": null}),
        json!({"data": "text"}),
        json!({"data": object}),
        json!({}),
        json!([CHANNELS]),
    ] {
        let answer = ok(answer.to_string());
        cases.push(case(V8, json!([["regdomain", 840, 20]]), &[&answer]));
    }

    let caps = ok("<script>\nvar radio_caps = 4294967295;\nvar radio_caps = 2;\n");
    let system = [
        &caps[..],
        &ok("var radio_caps = 0x10;"),
        &ok("var radio_caps = \u{661};"),
        &page(500, "", "var radio_caps = 7;"),
        NONE,
    ];
    for system in system {
        let answers = [&ok(BOARD)[..], system];
        cases.push(case(V6, json!([["board_info"]]), &answers));
        cases.push(case(V6, json!([["device_limits"]]), &answers));
    }
    for board in [ok("name=x"), page(404, "", BOARD), ok(""), NONE.to_vec()] {
        let calls = json!([["board_info"], ["device_limits"]]);
        cases.push(case(V6, calls, &[&board, &board]));
    }
    for lines in [
        json!(CHANNELS_V6),
        json!(["", "Spain", ""]), // (named, with no channels)
        json!(["", " \t\u{a0}"]),
        json!([]),
        json!([1, null, ["x"]]),
        json!({"data": CHANNELS_V6}),
    ] {
        let answer = ok(lines.to_string());
        let calls = json!([["regdomain", 724, 40], ["regdomain", 0, -5]]);
        cases.push(case(V6, calls, &[&answer, &answer]));
    }
    // (each width is another question, and each one is asked once)
    let limits = json!([["device_limits", [724, 40], [724, 40], [724, 20], [840, 20]]]);
    let lines = ok(json!(CHANNELS_V6).to_string());
    let answers = [&ok(BOARD)[..], &caps, &lines, &lines, &lines];
    cases.push(case(V6, limits, &answers));

    // Not known, and not asked again: no answer, a page that is not its, and a refused login.
    let limits = json!([["device_limits", [840, 20], [840, 20], [724, 20]]]);
    let refused = page(403, "", r#"{"error": "no"}"#);
    let board = ok("");
    for failed in [
        &[NONE][..],
        &[&page(500, "", "")],
        &[&ok("[]")],
        &[&refused, &refused],
        &[&refused, &api(2, &json!({})), &refused],
    ] {
        let answers = [&[&board[..]], failed, &[&country]].concat();
        cases.push(case(V8, limits.clone(), &answers));
    }
    cases
}

/// The configuration, the test mode and the warnings (E03-REQ-30, 31, 35.4).
fn reads() -> Vec<Case> {
    let mut cases = Vec::new();
    let text = configuration();
    let modified = |value: &str| page(200, &format!("X-Cfg-Modified: {value}\r\n"), &text);
    let (waits, not) = (modified("1"), modified("0"));
    let three = json!([["get_config"], ["get_config"], ["get_config"]]);
    for flavor in [V8, V6, None] {
        for then in [
            not.clone(),
            ok(&text),
            modified("true"),
            page(500, "X-Cfg-Modified: 0\r\n", &text),
            ok("<html>a page</html>"),
            ok("radio.1.x=1\n"),
            NONE.to_vec(),
        ] {
            let answers = [&waits[..], &then, &waits];
            cases.push(case(flavor, three.clone(), &answers));
        }
    }
    let others = "users.1.name=ubnt\n".repeat(12);
    let bytes = [text.as_bytes(), b"system.x=\xff\xc3(\n"].concat();
    let answers = [&ok(others)[..], &ok(bytes), &ok(text.replace('\n', "\r"))];
    cases.push(case(V8, three, &answers));

    for info in [
        json!({"active": 1, "time_left": 170}),
        json!({"active": "1", "time_left": "9"}),
        json!({"active": true, "time_left": 9.7}),
        json!({"active": "TRUE", "time_left": "soon"}),
        json!({"active": "0", "time_left": 0}),
        json!({"active": "0"}),
        json!({"active": 0, "time_left": null}),
        json!({"active": 1.0, "time_left": []}),
        json!({"time_left": true}),
        json!({}),
    ] {
        let answer = ok(info.to_string());
        cases.push(case(V8, json!([["test_mode_info"]]), &[&answer]));
    }
    for body in [
        "var testmode = 'on';\nvar testtime_left = 170;",
        "var testmode = 'off';\nvar testtime_left = 0;",
        "var testmode = 'on';",
        "var testmode = '';",
        "var testmode = 'on",
        "var testmode = 'on\u{f1}';\nvar testtime_left = \u{661};",
        "var testtime_left = 170;",
        "",
    ] {
        cases.push(case(V6, json!([["test_mode_info"]]), &[&ok(body)]));
    }
    let warnings = json!({"fwupload": {"version": "x"}, "emergency": null}).to_string();
    let answers = [&ok(warnings)[..], &ok("{}")];
    cases.push(case(V8, json!([["warnings"], ["warnings"]]), &answers));
    cases
}

/// Each tool, with what is good and what is odd (E03-REQ-30, 31).
fn tools() -> Vec<Case> {
    let mut cases = Vec::new();
    let control = b"{\"devices\": [{\"hostname\": \"A\x01\xc3\xb1\x1fB\"}\n, {\"x\": 1}]}";
    for body in [
        &control[..],
        br#"{"devices": [{"hwaddr": "00:00:5E:00:53:01"}, 5, null, ["x"], {}]}"#,
        br#"{"devices": {"a": {}}}"#,
        br#"{"devices": null}"#,
        br#"{"devices": [{"$num": "NaN"}]}"#,
        b"{}",
        b"null",
        b"\x01\x02",
        b"[1]\x01",
        b"\xef\xbb\xbf{\"devices\": []}",
    ] {
        let calls = json!([["device_discovery", 3000]]);
        cases.push(case(V8, calls, &[&ok(body)]));
    }
    for body in [
        "10.0.0.1\n\n 10.0.0.2 \r\n\r\n10.0.0.3",
        "\n",
        "",
        "a\u{85}\nb\u{2028}c\n\u{a0}\n",
    ] {
        cases.push(case(V8, json!([["ip_scan"]]), &[&ok(body)]));
    }
    for body in [
        "0|10.0.0.1|1.25|64",
        "0|10.0.0.1|1.25|64|more",
        " 0|a|b|c\n",
        "0|10.0.0.1|0|x",
        "0|10.0.0.1|-0|64.9",
        "0|10.0.0.1|1e400|64",
        "0|10.0.0.1|-Infinity|64",
        "0|10.0.0.1|12ms|64",
        "0|10.0.0.1|1.25",
        "0",
        "-4|10.0.0.1||",
        "-4",
        "-1|10.0.0.1|0|0",
        "|10.0.0.1|1|1",
        "error",
        "<b>x</b>",
        " \n",
        "",
    ] {
        let calls = json!([["ping_once", "10.0.0.9", 56]]);
        cases.push(case(V8, calls, &[&ok(body)]));
    }
    let object = ok(r#"{"scan_status": 1, "x": [1.0, 5e-324, {"y": null}]}"#);
    let long = ok("<p>".to_owned() + &"no { answer }  of its \n ".repeat(12));
    for body in [&object, &long, &ok(""), &ok("<br>")] {
        let survey = json!([["site_survey", false], ["site_survey", true]]);
        cases.push(case(V8, survey.clone(), &[body, body]));
        // (on airOS 6, no request of the first one, and the second as on airOS 8)
        cases.push(case(V6, survey, &[body]));
        let hops = json!([
            ["traceroute_hop", "example.com", 1, true],
            ["traceroute_hop", "10.0.0.1", 30, false]
        ]);
        cases.push(case(V8, hops.clone(), &[body, body]));
        cases.push(case(V6, hops, &[body, body]));
        cases.push(case(V8, json!([["airview_data"]]), &[body]));
        let speed = json!([["speed_test", ["ticket", "7"], ["passwd", "made-up-2"]]]);
        cases.push(case(V8, speed, &[body]));
    }
    cases
}

/// Every read and every tool, with a body that is good, and the calls of one airOS alone after
/// (E03-REQ-31.1): each answered badly in five ways.
fn bad_answers() -> Vec<Case> {
    let host = r#"{"host": {"fwversion": "v8.7.19"}}"#;
    let config = configuration();
    let v8 = json!({"data": CHANNELS}).to_string();
    let v6 = json!(CHANNELS_V6).to_string();
    let methods: [(Option<Flavor>, Value, &str); 18] = [
        (V8, json!(["status"]), host),
        (V8, json!(["get_config"]), &config),
        (V6, json!(["get_config"]), &config),
        (V8, json!(["board_info"]), BOARD),
        (V6, json!(["board_info"]), BOARD),
        (V8, json!(["regdomain", 840, 20]), &v8),
        (V6, json!(["regdomain", 840, 20]), &v6),
        (V8, json!(["test_mode_info"]), r#"{"active": 1}"#),
        (V6, json!(["test_mode_info"]), "var testmode = 'on';"),
        (V8, json!(["warnings"]), r#"{"a": 1}"#),
        (V8, json!(["airview_data"]), "{}"),
        (V8, json!(["site_survey", false]), "{}"),
        (
            V8,
            json!(["device_discovery", 1]),
            r#"{"devices": [{"a": 1}]}"#,
        ),
        (V8, json!(["ip_scan"]), "10.0.0.1\n"),
        (V8, json!(["ping_once", "10.0.0.1", 1]), "0|10.0.0.1|1.5|64"),
        (V8, json!(["traceroute_hop", "x", 1, false]), "{}"),
        (V8, json!(["speed_test", ["action", "status"]]), "{}"),
        (V8, json!(["public_info"]), "{}"),
    ];
    let mut cases = Vec::new();
    for (flavor, call, good) in methods {
        for answer in [
            ok(good),
            page(500, "", "<h1>Internal   Server Error</h1>"),
            page(500, "", good),
            ok("no JSON"),
            ok("[]"),
            NONE.to_vec(),
        ] {
            // (what the next one gives does not depend on this one)
            let calls = json!([call, call]);
            cases.push(case(flavor, calls, &[&answer, &ok(good), &ok(good)]));
        }
    }
    cases
}

/// A web session that was lost (E03-REQ-33, 34).
fn lost_sessions() -> Vec<Case> {
    let mut cases = Vec::new();
    let status = ok(r#"{"host": {}}"#);
    let login = api(1, &json!({"fullVersion": "one"}));
    let again = api(2, &json!({"fullVersion": "two"}));
    let calls = json!([["login"], ["full_version"], ["status"], ["full_version"]]);
    let mut lost = vec![page(401, "", ""), page(403, "", "{}")];
    for page in [
        "/login.cgi?uri=/status.cgi",
        "/cookiechecker?uri=/",
        "/NoCookies.html",
    ] {
        lost.extend([301, 302, 303, 307].map(|status| to(status, page)));
    }
    let known = [
        to(302, "/index.cgi"),
        to(308, "/login.cgi"),
        page(302, "", ""),
        page(200, "Location: /login.cgi\r\n", "{}"),
        page(404, "", ""),
    ];
    for answer in lost.iter().chain(&known) {
        let answers = [&login[..], answer, &again, &status];
        cases.push(case(V8, calls.clone(), &answers));
    }
    let refused = page(403, "", r#"{"error": "made another"}"#);
    let lost = &lost[0][..];
    let cgi = cgi();
    let cgi: Vec<&[u8]> = cgi.iter().map(Vec::as_slice).collect();
    for then in [
        vec![&again[..], lost],          // (again, after that login)
        vec![&refused[..]],              // (its login refused)
        vec![NONE],                      // (no answer to it)
        vec![&again[..], NONE],          // (nor to the request)
        [&cgi[..], &[&status]].concat(), // (by the other login)
        vec![&page(404, "", "")[..], &login_page(FIRST), &ok("")],
    ] {
        let answers = [&[&login[..], lost], &then[..]].concat();
        cases.push(case(V8, calls.clone(), &answers));
        // (which says nothing of any of it)
        let calls = json!([["login"], ["warnings"], ["full_version"], ["warnings"]]);
        cases.push(case(V8, calls, &answers));
    }
    // (a POST goes again whole)
    let calls = json!([["login"], ["ping_once", "10.0.0.1", 56]]);
    let answers = [&login[..], lost, &again, &ok("0|10.0.0.1|1.5|64")];
    cases.push(case(V8, calls, &answers));
    // (a new password, taken and refused: it is the one of the next login)
    let calls = json!([
        ["login"],
        ["new_password", "made-up-new"],
        ["status"],
        ["new_password", "made-up-wrong"],
        ["status"]
    ]);
    let answers = [&login[..], &again, &status, &refused, lost, &login, &status];
    cases.push(case(V8, calls, &answers));
    cases
}

/// The bytes of each form and each query (E03-REQ-30.1).
fn forms() -> Vec<Case> {
    const ODD: &str = "a b&c+d%e=f~g/h*i\u{f1}\u{1f4e1}\r\n_.-\u{7f}\0;'\"<>?#[]@!$(),:\\^`{|}";
    let status = ok("{}");
    let mut login = case(V8, json!([["login"]]), &[&cgi()[0], &login_page("")]);
    login.user = [ODD, ODD];
    let mut blank = case(V8, json!([["login"]]), &[]);
    blank.user = ["", " "];
    let calls = json!([
        ["speed_test", ["passwd", ODD], [ODD, "1"], ["", ""]],
        ["speed_test"],
        ["ping_once", ODD, 65507],
        ["traceroute_hop", ODD, 1, true]
    ]);
    let answers = [&status[..], &status, &ok("0|a|1|1"), &status];
    vec![login, blank, case(V8, calls, &answers)]
}

/// The lines of the Python's methods that no case runs, by their texts: the options of the lists of a
/// first login, which only the screen of E08 asks for.
const NEVER_RUN: [&str; 2] = [
    r#""selected" in attrs)"#,
    r#"for v, attrs, n in re.findall(r'<option value="([^"]*)"([^>]*)>(.*?)</option>',"#,
];

/// A web at that address which gives each request the next answer of its case, one of `cases`: the
/// last number of its `User-Agent`, which says who asks too.
fn written(at: &str, cases: Vec<Vec<Vec<u8>>>) -> R<Web> {
    let given = RefCell::new(HashMap::<String, usize>::new());
    Web::of_requests(at, move |request| {
        let agent = header_of(request, "User-Agent");
        let mut given = given.borrow_mut();
        let next = given.entry(agent.to_owned()).or_default();
        *next += 1;
        let case = agent.rsplit(' ').next().and_then(|n| n.parse().ok());
        let answers = case.and_then(|case: usize| cases.get(case));
        let answer = answers.and_then(|answers| answers.get(*next - 1));
        answer.cloned().unwrap_or_default()
    })
}

/// Who asks in the case `n`.
fn agent(program: &str, language: &str, n: usize) -> String {
    format!("{program}/0 {language} {n}")
}

/// E03-REQ-30 to 31.3, 33 to 34.1 and 35.4: in a namespace and a process of its own, whose language
/// it changes.
#[test]
fn each_method_answers_as_the_pythons() {
    if outside("each_method_answers_as_the_pythons").unwrap() {
        return;
    }
    assert!(install(&catalog()));
    let cases: Vec<Case> = [
        api_logins(),
        cgi_logins(),
        firmwares(),
        boards(),
        reads(),
        tools(),
        bad_answers(),
        lost_sessions(),
        forms(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let answers: Vec<_> = cases.iter().map(|case| case.answers.clone()).collect();
    let web = written("127.0.0.180:80", answers).unwrap();
    let visits: Vec<Visit<'_>> = cases
        .iter()
        .map(|case| Visit {
            target: "http://127.0.0.180".to_owned(),
            user: case.user,
            flavor: case.flavor,
            calls: &case.calls,
        })
        .collect();
    let mut lines = Vec::new();
    for language in ["en", "es"] {
        let each = visits.iter().enumerate();
        lines.extend(each.map(|(n, visit)| visit.line(language, &agent("python", language, n))));
    }
    let script = format!(
        "{VISIT}\nleft = every_line(map(code_of, METHODS))\n\
         for case in lines():\n    say(list(visit(case)))\nsay(left())\n"
    );
    let mut expected = run(command(&script), &lines).unwrap();
    let left = expected.pop().unwrap();
    assert_eq!(expected.len(), 2 * cases.len());
    // (what each visit sent, but for who asks)
    let sent = |program: &str| {
        let mut sent = HashMap::<String, Vec<String>>::new();
        for request in web.got().unwrap() {
            let agent = header_of(&String::from_utf8_lossy(&request), "User-Agent").to_owned();
            let agent = agent.strip_prefix(program).unwrap().to_owned();
            let request = request.escape_ascii().to_string();
            let request = request.replacen(&format!("User-Agent: {program}"), "User-Agent: ", 1);
            sent.entry(agent).or_default().push(request);
        }
        sent
    };
    let theirs = sent("python");
    let mut ours = Vec::new();
    for language in ["en", "es"] {
        assert_eq!(set_language(language), language);
        for (n, visit) in visits.iter().enumerate() {
            ours.push(visit.made(&agent("rust", language, n)).unwrap());
        }
    }
    let requests = sent("rust");
    for (n, (ours, expected)) in ours.iter().zip(&expected).enumerate() {
        let language = if n < cases.len() { "en" } else { "es" };
        let case = &cases[n % cases.len()];
        let answers: Vec<String> = case
            .answers
            .iter()
            .map(|answer| answer.escape_ascii().to_string())
            .collect();
        let what = format!("{:?} {language} {:?} {answers:#?}", case.flavor, case.calls);
        let asked = agent("", language, n % cases.len());
        let of = |sent: &HashMap<String, Vec<String>>| sent.get(&asked).cloned();
        assert_eq!(of(&requests), of(&theirs), "the requests of {what}");
        // (as text: a JSON object compares its keys in any order)
        let expected = expected.as_array().unwrap();
        for (ours, expected) in ours.iter().zip(expected) {
            assert_eq!(ours.to_string(), expected.to_string(), "{what}");
        }
        let calls = case.calls.len();
        assert_eq!((ours.len(), expected.len()), (calls, calls), "{what}");
    }
    let differ = |n: usize| expected[n] != expected[n + cases.len()];
    let differ = (0..cases.len()).filter(|&n| differ(n)).count();
    assert!(differ > 150, "only {differ} cases say something translated");
    let Some(left) = left.as_array() else {
        left_out("the lines that the cases run, which only Python 3.12 on can count");
        return;
    };
    let texts: Vec<&str> = left.iter().filter_map(|line| line[1].as_str()).collect();
    assert_eq!(texts, NEVER_RUN, "lines that never ran: {left:?}");
}

/// E03-REQ-121.9: what the login gave of the board is what `board_info` says with no request, which
/// the case above has beside the Python's; with none, `board_info` asks for it.
#[test]
fn the_board_that_the_login_gave_asks_for_nothing() {
    let board = json!({"radio.1.web_exclude": 1, "a": true, "b": null});
    let infos = [
        (json!({"boardinfo": board}), true),
        (json!({"boardinfo": BOARD}), true),
        (json!({"boardinfo": {}}), true),
        (json!({"boardinfo": "none"}), false),
        (json!({"boardinfo": ""}), false),
        (json!({"boardinfo": [1]}), false),
        (json!({"boardinfo": null}), false),
        (json!({}), false),
    ];
    let answers = infos
        .iter()
        .map(|(info, _)| vec![api(1, info), ok(BOARD), ok("no caps")]);
    let web = written("127.0.0.184:0", answers.collect()).unwrap();
    for (n, (info, given)) in infos.iter().enumerate() {
        let agent = agent("board", "en", n);
        let target = format!("http://{}", web.at);
        let mut device = AirOS::new(&target, "ubnt", "made-up", &agent, None, PATIENT).unwrap();
        device.flavor = V8;
        assert_eq!(device.given_board(), None, "before its login");
        device.login().unwrap();
        web.got().unwrap();
        let board = device.given_board();
        assert_eq!(board.is_some(), *given, "{info}");
        assert_eq!(web.got().unwrap().len(), 0, "{info}");
        let asked = device.board_info().unwrap();
        assert_eq!(web.got().unwrap().is_empty(), *given, "{info}");
        assert!(board.is_none_or(|board| board == asked), "{info}");
    }
}

/// What `VISIT` says of those visits, made by the Python, whose Data folder is in `home`.
fn pythons(before: &str, home: &Path, lines: &[Value]) -> R<Vec<Value>> {
    let script = format!("{VISIT}\n{before}\nfor case in lines():\n    say(list(visit(case)))\n");
    python(&script, home, lines)
}

/// E03-REQ-30 and 31: a whole visit to the simulator, over HTTP and behind TLS.
#[test]
fn both_leave_the_same_journal() {
    if outside("both_leave_the_same_journal").unwrap() {
        return;
    }
    let speed = |action: &str| {
        json!([
            "speed_test",
            ["ticket", "7"],
            ["target", "192.168.1.21"],
            ["port", "80"],
            ["login", "ubnt"],
            ["passwd", "ubnt"],
            ["action", action],
            ["duration", "30"]
        ])
    };
    let v8 = [
        json!(["public_info"]),
        json!(["connect"]),
        json!(["status"]),
        json!(["get_config"]),
        json!(["board_info"]),
        json!(["regdomain", 840, 20]),
        json!(["regdomain", 724, 40]),
        json!(["device_limits", [484, 20], [840, 20], [840, 40], [5, 20]]),
        json!(["test_mode_info"]),
        json!(["warnings"]),
        json!(["full_version"]),
        json!(["airview_data"]),
        json!(["site_survey", false]),
        json!(["site_survey", true]),
        json!(["device_discovery", 100]),
        json!(["ip_scan"]),
        json!(["ping_once", "192.168.1.21", 56]),
        json!(["traceroute_hop", "192.168.1.21", 1, true]),
        json!(["traceroute_hop", "192.168.1.21", 1, false]),
        speed("remote"),
        speed("start"),
        speed("status"),
        speed("stop"),
        json!(["new_password", "made-up-wrong"]),
        json!(["status"]),
    ];
    let v6 = [
        json!(["public_info"]),
        json!(["v6_first_login_info"]),
        json!(["connect"]),
        json!(["status"]),
        json!(["get_config"]),
        json!(["board_info"]),
        json!(["regdomain", 840, 20]),
        json!(["regdomain", 724, 40]),
        json!(["device_limits", [484, 20], [840, 20], [840, 40], [5, 20]]),
        json!(["test_mode_info"]),
        json!(["warnings"]),
        json!(["full_version"]),
        // (the tools: its web has none of these pages, and the survey is not asked for)
        json!(["airview_data"]),
        json!(["site_survey", false]),
        json!(["device_discovery", 100]),
        json!(["ip_scan"]),
        json!(["ping_once", "192.168.1.21", 56]),
        json!(["traceroute_hop", "192.168.1.21", 1, true]),
        speed("status"),
        json!(["new_password", "made-up-wrong"]),
        json!(["status"]),
    ];
    let scratch = Scratch::new("visits").unwrap();
    // (its answer changes between two reads)
    let changes = |call: &Value| match call[0].as_str().unwrap() {
        "connect" | "status" | "airview_data" | "device_discovery" | "ping_once" => true,
        "site_survey" => call[1] == true,
        "speed_test" => *call == speed("status"),
        _ => false,
    };
    // (nor is its session the same)
    let stable = |calls: &[Value], mut said: Value| -> Vec<Value> {
        let said = said.as_array_mut().unwrap();
        for (call, said) in calls.iter().zip(said.iter_mut()) {
            (said[1], said[2]) = (
                json!(said[1].as_array().unwrap().len()),
                said[2].is_null().into(),
            );
            if said[0][0] == "ok" && changes(call) {
                said[0][1] = Value::Null;
            }
        }
        std::mem::take(said)
    };
    for (version, calls, requests) in [(8, &v8[..], 27), (6, &v6[..], 35)] {
        let path = scratch.path(&format!("{version}.jsonl"));
        let plain = format!("127.0.0.18{version}");
        let web = simulator(version, &plain, 80, Some(&path)).unwrap();
        let behind = format!("127.0.0.19{version}");
        let name = format!("visit-{version}");
        let front = Front::start(&name, &format!("{behind}:443"), web, &[]).unwrap();
        let mut seen = 0;
        for target in [format!("http://{plain}"), format!("https://{behind}")] {
            let agent = "airos-tui/1.2.3";
            let user = ["ubnt", "ubnt"];
            let flavor = None;
            let visit = Visit {
                target,
                user,
                flavor,
                calls,
            };
            let line = visit.line("en", agent);
            let mut expected = pythons("", &scratch.path("python"), &[line]).unwrap();
            let ours = Value::Array(visit.made(agent).unwrap());
            let (ours, expected) = (stable(calls, ours), stable(calls, expected.remove(0)));
            for ((call, ours), expected) in calls.iter().zip(&ours).zip(&expected) {
                assert_eq!(
                    ours.to_string(),
                    expected.to_string(),
                    "{call} of airOS {version}"
                );
            }
            assert_eq!((ours.len(), expected.len()), (calls.len(), calls.len()));
            assert!(
                ours.iter().filter(|said| said[0][0] == "ok").count() > 9,
                "{ours:?}"
            );

            let mut entries = journal(&path).unwrap().split_off(seen);
            seen += entries.len();
            entries.iter_mut().for_each(without_session);
            let ours = entries.split_off(entries.len() / 2);
            assert_eq!(ours.len(), entries.len());
            for (ours, theirs) in ours.iter().zip(&entries) {
                assert_eq!(ours.to_string(), theirs.to_string(), "airOS {version}");
            }
            assert_eq!(ours.len(), requests, "airOS {version}: {ours:#?}");
        }
        drop(front);
    }
}

/// E03-REQ-29: a name that is not valid is no web either, and a web that is reached gets no byte.
#[test]
fn reachable_answers_as_the_pythons() {
    if outside("reachable_answers_as_the_pythons").unwrap() {
        return;
    }
    let webs = [
        "127.0.0.1:443",
        "127.0.0.180:443",
        "127.0.0.180:80",
        "127.0.0.181:80",
        "127.0.0.182:8080",
    ];
    let webs = webs.map(|at| Web::start(at, |_| ok("")).unwrap());
    let long = "x".repeat(64);
    let cases = [
        ("127.0.0.180", &WEB_PORTS[..], true), // (the first one, and no more)
        ("127.0.0.181", &WEB_PORTS, true),     // (the second one)
        ("127.0.0.182", &WEB_PORTS, false),
        ("127.0.0.182", &[443, 80, 8080], true),
        ("127.0.0.180", &[8080], false),
        ("127.0.0.180", &[], false),
        ("127.1", &WEB_PORTS, true),
        ("localhost", &WEB_PORTS, true),
        ("::1", &WEB_PORTS, false),
        ("192.0.2.1", &WEB_PORTS, false), // (there is no way to it)
        ("127.0..180", &WEB_PORTS, false),
        (&long, &WEB_PORTS, false),
        ("127.0.0.180\0", &WEB_PORTS, false),
        ("127.0.0.180 ", &WEB_PORTS, false),
        ("", &WEB_PORTS, false),
    ];
    let script = format!(
        "{VISIT}\nleft = every_line([client.reachable])\nfor host, ports in lines():\n    \
         say(client.reachable(host, ports=ports))\nsay(left())"
    );
    let lines = cases.map(|(host, ports, _)| json!([host, ports]));
    let mut expected = run(command(&script), &lines).unwrap();
    let left = expected.pop().unwrap();
    assert!(left.is_null() || left == json!([]), "{left}");
    let got = || {
        webs.iter()
            .map(|web| web.got().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(expected.len(), cases.len());
    let reached = cases.iter().filter(|(_, _, is)| *is).count();
    // (each connection is counted once its web has read its end)
    let counted = |theirs: Option<&Vec<Vec<Vec<u8>>>>| {
        let wanted: usize = theirs.map_or(reached, |theirs| theirs.iter().map(Vec::len).sum());
        let mut all = got();
        for _ in 0..500 {
            if all.iter().map(Vec::len).sum::<usize>() >= wanted {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            for (all, more) in all.iter_mut().zip(got()) {
                all.extend(more);
            }
        }
        all
    };
    let theirs = counted(None);
    for ((host, ports, is), expected) in cases.into_iter().zip(expected) {
        assert_eq!(reachable(host, ports), is, "{host:?}, {ports:?}");
        assert_eq!(expected, is, "{host:?}, {ports:?}");
    }
    let ours = counted(Some(&theirs));
    assert_eq!(ours, theirs);
    assert!(ours.iter().flatten().all(Vec::is_empty), "{ours:?}");
}

/// INV-4: what both write in their debug log, alone in its process, which has one. `debug_entries`
/// fails if a password, a cookie or a token is there.
#[test]
fn the_debug_log_has_no_secret() {
    if outside("the_debug_log_has_no_secret").unwrap() {
        return;
    }
    let status = ok(r#"{"host": {}}"#);
    let lost = to(302, "/login.cgi?uri=/status.cgi");
    let speed = json!([
        "speed_test",
        ["login", "ubnt"],
        ["passwd", "made-up-other"],
        ["ticket", "7"]
    ]);
    let v8 = json!([
        ["login"],
        ["status"],
        ["new_password", "made-up-new"],
        ["status"],
        ["new_password", "made-up-wrong"],
        speed
    ]);
    let refused = page(403, "", r#"{"error": "no"}"#);
    let (one, two) = (api(1, &json!({})), api(2, &json!({})));
    let v8_answers = [
        &one[..],
        &lost,
        &two,
        &status,
        &one,
        &status,
        &refused,
        &status,
    ];
    let v6 = json!([
        ["login"],
        ["status"],
        ["new_password", "made-up-new"],
        ["status"]
    ]);
    let cgi = cgi();
    let v6_answers = [
        &cgi[..],
        from_ref(&lost),
        &cgi,
        from_ref(&status),
        &cgi,
        from_ref(&lost),
    ]
    .concat();
    let v6_answers: Vec<&[u8]> = v6_answers.iter().map(Vec::as_slice).collect();
    let cases = [case(V8, v8, &v8_answers), case(V6, v6, &v6_answers)];
    let answers = cases.iter().map(|case| case.answers.clone()).collect();
    let web = written("127.0.0.180:80", answers).unwrap();
    let visits = cases.each_ref().map(|case| Visit {
        target: "http://127.0.0.180".to_owned(),
        user: case.user,
        flavor: case.flavor,
        calls: &case.calls,
    });
    let scratch = Scratch::new("visits-debug").unwrap();
    let each = visits.iter().enumerate();
    let lines: Vec<Value> = each
        .map(|(n, visit)| visit.line("en", &agent("python", "en", n)))
        .collect();
    let start = "from airos_tui.core import debuglog\ndebuglog.start_debug()";
    let expected = pythons(start, &scratch.path("python"), &lines).unwrap();
    assert_eq!(expected.len(), visits.len());

    let path = debug::start(&data_dir(&scratch.path("rust"))).unwrap();
    for (n, (visit, expected)) in visits.iter().zip(expected).enumerate() {
        let ours = Value::Array(visit.made(&agent("rust", "en", n)).unwrap());
        assert_eq!(ours.to_string(), expected.to_string());
    }
    debug::stop();
    let python = data_dir(&scratch.path("python")).path().join("debug.log");
    let theirs = debug_entries(&python).unwrap();
    let ours = debug_entries(&path).unwrap().into_iter();
    let ours: Vec<String> = ours
        .map(|entry| entry.replace("rust/0", "python/0"))
        .collect();
    assert_eq!(ours, theirs);
    let sent = web.got().unwrap();
    assert_eq!(2 * ours.len(), sent.len());
    // (and each secret was there to be left out)
    let sent = String::from_utf8(sent.concat()).unwrap();
    for secret in [
        "password=made-up-password",
        "password=made-up-new",
        "password=made-up-wrong",
        "passwd=made-up-other",
        "AIROS_2=made-up-cookie-2",
        "AIROS_6=made-up-cookie-6",
        "X-CSRF-ID: made-up-token-2",
    ] {
        assert!(sent.contains(secret), "{secret}");
    }
}

/// The two numbers that the client reads by itself are the nearest one of 64 bits, where the
/// Python has them whole (`docs/design.md`).
#[test]
fn a_number_past_64_bits_is_the_nearest() {
    let many = "9".repeat(30);
    let answers = vec![
        vec![
            ok("<html>"),
            api(1, &json!({})),
            ok(json!({"host": {"fwversion": format!("v{many}.1")}}).to_string()),
        ],
        vec![ok(format!(
            "var testmode = 'on';\nvar testtime_left = {many};"
        ))],
    ];
    let web = written("127.0.0.181:0", answers).unwrap();
    let client = |n: usize| {
        let target = format!("http://{}", web.at);
        AirOS::new(&target, "u", "p", &agent("rust", "en", n), None, PATIENT).unwrap()
    };
    let mut dev = client(0);
    dev.connect().unwrap();
    assert_eq!((dev.fw_major, dev.flavor), (i64::MAX, V8));
    assert_eq!(dev.fw, format!("v{many}.1"));
    assert_eq!(dev.notes, [""; 0]);
    let mut dev = client(1);
    dev.flavor = V6;
    let info = dev.test_mode_info().unwrap().unwrap();
    assert_eq!((info.active, info.time_left), (true, Some(i64::MAX)));
}

/// A number that `int()` refuses for its digits is an error of the antenna's, with the text of the
/// Python's `ValueError`, which goes up there as an unexpected one (`docs/design.md`).
#[test]
fn a_number_past_4300_digits_is_an_error_of_the_antenna() {
    let many = "9".repeat(4301);
    let status = json!({"host": {"fwversion": format!("v{many}.1")}}).to_string();
    let left = format!("var testmode = 'on';\nvar testtime_left = {many};");
    let ping = json!([["ping_once", "10.0.0.1", 56]]);
    let connecting = [&ok("<html>")[..], &api(1, &json!({})), &ok(status)];
    let cases = [
        case(None, json!([["connect"]]), &connecting),
        case(V6, json!([["test_mode_info"]]), &[&ok(left)]),
        case(V8, ping.clone(), &[&ok(format!("{many}|10.0.0.1|1.5|64"))]),
        case(V8, ping, &[&ok(format!("0|10.0.0.1|1.5|{many}"))]),
    ];
    let answers = cases.iter().map(|case| case.answers.clone()).collect();
    let web = written("127.0.0.183:0", answers).unwrap();
    let visits = cases.each_ref().map(|case| Visit {
        target: format!("http://{}", web.at),
        user: case.user,
        flavor: case.flavor,
        calls: &case.calls,
    });
    let each = visits.iter().enumerate();
    let lines: Vec<Value> = each
        .map(|(n, visit)| visit.line("en", &agent("python", "en", n)))
        .collect();
    let scratch = Scratch::new("visits-digits").unwrap();
    let theirs = pythons("", &scratch.path("python"), &lines).unwrap();
    assert_eq!(theirs.len(), visits.len());
    for (n, (visit, mut theirs)) in visits.iter().zip(theirs).enumerate() {
        let ours = Value::Array(visit.made(&agent("rust", "en", n)).unwrap());
        let class = std::mem::replace(&mut theirs[0][0][0], "AirOSError".into());
        assert_eq!(class, "ValueError", "{:?}", visit.calls);
        assert_eq!(ours.to_string(), theirs.to_string());
        let text = ours[0][0][1].as_str().unwrap();
        assert!(text.contains("4300 digits"), "{text}");
    }
}

/// What gives none at any error of the antenna's lets a bug go up, as the Python: here, a header that
/// cannot be sent, which is seen before connecting.
#[test]
fn a_bug_is_not_taken_for_no_answer() {
    let dev = AirOS::new(
        "http://127.0.0.182:9",
        "u",
        "p",
        "made-up\n1",
        None,
        PATIENT,
    );
    let dev = dev.unwrap();
    for (name, asked) in [
        ("warnings", dev.warnings().map(|_| ())),
        ("public_info", dev.public_info().map(|_| ())),
        ("v6_first_login_info", dev.v6_first_login_info().map(|_| ())),
    ] {
        let is_bug = matches!(&asked, Err(Error::Bug { class, .. }) if class == "ValueError");
        assert!(is_bug, "{name}: {asked:?}");
    }
}
