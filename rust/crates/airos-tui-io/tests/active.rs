//! The active search (E02-REQ-20, 37 to 40; E03-REQ-13; AD-38, AD-39, AD-41, AD-56): what it makes
//! of each port, what it sends and what it tells as it goes, against the repository's `active_scan`,
//! and its pace. What the whole program prints is compared by `tests/compare_programs.py`; ARP and
//! this computer's own address need a link, which `tests/test_neighbors_netns.py` has.
//!
//! Every test that opens a socket runs in a network namespace (INV-3). But for the one of what it
//! finds at once, each has a clock of its own, so none waits for the pace: only for an address that
//! does not answer.

mod common;

use std::collections::HashMap;
use std::io::{ErrorKind, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use airos_tui_device_discovery::port::device::Device;
use airos_tui_io::active::{self, OldTls, Search, scan};
use airos_tui_io::clock::{Clock, Stop, SystemClock};
use airos_tui_io::debug;
use airos_tui_io::error::Error;
use airos_tui_io::found::Found;
use airos_tui_testing::Scratch;
use common::{Front, R, Web, data_dir, ip, journal, outside, python, simulator};
use rustix::net::{AddressFamily, SocketType};
use serde_json::{Value, json};

const USER_AGENT: &str = "airos-tui/1.2.3";
/// What airOS 8 says before any login.
const PUBLIC: &str = "HTTP/1.1 200 OK\r\n\r\n{\"product_name\": \"LiteBeam\"}";
/// The seconds between two connections.
const GAP: f64 = 0.025;

/// A clock for which nobody waits: each sleep is over at once, and it keeps how long it was. Each
/// turn after the first one sleeps, since no time goes by but that.
#[derive(Default)]
struct Fast(Mutex<(f64, Vec<f64>)>);

impl Fast {
    /// How long each turn waited for, but the first.
    fn sleeps(&self) -> Vec<f64> {
        let state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.1.clone()
    }

    /// The turns that were given.
    fn turns(&self) -> usize {
        self.sleeps().len() + 1
    }
}

impl Clock for Fast {
    fn now(&self) -> f64 {
        self.monotonic()
    }

    fn monotonic(&self) -> f64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0
    }

    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        state.0 += seconds;
        state.1.push(seconds);
        stop.is_set()
    }
}

/// A search on a computer with no network of its own.
fn search(ports: &[u16], clock: Arc<dyn Clock>) -> Search {
    Search {
        ports: ports.to_vec(),
        ifaces: Vec::new(),
        user_agent: USER_AGENT.to_owned(),
        clock,
        found: Found::new(),
        old_tls: OldTls::new(),
        stop: Stop::new(),
    }
}

type Scanning = JoinHandle<Result<(), Error>>;

/// Starts a search of those addresses in a thread of its own.
fn start(search: Search, addresses: Vec<String>) -> Scanning {
    thread::spawn(move || scan(search, addresses, |_, _, _| {}))
}

/// The addresses 127.0.1.1 to 127.0.1.`last`.
fn many(last: usize) -> Vec<String> {
    (1..=last).map(|n| format!("127.0.1.{n}")).collect()
}

/// What its web is, of a device found.
fn web(device: &Device, key: &str) -> Value {
    device["web"][key].clone()
}

// -- what each port is ------------------------------------------------------------------------

