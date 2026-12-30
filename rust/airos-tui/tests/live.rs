//! Status, the stations' section and Graphs on the session's own threads and on webs of written answers
//! (E03-REQ-58, 58.3, 122.14 to 122.16, 123.1 to 123.5, 124.1, 124.2, 124.13 to 124.18, 125 to 125.5, 137.10
//! to 139.4; INV-1): what each one asks and when, and what it says meanwhile, on a clock of the test.
//!
//! Every user, password and session here is made up.

#[path = "../../crates/airos-tui-io/tests/common/mod.rs"]
mod common;
#[path = "../../crates/airos-tui-flows/tests/face/mod.rs"]
mod face;
mod real;
mod screens;
mod stage;

use std::fs;
use std::io::copy;
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use airos_tui_io::panic::ERROR_FILE;
use airos_tui_testing::{made_station, made_status, with};
use face::{Holding, NONE, Site, api, configuration, ok, page_of, pages, refused, waiting};
use ratatui::crossterm::event::KeyCode;
use real::{Line, On, content_of, focused, is_muted, said};
use screens::speaking;
use serde_json::{Value, json};
use stage::R;

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;

const LOGIN: &str = "POST /api/auth";
const STATUS: &str = "GET /status.cgi";
/// The box of the password of a session that the antenna no longer takes.
const ASKS: &str = "Password of ubnt on ";

/// A status with that local signal.
fn status(signal: i64) -> Vec<u8> {
    let station = with(&made_station(), json!({ "signal": signal }));
    ok(made_status("ap-ptmp", &[station]).to_string())
}

/// One that no unit reads.
fn unreadable() -> Vec<u8> {
    let mut status = made_status("ap-ptmp", &[made_station()]);
    status["wireless"] = json!(["made up"]);
    ok(status.to_string())
}

/// One that a unit refuses with a `ValueError`: a place that is not on Earth.
fn nowhere() -> Vec<u8> {
    let mut far = made_station();
    far["remote"]["gps"] = json!({"lat": "95", "lon": "10"});
    let mut status = made_status("ap-ptmp", &[far]);
    status["gps"] = json!({"fix": 1, "lat": "1e20", "lon": "95"});
    ok(status.to_string())
}

/// Connecting asks it twice: with the login, and then for the session.
fn site<const N: usize>(then: [Vec<u8>; N]) -> Site {
    let first = [status(-50), status(-50)];
    Site::v8().with_all(STATUS, first.into_iter().chain(then).collect())
}

fn web(site: Site) -> R<Holding> {
    Holding::new("127.0.0.182:0", site)
}

/// The program, connecting to that address with nothing to ask.
fn at(address: SocketAddr) -> R<On> {
    let line = Line {
        user: Some("ubnt"),
        password: Some("made-up"),
        device: Some(format!("http://{address}")),
        ..Line::default()
    };
    line.real("live")
}

/// In Status, with nothing asked yet.
fn within(web: &Holding) -> R<On> {
    let mut on = at(web.web.at)?;
    opens(&mut on)?;
    web.log.take();
    Ok(on)
}

fn opens(on: &mut On) -> R<()> {
    on.bench
        .until("a session", |bench| bench.app.is_connected())?;
    on.bench.until_shown("Esc back", true)
}

/// What it was asked since the last time, once the requests under way came.
fn asked(on: &mut On, web: &Holding) -> R<Vec<String>> {
    for _ in 0..30 {
        on.bench.turn()?;
        thread::sleep(Duration::from_millis(1));
    }
    Ok(pages(&web.log))
}

/// Those seconds go by, in 200 steps at most, in which its answers come.
fn passes(on: &mut On, seconds: f64) -> R<()> {
    let step = (seconds / 200.0).max(0.05);
    for _ in 0..(seconds / step).round() as usize {
        on.clock.pass(step);
        on.bench.turn()?;
        thread::sleep(Duration::from_millis(3));
    }
    Ok(())
}

/// Status with those values, not muted, and nothing said over them.
fn plain(on: &mut On, signal: &str) -> R<()> {
    on.bench.until(signal, |bench| {
        let shown = bench.shown();
        let row = shown
            .rows()
            .into_iter()
            .find(|row| row.contains("Local signal"));
        row.is_some_and(|row| row.contains(signal)) && !is_muted(&shown, signal)
    })?;
    assert_eq!(said(&on.bench.shown()), None);
    assert!(!on.has(" ago ─"));
    Ok(())
}

