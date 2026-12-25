//! TLS toward an antenna (E02-REQ-21, 22.1, 23, 32; AD-39), behind `tests/tls_front.py`, so with
//! OpenSSL on the other side, as the antennas have: any certificate, a web that closes without
//! saying so, which failure is which, and what name goes in the clear.

mod common;

use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use airos_tui_io::airos::{AirOS, Call};
use airos_tui_io::error::{Error, Transport};
use airos_tui_io::http::{self, BodyLimit, Failure, Request, Source};
use airos_tui_testing::Scratch;
use common::{Front, OLD_HELLO, PATIENT, R, Web, little_by_little, outside, python, simulator};
use serde_json::json;

const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";

fn client(target: &str, timeout: Duration) -> Result<AirOS, Error> {
    AirOS::new(target, "ubnt", "ubnt", "airos-tui/0", None, timeout)
}

/// `common::get` over TLS, whose `Host` leaves out port 443.
fn get_over_tls<'a>(at: SocketAddr, host: &'a str, path: &'a str) -> Request<'a> {
    Request {
        tls: true,
        host_default_port: 443,
        ..common::get(at, host, path)
    }
}

const SOON: Duration = Duration::from_millis(500);

/// E02-REQ-23 and 32.
#[test]
fn an_antenna_is_read_with_any_certificate() {
    let mut fronts = Vec::new();
    std::thread::scope(|scope| {
        let mut starting = Vec::new();
        for (version, ip, path) in [
            (8, "127.0.0.190", "/api/info/public"),
            (6, "127.0.0.191", "/login.cgi"),
        ] {
            let plain = simulator(version, ip, 18780, None).unwrap();
            for key in ["rsa2048", "rsa1024", "ec"] {
                for tls in ["1.2", "1.3"] {
                    let name = format!("certificate-{version}-{key}-{tls}");
                    let options = ["--key", key, "--min", tls, "--max", tls];
                    let listen = format!("{ip}:0");
                    let front = scope.spawn(move || Front::start(&name, &listen, plain, &options));
                    starting.push((plain, path, tls, front));
                }
            }
        }
        for (plain, path, tls, front) in starting {
            fronts.push((plain, path, tls, front.join().unwrap().unwrap()));
        }
    });
    assert_eq!(fronts.len(), 12);
    for (plain, path, tls, front) in &mut fronts {
        let page = |target: String| client(&target, PATIENT)?.raw(&Call::get(path));
        let expected = page(format!("http://{plain}")).unwrap();
        let answer = page(format!("https://{}", front.at)).unwrap();
        assert_eq!((answer.status, answer.body.is_empty()), (200, false));
        assert_eq!(answer.body, expected.body, "{path}");
        let handshake = front.line().unwrap();
        assert!(handshake.starts_with(&format!("TLSv{tls} ")), "{handshake}");
    }
}

/// E02-REQ-21 to 21.2: every byte is there, and whether one is missing is told by the body.
#[test]
fn a_web_that_closes_with_no_close_notify_is_read() {
    let web = Web::start("127.0.0.192:0", |path| match path {
        "/length" => OK.to_vec(),
        "/end" => b"HTTP/1.1 200 OK\r\n\r\nok".to_vec(),
        "/chunks" => {
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n0\r\n".to_vec()
        }
        "/cut" => b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nok".to_vec(),
        "/cut-chunk" => {
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nok\r\n".to_vec()
        }
        _ => Vec::new(),
    });
    let web = web.unwrap();
    let bad = |text: &str| Err(Transport::BadAnswer(text.to_owned()));
    let ok = || Ok(b"ok".to_vec());
    let disconnected = "RemoteDisconnected('Remote end closed connection without response')";
    for (name, options) in [
        ("notified", &[][..]),
        ("ragged", &["--no-close-notify"][..]),
        ("ragged-1.2", &["--no-close-notify", "--max", "1.2"][..]),
    ] {
        let front = Front::start(name, "127.0.0.192:0", web.at, options).unwrap();
        let body = |path: &str, body_limit| {
            let answer = http::request(Request {
                body_limit,
                ..get_over_tls(front.at, "127.0.0.192", path)
            });
            answer.map(|a| a.body).map_err(|f: Failure| f.error)
        };
        let whole = [None, Some(BodyLimit::Fail(16 << 20))];
        for limit in whole.into_iter().chain([Some(BodyLimit::Cut(65536))]) {
            assert_eq!(body("/length", limit), ok(), "{name}");
            assert_eq!(body("/end", limit), ok(), "{name}");
            assert_eq!(body("/chunks", limit), ok(), "{name}");
            let cut = bad("IncompleteRead(2 bytes read)");
            assert_eq!(body("/cut-chunk", limit), cut, "{name}");
            assert_eq!(body("/nothing", limit), bad(disconnected), "{name}");
        }
        let cut = bad("IncompleteRead(2 bytes read, 7 more expected)");
        for limit in whole {
            assert_eq!(body("/cut", limit), cut, "{name}");
        }
        assert_eq!(body("/cut", Some(BodyLimit::Cut(65536))), ok(), "{name}");
    }
}

