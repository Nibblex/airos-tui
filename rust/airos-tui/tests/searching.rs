//! The searches of the list before connecting (E03-REQ-14, 101 to 105.4): which ones it offers, where each
//! one asks, what a search does while it runs, how it ends, and what is told of it. Most of them are on a
//! network of the test (`net`); the last ones, on 127.0.0.x or in a namespace. Every name is made up.

#[path = "../../crates/airos-tui-io/tests/common/mod.rs"]
mod common;
mod looking;
mod net;
mod real;
mod screens;
mod stage;

use std::io::{Read as _, Write as _};
use std::net::{Ipv4Addr, TcpListener, UdpSocket};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use airos_tui::app::state::Over;
use airos_tui::sections::searching::{Computer, Network};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_discovery::port::plans::Interface;
use airos_tui_flows::channel::End;
use airos_tui_io::data::DataDir;
use airos_tui_io::error::{Error, Transport};
use airos_tui_io::panic;
use airos_tui_testing::Scratch;
use common::{Web, ip, journal, outside, page, simulator};
use looking::{ACTIVELY, AGAIN, ANOTHER, AT, FIRST, FORGET, PROGRAM, each, starts};
use net::{Announces, Gate, MadeUp, Name, ap, interface, unifi, web};
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use real::{Line, focused};
use screens::{key, speaking, spoken};
use stage::{Loop, R, locked, patiently, told};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const DOWN: KeyCode = KeyCode::Down;

const LOOKING: &str = "Looking for Ubiquiti antennas on";
const NAMES: &str = "is not an IP or a name that can be resolved.";
const NO_IPV4: &str = concat!(
    "This computer has no IPv4 address, so it cannot search a network: connect it to one and give ",
    "it an address (by DHCP or by hand)."
);
const REASONS: &str = "No answer may be because";
const HINT: &str = "The active search also finds";

/// E03-REQ-101.2 to 101.4: where the first search asks, and an address left empty, before and after it.
#[test]
fn the_first_search_and_an_empty_address() {
    let _turn = speaking("en");
    for (target, asked) in [
        (None, "255.255.255.255"),
        (Some("127.0.0.160"), "127.0.0.160"),
        (Some("http://127.0.0.160:8080/"), "127.0.0.160"),
        (Some("255.255.255.255"), "255.255.255.255"),
        (Some(""), "255.255.255.255"),
    ] {
        for empty in [None, Some(""), Some("   "), Some("\u{a0}")] {
            let network = MadeUp::new();
            let line = Line {
                target,
                ..Line::default()
            };
            let mut on = starts(&network, line).unwrap();
            match empty {
                None => on.chooses(FIRST).unwrap(),
                Some(text) => {
                    on.chooses(ANOTHER).unwrap();
                    on.writes(text).unwrap();
                }
            }
            on.until_over().unwrap();
            let asked = [format!("discover {asked}")];
            assert_eq!(network.asked(), asked, "{target:?}, {empty:?}");
            assert_eq!(on.flows.started(), 0);

            // An address left empty searches there again, wherever the last search was.
            on.searches_at("127.0.0.161").unwrap();
            assert_eq!(network.asked(), ["discover 127.0.0.161"]);
            on.chooses(ANOTHER).unwrap();
            on.writes(empty.unwrap_or_default()).unwrap();
            on.until_over().unwrap();
            assert_eq!(network.asked(), asked, "{target:?}, {empty:?}, again");
        }
    }

    // `DEVICE` is not where it searches.
    let network = MadeUp::new();
    let line = Line {
        device: Some("127.0.0.170".to_owned()),
        ..Line::default()
    };
    let mut on = starts(&network, line).unwrap();
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_idle().unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 255.255.255.255"]);
}

/// E03-REQ-101.1, 104 to 104.2: which rows there are before a search, and after one, whatever it found;
/// and where "Search again" asks.
#[test]
fn the_other_searches_come_after_the_first() {
    let _turn = speaking("en");
    for found in [&[ap("10.9.0.20", "A")][..], &[]] {
        for recent in [&[][..], &[("10.1.0.1", "ubnt")]] {
            let network = MadeUp::new();
            network.finds(found);
            let mut on = starts(&network, Line::with(recent)).unwrap();
            let forgets = (!recent.is_empty()).then_some(FORGET);
            let rows = |ways: &[&str]| -> Vec<String> {
                let rows = [ANOTHER].into_iter().chain(ways.iter().copied());
                let rows = rows.chain(forgets).chain([PROGRAM]);
                rows.map(str::to_owned).collect()
            };
            assert_eq!(on.others(), rows(&[FIRST]));
            on.chooses(FIRST).unwrap();
            on.until_over().unwrap();
            assert_eq!(on.others(), rows(&[AGAIN, AT, ACTIVELY]));

            on.searches_at("127.0.0.161").unwrap();
            on.searches_actively("127.0.0.170", "80").unwrap();
            network.asked();
            on.chooses(AGAIN).unwrap();
            on.until_over().unwrap();
            assert_eq!(network.asked(), ["discover 127.0.0.161"]);
            assert_eq!(on.others(), rows(&[AGAIN, AT, ACTIVELY]));
        }
    }
}

/// E03-REQ-104.3 to 104.5: the box of a search at an address: its texts, what it starts with, and where
/// each form of a place asks.
#[test]
fn the_box_of_a_place() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    let mut on = starts(&network, Line::default()).unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    on.chooses(AT).unwrap();
    let text = on.joined();
    assert!(text.starts_with("Discovery"), "{text}");
    let its = concat!(
        "IP of the antenna (it gets there even with routers in between), a range such as 10.3.0.0/24 ",
        "(asked address by address, up to a /22) or the broadcast of one of your networks, for example ",
        "192.168.1.255, to search only there. Empty = all your networks:"
    );
    assert!(text.contains(its), "{text}");
    assert!(text.ends_with(" Search Back"), "{text}");
    assert_eq!(on.in_box("networks:"), "");
    network.asked();
    on.bench.press(ESC).unwrap();
    assert!(network.asked().is_empty());
    assert_eq!(on.focused(), AT);

    on.searches_at("127.0.0.161").unwrap();
    on.searches_actively("127.0.0.170", "80").unwrap();
    on.chooses(AT).unwrap();
    assert_eq!(on.in_box("networks:"), "127.0.0.161");
    on.bench.press(ESC).unwrap();
    network.asked();
    for (typed, asked) in [
        ("", "255.255.255.255"),
        ("  ", "255.255.255.255"),
        ("255.255.255.255", "255.255.255.255"),
        (" 127.0.0.160 ", "127.0.0.160"),
        ("127.0.0.160:443", "127.0.0.160"),
        ("https://127.0.0.160/x", "127.0.0.160"),
        ("127.0.0.160/30", "127.0.0.160/30"),
    ] {
        on.searches_at(typed).unwrap();
        assert_eq!(network.asked(), [format!("discover {asked}")], "{typed:?}");
        on.chooses(AT).unwrap();
        let starts = if asked == "255.255.255.255" {
            ""
        } else {
            asked
        };
        assert_eq!(on.in_box("networks:"), starts, "{typed:?}");
        on.bench.press(ESC).unwrap();
    }
}

