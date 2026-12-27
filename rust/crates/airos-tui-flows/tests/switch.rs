//! Another antenna (E03-REQ-67), in a namespace: the ports that are tried for its web, and a command
//! that is left meanwhile. An antenna that is not reached is `watched.rs`'s, beside the Python.
//!
//! `reachable` takes real time, a second or two where nothing answers.

#[path = "../../airos-tui-io/tests/common/mod.rs"]
mod common;
mod face;
mod stage;

use std::cell::RefCell;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use airos_tui_core_config::port::config::Flavor;
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, Event};
use airos_tui_flows::session::Session;
use airos_tui_io::clock::Stop;
use common::{R, Web, ip, outside};
use face::Hands;
use serde_json::Value;
use stage::{entry, session};

/// Connects from `session` to an address, and gives how it ended and what it said.
fn switches(session: &Session, to: &str, stop: &Stop) -> (End, Vec<Value>) {
    let said = RefCell::new(Vec::new());
    let events = |event: Event| {
        said.borrow_mut().push(entry(&event.what));
        true
    };
    let asking = Asking::new(1, stop.clone(), Arc::<Hands>::default(), &events);
    let end = session.switch_to(to, &asking);
    (end, said.into_inner())
}

/// What a web got, once it had so many connections, each with what it was sent.
fn got(web: &Web, connections: usize) -> R<Vec<Vec<u8>>> {
    let mut got = web.got()?;
    for _ in 0..500 {
        if got.len() >= connections {
            break;
        }
        thread::sleep(Duration::from_millis(10));
        got.extend(web.got()?);
    }
    Ok(got)
}

/// E03-REQ-67 to 67.2, 67.4: the address as it was given, by its own port, or by 443 and then 80.
#[test]
fn another_antenna() {
    if outside("another_antenna").unwrap() {
        return;
    }
    let web = |at: &str| Web::start(at, |_| Vec::new()).unwrap();
    // (which of its webs each address reaches: no other one gets a connection)
    let webs = [
        web("127.0.0.167:443"),
        web("127.0.0.167:80"),
        web("127.0.0.167:8081"),
        web("127.0.0.168:80"),
        web("127.0.0.169:443"),
    ];
    let current = web("127.0.0.170:80");
    let session = session("http://127.0.0.170", Flavor::V8).unwrap();
    let addresses = [
        ("127.0.0.167", 0),
        ("127.0.0.168", 3),
        ("http://127.0.0.168:0", 3), // (0 is no port)
        ("http://127.0.0.169", 4),
        ("http://127.0.0.167:8081", 2),
        ("https://127.0.0.167", 0),
    ];
    for (address, reached) in addresses {
        let (end, said) = switches(&session, address, &Stop::new());
        assert_eq!(end, End::Switch(address.to_owned()));
        assert!(said.is_empty(), "{said:?}");
        assert_eq!(
            got(&webs[reached], 1).unwrap(),
            [Vec::<u8>::new()],
            "{address}"
        );
        for web in &webs {
            assert!(web.got().unwrap().is_empty(), "{address}");
        }
    }
    assert!(current.got().unwrap().is_empty());
}

/// E03-REQ-67.5: left before it looks, and while it does: for a web that is there, and for one that is
/// not.
#[test]
fn left_meanwhile() {
    if outside("left_meanwhile").unwrap() {
        return;
    }
    // (10.9.0.0/24 goes nowhere)
    ip("link add v0 type veth peer name v1").unwrap();
    ip("link set v1 up").unwrap();
    ip("link set v0 arp off up").unwrap();
    ip("addr add 10.9.0.1/24 dev v0").unwrap();
    let _web = Web::start("0.0.0.0:80", |_| Vec::new()).unwrap();
    let session = session("http://127.0.0.170", Flavor::V8).unwrap();
    let nothing = (End::Stay, Vec::new());

    for address in ["127.0.0.171", "http://127.0.0.171:8080"] {
        let stop = Stop::new();
        stop.set();
        assert_eq!(switches(&session, address, &stop), nothing, "{address}");
    }

    // The first host appears here a while after it is left, before the first port is given up.
    for (address, appears) in [("10.9.0.3", true), ("http://10.9.0.2:8080", false)] {
        let stop = Stop::new();
        let end = thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(200));
                stop.set();
                if appears {
                    ip("addr add 10.9.0.3/32 dev lo").unwrap();
                }
            });
            switches(&session, address, &stop)
        });
        assert_eq!(end, nothing, "{address}");
        // (it is there, for who does not leave)
        let reached = matches!(switches(&session, address, &Stop::new()).0, End::Switch(_));
        assert_eq!(reached, appears, "{address}");
    }
}
