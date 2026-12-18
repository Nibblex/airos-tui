//! `AirOS` asks an antenna as the Python's does (E02-REQ-20, 20.2, 20.3, 24 to 25.2, 30; INV-1):
//! the same bytes in the same connections, the same address, protocol, notes and errors, the same
//! cookies and the same debug log; and a TLS that this version does not support, told in both
//! languages. Every user, password and session here is made up.

mod common;

use std::fs;
use std::path::Path;
use std::time::Duration;

use airos_tui_core_i18n::port::catalog::{install, set_language};
use airos_tui_io::airos::{AirOS, Call, FORM, Scheme, Session};
use airos_tui_io::debug;
use airos_tui_io::error::{Error, Transport};
use airos_tui_io::http::Method;
use common::{Front, R, Scratch, Web, data_dir, ip, outside, python, simulator};
use serde_json::{Value, json};

const PATIENT: Duration = Duration::from_secs(30);

fn client(target: &str, user_agent: &str) -> Result<AirOS, Error> {
    AirOS::new(target, "ubnt", "made-up-1", user_agent, None, PATIENT)
}

/// An answer with those headers, each with its line end, and a body of two letters.
fn answer(status: &str, headers: &str) -> Vec<u8> {
    format!("HTTP/1.1 {status}\r\nContent-Length: 2\r\n{headers}\r\nok").into_bytes()
}

fn pairs<'a>(value: &'a Value) -> Vec<(&'a str, &'a str)> {
    let pairs = value.as_array().into_iter().flatten();
    let pair = |pair: &'a Value| Some((pair[0].as_str()?, pair[1].as_str()?));
    pairs.filter_map(pair).collect()
}

fn owned(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(k, v): &(&str, &str)| ((*k).to_owned(), (*v).to_owned());
    pairs.iter().map(owned).collect()
}

/// One request of each line, with its session; first, the program's name.
const ASK: &str = r#"
from airos_tui.device import client
say(client.USER_AGENT)
for x in lines():
    dev = client.AirOS(x["target"], "u", "p", timeout=30)
    dev.cookies, dev.csrf = dict(x["cookies"]), x["csrf"]
    status, headers, body = dev._raw(x["method"], x["path"], x["body"], dict(x["headers"]),
                                     auth=x["auth"])
    say([status, headers.items(), body.decode()])
"#;