/// E03-REQ-58, 58.3: Status opens so long after its status was asked, behind a notice: with its values, or
/// with them muted until its next answer; the next request is at 1 s, or at once; and then one a second,
/// and no other.
#[test]
fn it_reads_each_second() {
    let _turn = speaking("en");
    for (after, takes) in [(0.4, 0.0), (2.9, 0.0), (3.0, 0.0), (60.0, 2.0)] {
        let site = site([status(-61)]).with("GET /getcfg.cgi", [waiting(&configuration(""))]);
        let web = web(site).unwrap();
        let mut on = at(web.web.at).unwrap();
        on.bench.until_shown("─ Configuration ─", true).unwrap();
        on.clock.pass(after);
        web.log.take();
        web.hold();
        on.bench.press(ENTER).unwrap();
        web.wait().unwrap(); // (its warnings)
        web.let_one_go().unwrap();
        opens(&mut on).unwrap();
        on.turns(2).unwrap();
        let warnings = "GET /api/warnings".to_owned();
        if after < 1.0 {
            assert_eq!(asked(&mut on, &web).unwrap(), [warnings]);
            on.clock.pass(0.55);
            assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
            on.clock.pass(0.1);
            web.wait().unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
        } else {
            web.wait().unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [warnings, STATUS.to_owned()]);
        }
        let shown = on.bench.checked();
        assert_eq!(is_muted(&shown, "-50 dBm"), after >= 3.0, "{after}");
        let age = [(3.0, " · 3 s ago ─"), (60.0, " · 1 min ago ─")];
        let age = age.iter().find(|(at, _)| *at == after);
        assert_eq!(age.is_some(), shown.has(" ago ─"));
        assert!(age.is_none_or(|(_, age)| shown.has(age)));
        on.clock.pass(takes);
        on.turns(2).unwrap();
        assert_eq!(said(&on.bench.shown()), None);
        web.let_go().unwrap();
        plain(&mut on, "-61 dBm").unwrap();
        asked(&mut on, &web).unwrap();
        passes(&mut on, 10.0).unwrap();
        let asked = asked(&mut on, &web).unwrap();
        assert!((9..=11).contains(&asked.len()), "{asked:?}");
        assert!(asked.iter().all(|page| page == STATUS), "{asked:?}");
        plain(&mut on, "-61 dBm").unwrap();
    }
}

/// E03-REQ-122.14 to 122.16: a status that a unit fails on or refuses, after a good one and as the first
/// one: it is said once, with its report, and nothing more is asked until Status is entered again.
#[test]
fn a_status_that_it_cannot_show() {
    let _turn = speaking("en");
    for (first, odd, class) in [
        (false, unreadable(), "AttributeError"),
        (true, unreadable(), "AttributeError"),
        (false, nowhere(), "ValueError"),
        (true, nowhere(), "ValueError"),
    ] {
        let site = if first {
            Site::v8().with(STATUS, [status(-50), odd, status(-61)])
        } else {
            site([status(-55), odd, status(-61)])
        };
        let web = web(site).unwrap();
        let mut on = at(web.web.at).unwrap();
        if !first {
            opens(&mut on).unwrap();
            plain(&mut on, "-50 dBm").unwrap();
            passes(&mut on, 1.1).unwrap();
            plain(&mut on, "-55 dBm").unwrap();
            passes(&mut on, 1.0).unwrap();
        }
        on.bench.until_shown("─ Unexpected error ─", true).unwrap();
        let report = on.bench.data.path().join(ERROR_FILE);
        let said_there = fs::read_to_string(&report).unwrap();
        assert!(said_there.contains(class), "{said_there}");
        fs::remove_file(&report).unwrap();
        on.bench.press(ENTER).unwrap();
        // The last good rows, muted, with their age; or `…`.
        let shows = |on: &On| {
            let shown = on.bench.checked();
            assert!(!shown.has("Unexpected error") && !shown.has("made up"));
            if first {
                assert!(shown.has("─ Link ─") && shown.has("…") && !shown.has("dBm"));
            } else {
                assert!(is_muted(&shown, "-55 dBm") && shown.has(" s ago ─"));
            }
        };
        shows(&on);
        web.log.take();
        passes(&mut on, 5.0).unwrap();
        shows(&on);
        on.bench.press(ESC).unwrap();
        assert!(on.has("Esc disconnect"));
        shows(&on);
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        assert!(!report.exists());
        // Entered again: a request at once, and its rows.
        on.bench.press(ENTER).unwrap();
        plain(&mut on, "-61 dBm").unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    }
}

/// A port before a web, which the test closes and opens again: closed, the system refuses what comes.
struct Door {
    at: SocketAddr,
    to: SocketAddr,
    open: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}

impl Door {
    fn new(to: SocketAddr) -> R<Self> {
        let at = "127.0.0.183:0".parse().map_err(|_| "no address")?;
        let mut door = Self { at, to, open: None };
        door.opens()?;
        Ok(door)
    }

    fn opens(&mut self) -> R<()> {
        let listener = stage::told(TcpListener::bind(self.at))?;
        stage::told(listener.set_nonblocking(true))?;
        self.at = stage::told(listener.local_addr())?;
        let closes = Arc::<AtomicBool>::default();
        let (over, to) = (Arc::clone(&closes), self.to);
        let passes = move || {
            while !over.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((client, _)) => {
                        thread::spawn(move || through(&client, to));
                    }
                    Err(_) => thread::sleep(Duration::from_millis(1)),
                }
            }
        };
        self.open = Some((closes, thread::spawn(passes)));
        Ok(())
    }

    fn closes(&mut self) -> R<()> {
        let (closes, passes) = self.open.take().ok_or("closed twice")?;
        closes.store(true, Ordering::SeqCst);
        passes.join().map_err(|_| "the door failed".to_owned())
    }
}

