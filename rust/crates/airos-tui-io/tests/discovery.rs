//! Discovery's sockets against the Python's (E02-REQ-33.1, 33.3; AD-41): this computer's interfaces
//! and the address of a name, as the repository's `local_ipv4` and `getaddrinfo` give them, and
//! what a search keeps. The searches of the whole program are compared by
//! `tests/compare_programs.py` and `tests/test_neighbors_netns.py`.
//!
//! What needs an interface or a name runs in a network namespace (INV-3).

mod common;

use std::net::{Ipv4Addr, UdpSocket};
use std::thread;

use airos_tui_device_discovery::port::device::Device;
use airos_tui_device_discovery::port::plans::Interface;
use airos_tui_io::clock::{Stop, SystemClock};
use airos_tui_io::discovery::{DISCOVERY_PORT, discover};
use airos_tui_io::found::Found;
use airos_tui_io::interfaces::{local_ipv4, read_ipv4};
use airos_tui_io::resolver::resolve;
use airos_tui_testing::Scratch;
use common::{ip, outside, python};
use serde_json::{Value, json};

/// This computer's addresses, or none when they cannot be read; and whether the list that the
/// searches take is the same.
const INTERFACES: &str = "
from airos_tui.device import discovery
read = discovery._read_ipv4()
say([read, discovery.local_ipv4() == (read or [])])
";

/// The first IPv4 address of each name, or the class of the error that `target_problem` catches.
const NAMES: &str = "
import socket
for name in lines():
    try:
        say(socket.getaddrinfo(name, 10001, socket.AF_INET)[0][4][0])
    except (socket.gaierror, UnicodeError) as e:
        say('UnicodeError' if isinstance(e, UnicodeError) else 'socket.gaierror')
";

/// E02-REQ-82, E02-REQ-83. CI runs it with musl too, whose lists of names and of addresses are its own.
#[test]
fn the_interfaces_are_the_pythons() {
    if outside("the_interfaces_are_the_pythons").unwrap() {
        return;
    }
    let scratch = Scratch::new("interfaces").unwrap();
    let mut seen = Vec::new();
    // (each step adds to the one before)
    for (step, commands) in [
        ("only lo", &[][..]),
        (
            "with no address",
            &["link add v0 type veth peer name v1", "link set v0 up"],
        ),
        (
            "one that has no interface's name in its label: they cannot be read",
            &["addr add 10.1.0.1/24 dev v0 label v0x"],
        ),
        (
            "two addresses of a network, and one of another",
            &[
                "addr flush dev v0",
                "addr add 10.1.0.1/24 dev v0",
                "addr add 10.1.0.2/24 dev v0",
                "addr add 10.9.0.1/16 dev v0",
            ],
        ),
        (
            "a first address with a label, and the interface down",
            &[
                "link add w0 type veth peer name w1",
                "addr add 10.2.0.7/30 dev w0 label w0:x",
                "addr add 10.2.0.9/29 dev w0",
            ],
        ),
        (
            "every address with a label",
            &["addr add 10.3.0.1/24 dev v1 label v1:x"],
        ),
        (
            "a first address of 127.0.0.0/8",
            &["addr add 127.5.0.1/8 dev w1", "addr add 10.4.0.1/24 dev w1"],
        ),
        (
            "an address with two netmasks, and then one with a label of its own",
            &[
                "addr flush dev v0",
                "addr add 10.5.0.1/16 dev v0",
                "addr add 10.5.0.1/24 dev v0",
                "addr add 10.5.0.1/28 dev v0 label v0:y",
            ],
        ),
        (
            "a point-to-point one",
            &[
                "addr flush dev v0",
                "addr add 10.6.0.1 peer 10.7.0.1/30 dev v0",
            ],
        ),
        (
            "one whose label names no interface, beside others",
            &["addr flush dev v0", "addr add 10.8.0.1/24 dev v0 label v0x"],
        ),
    ] {
        for command in commands {
            ip(command).unwrap();
        }
        let read = read_ipv4();
        let same = local_ipv4() == read.clone().unwrap_or_default();
        let listed = read.as_ref().map(|all| {
            let one = |i: &Interface| json!([i.index, i.name, i.ip, i.mask]);
            all.iter().map(one).collect::<Vec<_>>()
        });
        let theirs = python(INTERFACES, &scratch.path(""), &[]).unwrap();
        assert_eq!([json!([listed, same])], theirs[..], "{step}");
        assert!(same, "{step}");
        let names = read.map(|all| {
            let one = |i: &Interface| format!("{} {} {}", i.name, i.ip, i.mask);
            all.iter().map(one).collect::<Vec<_>>().join(", ")
        });
        seen.push(names.unwrap_or("cannot be read".to_owned()));
    }
    let (wide, narrow) = ("255.255.0.0", "255.255.255.0");
    // (the kernel has the second address of a network after the first one of each)
    let v0 = format!("v0 10.1.0.1 {narrow}, v0 10.9.0.1 {wide}, v0 10.1.0.2 {narrow}");
    let w0 = "w0 10.2.0.7 255.255.255.252, w0 10.2.0.9 255.255.255.248";
    let (v1, w1) = (
        format!("v1 10.3.0.1 {narrow}"),
        format!("w1 10.4.0.1 {narrow}"),
    );
    // (by their index: v1, v0, w1 and w0, as a pair's second end comes first)
    let rest = format!("{w1}, {w0}");
    let twice = format!("v0 10.5.0.1 {wide}, v0 10.5.0.1 {wide}, v0 10.5.0.1 255.255.255.240");
    let expected = [
        String::new(),
        String::new(),
        "cannot be read".to_owned(),
        v0.clone(),
        format!("{v0}, {w0}"),
        format!("{v1}, {v0}, {w0}"),
        format!("{v1}, {v0}, {rest}"),
        format!("{v1}, {twice}, {rest}"),
        format!("{v1}, v0 10.6.0.1 255.255.255.252, {rest}"),
        format!("{v1}, {rest}"),
    ];
    assert_eq!(seen, expected);
}