/// E02-REQ-20 to 20.3: in a namespace, for port 80 and for an address with a zone.
#[test]
fn each_request_has_the_pythons_bytes() {
    if outside("each_request_has_the_pythons_bytes").unwrap() {
        return;
    }
    ip("link add v0 type veth peer name v1").unwrap();
    ip("addr add fe80::5/64 dev v0 nodad").unwrap();
    ip("link set v0 up").unwrap();
    ip("link set v1 up").unwrap();
    // (a redirect to itself, which nobody follows)
    let to = "http://127.0.0.180/again";
    let redirect = move |_: &str| answer("302 Found", &format!("Location: {to}\r\n"));
    let start = |at: &str| Web::start(at, redirect).unwrap();
    let [v4, short, other_port, v6, v6_port, zone] = [
        "127.0.0.180:80",
        "127.0.0.1:80",
        "127.0.0.180:8080",
        "[::1]:80",
        "[::1]:8080",
        "[::]:8200",
    ]
    .map(start);
    let case = |target: &str, method: &str, path: &str, body: Option<&str>, headers: Value| {
        json!({"target": target, "method": method, "path": path, "body": body, "headers": headers,
               "cookies": [["AIROS_1", "made-up-2"], ["ui", "b=c"], ["latin", "\u{f1}"]],
               "csrf": "made-up-3", "auth": true})
    };
    let without_session = |mut case: Value| {
        case["auth"] = json!(false);
        case
    };
    let empty_session = |mut case: Value| {
        (case["cookies"], case["csrf"]) = (json!([]), json!(""));
        case
    };
    let form = json!([["Content-Type", FORM]]);
    let own = json!([
        ["Accept", "a/b"],
        ["X-Other", "1"],
        ["User-Agent", "me"],
        ["Referer", "x"]
    ]);
    let http = "http://127.0.0.180";
    let cases = [
        (&v4, case(http, "GET", "/", None, json!([]))),
        (&v4, case(http, "GET", "", None, json!([]))),
        (
            &v4,
            case(http, "GET", "/a.cgi?b=c&d=%20#e", None, json!([])),
        ),
        (
            &v4,
            case(http, "POST", "/api/auth", Some("user=ñ&p=1"), form),
        ),
        (&v4, case(http, "POST", "/x", None, json!([]))),
        (&v4, case(http, "POST", "/x", Some(""), own.clone())),
        (&v4, case(http, "GET", "/x", Some("body"), own)),
        (
            &v4,
            without_session(case(http, "GET", "/x", Some("body"), json!([]))),
        ),
        (
            &v4,
            without_session(case(http, "POST", "/x", Some("a=b"), json!([]))),
        ),
        (
            &v4,
            empty_session(case(http, "POST", "/x", Some("a=b"), json!([]))),
        ),
        (
            &short,
            case("http://127.1", "POST", "/", Some(""), json!([])),
        ),
        (
            &other_port,
            case("http://127.0.0.180:8080/y?z", "POST", "/x", None, json!([])),
        ),
        (&v6, case("http://[::1]", "POST", "/", None, json!([]))),
        (
            &v6_port,
            case("http://[::1]:8080", "POST", "/", None, json!([])),
        ),
        (
            &zone,
            case("http://[fe80::5%v0]:8200", "POST", "/", None, json!([])),
        ),
    ];
    let inputs: Vec<Value> = cases.iter().map(|(_, case)| case.clone()).collect();
    let scratch = Scratch::new("requests").unwrap();
    let mut answers = python(ASK, &scratch.path("python"), &inputs).unwrap();
    let user_agent = answers.remove(0);
    let user_agent = user_agent.as_str().unwrap();
    let webs = [&v4, &short, &other_port, &v6, &v6_port, &zone];
    let expected = webs.map(|web| web.got().unwrap());
    let sent: usize = expected.iter().map(Vec::len).sum();
    assert_eq!(sent, cases.len(), "one connection each");

    for ((_, case), expected) in cases.iter().zip(answers) {
        let text = |key: &str| case[key].as_str().unwrap();
        let dev = client(text("target"), user_agent).unwrap();
        dev.set_session(Session {
            cookies: owned(&pairs(&case["cookies"])),
            csrf: case["csrf"].as_str().map(str::to_owned),
        });
        let answer = dev.raw(&Call {
            method: match text("method") {
                "POST" => Method::Post,
                _ => Method::Get,
            },
            path: text("path"),
            body: case["body"].as_str().map(str::as_bytes),
            headers: &pairs(&case["headers"]),
            timeout: None,
            auth: case["auth"] == json!(true),
        });
        let answer = answer.unwrap();
        let body = String::from_utf8(answer.body).unwrap();
        assert_eq!(json!([answer.status, answer.headers, body]), expected);
    }
    for (web, expected) in webs.into_iter().zip(expected) {
        let show = |got: Vec<Vec<u8>>| -> Vec<String> {
            got.iter().map(|b| b.escape_ascii().to_string()).collect()
        };
        assert_eq!(show(web.got().unwrap()), show(expected));
    }
}