/// Both ways, until each one ends.
fn through(client: &TcpStream, to: SocketAddr) {
    let _ = client.set_nonblocking(false);
    let Ok(web) = TcpStream::connect(to) else {
        return;
    };
    thread::scope(|scope| {
        scope.spawn(|| {
            let _ = copy(&mut &*client, &mut &web);
            let _ = web.shutdown(Shutdown::Write);
        });
        let _ = copy(&mut &web, &mut &*client);
        let _ = client.shutdown(Shutdown::Both);
    });
}

/// E03-REQ-138 to 138.3, 138.5, 138.6: an answer that does not come, and a web that refuses the connection
/// and then answers again: the data stay, muted, with the seconds; and all is as it was as it answers.
#[test]
fn nobody_answers() {
    let _turn = speaking("en");
    let web = web(site([status(-50)])).unwrap();
    let mut on = within(&web).unwrap();
    web.hold();
    on.clock.pass(1.0);
    web.wait().unwrap();
    on.clock.pass(1.9);
    on.turns(1).unwrap();
    plain(&mut on, "-50 dBm").unwrap();
    for (more, seconds) in [(0.1, 3), (1.0, 4), (8.0, 12)] {
        on.clock.pass(more);
        on.turns(1).unwrap();
        let line = format!("No answer for {seconds} s. Still trying.");
        assert_eq!(said(&on.bench.checked()), Some(line));
        assert!(is_muted(&on.bench.shown(), "-50 dBm"));
        assert!(on.has(&format!(" · {seconds} s ago ─")));
    }
    assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    web.let_go().unwrap();
    plain(&mut on, "-50 dBm").unwrap();

    let web = self::web(site([status(-61)])).unwrap();
    let mut door = Door::new(web.web.at).unwrap();
    let mut on = at(door.at).unwrap();
    opens(&mut on).unwrap();
    passes(&mut on, 1.1).unwrap();
    plain(&mut on, "-61 dBm").unwrap();
    on.bench.presses(&[KeyCode::Down; 3]).unwrap();
    let before = on.bench.shown().rows();
    door.closes().unwrap();
    passes(&mut on, 1.0).unwrap();
    on.bench
        .until_shown("No answer for 1 s. Still trying.", true)
        .unwrap();
    assert!(on.has("lines before") || on.has("more lines"));
    passes(&mut on, 3.5).unwrap();
    let line = said(&on.bench.shown()).unwrap();
    assert!(
        ["4", "5"]
            .iter()
            .any(|n| line == format!("No answer for {n} s. Still trying."))
    );
    web.log.take();
    door.opens().unwrap();
    passes(&mut on, 1.1).unwrap();
    on.bench
        .until("its rows", |bench| bench.shown().rows() == before)
        .unwrap();
    assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    door.closes().unwrap();
}

/// E03-REQ-138.4: an answer that is an error says its own text, and the next read is 1 s after it was asked;
/// one that nobody answers says that nobody does.
#[test]
fn an_answer_that_is_an_error() {
    let _turn = speaking("en");
    let web = web(site([
        page_of(500),
        ok("<html>made up</html>"),
        page_of(403),
        page_of(403),
        NONE.to_vec(),
        status(-61),
    ]))
    .unwrap();
    let mut on = within(&web).unwrap();
    for (text, pages) in [
        ("500", &[STATUS][..]),
        ("did not return valid data (HTTP 200)", &[STATUS]),
        (
            "The device rejected the request (read-only user?).",
            &[STATUS, LOGIN, STATUS],
        ),
        ("No answer for 1 s. Still trying.", &[STATUS]),
    ] {
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0], "{text}");
        on.clock.pass(1.0);
        on.bench
            .until(text, |bench| {
                said(&bench.shown()).is_some_and(|line| line.contains(text))
            })
            .unwrap();
        assert!(is_muted(&on.bench.checked(), "-50 dBm"));
        assert!(!on.has("Access denied") && !on.has("Got it"));
        assert_eq!(asked(&mut on, &web).unwrap(), pages);
    }
    on.clock.pass(1.0);
    plain(&mut on, "-61 dBm").unwrap();
}

/// E03-REQ-139 to 139.4: the session is lost and the password changed. Its box over Status, for 10 s: no
/// request, and nothing said of them; then the right password, a wrong one, and none.
#[test]
fn the_password_is_asked_again() {
    let _turn = speaking("en");
    for gives in ["right", "wrong", ""] {
        let last = if gives == "right" { api(2) } else { refused() };
        let site = site([page_of(403), status(-61)]).with(LOGIN, [api(1), refused(), last]);
        let web = web(site).unwrap();
        let mut on = within(&web).unwrap();
        on.clock.pass(1.0);
        on.bench.until_shown(ASKS, true).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS, LOGIN]);
        passes(&mut on, 10.0).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        let shown = on.bench.checked();
        assert!(shown.has(ASKS) && said(&shown).is_none() && !shown.has("Still trying"));
        if gives == "right" {
            web.hold();
            on.bench.types("made-up-new").unwrap();
            on.bench.press(ENTER).unwrap();
            web.wait().unwrap(); // (the login)
            web.let_one_go().unwrap();
            web.wait().unwrap();
            on.clock.pass(2.0);
            on.turns(2).unwrap();
            assert_eq!(said(&on.bench.shown()), None);
            web.let_go().unwrap();
            plain(&mut on, "-61 dBm").unwrap();
            // (the next read is due by then: it was asked 2 s before)
            assert_eq!(asked(&mut on, &web).unwrap(), [LOGIN, STATUS, STATUS]);
            continue;
        }
        on.bench.types(gives).unwrap();
        on.bench
            .press(if gives.is_empty() { ESC } else { ENTER })
            .unwrap();
        on.bench.until_shown("─ Access denied ─", true).unwrap();
        on.bench.press(ENTER).unwrap();
        let pages: &[&str] = if gives.is_empty() { &[] } else { &[LOGIN] };
        assert_eq!(asked(&mut on, &web).unwrap(), pages);
        passes(&mut on, 60.0).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        assert_eq!(said(&on.bench.checked()).unwrap(), "Access denied");
        assert!(is_muted(&on.bench.shown(), "-50 dBm") && on.has(" · 1 min ago ─"));
        // Entered again, it reads again.
        on.bench.presses(&[ESC, ENTER]).unwrap();
        plain(&mut on, "-61 dBm").unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    }
}

