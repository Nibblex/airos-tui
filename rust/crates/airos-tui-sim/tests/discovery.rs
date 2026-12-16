//! The discovery responder in-process (E01-REQ-34 to 34.4, 37, 37.1): its reply is the Python
//! simulator's, what it does not answer, the addresses it takes, its lines in the journal, and
//! `--discovery`. The responders listen on 127.0.0.160 to 127.0.0.167 and free ports; `--discovery`
//! itself is on 127.0.0.1, on a port that was free.
//!
//! Nothing waits to see that no answer comes: the responder takes the datagrams in order, so the
//! first answer a client gets must be that of the first datagram that has one.

mod common;

use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use airos_tui_sim::clock;
use airos_tui_sim::config::Cfg;
use airos_tui_sim::discovery::serve_discovery;
use airos_tui_sim::journal::Journal;
use airos_tui_sim::server::Make;
use airos_tui_sim::shared::Shared;
use common::*;
use serde_json::{Value, json};

const QUERY: &[u8] = &[1, 0, 0, 0];
/// The offset that the uptime has over the time since the device started.
const THREE_DAYS: u32 = 3 * 86400;

/// A client of one responder.
struct Client {
    socket: UdpSocket,
    at: SocketAddr,
}

impl Client {
    fn new(at: SocketAddr) -> R<Client> {
        let socket = UdpSocket::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        socket
            .set_read_timeout(Some(Duration::from_secs(60)))
            .map_err(|e| e.to_string())?;
        Ok(Client { socket, at })
    }

    fn send(&self, data: &[u8]) -> R<()> {
        let sent = self.socket.send_to(data, self.at);
        sent.map(|_| ()).map_err(|e| e.to_string())
    }

    /// The next answer, which must come from the responder.
    fn answer(&self) -> R<Vec<u8>> {
        let mut buffer = [0; 65536];
        let (size, from) = self
            .socket
            .recv_from(&mut buffer)
            .map_err(|e| format!("no answer: {e}"))?;
        if from != self.at {
            return Err(format!("an answer from {from}"));
        }
        Ok(buffer[..size].to_vec())
    }

    fn ask(&self) -> R<Vec<u8>> {
        self.send(QUERY)?;
        self.answer()
    }
}

/// The simulator of `make`, and a responder at its address on a free port.
fn responder(make: Make<'_>) -> R<(Arc<Shared>, Client)> {
    let bind = make.bind;
    let (shared, _) = start(make)?;
    let at = serve_discovery(&shared, bind, 0)?;
    Ok((shared, Client::new(at)?))
}

/// A reply with its uptime (the TLV `0A`) zeroed, and that uptime.
fn without_uptime(mut reply: Vec<u8>) -> R<(Vec<u8>, u32)> {
    let mut at = 4;
    while let Some(&[kind, high, low]) = reply.get(at..at + 3) {
        let value = at + 3..at + 3 + usize::from(u16::from_be_bytes([high, low]));
        if kind == 0x0A {
            let uptime = reply.get_mut(value).ok_or("a short reply")?;
            let seconds = <[u8; 4]>::try_from(&*uptime).map_err(|e| e.to_string())?;
            uptime.fill(0);
            return Ok((reply, u32::from_be_bytes(seconds)));
        }
        at = value.end;
    }
    Err(format!("no uptime: {}", hex(&reply)))
}

/// `bytes.fromhex(text)`.
fn unhex(text: &str) -> R<Vec<u8>> {
    let pairs = (0..text.len()).step_by(2).map(|i| text.get(i..i + 2));
    pairs
        .map(|pair| u8::from_str_radix(pair.ok_or("odd hex")?, 16).map_err(|e| e.to_string()))
        .collect()
}

/// The Python's replies for these devices, their uptimes zeroed, or their errors.
fn python_replies(devices: &[(i64, &Cfg)]) -> R<Vec<Value>> {
    python_devices("d.discovery_reply().hex()", devices)?
        .into_iter()
        .map(|reply| match reply.as_str() {
            Some(reply) => Ok(json!(hex(&without_uptime(unhex(reply)?)?.0))),
            None => Ok(reply),
        })
        .collect()
}