/// E03-REQ-104.6, 104.8, 104.19: a place that is refused, in its box: the reason beside what was typed, at
/// once or when its name does not resolve; nothing asked, and the list behind as it was.
#[test]
fn a_place_that_is_refused_in_its_box() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    network.finds(&[ap("10.9.0.20", "A"), ap("10.9.0.21", "B")]);
    let mut on = starts(&network, Line::default()).unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    network.asked();
    on.clock.pass(125.0);
    on.chooses(AT).unwrap();
    for (typed, reason) in [
        (
            "10.0.0.0/8",
            concat!(
                "10.0.0.0/8 has 16777216 addresses: outside your networks discovery asks them one by one, ",
                "1024 at most (a /22). Search a smaller range."
            ),
        ),
        (
            "10.3.0.0/33",
            r#""10.3.0.0/33" is not a valid range (for example 10.3.0.0/24)."#,
        ),
        (
            "cnobody?.invalid",
            r#""cnobody" is not an IP or a name that can be resolved."#,
        ),
    ] {
        on.writes(typed).unwrap();
        on.bench.until_shown("! ", true).unwrap();
        let text = on.joined();
        assert!(text.contains(&format!("! {reason}")), "{typed}: {text}");
        assert_eq!(on.in_box("networks:"), typed);
        assert!(network.asked().is_empty(), "{typed}");
    }
    on.bench.press(ESC).unwrap();
    assert_eq!(
        on.heading().unwrap(),
        "Found on your network: 2 · 2 min ago"
    );
    assert_eq!(on.focused(), AT);
    on.chooses(AGAIN).unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 255.255.255.255"]);
    on.chooses(AT).unwrap();
    on.writes("nobody.invalid").unwrap();
    on.bench.until_shown("! ", true).unwrap();
    on.writes("127.0.0.160").unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 127.0.0.160"]);

    // Esc in the very turn in which its name is refused is of the search, and not of its box.
    let gate = Arc::<Gate>::default();
    let late = Name::Waits(Arc::clone(&gate), "no address");
    network.names("late.invalid", &[late]);
    on.chooses(AT).unwrap();
    on.writes("late.invalid").unwrap();
    patiently("the name", || {
        network.resolved().iter().any(|name| name == "late.invalid")
    })
    .unwrap();
    gate.opens();
    thread::sleep(Duration::from_millis(50)); // (its end is there)
    on.bench.press(ESC).unwrap();
    assert!(!on.has("! ") && !on.has("┌"), "{}", on.joined());
    assert_eq!(on.focused(), AT);
    assert!(on.bench.keys().contains("Esc exit"));
}

/// E03-REQ-104.7, 104.8, 104.17, 104.19: a place that is refused with no box: a notice; and the other
/// searches with that place if it was the first one, or everything as it was.
#[test]
fn a_place_that_is_refused_with_no_box() {
    let _turn = speaking("en");
    for (target, reason) in [
        ("10.0.0.0/8", "10.0.0.0/8 has 16777216 addresses"),
        ("nobody.invalid", NAMES),
    ] {
        for from in [FIRST, ANOTHER] {
            let network = MadeUp::new();
            let line = Line {
                target: Some(target),
                ..Line::with(&[("10.1.0.1", "ubnt")])
            };
            let mut on = starts(&network, line).unwrap();
            on.chooses(from).unwrap();
            if from == ANOTHER {
                on.writes("").unwrap();
            }
            on.bench.until_shown("Got it", true).unwrap();
            let text = on.joined();
            assert!(
                text.starts_with("Discovery") && text.contains(reason),
                "{text}"
            );
            on.bench.press(ENTER).unwrap();
            assert!(network.asked().is_empty());
            assert_eq!(on.heading(), None);
            assert_eq!(on.others(), [ANOTHER, AGAIN, AT, ACTIVELY, FORGET, PROGRAM]);
            assert_eq!(on.focused(), AGAIN);
            on.chooses(AT).unwrap();
            assert_eq!(on.in_box("networks:"), target);
            // (nobody was asked there: what an active search finds next is of its own place alone)
            on.bench.press(ESC).unwrap();
            on.searches_actively("127.0.0.160", "80").unwrap();
            assert_eq!(network.asked(), ["scan 80 127.0.0.160"]);
            assert_eq!(
                on.heading().unwrap(),
                "Found on 127.0.0.160: none · 0 s ago"
            );
            let nobody = "No airOS antenna answered on 127.0.0.160. No answer";
            assert!(on.joined().contains(nobody), "{}", on.joined());
        }
    }

    // A name that no longer resolves, once it was searched.
    let network = MadeUp::new();
    network.names("tower.invalid", &[Name::Is("127.0.0.160")]);
    network.finds(&[ap("10.9.0.20", "A")]);
    let mut on = starts(&network, Line::default()).unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    network.finds(&[ap("10.9.0.21", "B")]);
    on.searches_at("tower.invalid").unwrap();
    network.names("tower.invalid", &[]);
    network.asked();
    on.clock.pass(61.0);
    on.chooses(AGAIN).unwrap();
    on.bench.until_shown("Got it", true).unwrap();
    assert!(on.joined().contains(NAMES));
    on.bench.press(ENTER).unwrap();
    assert!(network.asked().is_empty());
    assert_eq!(
        on.heading().unwrap(),
        "Found on tower.invalid: 1 · 1 min ago"
    );
    assert_eq!(on.focused(), AGAIN);
}

/// E03-REQ-14, 101.5, 102.1, 102.2: a name that takes long, of each search: its progress with no box, the
/// colors and the help at once, and Esc too, after which nothing is asked; and another search at once, which
/// goes on as that name resolves, is whole. And Esc in a search that holds later, as a name that is looked at
/// again.
#[test]
fn esc_waits_for_no_name() {
    let _turn = speaking("en");
    for active in [false, true] {
        let network = MadeUp::new();
        let gate = Arc::<Gate>::default();
        let slow = Name::Waits(Arc::clone(&gate), "10.9.0.30");
        network.names("slow.invalid", &[slow]);
        let mut on = starts(&network, Line::default()).unwrap();
        on.chooses(FIRST).unwrap();
        on.until_over().unwrap();
        network.asked();
        let searches = |on: &mut Loop, place: &str| {
            on.chooses(if active { ACTIVELY } else { AT }).unwrap();
            on.writes(place).unwrap();
            if active {
                on.bench.presses(&[ENTER, ENTER]).unwrap();
            }
        };
        let stops = |on: &mut Loop| {
            let pressed = Instant::now();
            on.bench.press(ESC).unwrap();
            assert!(on.bench.keys().contains("Esc exit"));
            assert!(pressed.elapsed() < Duration::from_millis(500));
        };
        searches(&mut on, "slow.invalid");
        patiently("the name", || network.resolved() == ["slow.invalid"]).unwrap();
        on.clock.pass(1.0);
        on.bench.turn().unwrap();
        let shown = on.bench.shown();
        assert!(!shown.has("┌"), "{:#?}", shown.rows());
        let doing = if active {
            "Asking each address for its web…"
        } else {
            "3 s left"
        };
        assert!(shown.has(doing), "{:#?}", shown.rows());
        let before = shown.colors(0, 5);
        on.bench.press(KeyCode::Char('c')).unwrap();
        assert_ne!(on.bench.shown().colors(0, 5), before);
        on.bench.press(KeyCode::Char('?')).unwrap();
        assert!(on.has("Esc  stop"), "{:#?}", on.bench.shown().rows());
        on.bench.press(ESC).unwrap();
        assert!(on.bench.keys().contains("Esc stop"));
        stops(&mut on);

        // Another one at once, still under way as that name resolves.
        let ends = Arc::<Gate>::default();
        let waits = Arc::clone(&ends);
        network.will(move |asked| {
            asked.puts(&[ap("10.9.0.40", "Early")]);
            waits.waits();
            asked.puts(&[ap("10.9.0.41", "Whole")]);
            Ok(())
        });
        on.chooses(AT).unwrap();
        on.writes("10.9.0.40").unwrap();
        patiently("the other one", || {
            network.asked() == ["discover 10.9.0.40"]
        })
        .unwrap();
        gate.opens();
        thread::sleep(Duration::from_millis(50));
        on.bench.turn().unwrap();
        assert!(on.bench.keys().contains("Esc stop"));
        assert!(network.asked().is_empty());
        ends.opens();
        on.until_over().unwrap();
        let whole = |on: &Loop| {
            assert_eq!(on.heading().unwrap(), "Found on 10.9.0.40: 2 · 0 s ago");
            assert!(on.has("Early") && on.has("Whole"));
        };
        whole(&on);
        assert!(network.asked().is_empty());

        // One whose name resolves at once, and that holds later, with no look at its stop.
        network.names("later.invalid", &[Name::Is("10.9.0.30")]);
        let (late, over) = (Arc::<Gate>::default(), Arc::<Gate>::default());
        let (waits, says) = (Arc::clone(&late), Arc::clone(&over));
        network.will(move |asked| {
            waits.waits();
            asked.puts(&[if active {
                web("10.9.0.30")
            } else {
                ap("10.9.0.30", "Late")
            }]);
            says.opens();
            Ok(())
        });
        searches(&mut on, "later.invalid");
        patiently("the search", || !network.asked().is_empty()).unwrap();
        stops(&mut on);
        late.opens();
        over.waits();
        thread::sleep(Duration::from_millis(50)); // (its end)
        on.bench.turn().unwrap();
        whole(&on);
        assert!(!on.has("10.9.0.30"));
    }
}