// -- the stations and the graphs -----------------------------------------------------------------

/// Their places in the panel.
const STATIONS: usize = 1;
const GRAPHS: usize = 2;
const AGAIN: &str = "Read them again";
/// What a sum of seconds may lack for a whole one.
const HAIR: f64 = 1e-6;

/// The status `n`, a second after the one before it, of an access point with stations of those names.
fn linked(n: i64, names: &[&str]) -> Value {
    let stations = names.iter().zip(1_i64..).map(|(name, i)| {
        let mut station = with(
            &made_station(),
            json!({"mac": format!("02:00:00:00:02:{i:02}"), "signal": -58,
                   "stats": {"rx_bytes": n * 1_000_000, "tx_bytes": n * 400_000}}),
        );
        station["remote"]["hostname"] = (*name).into();
        station
    });
    let mut status = made_status("ap-ptmp", &stations.collect::<Vec<_>>());
    status["host"]["timestamp"] = json!(5000 + n * 1000);
    status["host"]["uptime"] = json!(90_061 + n);
    status
}

const THREE: [&str; 3] = ["shed", "tower", "barn"];

/// Those answers, after the two of the connection.
fn then(answers: Vec<Vec<u8>>) -> Site {
    let first = ok(linked(0, &THREE).to_string());
    let all = [vec![first.clone(), first], answers].concat();
    Site::v8().with_all(STATUS, all)
}

/// So many statuses with those stations, from the number `n` on.
fn many(n: i64, count: i64, names: &[&str]) -> Vec<Vec<u8>> {
    let all = n..n + count;
    all.map(|n| ok(linked(n, names).to_string())).collect()
}

/// Connected, the focus in the panel on that section, with nothing asked for it.
fn beside(web: &Holding, section: usize) -> R<On> {
    let mut on = within(web)?;
    on.bench.press(ESC)?;
    on.bench.presses(&vec![KeyCode::Down; section])?;
    Ok(on)
}

/// Lets the request that is kept go, and waits for the pause after its answer to start.
fn pauses(on: &On, web: &Holding) -> R<()> {
    let before = on.clock.sleeps();
    web.let_one_go()?;
    stage::patiently("a pause", || on.clock.sleeps() > before)
}

/// The two requests of a reading of the stations, each kept `takes` seconds, from a key pressed with the
/// web held: the second one 1 s after the first answer.
fn read_twice(on: &mut On, web: &Holding, takes: f64) -> R<()> {
    web.wait()?;
    on.bench.until_shown("Reading the stations…", true)?;
    on.clock.pass(takes);
    pauses(on, web)?;
    assert_eq!(asked(on, web)?, [STATUS]);
    on.clock.pass(0.98);
    assert_eq!(asked(on, web)?, [""; 0]);
    on.clock.pass(0.02 + HAIR);
    web.wait()?;
    assert_eq!(asked(on, web)?, [STATUS]);
    assert!(on.has("Reading the stations…"));
    on.clock.pass(takes);
    web.let_go()?;
    on.bench.until_shown("Reading the stations…", false)
}

/// Reads the stations with nothing held, and leaves the focus on the third one, 30 s later.
fn has_a_list(on: &mut On, web: &Holding) -> R<()> {
    on.bench.press(ENTER)?;
    on.passes("the list", |bench| bench.shown().has(AGAIN))?;
    on.bench.presses(&[KeyCode::Down; 2])?;
    // (left and entered again, as "Read them again" would take the focus)
    on.bench.press(ESC)?;
    let at = heading(on);
    let age = |heading: &str| -> f64 {
        let text = heading.trim_start_matches("Stations · ");
        text.trim_end_matches(" s ago").parse().unwrap_or(f64::NAN)
    };
    on.clock.pass(30.0 - age(&at));
    on.turns(1)?;
    asked(on, web).map(|_| ())
}

/// The first heading of the content, without its rule.
fn heading(on: &On) -> String {
    let content = content_of(&on.bench.checked());
    let first = content.first().cloned().unwrap_or_default();
    first.trim_matches(['─', ' ', '█', '░']).to_owned()
}