/// A body of many TLS records, with the same `Origin` and `Referer` as any.
#[test]
fn a_long_body_goes_whole_over_tls() {
    let web = Web::start("127.0.0.185:0", |_| answer("200 OK", "")).unwrap();
    let body: String = (0..25_000).map(|n| format!("{n:07},")).collect();
    assert_eq!(body.len(), 200_000);
    let scratch = Scratch::new("long").unwrap();
    for tls in ["1.2", "1.3"] {
        let options = ["--min", tls, "--max", tls];
        let front = Front::start(&format!("long-{tls}"), "127.0.0.185:0", web.at, &options);
        let target = format!("https://{}", front.as_ref().unwrap().at);
        let input = json!({"target": target, "method": "POST", "path": "/x", "body": body,
                           "headers": [], "cookies": [], "csrf": null, "auth": true});
        let answers = python(ASK, &scratch.path("python"), &[input]).unwrap();
        let theirs = web.got().unwrap();

        let dev = client(&target, answers[0].as_str().unwrap()).unwrap();
        let answer = dev.raw(&Call::post("/x", body.as_bytes())).unwrap();
        assert_eq!((answer.status, answer.body.as_slice()), (200, &b"ok"[..]));
        let ours = web.got().unwrap();
        assert!(ours == theirs, "TLS {tls}: another request");
        let request = String::from_utf8(ours.concat()).unwrap();
        assert!(request.ends_with(&format!("\r\n\r\n{body}")), "TLS {tls}");
        for header in [format!("Origin: {target}"), format!("Referer: {target}/")] {
            assert!(request.contains(&format!("\r\n{header}\r\n")), "{header}");
        }
    }
}

/// A request's own time goes before the client's, and `probe` has its own.
#[test]
fn each_request_waits_its_own_time() {
    let web = Web::start("127.0.0.187:0", |path| {
        let seconds = if path == "/never" { 600 } else { 1 };
        std::thread::sleep(Duration::from_secs(seconds));
        answer("200 OK", "")
    });
    let target = format!("http://{}", web.unwrap().at);
    let short = Duration::from_millis(500);
    let mut dev = AirOS::new(&target, "u", "p", "airos-tui/0", None, short).unwrap();
    let long = Call {
        timeout: Some(PATIENT),
        ..Call::get("/")
    };
    assert_eq!(dev.raw(&long).unwrap().status, 200);
    dev.probe().unwrap();
    // (the last one: the web does not go on after it)
    let Err(Error::Io { error, .. }) = dev.raw(&Call::get("/never")) else {
        panic!("an answer");
    };
    assert_eq!(error, Transport::Timeout);
}

/// The address of each line: what it is, or the error.
const ADDRESS: &str = r#"
from airos_tui.device import client
for target, scheme in lines():
    try:
        dev = client.AirOS(target, "u", "p", scheme)
    except client.AirOSError as e:
        say(str(e))
        continue
    say([dev.host, dev.port, dev.scheme, dev.base if dev.scheme else dev._url("")])
"#;

/// E02-REQ-25.1.
#[test]
fn an_address_is_read_as_the_python_reads_it() {
    let targets = [
        "127.0.0.1",
        " \t127.0.0.1\u{1f}\n",
        "127.0.0.1:8080",
        "127.0.0.1:0",
        "127.0.0.1:",
        "127.0.0.1:x",
        "127.0.0.1:65536",
        "http://127.0.0.1:80/a?b#c",
        "HTTPS://127.0.0.1/",
        "https://127.0.0.1:443",
        "https://127.0.0.1:80",
        "http://u:p@127.0.0.1:81/",
        "ftp://127.0.0.1",
        "://127.0.0.1",
        "1http://127.0.0.1",
        "http://[x",
        "http://",
        "[::1",
        "",
        "  ",
        "it's ",
        "fe80::1",
        "FE80::1%eth0",
        "https://2001:db8::20/",
        "[2001:db8::20]:8443",
        "[127.0.0.1]",
        "Antena.Local:8080",
        "ÑANDÚ",
        "192.168.1 .20",
    ];
    let schemes = [None, Some("http"), Some("https"), Some("ftp")];
    let mut inputs = Vec::new();
    for target in targets {
        inputs.extend(schemes.map(|scheme| (target, scheme)));
    }
    let lines: Vec<Value> = inputs.iter().map(|input| json!(input)).collect();
    let scratch = Scratch::new("addresses").unwrap();
    let expected = python(ADDRESS, &scratch.path("python"), &lines).unwrap();
    assert_eq!(expected.len(), inputs.len());
    for ((target, scheme), expected) in inputs.into_iter().zip(expected) {
        let dev = AirOS::new(target, "u", "p", "airos-tui/0", scheme, PATIENT);
        let ours = match dev {
            Ok(dev) => {
                json!([
                    dev.host,
                    dev.port,
                    dev.scheme.map(Scheme::as_str),
                    dev.base()
                ])
            }
            Err(Error::AirOS(message)) => json!(message),
            Err(error) => panic!("{target:?}: {error:?}"),
        };
        assert_eq!(ours, expected, "{target:?}, {scheme:?}");
    }
}