/// A listener that says `banner` to each client, and closes.
fn banner(at: &str, banner: &'static [u8]) -> R<SocketAddr> {
    let listener = TcpListener::bind(at).map_err(|e| e.to_string())?;
    let at = listener.local_addr().map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        for mut client in listener.incoming().flatten() {
            let _ = client.write_all(banner);
            // (what the client said is read, or closing would reset the connection)
            let _ = std::io::Read::read(&mut client, &mut [0; 65536]);
        }
    });
    Ok(at)
}

/// E02-REQ-22 and 22.1.
#[test]
fn a_failed_handshake_is_told_by_its_type() {
    let web = Web::start("127.0.0.193:0", |_| OK.to_vec()).unwrap();
    // (what docs/design.md names; the last three, of some antennas with TLS 1.2)
    let [tls10, tls11, rsa, dhe, cbc] = [
        ["--min", "1.0", "--max", "1.0"],
        ["--min", "1.1", "--max", "1.1"],
        ["--max", "1.2", "--ciphers", "AES128-GCM-SHA256:@SECLEVEL=0"],
        [
            "--max",
            "1.2",
            "--ciphers",
            "DHE-RSA-AES128-GCM-SHA256:@SECLEVEL=0",
        ],
        [
            "--max",
            "1.2",
            "--ciphers",
            "ECDHE-RSA-AES128-SHA:@SECLEVEL=0",
        ],
    ]
    .map(|options| Front::start(&options.join("-"), "127.0.0.193:0", web.at, &options).unwrap());
    // (those end in an alert; this one answers the client with its own version)
    let by_hand = banner("127.0.0.193:0", OLD_HELLO).unwrap();
    let ssh = banner("127.0.0.193:0", b"SSH-2.0-dropbear\r\n").unwrap();
    let closes = banner("127.0.0.193:0", b"").unwrap();
    let silent = TcpListener::bind("127.0.0.193:0").unwrap();

    let eof = || Transport::Other("unexpected end of file".to_owned());
    for (name, at, timeout, expected) in [
        ("TLS 1.0", tls10.at, PATIENT, Transport::UnsupportedTls),
        ("TLS 1.1", tls11.at, PATIENT, Transport::UnsupportedTls),
        ("a ServerHello", by_hand, PATIENT, Transport::UnsupportedTls),
        ("no ECDHE", rsa.at, PATIENT, Transport::UnsupportedTls),
        ("DHE", dhe.at, PATIENT, Transport::UnsupportedTls),
        ("no GCM", cbc.at, PATIENT, Transport::UnsupportedTls),
        ("plain HTTP", web.at, PATIENT, Transport::NotTls),
        ("SSH", ssh, PATIENT, Transport::NotTls),
        ("closes", closes, PATIENT, eof()),
        (
            "silence",
            silent.local_addr().unwrap(),
            SOON,
            Transport::Timeout,
        ),
    ] {
        let request = Request {
            read_timeout: timeout,
            ..get_over_tls(at, "127.0.0.193", "/")
        };
        let failure = http::request(request).unwrap_err();
        assert_eq!(failure.error, expected, "{name}: {failure:?}");
        let source = match expected {
            Transport::Timeout => Source::Wire,
            _ => Source::Tls,
        };
        assert_eq!(failure.source, source, "{name}: {failure:?}");
        let incompatible = failure.reason.contains("peer is incompatible");
        assert_eq!(incompatible, name == "a ServerHello", "{name}: {failure:?}");
    }
    let error = client(&format!("https://{ssh}"), PATIENT).unwrap();
    let error = error.raw(&Call::get("/")).unwrap_err().to_string();
    let reason = "received corrupt message of type InvalidContentType";
    assert_eq!(error, format!("TLS error with 127.0.0.193: {reason}"));
    assert_eq!(web.got().unwrap(), [b""; 0], "no request in the clear");
}

/// E02-REQ-84: the whole handshake has the time of one read, as with Python's `ssl`, though each of
/// its bytes is in time; or what is left of the whole exchange, if that is less.
#[test]
fn a_handshake_that_never_ends_is_left_after_the_time_of_one_read() {
    // (the head of a record of 16 KiB, and its bytes one by one)
    let record = std::iter::once(b"\x16\x03\x03\x40\x00".to_vec());
    let pieces = record.chain(std::iter::repeat(b"\x02".to_vec()));
    let at = little_by_little("127.0.0.194:0", SOON / 10, pieces).unwrap();
    for (who, read_timeout, answer_timeout) in [
        ("AirOS", SOON, None),
        ("the active search", SOON, Some(PATIENT)),
        ("with less for it all", PATIENT, Some(SOON)),
    ] {
        let started = Instant::now();
        let failure = http::request(Request {
            read_timeout,
            answer_timeout,
            ..get_over_tls(at, "127.0.0.194", "/")
        });
        let failure = failure.unwrap_err();
        assert_eq!(failure.error, Transport::Timeout, "{who}: {failure:?}");
        // (at SOON, and not at PATIENT)
        let took = started.elapsed();
        assert!(took < PATIENT / 3, "{who}: {took:?}");
    }
    let dev = client(&format!("https://{at}"), SOON).unwrap();
    let error = dev.raw(&Call::get("/")).unwrap_err().to_string();
    assert_eq!(error, "127.0.0.194 did not answer in time.");
}