/// A listener that gives each client, in its turn, the next of `says`, and the last one to the others:
/// `None` is silence.
fn says(at: &str, says: &[Option<&'static str>]) -> R<()> {
    let listener = TcpListener::bind(at).map_err(|error| format!("{at}: {error}"))?;
    let says = says.to_vec();
    thread::spawn(move || {
        let mut silent = Vec::new();
        for (n, mut client) in listener.incoming().flatten().enumerate() {
            match says[n.min(says.len() - 1)] {
                Some(text) => {
                    let _ = client.write_all(text.as_bytes());
                    // (what the client said is read, or closing would reset the connection)
                    let _ = client.read(&mut [0; 65536]);
                }
                None => silent.push(client),
            }
        }
    });
    Ok(())
}

/// The path of each request that a web got.
fn paths(web: &Web) -> R<String> {
    let got = web.got()?;
    let path = |asked: &Vec<u8>| {
        let line = String::from_utf8_lossy(asked).into_owned();
        line.split(' ').nth(1).unwrap_or_default().to_owned()
    };
    Ok(got.iter().map(path).collect::<Vec<_>>().join(" "))
}

/// E02-REQ-37, 37.2, 39 and 39.1: AD-41's chart, a row for each answer of a port. Each address has two
/// ports, and another web at the second one, which is asked twice in each round that gets there. The
/// connections of a search are the turns that it took.
#[test]
fn each_port_is_what_the_chart_says() {
    if outside("each_port_is_what_the_chart_says").unwrap() {
        return;
    }
    // (a link where nobody answers, with a neighbour that ARP does not have to look for: without it,
    // after some seconds there is no route to it)
    ip("link add v0 type veth peer name v1").unwrap();
    for command in [
        "link set v0 up",
        "link set v1 up",
        "addr add 10.9.0.1/29 dev v0",
        "neigh add 10.9.0.2 lladdr 02:00:00:00:00:02 dev v0",
    ] {
        ip(command).unwrap();
    }

    let page = |answer: &str| {
        let answer = answer.as_bytes().to_vec();
        move |_: &str| answer.clone()
    };
    let sends = |to: &str| page(&format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\n\r\n"));
    let mut webs = HashMap::new();
    let mut put = |at: &str, web: R<Web>| webs.insert(at.to_owned(), web.unwrap());

    says("127.0.0.3:8080", &[None]).unwrap();
    says("127.0.0.4:8080", &[Some("SSH-2.0-dropbear\r\n")]).unwrap();
    let hi = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi";
    put("another", Web::start("127.0.0.5:8080", page(hi)));
    says("127.0.0.6:8080", &[Some("")]).unwrap();
    let cut = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n9\r\nhi";
    put("cut", Web::start("127.0.0.7:8080", page(cut)));
    let plain8 = simulator(8, "127.0.0.8", 8080, None).unwrap();
    let plain6 = simulator(6, "127.0.0.9", 8080, None).unwrap();
    let old6 = Web::start("127.0.0.10:8080", |path| match path {
        "/" => b"HTTP/1.1 200 OK\r\nSet-Cookie: AIROS_68D79A000001=x\r\n\r\n".to_vec(),
        _ => b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec(),
    });
    put("old 6", old6);
    // (HTTP where HTTPS is asked first)
    simulator(8, "127.0.0.13", 8443, None).unwrap();
    for n in [15, 16, 17, 18] {
        let to = format!("https://127.0.0.{n}:8443/");
        put(
            &format!("sends {n}"),
            Web::start(&format!("127.0.0.{n}:8080"), sends(&to)),
        );
    }
    says("127.0.0.17:8443", &[None]).unwrap();
    put(
        "sends away",
        Web::start("127.0.0.19:8080", sends("https://10.0.0.1/")),
    );
    put("old tls", Web::old_tls("127.0.0.20:8443", page(hi)));
    put("old tls and 8", Web::old_tls("127.0.0.21:8443", page(hi)));
    simulator(8, "127.0.0.21", 8080, None).unwrap();
    says("127.0.0.22:8080", &[None, Some(PUBLIC)]).unwrap();
    let old = ["--min", "1.0", "--max", "1.0"];
    let fronts = thread::scope(|scope| {
        let starting = [
            ("127.0.0.11:8443", plain8, &[][..]),
            ("127.0.0.12:8443", plain6, &[]),
            ("127.0.0.14:8080", plain8, &[]),
            ("127.0.0.15:8443", plain8, &[]),
            ("127.0.0.18:8443", plain8, &old),
        ]
        .map(|(listen, to, options)| {
            scope.spawn(move || Front::start(listen, listen, to, options))
        });
        starting.map(|front| front.join().unwrap().unwrap())
    });

    const ROUND: &str = "/api/info/public /";
    const TWICE: &str = "/api/info/public / /api/info/public /";
    let (http, https) = ([8080, 9090], [8443, 9090]);
    // (its address, its ports, the turns, what the second port was asked, what was found)
    let rows = [
        ("closed", "127.0.0.2", http, 3, ROUND, ""),
        ("no route", "10.0.0.1", http, 2, "", ""),
        ("no answer to the connection", "10.9.0.2", http, 4, "", ""),
        ("silence", "127.0.0.3", http, 6, TWICE, ""),
        ("SSH", "127.0.0.4", http, 4, ROUND, ""),
        ("another web", "127.0.0.5", http, 4, ROUND, ""),
        ("a web that closes", "127.0.0.6", http, 4, ROUND, ""),
        ("a chunked body cut", "127.0.0.7", http, 4, ROUND, ""),
        ("airOS 8", "127.0.0.8", http, 1, "", "8 http 8080"),
        ("airOS 6", "127.0.0.9", http, 1, "", "6 http 8080"),
        (
            "airOS 6, on its main page",
            "127.0.0.10",
            http,
            2,
            "",
            "6 http 8080",
        ),
        (
            "airOS 8 over HTTPS",
            "127.0.0.11",
            https,
            1,
            "",
            "8 https 8443",
        ),
        (
            "airOS 6 over HTTPS",
            "127.0.0.12",
            https,
            1,
            "",
            "6 https 8443",
        ),
        (
            "HTTP where HTTPS goes",
            "127.0.0.13",
            https,
            2,
            "",
            "8 http 8443",
        ),
        (
            "HTTPS where HTTP goes",
            "127.0.0.14",
            http,
            2,
            "",
            "8 https 8080",
        ),
        (
            "to its HTTPS, which answers",
            "127.0.0.15",
            http,
            2,
            "",
            "8 https 8443",
        ),
        ("to its HTTPS, refused", "127.0.0.16", http, 4, ROUND, ""),
        ("to its HTTPS, silent", "127.0.0.17", http, 8, TWICE, ""),
        (
            "to its HTTPS, with TLS 1.0",
            "127.0.0.18",
            http,
            4,
            ROUND,
            "old TLS",
        ),
        ("to another's HTTPS", "127.0.0.19", http, 4, ROUND, ""),
        ("TLS 1.0", "127.0.0.20", https, 3, ROUND, "old TLS"),
        (
            "TLS 1.0, and airOS 8 in the clear",
            "127.0.0.21",
            [8443, 8080],
            2,
            "",
            "8 http 8080",
        ),
        (
            "only the second time",
            "127.0.0.22",
            http,
            4,
            ROUND,
            "8 http 8080",
        ),
    ];
    let wrong = thread::scope(|scope| {
        let asking = rows.map(|(name, ip, ports, turns, next, came)| {
            scope.spawn(move || {
                let second = Web::start(&format!("{ip}:9090"), page(hi));
                let clock = Arc::new(Fast::default());
                let search = search(&ports, clock.clone());
                let (found, old_tls) = (search.found.clone(), search.old_tls.clone());
                scan(search, vec![ip.to_owned()], |_, _, _| {}).unwrap();
                let mut what: Vec<String> = (found.devices().iter())
                    .map(|d| {
                        let text = |key| web(d, key).as_str().unwrap_or_default().to_owned();
                        format!("{} {} {}", text("airos"), text("scheme"), web(d, "port"))
                    })
                    .collect();
                what.extend(old_tls.addresses().iter().map(|of| {
                    assert_eq!(of, ip);
                    "old TLS".to_owned()
                }));
                let asked = second.map_or_else(|_| String::new(), |web| paths(&web).unwrap());
                let ours = (clock.turns(), asked, what.join(", "));
                let expected = (turns, next.to_owned(), came.to_owned());
                (ours != expected).then(|| format!("{name}: {ours:?}, not {expected:?}"))
            })
        });
        let wrong = asking.into_iter().filter_map(|row| row.join().unwrap());
        wrong.collect::<Vec<_>>()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // (what each first port was asked in the clear: nothing, once its TLS is too old)
    let asked = |name: &str| paths(&webs[name]).unwrap();
    for (name, expected) in [
        ("another", ROUND),
        ("cut", "/api/info/public"),
        ("old 6", ROUND),
        ("sends 15", "/api/info/public"),
        ("sends 16", "/api/info/public"),
        ("sends 17", "/api/info/public /api/info/public"),
        ("sends away", ROUND),
        ("old tls", ""),
        ("old tls and 8", ""),
    ] {
        assert_eq!(asked(name), expected, "{name}");
    }
    drop(fronts);
}

/// E02-REQ-72.1: a web whose connection is reset in the middle of its body. The debug log has its
/// reason alone (`docs/design.md`), and the antenna beside it is found.
#[test]
fn a_reset_in_a_body_is_told_and_the_search_goes_on() {
    if outside("a_reset_in_a_body_is_told_and_the_search_goes_on").unwrap() {
        return;
    }
    let cut = TcpListener::bind("127.0.0.2:8080").unwrap();
    thread::spawn(move || {
        for mut client in cut.incoming().flatten() {
            // (who closes with some of the request unread resets the connection, and what it sent
            // before is read first)
            let _ = client.read_exact(&mut [0; 8]);
            let _ = client.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 99\r\n\r\n{\"product_");
        }
    });
    says("127.0.0.3:8080", &[Some(PUBLIC)]).unwrap();
    let scratch = Scratch::new("active-reset").unwrap();
    let log = debug::start(&data_dir(&scratch.path("data"))).unwrap();
    let search = search(&[8080], Arc::new(Fast::default()));
    let found = search.found.clone();
    let addresses = ["127.0.0.2", "127.0.0.3"].map(str::to_owned).to_vec();
    scan(search, addresses, |_, _, _| {}).unwrap();
    debug::stop();
    let log = std::fs::read_to_string(log).unwrap();
    let said = " GET http://127.0.0.2:8080/api/info/public → Connection reset by peer (";
    assert_eq!(log.matches(said).count(), 1, "{log}");
    let devices = found.by_address();
    let [device] = &devices[..] else {
        panic!("{devices:?}");
    };
    assert_eq!(device["ip"], "127.0.0.3");
    assert_eq!(web(device, "model"), "LiteBeam");
}

// -- what it sends ------------------------------------------------------------------------------

/// The web of each antenna that the Python's search finds.
const ACTIVE: &str = "
from airos_tui.device import discovery
for target, port, discovery.USER_AGENT in lines():
    say([d['web'] for d in discovery.active_scan(target, [port])[0]])
";

/// E02-REQ-20, 37.1 and INV-1, INV-4: each web gets the Python's requests, byte by byte, with the port
/// in `Host` unless it is 80, and no user, password or cookie; and it is the same antenna.
#[test]
fn it_sends_what_the_python_sends() {
    if outside("it_sends_what_the_python_sends").unwrap() {
        return;
    }
    let scratch = Scratch::new("active-journal").unwrap();
    let sim = |version: i64, ip: &str, port: i64| {
        let path = scratch.path(&format!("{ip}.jsonl"));
        (simulator(version, ip, port, Some(&path)).unwrap(), path)
    };
    let (plain8, log8) = sim(8, "127.0.0.2", 80);
    let (_, log8080) = sim(8, "127.0.0.3", 8080);
    let (plain6, log6) = sim(6, "127.0.0.4", 80);
    let front = |listen: &str, to: SocketAddr| Front::start(listen, listen, to, &[]).unwrap();
    let fronts = [
        front("127.0.0.5:443", plain8),
        front("127.0.0.6:443", plain6),
    ];
    // (another web, which is asked for its main page too)
    let hi = |_: &str| b"HTTP/1.1 200 OK\r\n\r\n{}".to_vec();
    let others = [
        Web::start("127.0.0.7:80", hi).unwrap(),
        Web::start("127.0.0.8:8080", hi).unwrap(),
    ];
    let logs = [&log8, &log8080, &log6];
    let targets = [
        ("127.0.0.2", 80),
        ("127.0.0.3", 8080),
        ("127.0.0.4", 80),
        ("127.0.0.5", 443),
        ("127.0.0.6", 443),
        ("127.0.0.7", 80),
        ("127.0.0.8", 8080),
    ];
    let inputs = targets.map(|(target, port)| json!([target, port, USER_AGENT]));
    let theirs = python(ACTIVE, &scratch.path("python"), &inputs).unwrap();
    let sent = others.each_ref().map(|web| web.got().unwrap());
    let logged = logs.map(|log| journal(log).unwrap());

    for ((target, port), theirs) in targets.into_iter().zip(theirs) {
        let search = search(&[port], Arc::new(Fast::default()));
        let found = search.found.clone();
        scan(search, vec![target.to_owned()], |_, _, _| {}).unwrap();
        let ours: Vec<Value> = found.devices().iter().map(|d| d["web"].clone()).collect();
        assert_eq!(json!(ours), theirs, "{target}");
    }
    assert_eq!(others.each_ref().map(|web| web.got().unwrap()), sent);
    let head = |path: &str, host: &str| {
        let sent = format!(
            "GET {path} HTTP/1.1\r\nHost: {host}\r\nAccept-Encoding: identity\r\nUser-Agent: \
             {USER_AGENT}\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        );
        sent.into_bytes()
    };
    for (sent, host) in sent.iter().zip(["127.0.0.7", "127.0.0.8:8080"]) {
        assert_eq!(*sent, [head("/api/info/public", host), head("/", host)]);
    }
    let mut hosts = Vec::new();
    for (log, theirs) in logs.iter().zip(logged) {
        let both = journal(log).unwrap();
        assert_eq!(both[theirs.len()..], theirs);
        for entry in theirs {
            let headers = entry["headers"].as_array().unwrap().clone();
            let names: Vec<&str> = headers.iter().filter_map(|h| h[0].as_str()).collect();
            let expected = [
                "Host",
                "Accept-Encoding",
                "User-Agent",
                "Accept",
                "Connection",
            ];
            assert_eq!(names, expected);
            assert_eq!(
                (&entry["form"], &entry["body_size"]),
                (&json!([]), &json!(0))
            );
            hosts.push(headers[0][1].as_str().unwrap().to_owned());
        }
    }
    let expected = [
        "127.0.0.2",
        "127.0.0.5:443",
        "127.0.0.3:8080",
        "127.0.0.4",
        "127.0.0.6:443",
    ];
    assert_eq!(hosts, expected);
    drop(fronts);
}

// -- its limits, and its pace --------------------------------------------------------------------

/// The Python's times, workers and pace.
const LIMITS: &str = "
from airos_tui.device import discovery as d
say([d.CONNECT_SECONDS, d.READ_SECONDS, d.ANSWER_SECONDS, d.ACTIVE_WORKERS, 1 / d.ACTIVE_RATE])
";

/// E02-REQ-73.
#[test]
fn its_limits_are_the_pythons() {
    let scratch = Scratch::new("active-limits").unwrap();
    let theirs = python(LIMITS, &scratch.path("python"), &[]).unwrap();
    let times = [active::CONNECT, active::READ, active::ANSWER];
    let [connect, read, answer] = times.map(|time| time.as_secs_f64());
    let ours = json!([connect, read, answer, active::WORKERS, active::GAP]);
    assert_eq!(theirs, [ours]);
}

/// E02-REQ-38: of 200 addresses that send from their main page to their HTTPS, three connections each.
#[test]
fn each_connection_waits_for_its_turn() {
    if outside("each_connection_waits_for_its_turn").unwrap() {
        return;
    }
    // (one web for every address, so it names none: `https:///` is its own HTTPS)
    let plain = Web::start("0.0.0.0:8080", |path| match path {
        "/" => b"HTTP/1.1 302 Found\r\nLocation: https:///\r\n\r\n".to_vec(),
        _ => b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec(),
    });
    let secure = TcpListener::bind("0.0.0.0:443").unwrap();
    let closed = Arc::new(Mutex::new(0));
    let count = Arc::clone(&closed);
    thread::spawn(move || {
        for client in secure.incoming().flatten() {
            *count.lock().unwrap() += 1;
            drop(client);
        }
    });
    let clock = Arc::new(Fast::default());
    let addresses = many(200);
    scan(search(&[8080], clock.clone()), addresses, |_, _, _| {}).unwrap();
    let connections = plain.unwrap().got().unwrap().len() + *closed.lock().unwrap();
    assert_eq!(connections, 600);
    assert_eq!(clock.turns(), connections);
    let sleeps = clock.sleeps();
    let gap = |seconds: &f64| (seconds - GAP).abs() < 1e-6;
    assert!(sleeps.iter().all(gap), "{sleeps:?}");
}

/// The next client of a listener that does not block; none once the search has ended.
fn client(listener: &TcpListener, search: &Scanning) -> R<TcpStream> {
    loop {
        let ended = search.is_finished();
        match listener.accept() {
            Ok((client, _)) => return Ok(client),
            Err(error) if error.kind() != ErrorKind::WouldBlock => return Err(error.to_string()),
            Err(_) if ended => return Err("the search has ended".into()),
            Err(_) => thread::sleep(Duration::from_millis(1)),
        }
    }
}

/// E02-REQ-38.1. Each connection is kept until as many as there can be are open.
#[test]
fn it_asks_64_addresses_at_once_and_no_more() {
    if outside("it_asks_64_addresses_at_once_and_no_more").unwrap() {
        return;
    }
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    listener.set_nonblocking(true).unwrap();
    let search = search(&[8080], Arc::new(Fast::default()));
    let found = search.found.clone();
    let scanning = start(search, many(200));
    for at_once in [64, 64, 64, 8] {
        let mut open: Vec<TcpStream> = (0..at_once)
            .map(|_| client(&listener, &scanning).unwrap())
            .collect();
        for one in &mut open {
            one.set_nonblocking(false).unwrap();
            let asked = one.read(&mut [0; 65536]).unwrap();
            assert_ne!(asked, 0);
            one.set_nonblocking(true).unwrap();
        }
        // (time for another to come, if there could be one)
        thread::sleep(Duration::from_millis(300));
        let more = listener.accept().unwrap_err();
        assert_eq!(more.kind(), ErrorKind::WouldBlock);
        for mut one in open {
            let still = one.read(&mut [0; 1]).unwrap_err();
            assert_eq!(still.kind(), ErrorKind::WouldBlock, "it was open");
            one.write_all(PUBLIC.as_bytes()).unwrap();
        }
    }
    scanning.join().unwrap().unwrap();
    assert_eq!(found.devices().len(), 200);
}

// -- its progress ----------------------------------------------------------------------------------

/// A port where nobody answers in time: a listener whose queue one connection fills, and that
/// accepts none, so the kernel drops what comes after. A connection of a search there waits for its
/// whole time (`CONNECT`), or, should the kernel queue it after all, for its read (`READ`).
fn silent(at: &str) -> R<(TcpListener, TcpStream)> {
    let told = |error: &dyn std::fmt::Display| format!("{at}: {error}");
    let address: SocketAddr = at.parse().map_err(|error| told(&error))?;
    let socket = rustix::net::socket(AddressFamily::INET, SocketType::STREAM, None);
    let socket = socket.map_err(|error| told(&error))?;
    rustix::net::bind(&socket, &address).map_err(|error| told(&error))?;
    rustix::net::listen(&socket, 0).map_err(|error| told(&error))?;
    let filler = TcpStream::connect(address).map_err(|error| told(&error))?;
    Ok((TcpListener::from(socket), filler))
}

/// What the Python's search tells as it goes, through `progress`, of those addresses, which
/// `scan_addresses` gives it.
const PROGRESS: &str = "
from airos_tui.device import discovery
for addresses, port in lines():
    discovery.scan_addresses = lambda ranges, ifaces: addresses
    told = []
    discovery.active_scan(addresses[0], [port], interfaces=[],
                          progress=lambda *done: told.append(done))
    say(told)
";

/// E03-REQ-13 and 13.1: at the start of each round, and after each address; the second round asks
/// the two that did not answer. 127.0.0.2 is closed and 127.0.0.3 an antenna, which are final.
#[test]
fn it_tells_its_progress_as_the_pythons() {
    if outside("it_tells_its_progress_as_the_pythons").unwrap() {
        return;
    }
    says("127.0.0.3:8080", &[Some(PUBLIC)]).unwrap();
    let _silent = ["127.0.0.4:8080", "127.0.0.5:8080"].map(|at| silent(at).unwrap());
    let addresses: Vec<String> = (2..=5).map(|n| format!("127.0.0.{n}")).collect();
    let scratch = Scratch::new("active-progress").unwrap();
    let input = [json!([addresses, 8080])];
    let (ours, theirs) = thread::scope(|scope| {
        let theirs = scope.spawn(|| python(PROGRESS, &scratch.path("python"), &input));
        let mut ours = Vec::new();
        let search = search(&[8080], Arc::new(Fast::default()));
        let found = search.found.clone();
        let told = |done, total, again| ours.push((done, total, again));
        scan(search, addresses.clone(), told).unwrap();
        assert_eq!(found.devices().len(), 1);
        (ours, theirs.join().unwrap().unwrap())
    });
    let expected = [
        (0, 4, false),
        (1, 4, false),
        (2, 4, false),
        (3, 4, false),
        (4, 4, false),
        (0, 2, true),
        (1, 2, true),
        (2, 2, true),
    ];
    assert_eq!(ours, expected);
    assert_eq!(theirs, [json!(expected)]);
}

// -- Ctrl+C, and a panic ---------------------------------------------------------------------------

/// A clock that stands still: who waits for a turn does until the flag is set. Then every turn is due.
#[derive(Default)]
struct Still {
    asleep: Mutex<usize>,
    time: Mutex<f64>,
}

impl Clock for Still {
    fn now(&self) -> f64 {
        0.0
    }

    fn monotonic(&self) -> f64 {
        *self.time.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn sleep(&self, _: f64, stop: &Stop) -> bool {
        *self.asleep.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        let stopped = SystemClock.sleep(f64::INFINITY, stop);
        *self.time.lock().unwrap_or_else(PoisonError::into_inner) += 1000.0;
        stopped
    }
}

/// E02-REQ-40: the search ends with a connection that nobody answers, and none of the others leaves
/// after it, nor the next one of the address that was being asked.
#[test]
fn once_stopped_no_connection_leaves() {
    if outside("once_stopped_no_connection_leaves").unwrap() {
        return;
    }
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    listener.set_nonblocking(true).unwrap();
    let clock = Arc::new(Still::default());
    let search = search(&[8080], clock.clone());
    let stop = search.stop.clone();
    let scanning = start(search, many(200));
    let mut asked = client(&listener, &scanning).unwrap();
    while *clock.asleep.lock().unwrap() == 0 {
        thread::yield_now();
    }
    stop.set();
    scanning.join().unwrap().unwrap();
    asked.set_nonblocking(false).unwrap();
    assert_ne!(asked.read(&mut [0; 65536]).unwrap(), 0);
    // (another web, whose main page would be next)
    asked.write_all(b"HTTP/1.1 404 Not Found\r\n\r\n").unwrap();
    drop(asked);
    // (each worker has the clock until it ends)
    while Arc::strong_count(&clock) > 1 {
        thread::yield_now();
    }
    let more = listener.accept().unwrap_err();
    assert_eq!(more.kind(), ErrorKind::WouldBlock);
}

/// E02-REQ-40: an antenna is there as soon as its web answers, while another address does not.
#[test]
fn what_it_finds_is_there_at_once() {
    if outside("what_it_finds_is_there_at_once").unwrap() {
        return;
    }
    says("127.0.0.2:8080", &[None]).unwrap();
    says("127.0.0.3:8080", &[Some(PUBLIC)]).unwrap();
    let search = search(&[8080], Arc::new(SystemClock));
    let (found, stop) = (search.found.clone(), search.stop.clone());
    let addresses = ["127.0.0.2", "127.0.0.3"].map(str::to_owned).to_vec();
    let scanning = start(search, addresses);
    while found.devices().is_empty() {
        assert!(!scanning.is_finished());
        thread::yield_now();
    }
    assert!(!scanning.is_finished());
    stop.set();
    scanning.join().unwrap().unwrap();
    let devices = found.by_address();
    let [device] = &devices[..] else {
        panic!("{devices:?}");
    };
    assert_eq!(
        (&device["ip"], &device["local"]),
        (&json!("127.0.0.3"), &json!(""))
    );
    assert_eq!(web(device, "model"), "LiteBeam");
}

/// A clock that breaks.
struct Broken;

impl Clock for Broken {
    fn now(&self) -> f64 {
        0.0
    }

    #[allow(clippy::panic)] // (it is what this clock is for)
    fn monotonic(&self) -> f64 {
        panic!("made-up trouble")
    }

    fn sleep(&self, _: f64, _: &Stop) -> bool {
        false
    }
}

/// E02-REQ-31: who runs the search sees the panic of a worker, and ends the program with it.
#[test]
fn a_worker_that_panics_ends_the_search() {
    if outside("a_worker_that_panics_ends_the_search").unwrap() {
        return;
    }
    let panic = start(search(&[8080], Arc::new(Broken)), many(2)).join();
    let panic = panic.unwrap_err();
    assert_eq!(panic.downcast_ref(), Some(&"made-up trouble"));
}