/// The cookies after each request, in order.
const COOKIES: &str = r#"
from airos_tui.device import client
dev = None
for target, path, auth in lines():
    if dev is None:
        dev = client.AirOS(target, "u", "p", timeout=30)
        dev.cookies, dev.csrf = {"kept": "0"}, "made-up-4"
    dev._raw("GET", path, auth=auth)
    say([list(dev.cookies.items()), dev.csrf])
"#;

/// E02-REQ-25.2, and what a session keeps of its answers.
#[test]
fn the_session_is_kept_as_the_python_keeps_it() {
    let web = Web::start("127.0.0.186:0", |path| {
        let cookies: &[&str] = match path {
            "/set" => &[
                "a=1; Path=/; HttpOnly",
                "b = 2 ;x",
                "c=3=4",
                "novalue",
                "=5",
                "d=\u{f1}",
            ],
            "/change" => &["b=6", "e=7", "a=deleted", "a=8", "A=9"],
            "/delete" => &["c=", "e= DELETED ; Path=/", "nothing=deleted", "b=\r\n 10"],
            _ => &[],
        };
        let lines: String = cookies
            .iter()
            .map(|c| format!("Set-Cookie: {c}\r\n"))
            .collect();
        let text = format!("HTTP/1.1 200 OK\r\nX-CSRF-ID: made-up-5\r\n{lines}\r\n");
        text.chars().map(|c| c as u8).collect() // (Latin-1)
    });
    let web = web.unwrap();
    let target = format!("http://{}", web.at);
    let calls = [
        ("/set", false),
        ("/set", true),
        ("/change", false),
        ("/change", true),
        ("/delete", true),
        ("/none", true),
        ("/none", false),
    ];
    let inputs: Vec<Value> = calls
        .iter()
        .map(|(path, auth)| json!([target, path, auth]))
        .collect();
    let scratch = Scratch::new("cookies").unwrap();
    let expected = python(COOKIES, &scratch.path("python"), &inputs).unwrap();
    assert_eq!(expected.len(), calls.len());
    let theirs = web.got().unwrap();

    let dev = client(&target, "airos-tui/0").unwrap();
    dev.set_session(Session {
        cookies: owned(&[("kept", "0")]),
        csrf: Some("made-up-4".to_owned()),
    });
    for ((path, auth), expected) in calls.iter().zip(expected) {
        let call = Call {
            auth: *auth,
            ..Call::get(path)
        };
        dev.raw(&call).unwrap();
        let Session { cookies, csrf } = dev.session();
        assert_eq!(json!([cookies, csrf]), expected, "{path}, {auth}");
    }
    let session = |request: &Vec<u8>| -> Vec<String> {
        let text: String = request.iter().copied().map(char::from).collect();
        let of_it = |line: &&str| line.starts_with("Cookie") || line.starts_with("X-CSRF-ID");
        text.lines().filter(of_it).map(str::to_owned).collect()
    };
    let ours: Vec<Vec<String>> = web.got().unwrap().iter().map(session).collect();
    assert_eq!(ours, theirs.iter().map(session).collect::<Vec<_>>());
    for (session, (_, auth)) in ours.iter().zip(calls) {
        assert_eq!(session.len(), if auth { 2 } else { 0 }, "{session:?}");
    }
}

/// Where each address's web answers, or the error; each is asked twice, the second with nothing
/// sent if the first found it.
const PROBE: &str = r#"
from airos_tui.device import client
for target, user_agent in lines():
    client.USER_AGENT = user_agent
    dev = client.AirOS(target, "u", "p")
    error = None
    try:
        dev.probe()
        dev.probe()
    except client.AirOSError as e:
        error = str(e)
    say([dev.scheme, dev.port, dev.http_fallback, dev.notes, error])