/// E03-REQ-120.5, 123.1, 123.2, 123.18, 124.17: moving in the panel asks nothing; entering the stations, and
/// "Read them again", ask for two status, the second one 1 s after the first answer, on webs of 0 and 0.6 s;
/// and nothing else, also in a station's page.
#[test]
fn the_stations_are_read_twice() {
    let _turn = speaking("en");
    for takes in [0.0, 0.6] {
        let web = web(then(many(1, 4, &THREE))).unwrap();
        let mut on = beside(&web, STATIONS).unwrap();
        for _ in 0..3 {
            on.bench.presses(&[KeyCode::Down, KeyCode::Down]).unwrap();
            on.bench.presses(&[KeyCode::Up, KeyCode::Up]).unwrap();
            passes(&mut on, 2.0).unwrap();
        }
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        assert!(on.has("3 station(s) connected."));
        for keys in [&[ENTER][..], &[KeyCode::End, ENTER]] {
            web.hold();
            on.bench.presses(keys).unwrap();
            read_twice(&mut on, &web, takes).unwrap();
            assert!(on.has("shed") && on.has("barn") && on.has(AGAIN));
            assert_eq!(heading(&on), "Stations · 0 s ago");
            on.bench.presses(&[KeyCode::Home, ENTER]).unwrap();
            assert!(on.has("Device Name"));
            // (1 MB between both, over the second and what the last one took)
            let speed = if takes > 0.0 {
                "5.00 Mbps"
            } else {
                "8.00 Mbps"
            };
            assert!(on.has(speed), "{:#?}", on.bench.shown().rows());
            passes(&mut on, 5.0).unwrap();
            on.bench.press(ESC).unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        }
    }
}

/// E03-REQ-123.1: the password asked again in either request, and given 10 s later: that one goes again, and
/// the list comes all the same, with a second between both answers.
#[test]
fn the_password_as_the_stations_are_read() {
    let _turn = speaking("en");
    for at in [0, 1] {
        let mut answers = many(1, 3, &THREE);
        answers.insert(at, page_of(403));
        let site = then(answers).with(LOGIN, [api(1), refused(), api(2)]);
        let web = web(site).unwrap();
        let mut on = beside(&web, STATIONS).unwrap();
        on.bench.press(ENTER).unwrap();
        on.passes("the box", |bench| bench.shown().has(ASKS))
            .unwrap();
        let before = [&[][..], &[STATUS]][at];
        let expected = [before, &[STATUS, LOGIN]].concat();
        assert_eq!(asked(&mut on, &web).unwrap(), expected);
        passes(&mut on, 10.0).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        on.bench.types("made-up-new").unwrap();
        on.bench.press(ENTER).unwrap();
        on.passes("the list", |bench| bench.shown().has(AGAIN))
            .unwrap();
        let after = [&[STATUS][..], &[]][at];
        assert_eq!(
            asked(&mut on, &web).unwrap(),
            [&[LOGIN, STATUS], after].concat()
        );
        assert!(on.has("shed") && !on.has("Got it"));
    }
}

/// E03-REQ-123.3 to 123.5: Esc during the first request, in the pause, and during the last one, with a list
/// from before and without one: no other status, and no notice, whatever comes of the one under way.
#[test]
fn esc_stops_the_stations() {
    let _turn = speaking("en");
    for with_one in [false, true] {
        for at in [0, 1, 2] {
            for bad in [false, true] {
                if bad && at == 1 {
                    continue; // (nothing is under way there)
                }
                let what = format!("{with_one}, {at}, {bad}");
                let before = if with_one { 2 } else { 0 };
                let mut answers = many(1, before + 2, &THREE);
                if bad {
                    let last = usize::try_from(before).unwrap() + at / 2;
                    answers[last] = page_of(500);
                }
                let web = web(then(answers)).unwrap();
                let mut on = beside(&web, STATIONS).unwrap();
                if with_one {
                    has_a_list(&mut on, &web).unwrap();
                }
                web.hold();
                on.bench.press(ENTER).unwrap();
                web.wait().unwrap();
                if at > 0 {
                    pauses(&on, &web).unwrap();
                }
                if at == 2 {
                    on.clock.pass(1.0);
                    web.wait().unwrap();
                }
                on.turns(2).unwrap();
                on.bench.press(ESC).unwrap();
                if at != 1 {
                    assert!(on.has("Stopping…"), "{what}");
                    web.let_go().unwrap();
                }
                let over = if with_one {
                    AGAIN
                } else {
                    "3 station(s) connected."
                };
                let is_over = |bench: &stage::Bench| {
                    let shown = bench.shown();
                    shown.has(over) && !shown.has("Stopping…") && !shown.has("Reading the")
                };
                on.bench.until("its end", is_over).unwrap();
                passes(&mut on, 3.0).unwrap();
                let requests = if at == 2 { 2 } else { 1 };
                assert_eq!(
                    asked(&mut on, &web).unwrap(),
                    vec![STATUS; requests],
                    "{what}"
                );
                assert!(!on.has("Got it") && !on.has("500"), "{what}");
                assert_eq!(on.bench.keys().contains("section"), !with_one, "{what}");
                if with_one {
                    assert!(focused(&on.bench.shown()).starts_with("barn"), "{what}");
                }
            }
        }
    }
}