/// E03-REQ-101, 101.6, 101.7, 101.19: the progress of a search, in the place of the group, whole and in
/// sight, for its 3 s, and the rest of the list as it was, with no focus in it.
#[test]
fn a_search_shows_its_seconds() {
    let recent: Vec<(String, String)> = (1..=10)
        .map(|i| (format!("10.1.0.{i}"), "ubnt".to_owned()))
        .collect();
    each(|case| {
        for count in [0, 10] {
            let network = MadeUp::new();
            let gate = Arc::<Gate>::default();
            let slow = Name::Waits(Arc::clone(&gate), "10.9.0.30");
            network.names("tower", &[slow, Name::Is("10.9.0.30")]);
            network.will(|asked| {
                asked.clock.sleep(3.0, asked.stop);
                Ok(())
            });
            let line = Line {
                target: Some("tower"),
                recent: recent[..count].to_vec(),
                ..Line::default()
            };
            let mut on = starts(&network, line.of(case)).unwrap();
            on.bench.press(KeyCode::End).unwrap();
            on.bench.press(KeyCode::Up).unwrap();
            if count > 0 {
                on.bench.press(KeyCode::Up).unwrap();
            }
            on.bench.press(ENTER).unwrap();
            let (text, title) = (
                spoken(
                    case,
                    "Looking for Ubiquiti antennas on tower (about 3 s)…",
                    "Buscando antenas Ubiquiti en tower (unos 3 s)…",
                ),
                spoken(case, "─ Discovery ─", "─ Descubrimiento ─"),
            );
            let left = |n: u8| spoken(case, &format!("{n} s left"), &format!("faltan {n} s"));
            let whole = |on: &Loop, n: u8| {
                let shown = on.bench.checked();
                assert!(on.joined().contains(&text), "{case:?}: {:#?}", shown.rows());
                let (heading, seconds) = (shown.find(&title), shown.find(&left(n)));
                let (heading, seconds) = (heading.unwrap(), seconds.unwrap());
                assert!(heading.1 < seconds.1);
                assert_eq!(focused(&shown), "", "{case:?}");
                let stop = spoken(case, "Esc stop", "Esc detener");
                assert!(on.bench.keys().contains(&stop), "{}", on.bench.keys());
                for other in ["Enter", "Intro", "↑↓"] {
                    assert!(!on.bench.keys().contains(other), "{}", on.bench.keys());
                }
            };
            whole(&on, 3);
            on.clock.pass(2.0);
            on.bench.turn().unwrap();
            whole(&on, 3); // (until it asks)
            gate.opens();
            patiently("the search", || on.clock.sleeps() > 0).unwrap();
            on.bench.turn().unwrap();
            for n in [3, 2, 1] {
                // (each one until the next one is whole)
                for _ in 0..2 {
                    whole(&on, n);
                    on.clock.pass(0.5);
                    on.bench.turn().unwrap();
                }
            }
            let over = spoken(case, "Esc exit", "Esc salir");
            on.bench
                .until("its end", |bench| bench.keys().contains(&over))
                .unwrap();
            assert_eq!(network.asked(), ["discover tower"]);
        }
    });
}

/// E03-REQ-102, 102.2, 102.3: Esc keeps what answered, in the first search and in others, whose place is
/// then the last one; with nobody, or no antenna among them, the list, its places, its ports and its focus
/// are as before.
#[test]
fn esc_keeps_what_answered() {
    let _turn = speaking("en");
    let (a, b) = (ap("10.9.0.20", "First"), ap("10.9.0.21", "Second"));
    let network = MadeUp::new();
    let mut on = starts(&network, Line::default()).unwrap();
    let first = on.others();
    // Nobody, nor with a device that is no antenna: from its row, and from an empty address.
    for answers in [&[][..], &[unifi("10.9.0.50")]] {
        for from in [FIRST, ANOTHER] {
            network.finds_and_waits(answers);
            let sleeps = on.clock.sleeps();
            on.chooses(from).unwrap();
            if from == ANOTHER {
                on.writes("").unwrap();
            }
            patiently("its answers", || on.clock.sleeps() > sleeps).unwrap();
            on.bench.press(ESC).unwrap();
            assert_eq!(on.heading(), None);
            assert_eq!(on.others(), first);
            assert_eq!(on.focused(), from);
        }
    }
    let stopped = |on: &mut Loop, sleeps: usize| {
        patiently("its answers", || on.clock.sleeps() > sleeps).unwrap();
        on.bench.press(ESC).unwrap();
    };
    // One, in the first search.
    network.finds_and_waits(std::slice::from_ref(&a));
    let sleeps = on.clock.sleeps();
    on.chooses(FIRST).unwrap();
    stopped(&mut on, sleeps);
    assert_eq!(on.heading().unwrap(), "Found on your network: 1 · 0 s ago");
    assert!(on.focused().contains("First"));
    assert_eq!(on.others(), [ANOTHER, AGAIN, AT, ACTIVELY, PROGRAM]);
    // And at another place, which "Search again" searches whole.
    network.finds_and_waits(std::slice::from_ref(&a));
    let sleeps = on.clock.sleeps();
    on.chooses(AT).unwrap();
    on.writes("127.0.0.161").unwrap();
    stopped(&mut on, sleeps);
    network.asked();
    network.finds(&[a.clone(), b.clone()]);
    on.chooses(AGAIN).unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 127.0.0.161"]);
    assert_eq!(on.heading().unwrap(), "Found on 127.0.0.161: 2 · 0 s ago");

    // Nobody, with something found before: again, at another place, and actively.
    on.clock.pass(300.0);
    on.bench.turn().unwrap();
    for from in [AGAIN, AT, ACTIVELY] {
        network.finds_and_waits(&[]);
        let sleeps = on.clock.sleeps();
        on.chooses(from).unwrap();
        if from != AGAIN {
            on.writes("10.9.0.77").unwrap();
        }
        if from == ACTIVELY {
            on.writes("8080").unwrap();
            on.bench.press(ENTER).unwrap();
        }
        stopped(&mut on, sleeps);
        assert_eq!(on.heading().unwrap(), "Found on 127.0.0.161: 2 · 5 min ago");
        assert_eq!(on.focused(), from);
    }
    on.chooses(ACTIVELY).unwrap();
    assert_eq!(on.field("Where"), "127.0.0.161");
    assert_eq!(on.field("Ports"), "443, 80");
    on.bench.press(ESC).unwrap();
    network.asked();
    on.chooses(AGAIN).unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 127.0.0.161"]);
    // With nobody found, the hint of the active search is still there after one that was stopped.
    let hint = "The active search also finds antennas with discovery off";
    assert!(on.joined().contains(hint));
    network.finds_and_waits(&[]);
    let sleeps = on.clock.sleeps();
    on.chooses(ACTIVELY).unwrap();
    on.bench.presses(&[ENTER, ENTER, ENTER]).unwrap();
    stopped(&mut on, sleeps);
    assert!(on.joined().contains(hint));
}