"#;

/// The same of the Rust one.
fn probed(target: &str, user_agent: &str) -> R<Value> {
    let mut dev = client(target, user_agent).map_err(|error| error.to_string())?;
    let found = dev.probe().and_then(|()| dev.probe());
    let error = found.err().map(|error| error.to_string());
    let scheme = dev.scheme.map(Scheme::as_str);
    Ok(json!([
        scheme,
        dev.port,
        dev.http_fallback,
        dev.notes,
        error
    ]))
}

/// E02-REQ-25: in a namespace, for ports 443 and 80.
#[test]
fn probe_finds_what_the_python_finds() {
    if outside("probe_finds_what_the_python_finds").unwrap() {
        return;
    }
    let page = |_: &str| answer("200 OK", "");
    let sends =
        |to: &'static str| move |_: &str| answer("302 Found", &format!("Location: {to}\r\n"));
    let http = Web::start("127.0.0.180:80", page).unwrap();
    let https = Front::start("probe", "127.0.0.181:443", http.at, &[]).unwrap();
    let moved = Front::start("moved", "127.0.0.182:8443", http.at, &[]).unwrap();
    let start = |at, to| Web::start(at, sends(to)).unwrap();
    let webs = [
        start("127.0.0.182:80", "https://127.0.0.182:8443/"),
        start("127.0.0.183:80", "HTTPS://127.0.0.183:x/"),
        start("127.0.0.184:80", "https://127.0.0.184:0/"),
        start("127.0.0.185:80", "https://["),
        start("127.0.0.186:80", "/login.cgi"),
        start("127.0.0.187:80", "http://127.0.0.187:8080/"),
        Web::start("127.0.0.188:8080", page).unwrap(),
    ];
    let targets = [
        ("127.0.0.180", "http"),
        ("127.0.0.181", "https"),
        ("127.0.0.182", "https"), // (its HTTP sends there)
        ("127.0.0.183", "https"),
        ("127.0.0.184", "https"),
        ("127.0.0.185", "https"),
        ("127.0.0.186", "http"),
        ("127.0.0.187", "http"),
        ("127.0.0.188:8080", "http"), // (HTTPS is asked on that port too)
        ("127.0.0.182:8443", "https"),
        ("http://127.0.0.180", "http"),
        ("http://127.0.0.182", "https"),
        ("https://127.0.0.181", "https"),
        ("127.0.0.189", ""),
        ("127.0.0.189:8080", ""),
        ("http://127.0.0.189", ""),
        ("https://127.0.0.180", ""),
        ("127.0..1", ""),
    ];
    let inputs: Vec<Value> = targets
        .iter()
        .map(|(target, _)| json!([target, "airos-tui/0"]))
        .collect();
    let scratch = Scratch::new("probe-python").unwrap();
    let expected = python(PROBE, &scratch.path("python"), &inputs).unwrap();
    assert_eq!(expected.len(), targets.len());
    let connections = || -> Vec<usize> {
        let webs = [&http].into_iter().chain(&webs);
        webs.map(|web| web.got().unwrap().len()).collect()
    };
    let theirs = connections();
    for ((target, scheme), expected) in targets.into_iter().zip(expected) {
        let ours = probed(target, "airos-tui/0").unwrap();
        assert_eq!(ours[4].is_null(), !scheme.is_empty(), "{target}: {ours}");
        if scheme.is_empty() {
            // (the Python keeps the last protocol and port that it tried; this one, the address's)
            let typed = client(target, "airos-tui/0").unwrap();
            let typed = json!([typed.scheme.map(Scheme::as_str), typed.port]);
            assert_eq!(json!([ours[0], ours[1]]), typed, "{target}");
            let rest = |found: &Value| found.as_array().unwrap()[2..].to_vec();
            assert_eq!(rest(&ours), rest(&expected), "{target}");
        } else {
            assert_eq!(ours, expected, "{target}");
            assert_eq!(ours[0], json!(scheme), "{target}");
        }
    }
    assert_eq!(connections(), theirs);
    drop((https, moved));
}