/// E03-REQ-123.4, 123.5, 137.10, 137.11: a read that fails, in either request, as the first reading and after a
/// list of 30 s: one notice, with what the Python says of it; and the panel, or the list as it was.
#[test]
fn the_stations_that_fail() {
    let _turn = speaking("en");
    let slip = ok(json!({"wireless": ["made up"]}).to_string());
    for (n, (bad, says)) in [
        (page_of(500), ["─ Error ─", "500"]),
        (NONE.to_vec(), ["─ Error ─", "Got it"]),
        (
            ok("<html>made up</html>"),
            ["─ Error ─", "did not return valid data"],
        ),
        (slip, ["─ Unexpected error ─", "last-error.txt"]),
        (page_of(403), ["─ Access denied ─", "Got it"]), // (another password that is refused)
        (page_of(403), ["─ Access denied ─", "Got it"]), // (and none given)
    ]
    .into_iter()
    .enumerate()
    {
        for with_one in [false, true] {
            for at in [0, 1] {
                let what = format!("{n}, {with_one}, {at}");
                let before = if with_one { 2 } else { 0 };
                let mut answers = many(1, before + at, &THREE);
                answers.push(bad.clone());
                answers.extend(many(10, 2, &THREE));
                let site = then(answers).with(LOGIN, [api(1), refused()]);
                let web = web(site).unwrap();
                let mut on = beside(&web, STATIONS).unwrap();
                if with_one {
                    has_a_list(&mut on, &web).unwrap();
                }
                on.bench.press(ENTER).unwrap();
                let text = if n >= 4 { ASKS } else { says[0] };
                on.passes(text, |bench| bench.shown().has(text)).unwrap();
                if n == 4 {
                    on.bench.types("wrong").unwrap();
                    on.bench.press(ENTER).unwrap();
                } else if n == 5 {
                    on.bench.press(ESC).unwrap();
                }
                on.bench.until_shown(says[0], true).unwrap();
                assert!(
                    on.bench.checked().has(says[1]),
                    "{what}: {:#?}",
                    on.bench.shown().rows()
                );
                on.bench.press(ENTER).unwrap();
                web.log.take();
                passes(&mut on, 5.0).unwrap();
                assert_eq!(asked(&mut on, &web).unwrap(), [""; 0], "{what}");
                assert!(!on.has("Got it"), "{what}");
                assert_eq!(on.bench.keys().contains("section"), !with_one, "{what}");
                let report = on.bench.data.path().join(ERROR_FILE);
                assert_eq!(report.exists(), n == 3, "{what}");
                if with_one {
                    assert!(focused(&on.bench.shown()).starts_with("barn"), "{what}");
                    assert!(!heading(&on).contains(" 0 s ago"), "{what}");
                } else {
                    assert!(
                        on.has("3 station(s) connected.") && !on.has(AGAIN),
                        "{what}"
                    );
                }
            }
        }
    }
}

/// How many of the last points of this device's latency there are, from its row: `█` or a lower step.
fn points(on: &On) -> usize {
    let shown = on.bench.shown();
    let content = content_of(&shown);
    let row = content.iter().find(|row| row.starts_with(" Latency"));
    let row = row.cloned().unwrap_or_default();
    row.chars().filter(|c| ('▁'..='█').contains(c)).count()
}

/// Graphs with its last `Latency` of this device.
fn latency(on: &On) -> String {
    let content = content_of(&on.bench.shown());
    let row = content.iter().find(|row| row.starts_with(" Latency"));
    let last = row.and_then(|row| row.rsplit("  ").next().map(str::to_owned));
    last.unwrap_or_default()
}

/// E03-REQ-124.1, 124.13, 124.18: a status, another one at once as it is answered, and then one each second from
/// that one's start, or at once when it is late; the first point comes with the fourth one, also entered again;
/// and nothing is asked after it is left.
#[test]
fn graphs_read_one_at_once_and_then_each_second() {
    let _turn = speaking("en");
    for takes in [0.0, 0.3, 1.5] {
        let web = web(then(many(1, 40, &["shed"]))).unwrap();
        let mut on = beside(&web, GRAPHS).unwrap();
        for time in 0..2 {
            web.hold();
            on.bench.press(ENTER).unwrap();
            for n in 1..=6 {
                let what = format!("{takes}, {time}, {n}");
                web.wait().unwrap();
                on.clock.pass(takes);
                assert_eq!(asked(&mut on, &web).unwrap(), [STATUS], "{what}");
                // (what the ones before it gave)
                assert_eq!(
                    points(&on) > 0,
                    n > 4,
                    "{what}: {:#?}",
                    on.bench.shown().rows()
                );
                assert_eq!(latency(&on), if n > 4 { "2 ms" } else { "0 ms" }, "{what}");
                assert_eq!(on.has("─ The other end: shed ─"), n > 2, "{what}");
                // (the first one is followed at once, and so is one that took more than its second)
                if n == 1 || takes > 1.0 {
                    web.let_one_go().unwrap();
                    continue;
                }
                if n == 6 {
                    break;
                }
                pauses(&on, &web).unwrap();
                on.clock.pass(1.0 - takes - 0.02);
                assert_eq!(asked(&mut on, &web).unwrap(), [""; 0], "{what}");
                on.clock.pass(0.02 + HAIR);
            }
            if takes > 1.0 {
                web.wait().unwrap(); // (the seventh)
                asked(&mut on, &web).unwrap();
            }
            // Left with a request under way.
            on.bench.press(ESC).unwrap();
            assert!(on.has("Graphs: capacity, throughput and latency, live"));
            web.let_go().unwrap();
            passes(&mut on, 5.0).unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        }
    }
}