/// From now on, a panic is reported in `data`, and told as any test's: the hook is one for the process,
/// where each test has its turn (`speaking`).
fn reporting(data: &DataDir) {
    let _ = std::panic::take_hook();
    let told = std::panic::take_hook();
    panic::install(data.clone());
    let reports = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        reports(info);
        told(info);
    }));
}

/// E03-REQ-102.4: a search that fails, and one that panics, with nothing found and with a device: its
/// notice, what was found, and the keys that go on.
#[test]
fn a_search_that_goes_wrong_is_told() {
    let _turn = speaking("en");
    let a = ap("10.9.0.20", "First");
    for active in [false, true] {
        for panics in [false, true] {
            for finds in [false, true] {
                let network = MadeUp::new();
                let mut on = starts(&network, Line::default()).unwrap();
                reporting(&on.bench.data);
                on.chooses(FIRST).unwrap();
                on.until_over().unwrap();
                let device = if active { web("10.9.0.20") } else { a.clone() };
                network.will(move |asked| {
                    if finds {
                        asked.puts(&[device]);
                    }
                    assert!(!panics, "made-up trouble of a search");
                    Err(Error::Io {
                        message: "made-up socket".to_owned(),
                        error: Transport::Timeout,
                    })
                });
                on.chooses(if active { ACTIVELY } else { AGAIN }).unwrap();
                if active {
                    on.bench.presses(&[ENTER, ENTER, ENTER]).unwrap();
                }
                on.bench.until_shown("Got it", true).unwrap();
                let text = on.joined();
                let report = on.bench.data.path().join("last-error.txt");
                if panics {
                    assert!(text.starts_with("Unexpected error"), "{text}");
                    assert!(text.contains("last-error.txt"), "{text}");
                    let report = std::fs::read_to_string(&report).unwrap();
                    assert!(report.contains("made-up trouble of a search"));
                } else {
                    assert!(text.starts_with("Error"), "{text}");
                    assert!(text.contains("made-up socket"), "{text}");
                    assert!(!report.exists());
                }
                on.bench.press(ENTER).unwrap();
                assert!(!on.has("Got it"));
                let count = if finds { "1" } else { "none" };
                let heading = on.heading().unwrap();
                assert!(heading.contains(&format!(": {count} · ")), "{heading}");
                assert_eq!(on.has("10.9.0.20"), finds);
                on.bench.press(KeyCode::End).unwrap();
                assert_eq!(on.focused(), PROGRAM);
            }
        }
    }
}

/// E03-REQ-103 to 103.4: during a search, no key but Esc, `?`, `c` and Ctrl+C does anything, nor once it
/// ends; those pressed before its end was drawn go away; and Ctrl+C leaves at once.
#[test]
fn only_some_keys_act_during_a_search() {
    let _turn = speaking("en");
    let a = ap("10.9.0.20", "First");
    for active in [false, true] {
        let network = MadeUp::new();
        let mut on = starts(&network, Line::with(&[("10.1.0.1", "ubnt")])).unwrap();
        on.chooses(FIRST).unwrap();
        on.until_over().unwrap();
        network.asked();
        let gate = Arc::<Gate>::default();
        let opens = Arc::clone(&gate);
        network.names("slow", &[Name::Waits(opens, "10.9.0.20")]);
        network.finds(&[if active { web("10.9.0.20") } else { a.clone() }]);
        on.chooses(if active { ACTIVELY } else { AT }).unwrap();
        on.writes("slow").unwrap();
        if active {
            on.bench.presses(&[ENTER, ENTER]).unwrap();
        }
        patiently("the name", || network.resolved() == ["slow"]).unwrap();
        on.bench.turn().unwrap();
        let before = on.bench.shown().rows();
        on.bench.drawn();
        for code in [
            ENTER,
            DOWN,
            KeyCode::Up,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Tab,
            KeyCode::End,
            KeyCode::PageDown,
            KeyCode::Char('x'),
            KeyCode::Char('q'),
            KeyCode::Char(' '),
        ] {
            on.bench.press(code).unwrap();
        }
        assert_eq!(on.bench.shown().rows(), before);
        assert_eq!(on.bench.drawn(), 0);
        assert_eq!(on.flows.started(), 0);

        // Its end, with keys in the same turn and after it: they are not for the list.
        gate.opens();
        let asked = if active {
            "scan 443,80 10.9.0.20"
        } else {
            "discover slow"
        };
        let mut asks = Vec::new();
        patiently("the search", || {
            asks.extend(network.asked());
            !asks.is_empty()
        })
        .unwrap();
        assert_eq!(asks, [asked]);
        thread::sleep(Duration::from_millis(50)); // (its end is there)
        for code in [ENTER, ENTER, ESC, DOWN, KeyCode::Char('x')] {
            on.bench.window.keys.push_back(Event::Key(key(code)));
        }
        assert_eq!(on.bench.turn().unwrap(), None);
        assert!(on.bench.window.keys.is_empty());
        let rows = on.bench.shown().rows();
        assert!(on.focused().starts_with("10.9.0.20"), "{active}: {rows:#?}");
        assert!(on.bench.keys().contains("Esc exit"));

        // And after Esc, another one that was pressed with it does not leave.
        network.finds_and_waits(&[]);
        let sleeps = on.clock.sleeps();
        on.chooses(AGAIN).unwrap();
        patiently("the search", || on.clock.sleeps() > sleeps).unwrap();
        network.asked();
        for code in [ESC, ESC, ENTER] {
            on.bench.window.keys.push_back(Event::Key(key(code)));
        }
        assert_eq!(on.bench.turn().unwrap(), None);
        assert!(on.bench.window.keys.is_empty());
        assert_eq!(on.focused(), AGAIN);

        // The help stays open as the search goes on, and as it ends.
        let gate = Arc::<Gate>::default();
        let waits = Arc::clone(&gate);
        network.will(move |asked| {
            waits.waits();
            asked.puts(&[ap("10.9.0.21", "Second")]);
            Ok(())
        });
        on.chooses(AGAIN).unwrap();
        on.bench.press(KeyCode::Char('?')).unwrap();
        patiently("the search", || !network.asked().is_empty()).unwrap();
        on.bench.turn().unwrap();
        on.bench.drawn();
        gate.opens();
        // (what is drawn is its end: no time goes by)
        on.bench
            .until("its end", |bench| bench.window.drawings > 0)
            .unwrap();
        assert!(on.has("─ Help ─") && on.bench.keys().contains("Esc back"));
        on.bench.press(ESC).unwrap();
        assert!(!on.has("─ Help ─") && on.bench.keys().contains("Esc exit"));
        assert!(on.heading().unwrap().ends_with(": 1 · 0 s ago"));
        assert!(on.focused().contains("Second"), "{}", on.focused());

        network.finds_and_waits(&[]);
        on.chooses(AGAIN).unwrap();
        on.bench.press(KeyCode::Char('?')).unwrap();
        on.bench.press(ESC).unwrap();
        assert!(on.bench.keys().contains("Esc stop"));
        let control = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        let over = on.bench.hears(Event::Key(control)).unwrap();
        assert_eq!(over, Some(Over::Left));
    }
}