/// The journals' lines without what C12 ignores.
fn journal(path: &Path) -> R<Vec<Value>> {
    let text = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let line = |line: &str| -> R<Value> {
        let mut line: Value = serde_json::from_str(line).map_err(|error| error.to_string())?;
        let fields = line.as_object_mut().ok_or("no object")?;
        for ignored in ["seq", "t", "peer"] {
            fields.shift_remove(ignored).ok_or(ignored)?;
        }
        Ok(line)
    };
    text.lines().map(line).collect()
}

/// E02-REQ-25, INV-1: what the antenna sees, over HTTP and behind TLS.
#[test]
fn probe_leaves_the_pythons_journal() {
    if outside("probe_leaves_the_pythons_journal").unwrap() {
        return;
    }
    let scratch = Scratch::new("journal").unwrap();
    let fronts: Vec<(Front, std::path::PathBuf)> = [(8, "127.0.0.180"), (6, "127.0.0.181")]
        .into_iter()
        .map(|(version, ip)| {
            let path = scratch.path(&format!("{version}.jsonl"));
            let plain = simulator(version, ip, 80, Some(&path)).unwrap();
            let listen = format!("127.0.0.19{version}:443");
            let name = format!("journal-{version}");
            let front = Front::start(&name, &listen, plain, &[]).unwrap();
            (front, path)
        })
        .collect();
    let targets = ["127.0.0.180", "127.0.0.181", "127.0.0.198", "127.0.0.196"];
    let user_agent = "airos-tui/1.2.3";
    let inputs = targets.map(|target| json!([target, user_agent]));
    let expected = python(PROBE, &scratch.path("python"), &inputs).unwrap();
    let theirs: Vec<_> = fronts
        .iter()
        .map(|(_, path)| journal(path).unwrap())
        .collect();
    for (target, expected) in targets.into_iter().zip(expected) {
        assert_eq!(probed(target, user_agent).unwrap(), expected, "{target}");
    }
    for ((_, path), theirs) in fronts.iter().zip(theirs) {
        let both = journal(path).unwrap();
        // (one over HTTP and one behind the front)
        assert_eq!((theirs.len(), both.len()), (2, 4), "{both:?}");
        assert!(
            theirs[0]["headers"].to_string().contains(user_agent),
            "{theirs:?}"
        );
        assert_eq!(both[2..], theirs);
    }
}