#[test]
fn a_name_is_the_address_that_the_python_finds() {
    if outside("a_name_is_the_address_that_the_python_finds").unwrap() {
        return;
    }
    let scratch = Scratch::new("names").unwrap();
    let long = "x".repeat(64);
    let names = [
        "127.0.0.1",
        "255.255.255.255",
        "127.1",
        "0x7f.1",
        "localhost",
        "LOCALHOST",
        // (with IPv6 alone in /etc/hosts, as Debian and Ubuntu write it)
        "ip6-localhost",
        "ip6-loopback",
        "::1",
        "fe80::1%lo",
        "http://[x",
        "no-such-antenna.invalid",
        "a..b",
        ".",
        "",
        &long,
        "a b",
    ];
    let ours: Vec<Value> = (names.iter())
        .map(|name| match resolve(name) {
            Ok(ip) => json!(ip.to_string()),
            Err(error) => json!(error.split(": ").next()),
        })
        .collect();
    let theirs = python(NAMES, &scratch.path(""), &names.map(|name| json!(name))).unwrap();
    for ((name, ours), theirs) in names.iter().zip(ours).zip(theirs) {
        assert_eq!(ours, theirs, "{name:?}");
    }
}

/// An answer to the query: a MAC, one address, a firmware and a name.
fn answer(last: u8, address: [u8; 4], name: &str) -> Vec<u8> {
    let mac = [0x68, 0xd7, 0x9a, 0, 0, last];
    let mut out = vec![1, 0, 0, 0];
    for (kind, value) in [
        (1, mac.to_vec()),
        (2, [&mac[..], &address].concat()),
        (3, b"WA.ar934x.v8.7.19.48279".to_vec()),
        (0x0b, name.into()),
    ] {
        out.extend([kind, 0, value.len() as u8]);
        out.extend(value);
    }
    out
}

fn texts(devices: &[Device], key: &str) -> Vec<String> {
    let text = |d: &Device| d[key].as_str().unwrap_or("no text").to_owned();
    devices.iter().map(text).collect()
}