/// E03-REQ-105, 105.1: whether this computer has an address is looked at again as a search ends: for its own
/// place, and after an active one, for the last place of a search that was not.
#[test]
fn an_address_that_goes_away() {
    let _turn = speaking("en");
    let says = |on: &Loop, alone: bool| {
        let text = on.joined();
        assert!(text.contains("No airOS antenna answered on "), "{text}");
        assert_eq!(text.contains(NO_IPV4), alone, "{text}");
        assert_eq!(text.contains(REASONS), !alone, "{text}");
        assert!(!text.contains(HINT), "{text}");
    };
    // While a search runs.
    let network = MadeUp::new();
    let its = Arc::clone(&network);
    network.will(move |_| {
        its.has(&[]);
        Ok(())
    });
    let mut on = starts(&network, Line::default()).unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    assert_eq!(network.asked(), ["discover 255.255.255.255"]);
    says(&on, true);

    // Before an active search of loopback, which this computer can always ask.
    for (last, alone) in [("10.9.0.20", true), ("127.0.0.161", false)] {
        let network = MadeUp::new();
        let line = Line {
            target: Some(last),
            ..Line::default()
        };
        let mut on = starts(&network, line).unwrap();
        on.chooses(FIRST).unwrap();
        on.until_over().unwrap();
        assert!(on.joined().contains(REASONS));
        network.has(&[]);
        network.asked();
        on.searches_actively("127.0.0.170", "80").unwrap();
        assert_eq!(network.asked(), ["scan 80 127.0.0.170"]);
        says(&on, alone);
        // (and a search there is of its own place, whatever the last one was)
        on.searches_at("127.0.0.170").unwrap();
        let text = on.joined();
        assert!(text.contains(REASONS) && !text.contains(NO_IPV4), "{text}");
    }
}

/// E03-REQ-104.9 to 104.11: the active search's form: its fields and their help, what each one starts with
/// after each search, and where it asks.
#[test]
fn the_form_of_the_active_search() {
    let _turn = speaking("en");
    for (ports, first) in [(vec![443, 80], "443, 80"), (vec![8443], "8443")] {
        let network = MadeUp::new();
        let line = Line {
            ports,
            ..Line::default()
        };
        let mut on = starts(&network, line).unwrap();
        on.chooses(FIRST).unwrap();
        on.until_over().unwrap();
        let has = |on: &mut Loop, place: &str, ports: &str| {
            on.chooses(ACTIVELY).unwrap();
            assert_eq!(on.field("Where"), place);
            assert_eq!(on.field("Ports"), ports);
        };
        has(&mut on, "", first);
        let text = on.joined();
        assert!(
            text.contains("Where to search, address by address:"),
            "{text}"
        );
        assert!(
            text.starts_with("Active search ") && text.contains(" Search Back "),
            "{text}"
        );
        on.bench.press(DOWN).unwrap();
        let text = on.joined();
        assert!(text.contains("Ports of the web to ask (443 and 80 are its usual ones):"));
        on.bench.press(ESC).unwrap();
        assert_eq!(on.focused(), ACTIVELY);

        on.searches_at("127.0.0.161").unwrap();
        has(&mut on, "127.0.0.161", first);
        on.bench.press(ESC).unwrap();
        network.asked();
        on.searches_actively("127.0.0.160", "80, 8080").unwrap();
        assert_eq!(network.asked(), ["scan 80,8080 127.0.0.160"]);
        has(&mut on, "127.0.0.160", "80, 8080");
        on.bench.press(ESC).unwrap();
        on.searches_at("127.0.0.161").unwrap();
        has(&mut on, "127.0.0.161", "80, 8080");
        on.bench.press(ESC).unwrap();
        network.asked();
        for (typed, asked) in [
            ("  ", "scan 80,8080 10.9.0.1-10.9.0.254"),
            ("https://127.0.0.160/x", "scan 80,8080 127.0.0.160"),
        ] {
            on.searches_actively(typed, "80, 8080").unwrap();
            assert_eq!(network.asked(), [asked]);
        }
    }
}

/// E03-REQ-104.8, 104.12: what is wrong in the active search's form, each reason beside its field, at once
/// but for a name; both texts as they were typed, and nothing asked.
#[test]
fn what_is_wrong_in_the_active_form() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    let mut on = starts(&network, Line::default()).unwrap();
    on.chooses(FIRST).unwrap();
    on.until_over().unwrap();
    network.asked();
    let not_ports = |ports: &str| {
        format!("\"{ports}\" are not ports: numbers from 1 to 65535, separated by commas.")
    };
    let too_big = concat!(
        "10.0.0.0/8 has 16777216 addresses: the active search asks them one by one, 1024 at most (a ",
        "/22). Search a smaller range."
    );
    let name = r#""cnobody.invalid" is not an IP or a name that can be resolved."#;
    for (place, ports, reasons) in [
        ("10.9.0.20", "", vec![not_ports("")]),
        ("10.9.0.20", "0", vec![not_ports("0")]),
        ("10.9.0.20", "80,x", vec![not_ports("80,x")]),
        ("10.9.0.20", "65536", vec![not_ports("65536")]),
        ("10.0.0.0/8", "80", vec![too_big.to_owned()]),
        ("cnobody.invalid", "80", vec![name.to_owned()]),
        ("10.0.0.0/8", "0", vec![too_big.to_owned(), not_ports("0")]),
    ] {
        on.chooses(ACTIVELY).unwrap();
        on.writes(place).unwrap();
        on.writes(ports).unwrap();
        on.bench.press(ENTER).unwrap();
        on.bench.until_shown("! ", true).unwrap();
        let text = on.joined();
        let rows = on.bench.shown().rows();
        let starts = |text: &str| {
            rows.iter()
                .position(|row| row.trim_start().starts_with(text))
        };
        for reason in reasons {
            assert!(text.contains(&format!("! {reason}")), "{place}: {text}");
            // (under its own field)
            let its = starts(&format!("! {}", &reason[..8])).unwrap();
            assert!(its > starts("Where").unwrap(), "{rows:#?}");
            let is_of_ports = reason.contains("are not ports");
            assert_eq!(its > starts("Ports").unwrap(), is_of_ports, "{rows:#?}");
        }
        assert!(on.field("Where").starts_with(place), "{text}");
        assert!(on.field("Ports").starts_with(ports), "{text}");
        on.bench.press(ESC).unwrap();
        assert!(network.asked().is_empty(), "{place}, {ports}");
        assert_eq!(on.focused(), ACTIVELY);
        assert_eq!(
            on.heading().unwrap(),
            "Found on your network: none · 0 s ago"
        );
    }
}

