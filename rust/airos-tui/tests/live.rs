//! Status on the session's own threads and on webs of written answers (E03-REQ-58, 58.3, 122.14 to 122.16,
//! 138 to 139.4; INV-1): what it asks and when, and what it says meanwhile, on a clock of the test.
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
use real::{Line, On, is_muted, said};
use screens::speaking;
use serde_json::json;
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