/// E03-REQ-124.2, 124.12, 124.14, 125.1: nobody answers the first status, nor the next one, and then a 500: each
/// second another one, and what it says of them; then its question, once; and one that is lost later adds no
/// point.
#[test]
fn graphs_with_no_answer_at_first() {
    let _turn = speaking("en");
    let pair = ["shed", "tower"];
    for several in [false, true] {
        let names = if several { &pair[..] } else { &pair[..1] };
        let mut answers = vec![NONE.to_vec(), NONE.to_vec(), page_of(500)];
        answers.extend(many(1, 7, names));
        answers.push(NONE.to_vec());
        answers.extend(many(9, 10, names));
        let web = web(then(answers)).unwrap();
        let mut on = beside(&web, GRAPHS).unwrap();
        on.bench.press(ENTER).unwrap();
        for text in ["No answer for 1 s. Still trying.", "No answer for ", "500"] {
            let says =
                |bench: &stage::Bench| said(&bench.shown()).is_some_and(|line| line.contains(text));
            on.bench.until(text, says).unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [STATUS], "{text}");
            assert!(!on.has("Got it") && !on.has("The other end"));
            assert_eq!((points(&on), latency(&on)), (0, "0 ms".to_owned()));
            on.clock.pass(1.0);
        }
        if several {
            on.bench
                .until_shown("Which station, as the other end?", true)
                .unwrap();
            assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
            passes(&mut on, 20.0).unwrap();
            assert!(!on.has("No answer") && on.has("tower  02:00:00:00:02:02"));
            assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
            on.bench.presses(&[KeyCode::Down, ENTER]).unwrap();
        }
        let far = if several {
            "─ The other end: tower ─"
        } else {
            "─ The other end: shed ─"
        };
        on.bench.until_shown(far, true).unwrap();
        assert_eq!(said(&on.bench.shown()), None);
        let pages = if several { 1 } else { 2 }; // (at once after the first one that answers)
        assert_eq!(asked(&mut on, &web).unwrap(), vec![STATUS; pages]);
        // (its points: one with each status from the third one for the graphs on)
        let pass = |on: &mut On| {
            on.clock.pass(1.0);
            asked(on, &web)
        };
        for n in 2..=6 {
            assert_eq!(pass(&mut on).unwrap(), [STATUS]);
            assert_eq!(latency(&on) == "2 ms", n > 2, "{n}");
        }
        let before = points(&on);
        assert_eq!(pass(&mut on).unwrap(), [STATUS]);
        assert_eq!(
            said(&on.bench.shown()).unwrap(),
            "No answer for 1 s. Still trying."
        );
        assert_eq!(points(&on), before);
        assert_eq!(pass(&mut on).unwrap(), [STATUS]);
        assert!(said(&on.bench.shown()).is_none() && on.has(far));
    }
}

/// E03-REQ-125, 125.1, 125.3 to 125.5: the stations of the status that Graphs just read: connected with three and
/// one there now, none is asked; Esc in the question asks nothing more; and each entering asks again.
#[test]
fn graphs_ask_which_station_each_time() {
    let _turn = speaking("en");
    const ASKS: &str = "Which station, as the other end?";
    let mut no_mac = linked(4, &THREE[..2]);
    no_mac["wireless"]["sta"][0]["mac"] = json!("");
    let answers = [
        many(1, 1, &["shed", "tower"]),
        many(2, 1, &["shed", ""]),
        many(3, 1, &["shed"]),
        many(4, 2, &["shed"]),
        vec![ok(no_mac.to_string()); 5],
    ];
    let web = web(then(answers.concat())).unwrap();
    let mut on = beside(&web, GRAPHS).unwrap();
    for rows in [
        ["shed  02:", "tower  02:"],
        ["shed  02:", "?  02:00:00:00:02:02"],
    ] {
        on.bench.press(ENTER).unwrap();
        on.bench.until_shown(ASKS, true).unwrap();
        assert!(rows.iter().all(|row| on.has(row)));
        on.bench.press(ESC).unwrap();
        on.bench.until_shown("↑↓ section", true).unwrap();
        assert!(on.has("Graphs: capacity") && !on.has("Got it"));
        passes(&mut on, 3.0).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    }
    // One alone, and one with a MAC beside one with none: the other end, with no question.
    for (name, reads) in [("shed", 2), ("tower", 2)] {
        on.bench.press(ENTER).unwrap();
        let far = format!("─ The other end: {name} ─");
        on.bench.until_shown(&far, true).unwrap();
        assert!(!on.has(ASKS));
        assert_eq!(asked(&mut on, &web).unwrap(), vec![STATUS; reads]);
        if name == "shed" {
            on.clock.pass(1.0);
            assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
        }
        on.bench.press(ESC).unwrap();
    }
}