/// E03-REQ-101.7, 104.13, 104.18: the progress of the active search, before it asks and in each round, over
/// its meter, whole and in sight.
#[test]
fn the_active_search_shows_its_rounds() {
    each(|case| {
        let network = MadeUp::new();
        let gate = Arc::<Gate>::default();
        let slow = Name::Waits(Arc::clone(&gate), "10.9.0.33");
        network.names("tower", &[slow]);
        let (says, told) = std::sync::mpsc::channel::<(usize, usize, bool)>();
        network.finds(&[]);
        network.will(move |asked| {
            for (done, of, again) in told {
                (asked.progress)(done, of, again);
            }
            Ok(())
        });
        let recent = (1..=10).map(|i| (format!("10.1.0.{i}"), "ubnt".to_owned()));
        let line = Line {
            recent: recent.collect(),
            ..Line::default()
        };
        let mut on = starts(&network, line.of(case)).unwrap();
        let goes = |on: &mut Loop, up: usize| {
            on.bench.press(KeyCode::End).unwrap();
            on.bench.presses(&vec![KeyCode::Up; up]).unwrap();
            on.bench.press(ENTER).unwrap();
        };
        goes(&mut on, 2);
        let over = spoken(case, "Esc exit", "Esc salir");
        let ends = |on: &mut Loop| {
            let is_over = |bench: &stage::Bench| bench.keys().contains(&over);
            on.bench.until("its end", is_over).unwrap();
        };
        ends(&mut on);
        goes(&mut on, 2);
        on.writes("tower").unwrap();
        on.bench.presses(&[ENTER, ENTER]).unwrap();
        let whole = |on: &Loop, english: &str, spanish: &str| -> Option<String> {
            let shown = on.bench.checked();
            let text = spoken(case, english, spanish);
            assert!(on.joined().contains(&text), "{text}: {:#?}", shown.rows());
            let title = spoken(case, "─ Active search ─", "─ Búsqueda activa ─");
            assert!(shown.has(&title), "{:#?}", shown.rows());
            assert_eq!(focused(&shown), "");
            // (its meter, and not the mark of the list's scroll alone)
            let rows = shown.rows();
            let meter = |row: &String| row.find(['░', '█']).is_some_and(|at| at < 5);
            rows.into_iter().find(meter)
        };
        let first = [
            "Asking each address for its web…",
            "Preguntando a cada dirección por su web…",
        ];
        assert_eq!(whole(&on, first[0], first[1]), None);
        gate.opens();
        for (of, again) in [(8, false), (3, true)] {
            for done in 0..=of {
                says.send((done, of, again)).unwrap();
                let texts = if again {
                    [
                        format!(
                            "Asking again the {of} addresses that did not answer: {done} done…"
                        ),
                        format!(
                            "Preguntando otra vez a las {of} direcciones que no respondieron: {done} hechas…"
                        ),
                    ]
                } else {
                    [
                        format!("Asking {of} addresses for their web: {done} done…"),
                        format!("Preguntando a {of} direcciones por su web: {done} hechas…"),
                    ]
                };
                let text = spoken(case, &texts[0], &texts[1]);
                let until = Instant::now() + Duration::from_secs(20);
                while !on.joined().contains(&text) && Instant::now() < until {
                    on.bench.turn().unwrap();
                    thread::sleep(Duration::from_millis(1));
                }
                let meter = whole(&on, &texts[0], &texts[1]).unwrap();
                let meter = meter.split(' ').find(|part| part.contains(['█', '░']));
                let meter = meter.unwrap_or_default();
                let full = meter.matches('█').count();
                let all = full + meter.matches('░').count();
                assert!((full * of).abs_diff(all * done) <= of, "{full} of {all}");
            }
        }
        drop(says);
        ends(&mut on);
    });
}

/// E03-REQ-104.15, 104.16: what is told as an active search ends, or is stopped: the networks left out, in
/// one notice; and nothing where there is nothing to tell.
#[test]
fn the_notes_of_an_active_search() {
    let _turn = speaking("en");
    let note = "Your network 10.8.0.0/20 (4096 addresses) is left out:";
    for (addresses, asked, told) in [
        (
            &["10.9.0.9/24", "10.8.0.9/20"][..],
            "10.9.0.1-10.9.0.254",
            true,
        ),
        (&["10.8.0.9/20"], "", true),
        (&["10.9.0.9/24"], "10.9.0.1-10.9.0.254", false),
    ] {
        for stopped in [false, true] {
            let network = MadeUp::new();
            network.has(addresses);
            network.finds(&[ap("10.9.0.20", "First")]);
            let mut on = starts(&network, Line::default()).unwrap();
            on.chooses(FIRST).unwrap();
            on.until_over().unwrap();
            network.asked();
            if stopped {
                network.finds_and_waits(&[]);
            }
            let sleeps = on.clock.sleeps();
            on.chooses(ACTIVELY).unwrap();
            on.bench.presses(&[ENTER, ENTER, ENTER]).unwrap();
            if stopped {
                patiently("it", || on.clock.sleeps() > sleeps).unwrap();
                on.bench.press(ESC).unwrap();
            } else {
                on.until_over().unwrap();
            }
            assert_eq!(network.asked(), [format!("scan 443,80 {asked}")]);
            assert_eq!(on.has("Got it"), told, "{addresses:?}, {stopped}");
            if told {
                let text = on.joined();
                assert!(
                    text.starts_with("Active search") && text.contains(note),
                    "{text}"
                );
                on.bench.press(ENTER).unwrap();
                assert!(!on.has("Got it"));
            }
            assert!(on.has("First"));
        }
    }
}

/// E03-REQ-78, 104.3, 104.9, 142, 143: the box of a place, the form of the active search with the help of each
/// field, and the help while a search runs, whole at each size and in both languages.
#[test]
fn the_boxes_in_each_window() {
    const PLACE: &str = concat!(
        "IP of the antenna (it gets there even with routers in between), a range such as 10.3.0.0/24 ",
        "(asked address by address, up to a /22) or the broadcast of one of your networks, for example ",
        "192.168.1.255, to search only there. Empty = all your networks:"
    );
    const WHERE: &str = concat!(
        "Where to search, address by address: a range such as 10.3.0.0/24 (a /22 at most), an IP, or ",
        "empty = your networks. It asks each address for its web, without a user or a password, and on ",
        "your networks it also gets each device's MAC with ARP:"
    );
    const PORTS: &str = "Ports of the web to ask (443 and 80 are its usual ones):";
    each(|case| {
        let bare = |text: &str| -> String { text.split_whitespace().collect() };
        let has = |on: &Loop, texts: &[&str]| {
            on.bench.checked();
            let all = bare(&on.joined());
            for text in texts {
                let text = tr(text, &[]);
                assert!(
                    all.contains(&bare(&text)),
                    "{case:?}: {text}\nis not in {all}"
                );
            }
        };
        let network = MadeUp::new();
        let mut on = starts(&network, Line::default().of(case)).unwrap();
        on.chooses(&spoken(case, "Search for antennas", "Buscar antenas"))
            .unwrap();
        on.bench
            .until("its end", |bench| {
                !bench.shown().has(" s left") && !bench.shown().has("faltan ")
            })
            .unwrap();
        let (at, actively) = (
            spoken(case, "Search at an address", "Buscar en una dirección"),
            spoken(case, "Active search: ", "Búsqueda activa: "),
        );
        on.chooses(&at).unwrap();
        has(&on, &["Discovery", PLACE, "Search", "Back"]);
        on.bench.press(ESC).unwrap();
        on.chooses(&actively).unwrap();
        has(
            &on,
            &["Active search", "Where", "Ports", WHERE, "Search", "Back"],
        );
        on.bench.press(DOWN).unwrap();
        has(&on, &["Where", "Ports", PORTS, "Search", "Back"]);
        on.bench.press(ESC).unwrap();

        network.finds_and_waits(&[]);
        on.chooses(&at).unwrap();
        on.writes("127.0.0.160").unwrap();
        on.bench.press(KeyCode::Char('?')).unwrap();
        has(
            &on,
            &["The address and the user are remembered, never the password."],
        );
        let stop = spoken(case, "Esc  stop", "Esc  detener");
        assert!(on.has(&stop), "{:#?}", on.bench.shown().rows());
        on.bench.presses(&[ESC, ESC]).unwrap();
        assert!(
            on.bench
                .keys()
                .contains(&spoken(case, "Esc exit", "Esc salir"))
        );
    });
}