/// The last answer of each device is the one that stays, and they come by address. The search ends
/// when the flag is set, with no more time: who sets it is another thread, once it has seen what it
/// wanted.
#[test]
fn a_search_shares_what_it_finds_and_ends_with_the_flag() {
    if outside("a_search_shares_what_it_finds_and_ends_with_the_flag").unwrap() {
        return;
    }
    let antenna = UdpSocket::bind(("127.0.0.1", DISCOVERY_PORT)).unwrap();
    thread::spawn(move || {
        let mut buffer = [0; 64];
        let (size, from) = antenna.recv_from(&mut buffer).unwrap();
        assert_eq!(buffer[..size], [1, 0, 0, 0]);
        for reply in [
            b"noise".to_vec(),
            answer(1, [10, 0, 0, 20], "old name"),
            answer(2, [10, 0, 0, 3], "another"),
            answer(1, [10, 0, 0, 20], "new name"),
        ] {
            antenna.send_to(&reply, from).unwrap();
        }
    });
    let (found, stop) = (Found::new(), Stop::new());
    let search = {
        let (found, stop) = (found.clone(), stop.clone());
        thread::spawn(move || discover(600.0, "127.0.0.1", &found, &stop, &SystemClock, resolve))
    };
    // (what it finds is seen while it goes on)
    while !texts(&found.devices(), "hostname").contains(&"new name".to_owned()) {
        assert!(!search.is_finished(), "{:?}", search.join());
        thread::yield_now();
    }
    stop.set();
    search.join().unwrap().unwrap();
    assert_eq!(texts(&found.devices(), "hostname"), ["new name", "another"]);
    let devices = found.by_address();
    assert_eq!(texts(&devices, "ip"), ["10.0.0.3", "10.0.0.20"]);
    assert_eq!(texts(&devices, "src"), ["127.0.0.1", "127.0.0.1"]);
}

/// An answer from an address outside the range, with an address outside it, is of nobody that was
/// asked for (E02-REQ-33.2).
#[test]
fn an_answer_from_outside_the_range_does_not_count() {
    if outside("an_answer_from_outside_the_range_does_not_count").unwrap() {
        return;
    }
    let antenna = UdpSocket::bind(("127.0.0.1", DISCOVERY_PORT)).unwrap();
    let other = UdpSocket::bind(("127.0.0.9", DISCOVERY_PORT)).unwrap();
    thread::spawn(move || {
        let (_, from) = antenna.recv_from(&mut [0; 64]).unwrap();
        let reply = answer(1, [10, 0, 0, 20], "outside");
        other.send_to(&reply, from).unwrap();
        let reply = answer(2, [10, 0, 0, 3], "inside");
        antenna.send_to(&reply, from).unwrap();
    });
    let (found, stop) = (Found::new(), Stop::new());
    let search = {
        let (found, stop) = (found.clone(), stop.clone());
        thread::spawn(move || discover(600.0, "127.0.0.0/30", &found, &stop, &SystemClock, resolve))
    };
    while !texts(&found.devices(), "hostname").contains(&"inside".to_owned()) {
        assert!(!search.is_finished(), "{:?}", search.join());
        thread::yield_now();
    }
    stop.set();
    search.join().unwrap().unwrap();
    assert_eq!(texts(&found.devices(), "hostname"), ["inside"]);
}

/// E03-REQ-102.2: a search that is stopped while a name resolves sends nothing once it did, to one
/// address and through a range. The resolver is the caller's, and it is asked before each query.
#[test]
fn nothing_leaves_once_it_is_stopped_while_a_name_resolves() {
    if outside("nothing_leaves_once_it_is_stopped_while_a_name_resolves").unwrap() {
        return;
    }
    let antenna = UdpSocket::bind(("127.0.0.1", DISCOVERY_PORT)).unwrap();
    antenna.set_nonblocking(true).unwrap();
    let heard = || {
        let mut buffer = [0; 64];
        std::iter::from_fn(|| antenna.recv_from(&mut buffer).ok()).count()
    };
    // (the range has two addresses, each asked twice)
    for target in ["antenna.example", "127.0.0.0/30"] {
        for stopped_at in [1, 2, 3] {
            let (stop, mut asked) = (Stop::new(), Vec::new());
            let resolver = |name: &str| {
                asked.push(name.to_owned());
                if asked.len() == stopped_at {
                    stop.set();
                }
                Ok(Ipv4Addr::LOCALHOST)
            };
            discover(5.0, target, &Found::new(), &stop, &SystemClock, resolver).unwrap();
            assert_eq!(asked.len(), stopped_at, "{target}: {asked:?}");
            assert_eq!(heard(), stopped_at - 1, "{target}, at {stopped_at}");
            let its = |name: &String| name == target || name.starts_with("127.0.0.");
            assert!(asked.iter().all(its), "{asked:?}");
        }
    }
}

/// The port's own error (`query_plan`'s `ValueError`): `--discover` looks at the target first.
#[test]
fn a_range_too_big_is_an_error() {
    if outside("a_range_too_big_is_an_error").unwrap() {
        return;
    }
    let failed = discover(
        600.0,
        "10.0.0.0/8",
        &Found::new(),
        &Stop::new(),
        &SystemClock,
        resolve,
    );
    let error = failed.unwrap_err().to_string();
    assert_eq!(error, "10.0.0.0/8: 16777216 addresses, more than 1024");
}