/// E03-REQ-124.15, 137.12: what a unit refuses, as the first status and after 10 points, of the status and of its
/// graphs: told once, with its report, and nothing asked after it; what only Status refuses ends neither
/// section.
#[test]
fn a_status_that_graphs_cannot_draw() {
    let _turn = speaking("en");
    let slip = ok(json!({"wireless": ["made up"]}).to_string());
    let mut huge = linked(14, &["shed"]);
    huge["wireless"]["sta"][0]["airmax"]["dl_capacity"] = json!(2e305);
    let huge = ok(huge.to_string());
    for (bad, before) in [(&slip, 0), (&slip, 13), (&huge, 13)] {
        let mut answers = many(1, before, &["shed"]);
        answers.push(bad.clone());
        answers.extend(many(20, 5, &["shed"]));
        let web = web(then(answers)).unwrap();
        let mut on = beside(&web, GRAPHS).unwrap();
        on.bench.press(ENTER).unwrap();
        on.passes("it", |bench| bench.shown().has("─ Unexpected error ─"))
            .unwrap();
        let report = on.bench.data.path().join(ERROR_FILE);
        assert!(report.exists());
        fs::remove_file(&report).unwrap();
        on.bench.press(ENTER).unwrap();
        let sent = usize::try_from(before).unwrap() + 1;
        assert_eq!(asked(&mut on, &web).unwrap(), vec![STATUS; sent]);
        let shows = |on: &On| {
            assert!(!on.has("Unexpected error") && on.has("Esc back"));
            assert_eq!(points(on) > 0, before > 0);
            assert_eq!(heading(on).ends_with(" ago"), before > 0);
        };
        shows(&on);
        passes(&mut on, 5.0).unwrap();
        shows(&on);
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        assert!(!report.exists());
        on.bench.presses(&[ESC, ENTER]).unwrap();
        on.bench
            .until_shown("─ The other end: shed ─", true)
            .unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS, STATUS]);
    }

    let words = |n| {
        let mut words = linked(n, &["shed"]);
        words["host"]["totalram"] = "many".into();
        words["host"]["freeram"] = "some".into();
        ok(words.to_string())
    };
    let web = web(then((1..12).map(words).collect())).unwrap();
    let mut on = beside(&web, STATIONS).unwrap();
    on.bench.press(ENTER).unwrap();
    on.passes("the list", |bench| bench.shown().has(AGAIN))
        .unwrap();
    on.bench.presses(&[ESC, KeyCode::Down, ENTER]).unwrap();
    on.passes("its points", |_| true).unwrap();
    passes(&mut on, 5.0).unwrap();
    assert_eq!(
        (latency(&on).as_str(), said(&on.bench.shown())),
        ("2 ms", None)
    );
    assert!(on.has("-58 dBm") && !on.has("Unexpected error"));
}

/// E03-REQ-138.7, 139 to 139.4: the password asked over Graphs, after 5 points: the same points once it is given,
/// and no question about the station; and with none given, "Access denied", until it is entered again.
#[test]
fn the_password_over_graphs() {
    let _turn = speaking("en");
    let pair = ["shed", "tower"];
    for gives in [true, false] {
        let mut answers = many(1, 8, &pair);
        answers.push(page_of(403));
        answers.extend(many(9, 9, &pair));
        let last = if gives { api(2) } else { refused() };
        let site = then(answers).with(LOGIN, [api(1), refused(), last]);
        let web = web(site).unwrap();
        let mut on = beside(&web, GRAPHS).unwrap();
        on.bench.press(ENTER).unwrap();
        on.bench.until_shown("Which station,", true).unwrap();
        on.bench.presses(&[KeyCode::Down, ENTER]).unwrap();
        on.passes("the box", |bench| bench.shown().has(ASKS))
            .unwrap();
        let before = content_of(&on.bench.shown());
        assert_eq!(asked(&mut on, &web).unwrap().len(), 8 + 2);
        passes(&mut on, 10.0).unwrap();
        assert!(on.has(ASKS) && !on.has("Still trying"));
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        if gives {
            on.bench.types("made-up-new").unwrap();
            on.bench.press(ENTER).unwrap();
            on.bench.until_shown(ASKS, false).unwrap();
            on.passes("another one", |bench| {
                let shown = bench.shown();
                !shown.has(" ago") && content_of(&shown) != before
            })
            .unwrap();
            assert!(on.has("─ The other end: tower ─") && !on.has("Which station,"));
            assert!(points(&on) > 0);
            let pages = asked(&mut on, &web).unwrap();
            assert_eq!(pages[..2], [LOGIN, STATUS]);
            continue;
        }
        on.bench.press(ESC).unwrap();
        on.bench.until_shown("─ Access denied ─", true).unwrap();
        on.bench.press(ENTER).unwrap();
        passes(&mut on, 10.0).unwrap();
        assert_eq!(said(&on.bench.checked()).unwrap(), "Access denied");
        assert!(on.has("─ The other end: tower ─") && points(&on) > 0);
        assert_eq!(asked(&mut on, &web).unwrap(), [""; 0]);
        on.bench.presses(&[ESC, ENTER]).unwrap();
        on.bench.until_shown("Which station,", true).unwrap();
        assert_eq!(asked(&mut on, &web).unwrap(), [STATUS]);
    }
}