// -- on this computer ----------------------------------------------------------------------------

/// This computer, but for its addresses, which are `10.9.0.9` where there are none.
struct Real;

impl Network for Real {
    fn interfaces(&self) -> Option<Vec<Interface>> {
        Some(vec![interface("eth0", "10.9.0.9/24")])
    }
}

/// Answers discovery at that address with what `says` gives for each datagram; how many it got.
fn answers(
    at: &str,
    says: impl Fn(usize) -> Option<Vec<u8>> + Send + 'static,
) -> R<Arc<AtomicUsize>> {
    let socket = told(UdpSocket::bind((at, 10001)))?;
    let got = Arc::<AtomicUsize>::default();
    let count = Arc::clone(&got);
    thread::spawn(move || {
        let mut buffer = [0; 64];
        while let Ok((_, from)) = socket.recv_from(&mut buffer) {
            let n = count.fetch_add(1, Ordering::SeqCst);
            if let Some(answer) = says(n) {
                let _ = socket.send_to(&answer, from);
            }
        }
    });
    Ok(got)
}

/// The program on this computer.
fn at_home(line: Line) -> R<Loop> {
    let mut on = Line {
        network: Arc::new(Real),
        agent: concat!("airos-tui/", env!("CARGO_PKG_VERSION")).to_owned(),
        ..line
    }
    .scripted("searching-real")?;
    on.bench.turn()?;
    Ok(on)
}

/// E03-REQ-14, 102, 102.2: two devices, one that answers at once and one later: Esc between both keeps the
/// first one, and nothing leaves in the next 3 s; and then "Search again" finds both.
#[test]
fn esc_ends_the_datagrams() {
    if outside("esc_ends_the_datagrams").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let packet = |ip: &'static str, name: &'static str| {
        let of = Announces::AP;
        Announces { ip, name, ..of }.packet()
    };
    let (first, second) = (
        packet("127.0.0.161", "First"),
        packet("127.0.0.162", "Second"),
    );
    let near = answers("127.0.0.161", move |_| Some(first.clone())).unwrap();
    // (it answers from its second search on)
    let far = answers("127.0.0.162", move |n| (n >= 2).then(|| second.clone())).unwrap();
    let mut on = at_home(Line {
        target: Some("127.0.0.160/30"),
        ..Line::default()
    })
    .unwrap();
    on.chooses(FIRST).unwrap();
    // (each address is asked twice in 2.4 s: once, by its middle)
    on.passes("the first ones", |_| {
        near.load(Ordering::SeqCst) == 1 && far.load(Ordering::SeqCst) == 1
    })
    .unwrap();
    thread::sleep(Duration::from_millis(300)); // (its answer)
    on.bench.press(ESC).unwrap();
    assert!(
        on.has("First") && !on.has("Second"),
        "{:#?}",
        on.bench.shown().rows()
    );
    assert!(
        on.heading()
            .unwrap()
            .starts_with("Found on 127.0.0.160/30: 1 · ")
    );
    let before = (near.load(Ordering::SeqCst), far.load(Ordering::SeqCst));
    for _ in 0..30 {
        on.clock.pass(0.1);
        on.bench.turn().unwrap();
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        (near.load(Ordering::SeqCst), far.load(Ordering::SeqCst)),
        before
    );
    on.chooses(AGAIN).unwrap();
    on.passes_over().unwrap();
    assert!(
        on.heading()
            .unwrap()
            .starts_with("Found on 127.0.0.160/30: 2 · ")
    );
}

/// An antenna's web, airOS 8, before any login.
fn info() -> Vec<u8> {
    let info = r#"{"product_name": "NanoBeam 5AC"}"#;
    page(
        200,
        "Server: Ubiquiti\r\nContent-Type: application/json\r\n",
        info,
    )
}

/// E03-REQ-102, 102.1, 102.2: the active search of a /24 where one web answers and the others hold their
/// connection: Esc keeps that one, with the device of before, and opens nothing more; and the next one, in the
/// very next keys, asks each address once.
#[test]
fn esc_ends_the_connections() {
    if outside("esc_ends_the_connections").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    let opened = Arc::<Mutex<Vec<String>>>::default();
    let log = Arc::clone(&opened);
    // (from then on, every address answers)
    let all = Arc::<AtomicBool>::default();
    let all_answer = Arc::clone(&all);
    thread::spawn(move || {
        for mut client in listener.incoming().flatten() {
            let Ok(at) = client.local_addr() else {
                continue;
            };
            locked(&log).push(at.ip().to_string());
            let answers = at.ip().to_string() == "127.0.0.1" || all_answer.load(Ordering::SeqCst);
            thread::spawn(move || {
                let mut asked = [0; 2048];
                let _ = client.read(&mut asked);
                if answers {
                    let _ = client.write_all(&info());
                } else {
                    thread::sleep(Duration::from_secs(60));
                }
            });
        }
    });
    let packet = Announces {
        ip: "127.0.0.161",
        name: "Before",
        ..Announces::AP
    }
    .packet();
    answers("127.0.0.161", move |_| Some(packet.clone())).unwrap();
    let mut on = at_home(Line {
        target: Some("127.0.0.161"),
        ..Line::default()
    })
    .unwrap();
    on.chooses(FIRST).unwrap();
    on.passes_over().unwrap();
    on.chooses(ACTIVELY).unwrap();
    on.writes("127.0.0.0/24").unwrap();
    on.writes("8080").unwrap();
    on.bench.press(ENTER).unwrap();
    on.passes("some of them", |_| locked(&opened).len() >= 20)
        .unwrap();
    thread::sleep(Duration::from_millis(500)); // (the answer of the first one)
    let pressed = Instant::now();
    on.bench.press(ESC).unwrap();
    assert!(pressed.elapsed() < Duration::from_millis(500));
    assert!(on.bench.keys().contains("Esc exit"));
    let there = on.heading().unwrap_or_default();
    assert!(
        there.starts_with("Found on 127.0.0.161, 127.0.0.0/24: 2 · "),
        "{there}"
    );
    assert!(on.has("NanoBeam 5AC") && on.has("Before"));
    let before = locked(&opened).len();
    all.store(true, Ordering::SeqCst);
    on.chooses(ACTIVELY).unwrap();
    on.bench.presses(&[ENTER, ENTER, ENTER]).unwrap();
    on.passes_over().unwrap();
    let there = on.heading().unwrap_or_default();
    assert!(there.contains(": 254 · "), "{there}");
    let mut asked = locked(&opened).split_off(before);
    let count = asked.len();
    asked.sort();
    asked.dedup();
    assert_eq!(asked.len(), 254);
    // (and one that the first search was opening as it was stopped)
    assert!(count <= 255, "{count}");
}