/// A relay to a web with TLS 1.3: what comes back goes through whole until the client sends its first
/// encrypted record, which ends its handshake, and from then on a byte `every` so long.
fn slow_records(at: &str, to: SocketAddr, every: Duration) -> R<SocketAddr> {
    let listener = TcpListener::bind(at).map_err(|e| e.to_string())?;
    let at = listener.local_addr().map_err(|e| e.to_string())?;
    let relay = move |mut client: TcpStream| -> std::io::Result<()> {
        let mut web = TcpStream::connect(to)?;
        let (mut asks, mut asked) = (client.try_clone()?, web.try_clone()?);
        let done = Arc::new(AtomicBool::new(false));
        let slow = Arc::clone(&done);
        std::thread::spawn(move || -> std::io::Result<()> {
            let mut buffer = [0; 65536];
            loop {
                let size = asks.read(&mut buffer)?;
                if size == 0 {
                    return Ok(());
                }
                // (it may come after a ChangeCipherSpec, of 6 bytes, or that one alone before it)
                let sent = &buffer[..size];
                let sent_after = sent.strip_prefix(b"\x14\x03\x03\x00\x01\x01");
                if sent_after.unwrap_or(sent).first() == Some(&0x17) {
                    done.store(true, Ordering::SeqCst);
                }
                asked.write_all(sent)?;
            }
        });
        let mut buffer = [0; 65536];
        loop {
            let size = web.read(&mut buffer)?;
            if size == 0 {
                return Ok(());
            }
            if !slow.load(Ordering::SeqCst) {
                client.write_all(&buffer[..size])?;
                continue;
            }
            for byte in &buffer[..size] {
                client.write_all(std::slice::from_ref(byte))?;
                std::thread::sleep(every);
            }
        }
    };
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            std::thread::spawn(move || relay(client));
        }
    });
    Ok(at)
}

/// A read over TLS has its time for a whole record, as with Python's `ssl`, though each of the
/// record's bytes is in time. The Python's client asks beside this one.
#[test]
fn a_record_that_comes_byte_by_byte_is_left_after_the_time_of_one_read() {
    const ASK: &str = "
from airos_tui.device import client
for target in lines():
    try:
        client.AirOS(target, 'u', 'p', timeout=5)._raw('GET', '/')
        say(None)
    except client.AirOSError as e:
        say(str(e))
";
    let web = Web::start("127.0.0.195:0", |_| OK.to_vec()).unwrap();
    let tls = ["--min", "1.3", "--max", "1.3"];
    let front = Front::start("records", "127.0.0.195:0", web.at, &tls).unwrap();
    let every = Duration::from_millis(50);
    let at = slow_records("127.0.0.195:0", front.at, every).unwrap();
    let target = format!("https://{at}");
    let scratch = Scratch::new("records-python").unwrap();
    let (ours, theirs) = std::thread::scope(|scope| {
        let theirs = scope.spawn(|| python(ASK, &scratch.path(""), &[json!(target)]).unwrap());
        let dev = client(&target, Duration::from_secs(5)).unwrap();
        (dev.raw(&Call::get("/")), theirs.join().unwrap())
    });
    let ours = ours.map(|answer| answer.status).map_err(|e| e.to_string());
    let late = "127.0.0.195 did not answer in time.";
    assert_eq!(theirs, [json!(late)]);
    assert_eq!(ours, Err(late.to_owned()));
    // (both had done their handshake, and their request arrived)
    assert_eq!(web.got().unwrap().len(), 2);
}

/// What OpenSSL sees of the client: the host in the SNI when it is a name, nothing of an address or
/// of what rustls takes for no name; and a new session each time.
#[test]
fn the_name_goes_in_the_handshake_and_no_session_is_resumed() {
    if outside("the_name_goes_in_the_handshake_and_no_session_is_resumed").unwrap() {
        return;
    }
    let web = Web::start("127.0.0.1:0", |_| OK.to_vec()).unwrap();
    for tls in ["1.2", "1.3"] {
        let name = format!("sni-{tls}");
        let mut front = Front::start(&name, "127.0.0.1:0", web.at, &["--max", tls]).unwrap();
        for (host, sni) in [
            ("localhost", "localhost"),
            ("127.0.0.1", "None"),
            ("127.1", "None"),
        ] {
            let dev = client(&format!("https://{host}:{}", front.at.port()), PATIENT).unwrap();
            for _ in 0..2 {
                assert_eq!(dev.raw(&Call::get("/")).unwrap().body, b"ok");
                let expected = format!("TLSv{tls} sni={sni} resumed=False");
                assert_eq!(front.line().unwrap(), expected, "{host}");
            }
        }
    }
}
