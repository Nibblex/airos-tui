//! The simulator in-process, on 127.0.0.160 to 127.0.0.199 (INV-3; no Python suite uses them):
//! the rows of story 1.6's matrix that the server answers (E01-REQ-30, 31, 37, 38).

mod common;

use std::os::unix::fs::PermissionsExt;

use airos_tui_sim::clock;
use airos_tui_sim::device::Int;
use airos_tui_sim::journal::Journal;
use common::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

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
        ("POST", "/reset.cgi", "reset=no"),
        ("POST", "/api/provmode", "action=on"),
        ("GET", "/fwflash.cgi", ""),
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
    m.journal = Some(Journal::create(&path).unwrap());
    let (shared, address) = start(m)?;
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
    assert_eq!(last[0]["cause"], "restarting");
    assert_eq!(last[0]["body_size"], 9);
    assert_eq!(last[0]["body_sha256"], Value::Null);
    assert_eq!(last[0]["form"], serde_json::json!([]));
    assert_eq!(last[1]["body_size"], Value::Null);
    restarted(&shared, &at, 1.0)?;
    assert_eq!(request(&at, "GET", "/", "", None)?.status, 200);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn test_mode_not_confirmed_goes_back_to_the_saved_configuration() -> R<()> {
    let mut m = make("127.0.0.163");
    m.test_secs = Int::Small(60);
    let (shared, address) = start(m)?;
    let at = address.to_string();
    let session = login(&at)?;
    let form = writecfg_form(&at, &session, &[("wireless.1.ssid", "South")], true)?;
    let before = clock::now();
    assert_eq!(
        request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?.status,
        200
    );
    // the test time counts from the end of the restart
    let (until, length) = (shared.device().test_until, RESTART + 60.0);
    let times = before + length..=clock::now() + length;
    assert!(
        until.is_some_and(|until| times.contains(&until)),
        "{until:?}"
    );
    restarted(&shared, &at, 1.0)?;
    let config = request(&at, "GET", "/getcfg.cgi", "", Some(&session))?;
    assert!(config.body.contains("wireless.1.ssid=South\n"));
    assert_eq!(config.header("X-Cfg-Modified"), Some("0"));
    let mode = request(&at, "GET", "/test_mode.cgi", "", Some(&session))?.json()?;
    assert_eq!(
        (mode["active"].clone(), mode["countdown_started"].clone()),
        (1.into(), 1.into())
    );
    assert_eq!(shared.device().events, ["test-start"]);
    // the first request after the test time ends it: no answer while it restarts
    shared.device().test_until = Some(clock::now());
    assert_eq!(exchange(&at, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    restarted(&shared, &at, 1.0)?;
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
    let new = format!("127.0.0.165:{PORT}");
    restarted(&shared, &new, 1.0)?;
    assert_eq!(request(&new, "GET", "/", "", None)?.status, 200);
    assert_eq!(exchange(&old, b"GET / HTTP/1.1\r\n\r\n"), Ok(Vec::new()));
    let form = writecfg_form(&new, &session, &[("netconf.3.ip", "192.0.2.5")], false)?;
    assert_eq!(
        request(&new, "POST", "/writecfg.cgi", &form, Some(&session))?.status,
        200
    );
    restarted(&shared, &new, 1.0)?;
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
        "cause",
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
    assert_eq!(first["cause"], Value::Null);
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
