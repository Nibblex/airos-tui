//! The simulator in-process, on 127.0.0.160 to 127.0.0.199 (INV-3; no Python suite uses them):
//! the rows of story 1.6's matrix that the server answers (E01-REQ-30, 31, 37, 38). The helpers
//! return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

use airos_tui_sim::device::Int;
use airos_tui_sim::journal::Journal;
use airos_tui_sim::server::{Make, Shared, make_server};
use serde_json::Value;
use sha2::{Digest, Sha256};

const PORT: i64 = 18761;

fn make(bind: &str) -> Make<'_> {
    Make {
        version: 8,
        port: PORT,
        user: "ubnt",
        password: "ubnt",
        restart: 0.4,
        test_secs: Int::Small(180),
        bind,
        verbose: false,
        mode: "bridge",
        mgmt_ip: None,
        dhcp_ip: "127.0.0.77",
        station: false,
        emergency: -1,
        fw_update: None,
        web_follow: false,
        setup_wizard: true,
        first_setup: false,
        factory_password: false,
        journal: None,
    }
}

type R<T> = Result<T, String>;

fn start(make: Make<'_>) -> R<(Arc<Shared>, SocketAddr)> {
    let simulator = make_server(make).map_err(|e| format!("{e:?}"))?;
    Ok(simulator.spawn())
}

/// The bytes a request gets, or what reading them failed with (a reset, when the server
/// closed with the request's body unread).
fn exchange(at: &str, raw: &[u8]) -> R<Vec<u8>> {
    let mut stream = TcpStream::connect(at).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| e.to_string())?;
    stream.write_all(raw).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    stream.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

struct Reply {
    status_line: String,
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn json(&self) -> R<Value> {
        serde_json::from_str(&self.body).map_err(|e| format!("{e}: {}", self.body))
    }
}

fn parse(bytes: &[u8]) -> R<Reply> {
    let text = String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())?;
    let (head, body) = text.split_once("\r\n\r\n").ok_or("no head")?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("no status line")?.to_owned();
    let status = status_line
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or("no status")?;
    let headers = lines
        .map(|l| {
            l.split_once(": ")
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
        })
        .collect::<Option<_>>()
        .ok_or("a bad header")?;
    Ok(Reply {
        status_line,
        status,
        headers,
        body: body.to_owned(),
    })
}

/// A session: its cookie and its CSRF token.
struct Session(String, String);