/// E03-REQ-105 to 105.4: with loopback alone: `NO_IPV4` at once, and nothing sent, but for a place of
/// loopback; and once an address arrives, a search.
#[test]
fn a_computer_with_no_address() {
    if outside("a_computer_with_no_address").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let of = Announces::AP;
    let packet = Announces {
        ip: "127.0.0.160",
        name: "Loop",
        ..of
    }
    .packet();
    let got = answers("127.0.0.160", move |_| Some(packet.clone())).unwrap();
    let web = Web::start("127.0.0.160:80", |_| info()).unwrap();
    let mut on = Line {
        network: Arc::new(Computer),
        ..Line::default()
    }
    .scripted("searching-alone")
    .unwrap();
    on.bench.turn().unwrap();
    let alone = |on: &Loop, place: &str| {
        let text = on.joined();
        assert!(
            text.contains(&format!("No airOS antenna answered on {place}.")),
            "{text}"
        );
        assert!(text.contains(NO_IPV4), "{text}");
        assert!(!text.contains(REASONS) && !text.contains(HINT), "{text}");
    };
    // (no turn goes by: it is told as its row is chosen)
    on.chooses(FIRST).unwrap();
    alone(&on, "your networks");
    on.chooses(AT).unwrap();
    on.writes("10.3.0.1").unwrap();
    alone(&on, "10.3.0.1");
    on.chooses(ACTIVELY).unwrap();
    on.writes("").unwrap();
    on.bench.presses(&[ENTER, ENTER]).unwrap();
    let text = on.joined();
    assert!(
        text.starts_with("Active search") && text.contains(NO_IPV4),
        "{text}"
    );
    on.bench.press(ENTER).unwrap();
    alone(&on, "10.3.0.1");
    assert_eq!(on.focused(), ACTIVELY);

    on.chooses(ACTIVELY).unwrap();
    on.writes("127.0.0.160").unwrap();
    on.writes("80").unwrap();
    on.bench.press(ENTER).unwrap();
    on.passes_over().unwrap();
    assert!(on.has("NanoBeam 5AC"), "{:#?}", on.bench.shown().rows());
    assert!(!web.got().unwrap().is_empty());
    assert_eq!(got.load(Ordering::SeqCst), 0);
    on.chooses(AT).unwrap();
    on.writes("127.0.0.160").unwrap();
    on.passes_over().unwrap();
    assert!(on.has("Loop"));

    on.chooses(AT).unwrap();
    on.writes("10.3.0.1").unwrap();
    alone(&on, "10.3.0.1");
    for line in [
        "link add out type dummy",
        "address add 10.3.0.9/24 dev out",
        "link set out up",
    ] {
        ip(line).unwrap();
    }
    on.clock.pass(5.0);
    on.bench.turn().unwrap();
    alone(&on, "10.3.0.1");
    on.chooses(AGAIN).unwrap();
    assert!(on.has(LOOKING));
    on.passes_over().unwrap();
    let text = on.joined();
    assert!(text.contains(REASONS) && !text.contains(NO_IPV4), "{text}");
}

/// E03-REQ-104.16: the addresses whose TLS this version does not support: told, also beside an antenna, but
/// for one that discovery found before.
#[test]
fn an_old_tls_is_told() {
    if outside("an_old_tls_is_told").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let _old = Web::old_tls("127.0.0.165:8443", |_| page(200, "", "hi")).unwrap();
    let _antenna = Web::start("127.0.0.166:8443", |_| info()).unwrap();
    let of = Announces::AP;
    let packet = Announces {
        ip: "127.0.0.165",
        name: "Old",
        ..of
    }
    .packet();
    answers("127.0.0.165", move |_| Some(packet.clone())).unwrap();
    let said = concat!(
        "1 address(es) answer over HTTPS with a TLS that this version does not support: 127.0.0.165. ",
        "airos-tui 2.x (the Python version, on PyPI) can open them."
    );
    for (before, place, told) in [
        ("127.0.0.170", "127.0.0.165", true),
        ("127.0.0.170", "127.0.0.164/30", true),
        ("127.0.0.165", "127.0.0.165", false),
        ("127.0.0.170", "127.0.0.166", false),
    ] {
        let mut on = at_home(Line {
            target: Some(before),
            ..Line::default()
        })
        .unwrap();
        on.chooses(FIRST).unwrap();
        on.passes_over().unwrap();
        assert_eq!(on.has(" Old "), !told && before == place);
        on.chooses(ACTIVELY).unwrap();
        on.writes(place).unwrap();
        on.writes("8443").unwrap();
        on.bench.press(ENTER).unwrap();
        on.passes_over().unwrap();
        assert_eq!(
            on.has("Got it"),
            told,
            "{place}: {:#?}",
            on.bench.shown().rows()
        );
        if told {
            let text = on.joined();
            assert!(
                text.starts_with("Active search") && text.contains(said),
                "{text}"
            );
            on.bench.press(ENTER).unwrap();
        }
        let covers = place != "127.0.0.165";
        assert_eq!(on.has("NanoBeam 5AC"), covers, "{place}");
    }
}

/// E03-REQ-101.4, 104.11, INV-1: the same places and ports through the command line and through the screens
/// send the same datagrams and the same requests, with the same headers.
#[test]
fn it_asks_as_the_command_line() {
    if outside("it_asks_as_the_command_line").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let scratch = Scratch::new("searching-same").unwrap();
    let path = scratch.path("journal");
    let web = simulator(8, "127.0.0.160", 8080, Some(&path)).unwrap();
    let heard = Arc::<Mutex<Vec<(Ipv4Addr, Vec<u8>)>>>::default();
    for last in [161, 162] {
        let at = Ipv4Addr::new(127, 0, 0, last);
        let socket = UdpSocket::bind((at, 10001)).unwrap();
        let heard = Arc::clone(&heard);
        thread::spawn(move || {
            let mut buffer = [0; 64];
            while let Ok((size, _)) = socket.recv_from(&mut buffer) {
                locked(&heard).push((at, buffer[..size].to_vec()));
            }
        });
    }
    let cli = |args: &[&str]| {
        let binary = env!("CARGO_BIN_EXE_airos-tui");
        let mut command = Command::new(binary);
        command.args(args).env("XDG_DATA_HOME", &scratch.0);
        command.output().unwrap()
    };
    // Datagrams: one address, and a range, whose addresses are asked twice each.
    for (place, each) in [("127.0.0.161", 0), ("127.0.0.160/30", 2)] {
        cli(&["--discover", "--target", place, "--timeout", "3"]);
        let theirs = std::mem::take(&mut *locked(&heard));
        let mut on = at_home(Line {
            target: Some(place),
            ..Line::default()
        })
        .unwrap();
        on.chooses(FIRST).unwrap();
        on.passes("its end", |bench| {
            thread::sleep(Duration::from_millis(5));
            !bench.keys().contains("Esc stop")
        })
        .unwrap();
        let ours = std::mem::take(&mut *locked(&heard));
        let distinct = |sent: &[(Ipv4Addr, Vec<u8>)]| {
            let mut sent = sent.to_vec();
            sent.sort();
            sent.dedup();
            sent
        };
        assert!(!theirs.is_empty());
        assert_eq!(distinct(&theirs), distinct(&ours), "{place}");
        if each > 0 {
            assert_eq!((theirs.len(), ours.len()), (2 * each, 2 * each), "{place}");
        }
    }
    // Requests.
    assert_eq!(web.port(), 8080);
    for ports in ["8080", "9, 8080"] {
        let before = journal(&path).unwrap().len();
        cli(&[
            "--active-scan",
            "--target",
            "127.0.0.160",
            "--ports",
            ports,
            "--timeout",
            "0",
        ]);
        let theirs = journal(&path).unwrap().split_off(before);
        let mut on = at_home(Line {
            target: Some("127.0.0.160"),
            ..Line::default()
        })
        .unwrap();
        on.chooses(FIRST).unwrap();
        on.passes_over().unwrap();
        let before = journal(&path).unwrap().len();
        on.chooses(ACTIVELY).unwrap();
        on.writes("127.0.0.160").unwrap();
        on.writes(ports).unwrap();
        on.bench.press(ENTER).unwrap();
        on.passes_over().unwrap();
        let ours = journal(&path).unwrap().split_off(before);
        assert!(!theirs.is_empty());
        assert_eq!(theirs, ours, "{ports}");
        assert!(on.heading().unwrap().contains(": 1 · "));
    }
}