/// E02-REQ-24 to 24.2 and INV-9. The catalog is the released one, read here: only the binaries
/// take its crate.
#[test]
fn a_tls_that_is_not_supported_is_told_in_both_languages() {
    if outside("a_tls_that_is_not_supported_is_told_in_both_languages").unwrap() {
        return;
    }
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let catalog = fs::read_to_string(crates.join("airos-tui-catalog/locales/es.json"));
    assert!(install(&catalog.unwrap()));

    let page = |_: &str| answer("200 OK", "");
    let sends =
        |to: &'static str| move |_: &str| answer("302 Found", &format!("Location: {to}\r\n"));
    let open = Web::start("127.0.0.182:80", page).unwrap();
    let itself = Web::start("127.0.0.181:80", sends("https://127.0.0.181/")).unwrap();
    let elsewhere = Web::start("127.0.0.183:80", sends("https://127.0.0.183:8443/")).unwrap();
    let old: Vec<Front> = std::thread::scope(|scope| {
        let start = |listen: &'static str| {
            let options = ["--min", "1.0", "--max", "1.0"];
            let at = open.at;
            scope.spawn(move || Front::start(&format!("old-{listen}"), listen, at, &options))
        };
        let starting = [
            start("127.0.0.180:443"),
            start("127.0.0.181:443"),
            start("127.0.0.182:443"),
            start("127.0.0.183:443"),
            start("127.0.0.180:8443"),
        ];
        let started = starting.map(|front| front.join().unwrap().unwrap());
        started.into_iter().collect()
    });
    assert_eq!(old.len(), 5);

    let expected = |language: &str, host: &str| Error::Io {
        message: match language {
            "es" => format!(
                "{host} responde por HTTPS con un TLS que esta versión no admite. Activa su web por \
                 HTTP y conéctate a http://{host}, o usa airos-tui 2.x (la versión en Python, en \
                 PyPI)."
            ),
            _ => format!(
                "{host} answers over HTTPS with a TLS that this version does not support. Turn on \
                 its web over HTTP and connect to http://{host}, or use airos-tui 2.x (the Python \
                 version, on PyPI)."
            ),
        },
        error: Transport::UnsupportedTls,
    };
    for language in ["en", "es"] {
        assert_eq!(set_language(language), language);
        for (target, host) in [
            ("127.0.0.180", "127.0.0.180"),         // (HTTP closed)
            ("127.0.0.181", "127.0.0.181"),         // (its HTTP only sends to that HTTPS)
            ("https://127.0.0.182", "127.0.0.182"), // (HTTP open, and not asked)
            ("127.0.0.180:8443", "127.0.0.180"),
            ("https://127.0.0.180:8443", "127.0.0.180"),
        ] {
            let error = client(target, "airos-tui/0").unwrap().probe().unwrap_err();
            assert_eq!(error, expected(language, host), "{target}");
        }
        assert_eq!(itself.got().unwrap().len(), 1);

        // With `http://` typed, `probe` goes where its HTTP sends without asking there, as the
        // Python: the next request finds the old TLS, and says the same.
        let mut dev = client("http://127.0.0.181", "airos-tui/0").unwrap();
        dev.probe().unwrap();
        assert_eq!((dev.scheme, dev.port), (Some(Scheme::Https), 443));
        assert_eq!(itself.got().unwrap().len(), 1);
        let error = dev.raw(&Call::get("/login.cgi")).unwrap_err();
        assert_eq!(error, expected(language, "127.0.0.181"));
        assert_eq!(itself.got().unwrap(), [b""; 0]);
    }
    set_language("en");
    assert_eq!(open.got().unwrap(), [b""; 0], "a request over HTTP");

    // An HTTP that answers by itself, and one that sends to another HTTPS, are followed.
    let fallback = json!(["http", 80, true, [], null]);
    assert_eq!(probed("127.0.0.182", "airos-tui/0").unwrap(), fallback);
    let note = "The device requires HTTPS; HTTPS is used.";
    let followed = json!(["https", 8443, false, [note], null]);
    assert_eq!(probed("127.0.0.183", "airos-tui/0").unwrap(), followed);
    assert_eq!(elsewhere.got().unwrap().len(), 1);
}

/// After an error, `probe` asks again all that it asked first; and a port with an old TLS that also
/// answers in the clear is no web over HTTP.
#[test]
fn a_probe_that_failed_can_be_asked_again() {
    if outside("a_probe_that_failed_can_be_asked_again").unwrap() {
        return;
    }
    let found = |dev: &AirOS| (dev.scheme, dev.port, dev.http_fallback);
    let mut dev = client("127.0.0.180", "airos-tui/0").unwrap();
    let mut errors = Vec::new();
    for _ in 0..2 {
        errors.push(dev.probe().unwrap_err());
        assert_eq!(found(&dev), (None, 80, false));
    }
    assert!(errors[0].to_string().contains("HTTPS: "), "{}", errors[0]);
    assert_eq!(errors[0], errors[1]);
    // (its web starts over HTTP: that HTTPS does not answer is known again)
    let _web = Web::start("127.0.0.180:80", |_| answer("200 OK", "")).unwrap();
    dev.probe().unwrap();
    assert_eq!(found(&dev), (Some(Scheme::Http), 80, true));

    let bad = |_: &str| answer("400 Bad Request", "");
    let sends = |_: &str| answer("302 Found", "Location: https://127.0.0.181:8443/\r\n");
    let closed = Web::old_tls("127.0.0.181:443", bad).unwrap(); // (and nothing on port 80)
    let webs = [
        Web::old_tls("127.0.0.181:8080", bad).unwrap(),
        Web::old_tls("127.0.0.181:8081", sends).unwrap(),
    ];
    for (target, port) in [
        ("127.0.0.181", 80),
        ("127.0.0.181:8080", 8080),
        ("127.0.0.181:8081", 8081),
    ] {
        let mut dev = client(target, "airos-tui/0").unwrap();
        for _ in 0..2 {
            let Err(Error::Io { message, error }) = dev.probe() else {
                panic!("{target}: no error");
            };
            assert_eq!(error, Transport::UnsupportedTls, "{target}");
            assert!(message.contains(" http://127.0.0.181, "), "{message}");
            assert_eq!(found(&dev), (None, port, false), "{target}");
        }
    }
    assert_eq!(closed.got().unwrap(), [b""; 0]);
    for web in webs {
        assert_eq!(web.got().unwrap().len(), 2, "asked in the clear, each time");
    }
}