fn request(at: &str, method: &str, path: &str, body: &str, session: Option<&Session>) -> R<Reply> {
    let mut raw = format!("{method} {path} HTTP/1.1\r\nHost: {at}\r\n");
    if let Some(Session(sid, csrf)) = session {
        raw.push_str(&format!(
            "Cookie: AIROS_68D79A98FBFF={sid}; ok=1\r\nX-CSRF-ID: {csrf}\r\n"
        ));
    }
    if method == "POST" {
        raw.push_str("Content-Type: application/x-www-form-urlencoded\r\n");
        raw.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    raw.push_str("\r\n");
    raw.push_str(body);
    parse(&exchange(at, raw.as_bytes())?)
}

fn login(at: &str) -> R<Session> {
    let reply = request(at, "POST", "/api/auth", "username=ubnt&password=ubnt", None)?;
    if reply.status != 200 {
        return Err(reply.body);
    }
    let cookie = reply
        .headers
        .iter()
        .find(|(k, v)| k == "Set-Cookie" && v.starts_with("AIROS_"))
        .map(|(_, v)| v.clone())
        .ok_or("no session cookie")?;
    let sid = cookie
        .split(['=', ';'])
        .nth(1)
        .ok_or("no session")?
        .to_owned();
    let csrf = reply.header("X-CSRF-ID").ok_or("no X-CSRF-ID")?.to_owned();
    Ok(Session(sid, csrf))
}

fn quote(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The configuration `getcfg.cgi` gives, with `changes` made, as `writecfg.cgi`'s form.
fn writecfg_form(at: &str, session: &Session, changes: &[(&str, &str)], test: bool) -> R<String> {
    let current = request(at, "GET", "/getcfg.cgi", "", Some(session))?.body;
    let mut lines: Vec<String> = current.lines().map(str::to_owned).collect();
    for (key, value) in changes {
        lines.retain(|l| !l.starts_with(&format!("{key}=")));
        lines.push(format!("{key}={value}"));
    }
    let mut form = format!("cfgData={}", quote(&(lines.join("\n") + "\n")));
    if test {
        form.push_str("&testmode=yes");
    }
    Ok(form)
}

#[test]
fn another_method_gets_http_servers_501_without_the_lock() -> R<()> {
    let (shared, address) = start(make("127.0.0.160"))?;
    let at = address.to_string();
    let held = shared.device();
    let bytes = exchange(&at, b"PUT / HTTP/1.1\r\nContent-Length: 3\r\n\r\nabc").unwrap();
    drop(held);
    let reply = parse(&bytes)?;
    assert_eq!(reply.status_line, "HTTP/1.0 501 Unsupported method ('PUT')");
    let names: Vec<&str> = reply.headers.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        names,
        [
            "Server",
            "Date",
            "Connection",
            "Content-Type",
            "Content-Length"
        ]
    );
    assert_eq!(reply.header("Server"), Some("lighttpd"));
    assert_eq!(
        reply.header("Content-Type"),
        Some("text/html;charset=utf-8")
    );
    assert_eq!(
        reply.header("Content-Length"),
        Some(reply.body.len().to_string().as_str())
    );
    assert!(reply.body.contains("<p>Error code: 501</p>"));
    assert!(
        reply
            .body
            .contains("<p>Message: Unsupported method ('PUT').</p>")
    );
    assert!(
        reply.body.contains(
            "<p>Error code explanation: 501 - Server does not support this operation.</p>"
        )
    );
    Ok(())
}

#[test]
fn a_method_named_like_a_field_of_the_error_page_stays_as_it_is() -> R<()> {
    let (_, address) = start(make("127.0.0.167"))?;
    let reply = parse(&exchange(
        &address.to_string(),
        b"EXPLAIN / HTTP/1.0\r\n\r\n",
    )?)?;
    assert_eq!(
        reply.status_line,
        "HTTP/1.0 501 Unsupported method ('EXPLAIN')"
    );
    assert!(
        reply
            .body
            .contains("<p>Message: Unsupported method ('EXPLAIN').</p>"),
        "{}",
        reply.body
    );
    assert!(
        reply.body.contains(
            "<p>Error code explanation: 501 - Server does not support this operation.</p>"
        )
    );
    Ok(())
}

#[test]
fn without_a_session_403_and_with_one_404() -> R<()> {
    let (_, address) = start(make("127.0.0.161"))?;
    let at = address.to_string();
    for path in ["/status.cgi", "/nothing", "/api/warnings"] {
        let reply = request(&at, "GET", path, "", None)?;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (403, "{\"error\": \"unauthorized\"}")
        );
        assert_eq!(reply.header("Content-Type"), Some("application/json"));
    }
    let wrong = Session("x".into(), "y".into());
    assert_eq!(
        request(&at, "GET", "/status.cgi", "", Some(&wrong))?.status,
        403
    );
    let session = login(&at)?;
    for (method, path, body) in [
        ("GET", "/nothing", ""),
        ("GET", "/writecfg.cgi", ""),
        ("POST", "/reboot.cgi", "reboot=no"),
        ("POST", "/api/fw/update-check", ""),
        ("GET", "/api/warnings", ""),
    ] {
        let reply = request(&at, method, path, body, Some(&session))?;
        assert_eq!(
            (reply.status, reply.body.as_str()),
            (404, "not found"),
            "{path}"
        );
        assert_eq!(reply.header("Content-Type"), Some("text/html"));
    }
    let status = request(&at, "GET", "/status.cgi", "", Some(&session))?;
    assert_eq!(status.status, 200);
    let status = status.json()?;
    assert_eq!(status["host"]["hostname"], "AP-North-Tower");
    assert_eq!(status["wireless"]["txpower"], 20);
    assert_eq!(
        status["wireless"]["sta"][0]["remote"]["hostname"],
        "Client-North-01"
    );
    let keys: Vec<&String> = status.as_object().unwrap().keys().collect();
    let order = [
        "host",
        "ntpclient",
        "firewall",
        "portfw",
        "services",
        "unms",
        "provmode",
        "wireless",
        "interfaces",
    ];
    assert_eq!(keys, order);
    let bad = request(&at, "POST", "/api/auth", "username=ubnt&password=x", None)?;
    assert_eq!(
        (bad.status, bad.body.as_str()),
        (403, "{\"error\": \"Invalid credentials\"}")
    );
    let setup = request(&at, "POST", "/api/auth", "device_setup=first", None)?;
    assert_eq!(setup.json()?["error"], "Missing device setup params.");
    assert_eq!(request(&at, "GET", "/api/auth", "", None)?.status, 403);
    Ok(())
}