#[test]
fn a_v1_query_gets_the_pythons_reply_and_a_line_in_the_journal() -> R<()> {
    let dir = scratch("discovery")?;
    let path = dir.join("journal.jsonl");
    let (shared, client) = responder(Make {
        journal: Some(Journal::create(&path).unwrap()),
        ..make("127.0.0.160")
    })?;
    let (version, running, boot) = {
        let dev = shared.device();
        (dev.version, dev.running.clone(), dev.boot)
    };
    let before = clock::now();
    let reply = client.ask()?;
    let after = clock::now();
    let (reply, uptime) = without_uptime(reply)?;
    assert_eq!(
        python_replies(&[(version, &running)])?,
        [json!(hex(&reply))]
    );
    let up = uptime - THREE_DAYS;
    assert!((before - boot) as u32 <= up && up <= (after - boot) as u32);

    // a request between two datagrams: one count for all the entries
    request(&format!("127.0.0.160:{PORT}"), "GET", "/", "", None)?;
    client.send(&[1, 0, 0xFE])?; // (the Python reads the first two bytes only)
    client.answer()?;
    let lines = wait_lines(&path, 3)?;
    let seen: Vec<_> = lines.iter().map(|l| (&l["seq"], &l["kind"])).collect();
    assert_eq!(
        seen,
        [
            (&json!(1), &json!("udp")),
            (&json!(2), &json!("http")),
            (&json!(3), &json!("udp"))
        ]
    );
    let first = &lines[0];
    let keys: Vec<&String> = first.as_object().unwrap().keys().collect();
    let order = ["v", "seq", "kind", "t", "at", "peer", "data", "answered"];
    assert_eq!(keys, order);
    let t = first["t"].as_f64().unwrap();
    assert!(before <= t && t <= after);
    let peer = client.socket.local_addr().unwrap().to_string();
    assert_eq!(
        [
            &first["v"],
            &first["at"],
            &first["peer"],
            &first["data"],
            &first["answered"]
        ],
        [
            &json!(1),
            &json!(client.at.to_string()),
            &json!(peer),
            &json!("01000000"),
            &json!(true)
        ]
    );
    assert_eq!(lines[2]["data"], "0100fe");
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn what_is_not_a_v1_query_gets_no_answer_and_a_long_one_is_cut() -> R<()> {
    let dir = scratch("datagrams")?;
    let path = dir.join("journal.jsonl");
    let (_, client) = responder(Make {
        journal: Some(Journal::create(&path).unwrap()),
        ..make("127.0.0.161")
    })?;
    let long = |first: u8| [&[first, 0][..], &[0xAB; 2998]].concat();
    for data in [&[2, 0][..], &[], &[1], &[0, 1, 0, 0], &long(2)] {
        client.send(data)?;
    }
    client.send(&long(1))?;
    client.answer()?;
    client.send(&[2, 0])?;
    let lines = wait_lines(&path, 7)?;
    let cut = |first: &str| format!("{first}{}", "ab".repeat(2046));
    let seen: Vec<_> = lines
        .iter()
        .map(|l| (l["data"].as_str().unwrap(), l["answered"] == true))
        .collect();
    assert_eq!(
        seen,
        [
            ("0200", false),
            ("", false),
            ("01", false),
            ("00010000", false),
            (cut("0200").as_str(), false),
            (cut("0100").as_str(), true),
            ("0200", false)
        ]
    );
    // one answer in all
    client.socket.set_nonblocking(true).unwrap();
    assert!(client.answer().is_err());
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn discovery_off_or_a_reply_that_fails_is_not_answered_and_it_goes_on() -> R<()> {
    let dir = scratch("off")?;
    let path = dir.join("journal.jsonl");
    let (shared, client) = responder(Make {
        journal: Some(Journal::create(&path).unwrap()),
        ..make("127.0.0.162")
    })?;
    let mut expected = Vec::new();
    for (key, value, answers) in [
        ("discovery.status", Some("disabled"), false),
        ("discovery.status", Some(""), false),
        ("discovery.status", None, true),
        ("discovery.status", Some("enabled"), true),
        ("netconf.3.ip", Some("999.1.1.1"), false),
        ("netconf.3.ip", Some("127.0.0.162"), true),
        // (each of its fields fits; all of them do not)
        ("wireless.1.ssid", Some(&"x".repeat(65_530)), false),
        ("wireless.1.ssid", Some("North"), true),
    ] {
        let name = format!("query-{}", expected.len());
        {
            let running = &mut shared.device().running;
            match value {
                Some(value) => running.insert(key.to_owned(), value.to_owned()),
                None => running.shift_remove(key),
            };
            running.insert("resolv.host.1.name".into(), name.clone());
        }
        client.send(QUERY)?;
        if answers {
            // (this query's own answer: the ones before it had none)
            let reply = hex(&client.answer()?);
            assert!(reply.contains(&hex(name.as_bytes())), "{key}={value:?}");
        }
        expected.push(json!(answers));
        let lines = wait_lines(&path, expected.len())?;
        let answered: Vec<&Value> = lines.iter().map(|l| &l["answered"]).collect();
        assert_eq!(answered, expected.iter().collect::<Vec<_>>());
    }
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn a_reply_too_long_for_a_datagram_is_not_answered_and_it_goes_on() -> R<()> {
    let dir = scratch("too-long")?;
    let path = dir.join("journal.jsonl");
    let (shared, client) = responder(Make {
        journal: Some(Journal::create(&path).unwrap()),
        ..make("127.0.0.167")
    })?;
    let set_ssid = |ssid: String| {
        let running = &mut shared.device().running;
        running.insert("wireless.1.ssid".into(), ssid);
    };
    set_ssid("x".repeat(65_390));
    // the reply is made, as its body fits in 16 bits; UDP takes 65,507 bytes at most
    let size = shared.device().discovery_reply()?.len();
    assert!(size > 65_507, "{size}");
    client.send(QUERY)?;
    assert_eq!(wait_lines(&path, 1)?[0]["answered"], false);
    set_ssid("After".into());
    assert!(hex(&client.ask()?).contains(&hex(b"After")));
    let lines = wait_lines(&path, 2)?;
    let answered: Vec<&Value> = lines.iter().map(|l| &l["answered"]).collect();
    assert_eq!(answered, [false, true]);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
fn it_answers_while_the_device_restarts() -> R<()> {
    let (_, client) = responder(Make {
        restart: 1000.0,
        ..make("127.0.0.163")
    })?;
    let at = format!("127.0.0.163:{PORT}");
    let session = login(&at)?;
    let form = writecfg_form(
        &at,
        &session,
        &[("resolv.host.1.name", "Restarting")],
        false,
    )?;
    request(&at, "POST", "/writecfg.cgi", &form, Some(&session))?;
    assert!(silent(&at));
    assert!(hex(&client.ask()?).contains(&hex(b"Restarting")));
    Ok(())
}

#[test]
fn it_starts_at_any_address_of_127_and_at_no_other() -> R<()> {
    let (shared, client) = responder(make("127.0.0.164"))?;
    let other = serve_discovery(&shared, "127.0.0.170", 0)?;
    assert_eq!(other.ip().to_string(), "127.0.0.170");
    Client::new(other)?.ask()?;
    client.ask()?;
    let refused = |ip: &str, port| serve_discovery(&shared, ip, port).unwrap_err();
    for ip in ["0.0.0.0", "10.0.0.1", "192.168.1.20", "255.255.255.255"] {
        assert_eq!(refused(ip, 0), "not within 127.0.0.0/8", "{ip}");
    }
    assert_eq!(
        refused("localhost", 0),
        "[Errno -2] Name or service not known"
    );
    assert_eq!(
        refused("127.0.0.170", i64::from(other.port())),
        "Address already in use (os error 98)"
    );
    assert_eq!(
        refused("127.0.0.170", 65536),
        "bind(): port must be 0-65535."
    );
    Ok(())
}

#[test]
fn every_devices_reply_is_the_pythons() -> R<()> {
    let devices = telling_devices(400)?;
    let configurations: Vec<_> = devices.iter().map(|d| (d.version, &d.running)).collect();
    let theirs = python_replies(&configurations)?;
    assert_eq!(theirs.len(), devices.len());
    let mut failed = 0;
    for (dev, theirs) in devices.iter().zip(theirs) {
        let ours = dev
            .discovery_reply()
            .map(without_uptime)
            .map(|r| r.unwrap());
        let ours = outcome(ours, |(reply, _)| json!(hex(&reply)));
        failed += usize::from(ours.is_object());
        assert_eq!(ours, theirs, "{} {:?}", dev.version, dev.running);
    }
    assert!((20..200).contains(&failed), "{failed} fail");
    Ok(())
}

/// A port of 127.0.0.1 with nothing on it, and the socket that holds it.
fn free_port() -> R<(UdpSocket, String)> {
    let socket = UdpSocket::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = socket.local_addr().map_err(|e| e.to_string())?.port();
    Ok((socket, port.to_string()))
}

#[test]
fn the_command_line_starts_it_or_says_why_not() -> R<()> {
    let dir = scratch("discovery-cli")?;
    let path = dir.join("journal.jsonl");
    let (held, port) = free_port()?;
    drop(held);
    let journal = path.to_str().ok_or("no path")?;
    let flags = ["--discovery", &port, "--journal", journal];
    command_line("127.0.0.165", &flags)?;
    let at = format!("127.0.0.1:{port}");
    let client = Client::new(at.parse().unwrap())?;
    assert!(hex(&client.ask()?).contains(&hex(b"LiteBeam 5AC")));
    let of_datagrams = |lines: Vec<Value>| lines.into_iter().rfind(|l| l["kind"] == "udp");
    let line = (0..1500).find_map(|_| {
        let line = of_datagrams(read_lines(&path).ok()?);
        std::thread::sleep(Duration::from_millis(20));
        line
    });
    let line = line.ok_or("no line of the datagram")?;
    assert_eq!((&line["at"], &line["answered"]), (&json!(at), &json!(true)));

    let (_held, taken) = free_port()?;
    for (port, error) in [
        (taken.as_str(), "Address already in use (os error 98)"),
        ("70000", "bind(): port must be 0-65535."),
        ("-1", "bind(): port must be 0-65535."),
        ("99999999999999999999", "bind(): port must be 0-65535."),
        ("-99999999999999999999", "bind(): port must be 0-65535."),
    ] {
        let flags = ["--lang", "en", "--bind", "127.0.0.166", "--port", "18761"];
        let line = format!("Cannot listen at 127.0.0.1:{port}: {error}\n");
        assert_eq!(
            ended(&[&flags[..], &["--discovery", port]].concat()),
            (1, line)
        );
        // its first listener closed with it
        assert!(TcpStream::connect("127.0.0.166:18761").is_err());
    }
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