/// The same three requests, with debugging on.
const DEBUG: &str = r#"
from airos_tui.core import debuglog
from airos_tui.device import client
debuglog.start_debug()
for target, user_agent in lines():
    client.USER_AGENT = user_agent
    dev = client.AirOS(target, "u", "p", timeout=30)
    dev.cookies, dev.csrf = {"AIROS_1": "made-up-6"}, "made-up-7"
    try:
        dev._raw("POST", "/login.cgi?token=made-up-8", "username=ubnt&password=made-up-9",
                 {"Content-Type": client.FORM})
    except client.AirOSError:
        pass
debuglog.stop_debug()
"#;

/// E02-REQ-30: alone in its process, which has one log. A host that is no name is not logged:
/// nothing was sent.
#[test]
fn each_request_goes_in_the_debug_log() {
    if outside("each_request_goes_in_the_debug_log").unwrap() {
        return;
    }
    let cookie = "Set-Cookie: AIROS_2=made-up-10; Path=/\r\n";
    let web = Web::start("127.0.0.180:80", |_| answer("200 OK", cookie)).unwrap();
    let user_agent = "airos-tui/0";
    let targets = ["http://127.0.0.180", "http://127.0.0.181", "http://a b"];
    let scratch = Scratch::new("debug-client").unwrap();
    let inputs = targets.map(|target| json!([target, user_agent]));
    python(DEBUG, &scratch.path("python"), &inputs).unwrap();

    let path = debug::start(&data_dir(&scratch.path("rust"))).unwrap();
    for target in targets {
        let dev = client(target, user_agent).unwrap();
        dev.set_session(Session {
            cookies: owned(&[("AIROS_1", "made-up-6")]),
            csrf: Some("made-up-7".to_owned()),
        });
        let body = b"username=ubnt&password=made-up-9";
        let answer = dev.raw(&Call {
            headers: &[("Content-Type", FORM)],
            ..Call::post("/login.cgi?token=made-up-8", body)
        });
        assert_eq!(answer.is_ok(), target == targets[0], "{target}");
    }
    debug::stop();
    assert_eq!(web.got().unwrap().len(), 2);

    let python = data_dir(&scratch.path("python")).path().join("debug.log");
    // (without the first line, its date, nor each entry's hour and how long it took)
    let entries = |path: &Path| -> Vec<String> {
        let text = fs::read_to_string(path).unwrap();
        assert!(!text.contains("made-up"), "a secret: {text}");
        let entry = |entry: &str| {
            let (head, rest) = entry.split_once('\n').unwrap();
            let (head, seconds) = head.rsplit_once(" (").unwrap();
            let (_, head) = head.split_once(' ').unwrap();
            let size = seconds.split_once(", ").map_or("", |(_, size)| size);
            format!("{head} {size}\n{rest}")
        };
        text.split_terminator("\n\n").skip(1).map(entry).collect()
    };
    let ours = entries(&path);
    assert_eq!(ours, entries(&python));
    assert_eq!(ours.len(), 2);
    let error = " → Could not connect to 127.0.0.181:80 (Connection refused). \n  > User-Agent";
    assert!(ours[1].contains(error), "{}", ours[1]);
}