#[test]
fn while_restarting_requests_close_with_no_answer_and_are_journaled() -> R<()> {
    let dir = scratch("restart")?;
    let path = dir.join("journal.jsonl");
    let mut m = make("127.0.0.162");
    m.restart = 1.5;
    m.journal = Some(Journal::create(&path).unwrap());
    let (_, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let form = writecfg_form(&at, &session, &[("wireless.1.ssid", "South")], false)?;
    let reply = request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    assert_eq!(
        reply.body,
        "{\"ok\": true, \"fast_restart\": true, \"code\": 0}"
    );
    let raw = "POST /apply.cgi HTTP/1.1\r\nContent-Length: 9\r\n\r\napply=yes";
    let answer = exchange(&at, raw.as_bytes());
    assert!(answer.as_ref().map_or(true, Vec::is_empty), "{answer:?}");
    assert_eq!(exchange(&at, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    let lines = wait_lines(&path, 5)?;
    let last: Vec<Value> = lines[lines.len() - 2..].to_vec();
    assert_eq!(last[0]["answered"], false);
    assert_eq!(last[0]["status"], Value::Null);
    assert_eq!(last[0]["body_size"], 9);
    assert_eq!(last[0]["body_sha256"], Value::Null);
    assert_eq!(last[0]["form"], serde_json::json!([]));
    assert_eq!(last[1]["body_size"], Value::Null);
    sleep(Duration::from_millis(1600));
    assert_eq!(request(&at, "GET", "/", "", None)?.status, 200);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn test_mode_not_confirmed_goes_back_to_the_saved_configuration() -> R<()> {
    let mut m = make("127.0.0.163");
    m.restart = 0.3;
    m.test_secs = Int::Small(1);
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let form = writecfg_form(&at, &session, &[("wireless.1.ssid", "South")], true)?;
    assert_eq!(
        request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?.status,
        200
    );
    sleep(Duration::from_millis(400));
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?;
    assert!(config.body.contains("wireless.1.ssid=South\n"));
    assert_eq!(config.header("X-Cfg-Modified"), Some("0"));
    let mode = request(&at, "GET", "/test_mode.cgi", "", Some(&session))?.json()?;
    assert_eq!(
        (mode["active"].clone(), mode["countdown_started"].clone()),
        (1.into(), 1.into())
    );
    sleep(Duration::from_millis(1000));
    // the first request after the test time ends it: no answer while it restarts
    assert_eq!(exchange(&at, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    sleep(Duration::from_millis(400));
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?.body;
    assert!(config.contains("wireless.1.ssid=North-Tower\n"), "{config}");
    assert!(config.contains("users.1.password=-\n"));
    let events = shared.device().events.clone();
    assert_eq!(events, ["test-start", "test-expired"]);
    Ok(())
}

#[test]
fn a_moved_management_ip_gets_a_listener_and_the_old_one_goes_silent() -> R<()> {
    let mut m = make("127.0.0.1");
    m.restart = 0.3;
    m.mgmt_ip = Some("127.0.0.164");
    let (shared, address) = start(m)?;
    let old = address.to_string();
    assert_eq!(old, format!("127.0.0.164:{PORT}"));
    let session = login(&old)?;
    let form = writecfg_form(&old, &session, &[("netconf.3.ip", "127.0.0.165")], false)?;
    assert_eq!(
        request(&old, "POST", "/writecfg.cgi", &form, Some(&session))?.status,
        200
    );
    sleep(Duration::from_millis(400));
    let new = format!("127.0.0.165:{PORT}");
    assert_eq!(request(&new, "GET", "/", "", None)?.status, 200);
    assert_eq!(exchange(&old, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    let form = writecfg_form(&new, &session, &[("netconf.3.ip", "192.0.2.5")], false)?;
    assert_eq!(
        request(&new, "POST", "/writecfg.cgi", &form, Some(&session))?.status,
        200
    );
    sleep(Duration::from_millis(400));
    assert_eq!(exchange(&new, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    let listeners = shared.listeners();
    assert_eq!(
        listeners,
        [
            ("127.0.0.164".to_owned(), PORT),
            ("127.0.0.165".to_owned(), PORT)
        ]
    );
    Ok(())
}

#[test]
fn the_journal_is_truncated_private_and_a_line_per_request_at_once() -> R<()> {
    let dir = scratch("journal")?;
    let path = dir.join("journal.jsonl");
    std::fs::write(&path, "old line\nanother\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let mut m = make("127.0.0.166");
    m.journal = Some(Journal::create(&path).unwrap());
    let (_, address) = start(m)?;
    let at = address.to_string();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    request(&at, "GET", "/?a=1&b=&a=2", "", None)?;
    assert_eq!(read_lines(&path)?.len(), 1);
    request(&at, "POST", "/api/auth", "username=ubnt&password=x", None)?;
    assert_eq!(read_lines(&path)?.len(), 2);
    request(&at, "GET", "/status.cgi", "", None)?;
    let lines = read_lines(&path)?;
    assert_eq!(lines.len(), 3);
    let seqs: Vec<u64> = lines.iter().map(|l| l["seq"].as_u64().unwrap()).collect();
    assert_eq!(seqs, [1, 2, 3]);
    let first = &lines[0];
    let keys: Vec<&String> = first.as_object().unwrap().keys().collect();
    let order = [
        "v",
        "seq",
        "kind",
        "t",
        "at",
        "peer",
        "method",
        "path",
        "query",
        "headers",
        "form",
        "files",
        "body_size",
        "body_sha256",
        "answered",
        "status",
    ];
    assert_eq!(keys, order);
    assert_eq!(first["at"], format!("127.0.0.166:{PORT}"));
    assert_eq!(first["path"], "/");
    assert_eq!(
        first["query"],
        serde_json::json!([["a", "1"], ["b", ""], ["a", "2"]])
    );
    assert_eq!(first["headers"][0], serde_json::json!(["Host", at]));
    assert_eq!(
        (first["answered"].clone(), first["status"].clone()),
        (true.into(), 200.into())
    );
    assert_eq!(
        lines[1]["form"],
        serde_json::json!([["username", "ubnt"], ["password", "x"]])
    );
    assert_eq!(lines[1]["body_size"], 24);
    assert_eq!(lines[1]["status"], 403);
    let digest: String = Sha256::digest(b"username=ubnt&password=x")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(lines[1]["body_sha256"], digest);
    assert_eq!(lines[0]["body_sha256"], Value::Null);
    assert_eq!(lines[0]["body_size"], 0);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

/// The journal's lines once it has `n`: an unanswered request's line is written after the
/// close that the client sees.
fn wait_lines(path: &std::path::Path, n: usize) -> R<Vec<Value>> {
    for _ in 0..100 {
        let lines = read_lines(path)?;
        if lines.len() >= n {
            return Ok(lines);
        }
        sleep(Duration::from_millis(20));
    }
    read_lines(path)
}

fn read_lines(path: &std::path::Path) -> R<Vec<Value>> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    text.lines()
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
}

/// A folder of this test's own under the system's temporary one.
fn scratch(name: &str) -> R<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("airos-tui-sim-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}
