//! Connecting from the list, on the session's own threads and on webs of written answers (E03-REQ-97.7,
//! 100, 100.1, 109 to 117.3, 120 to 120.5, 122; INV-1, INV-5): what is asked and shown until Status has the
//! focus, and until the list is back.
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
use std::os::unix::fs::PermissionsExt as _;

use airos_tui_io::airos::Scheme;
use airos_tui_io::recent::remember_device;
use airos_tui_testing::{made_station, made_status, with};
use common::outside;
use face::{
    FIRMWARE, Holding, NONE, Site, api, api_with, configuration, ok, page_of, pages, refused,
    waiting,
};
use ratatui::crossterm::event::KeyCode;
use real::{Line, On, focused, panel, remembered};
use screens::{every, speaking, spoken};
use serde_json::{Value, json};
use stage::R;

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const DOWN: KeyCode = KeyCode::Down;

const PROBE: [&str; 2] = ["GET /", "GET /api/info/public"];
const LOGIN: &str = "POST /api/auth";
const STATUS: &str = "GET /status.cgi";
/// The keys of the panel, and the list's.
const PANEL: &str = "Esc disconnect";
const LIST: &str = "Esc exit";
/// The question of a connection with no encryption.
const CLEAR: &str = "─ Unencrypted connection ─";
/// What the box of a connection says as it reads the antenna.
const READING: &str = "Reading the device's status";
/// A port that nobody has.
const NOBODY: &str = "127.0.0.180:1";

fn tower() -> Value {
    let mut status = made_status("ap-ptmp", &[made_station()]);
    status["host"]["hostname"] = json!("Tower");
    status
}

/// An airOS 8 with a status that Status shows, and nothing else to say.
fn site() -> Site {
    Site::v8().status(&tower())
}

fn web(site: Site) -> R<(Holding, String)> {
    let web = Holding::new("127.0.0.180:0", site)?;
    let at = web.web.at.to_string();
    Ok((web, at))
}

/// The users and the passwords that a web was sent since the last time, one text for each login.
fn logins(web: &Holding) -> Vec<String> {
    let log = web.log.take().into_iter();
    let request = |entry: Value| entry[1].as_str().unwrap_or_default().to_owned();
    let login = |request: String| {
        let is_one = request.starts_with(LOGIN);
        is_one.then(|| request.rsplit("\r\n").next().unwrap_or_default().to_owned())
    };
    log.map(request).filter_map(login).collect()
}

fn login(user: &str, password: &str) -> String {
    format!("username={user}&password={password}")
}

/// Chooses the row of the list that starts so.
fn chooses(on: &mut On, row: &str) -> R<()> {
    on.bench.press(KeyCode::Home)?;
    for _ in 0..20 {
        if focused(&on.bench.shown()).starts_with(row) {
            return on.bench.press(ENTER).map(|_| ());
        }
        on.bench.press(DOWN)?;
    }
    Err(format!("no {row}: {:#?}", on.bench.shown().rows()))
}

/// Writes that address in the box of "Another address…".
fn goes_to(on: &mut On, address: &str) -> R<()> {
    chooses(on, "Another address…")?;
    for _ in 0..60 {
        on.bench.press(KeyCode::Backspace)?;
    }
    on.bench.types(address)?;
    on.bench.press(ENTER).map(|_| ())
}

/// The login form of that address.
fn form(on: &mut On, address: &str) -> R<()> {
    on.bench
        .until_shown(&format!("─ Connect to {address} ─"), true)
}

/// Status, with the focus, with a session.
fn status_opens(on: &mut On) -> R<()> {
    on.bench
        .until("a session", |bench| bench.app.is_connected())?;
    on.bench.until_shown("Esc back", true)
}

/// The list, with no session.
fn list_is_back(on: &mut On) -> R<()> {
    on.bench.until_idle()?;
    on.bench.until_shown(LIST, true)?;
    let shown = on.bench.shown();
    assert!(shown.row(0).contains("not connected") && !on.bench.app.is_connected());
    assert!(!shown.has("Status"), "{:#?}", shown.rows()); // (no panel)
    Ok(())
}

/// From Status to the list, by the panel.
fn disconnects(on: &mut On) -> R<()> {
    on.bench.presses(&[ESC, ESC])?;
    assert!(on.has("Disconnect from Tower?"));
    on.bench.presses(&[KeyCode::Left, ENTER])?;
    list_is_back(on)
}

/// A notice with that title and that text, which is seen.
fn tells(on: &mut On, title: &str, text: &str) -> R<()> {
    on.bench.until_shown(&format!("─ {title} ─"), true)?;
    let shown = on.bench.checked();
    let bare = |text: &str| text.replace([' ', '│'], "");
    let said = bare(&shown.rows().concat());
    assert!(said.contains(&bare(text)), "{:#?}", shown.rows());
    on.bench.press(ENTER).map(|_| ())
}

fn known(device: &str) -> Line {
    Line {
        user: Some("ubnt"),
        ..Line::with(&[(device, "ubnt")])
    }
}

/// E03-REQ-97.7, 110.2: each protocol of the command line, for `DEVICE` and then for a recent device, on a
/// web with HTTP alone.
#[test]
fn every_connection_has_the_lines_protocol() {
    let _turn = speaking("en");
    for scheme in [Some(Scheme::Http), Some(Scheme::Https), None] {
        let (web, at) = web(site()).unwrap();
        let line = Line {
            scheme,
            device: Some(at.clone()),
            password: Some("made-up"),
            ..known(&at)
        };
        let mut on = line.real("connecting-scheme").unwrap();
        for again in [false, true] {
            if again {
                chooses(&mut on, &at).unwrap();
            }
            if scheme == Some(Scheme::Https) {
                tells(
                    &mut on,
                    "Connection error",
                    "Could not connect to the device",
                )
                .unwrap();
                list_is_back(&mut on).unwrap();
                assert!(web.log.take().is_empty()); // (no request that is not TLS)
                continue;
            }
            if scheme.is_none() {
                on.bench.until_shown(CLEAR, true).unwrap();
                on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
            }
            let asked = std::cell::Cell::new(false);
            on.bench
                .until("a session", |bench| {
                    asked.set(asked.get() || (scheme.is_some() && bench.shown().has(CLEAR)));
                    bench.app.is_connected()
                })
                .unwrap();
            assert!(!asked.get());
            disconnects(&mut on).unwrap();
        }
    }
}

/// E03-REQ-110, 110.2, 111, 113: HTTP is asked once for the tries of one connection, and again in the next
/// one; each refusal probes again and says its reason, beside an empty password.
#[test]
fn http_is_asked_once_for_each_connection() {
    let _turn = speaking("en");
    let site = site().with(LOGIN, [refused(), refused(), api(1)]);
    let (web, at) = web(site).unwrap();
    let mut on = Line::with(&[(&at, "ubnt")])
        .real("connecting-http")
        .unwrap();
    on.turns(1).unwrap();
    chooses(&mut on, &at).unwrap();
    on.bench.until_shown(CLEAR, true).unwrap();
    on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
    form(&mut on, &at).unwrap();
    assert_eq!(pages(&web.log), PROBE);
    for n in 0..2 {
        assert_eq!(on.has("! Wrong user or password"), n > 0);
        on.bench.types("made-up").unwrap();
        assert!(on.has("•••••••"));
        on.bench.press(ENTER).unwrap();
        // (its reason goes with the form that was sent, and comes with the next one)
        on.bench.until_shown("•", false).unwrap();
        let reason = "! Wrong user or password (Invalid credentials.).";
        on.bench
            .until("the form", |bench| {
                assert!(!bench.shown().has(CLEAR));
                bench.shown().has(reason)
            })
            .unwrap();
        assert_eq!(pages(&web.log), [LOGIN, PROBE[0], PROBE[1]]);
    }
    on.bench.press(ESC).unwrap();
    list_is_back(&mut on).unwrap();
    assert!(focused(&on.bench.shown()).starts_with(&at));
    assert!(web.log.take().is_empty());

    on.bench.press(ENTER).unwrap();
    on.bench.until_shown(CLEAR, true).unwrap();
    // ("Do not connect" has the focus)
    on.bench.press(ENTER).unwrap();
    list_is_back(&mut on).unwrap();
    assert_eq!(pages(&web.log), [PROBE[0]]);
}

/// E03-REQ-100, 100.1, 99.14, 112: `DEVICE` that answers, that does not and that is no address, with
/// recent devices: no list before its first connection ends, and then the first row.
#[test]
fn a_device_given() {
    let _turn = speaking("en");
    let (_web, at) = web(site()).unwrap();
    for (device, goes) in [
        (format!("http://{at}"), true),
        (NOBODY.to_owned(), false),
        ("http://".to_owned(), false),
    ] {
        let line = Line {
            device: Some(device.clone()),
            ..Line::with(&[("127.0.0.180:2", "one"), (NOBODY, "two")])
        };
        let mut on = line.real("connecting-device").unwrap();
        let ends = if goes {
            "─ Connect to"
        } else {
            "─ Connection error ─"
        };
        on.bench
            .until(ends, |bench| {
                let shown = bench.shown();
                assert!(!shown.has("Recent devices") && !shown.has("Other ways"));
                shown.has(ends)
            })
            .unwrap();
        on.bench.press(if goes { ESC } else { ENTER }).unwrap();
        list_is_back(&mut on).unwrap();
        assert!(focused(&on.bench.shown()).starts_with("127.0.0.180:2"));
        // (the address that was tried is the one that the box offers)
        chooses(&mut on, "Another address…").unwrap();
        assert!(
            on.has(&format!(" {device} ")),
            "{:#?}",
            on.bench.shown().rows()
        );
    }
}

/// E03-REQ-109, 109.2, 109.3, 113: one form for the user and the password, with airOS's own user, or that
/// of the session before; and nothing of what was typed for another address.
#[test]
fn one_login_form() {
    let _turn = speaking("en");
    let (first, one) = web(site()).unwrap();
    let (silent, two) = web(site().with(LOGIN, [NONE.to_vec()])).unwrap();
    let [one, two] = [one, two].map(|at| format!("http://{at}"));
    let mut on = Line::default().real("connecting-form").unwrap();
    on.turns(1).unwrap();
    // What the form starts with, and the focus on the user, whose text changes.
    let starts = |on: &mut On, address: &str, user: &str| {
        goes_to(on, address).unwrap();
        form(on, address).unwrap();
        let shown = on.bench.checked();
        let label = shown.find("User ").unwrap();
        let row = shown.row(label.1);
        assert_eq!(row.split_whitespace().collect::<Vec<_>>(), ["User", user]);
        assert!(shown.has("Password") && !shown.has("•"));
        on.bench.types("x").unwrap();
        assert!(on.has(&format!("{user}x ")));
        on.bench.press(KeyCode::Backspace).unwrap();
    };
    let gives = |on: &mut On, user: &str, password: &str| {
        for _ in 0..10 {
            on.bench.press(KeyCode::Backspace).unwrap();
        }
        on.bench.types(user).unwrap();
        on.bench.press(ENTER).unwrap();
        on.bench.types(password).unwrap();
        on.bench.press(ENTER).unwrap();
    };
    starts(&mut on, &one, "ubnt");
    assert_eq!(pages(&first.log), PROBE);
    on.bench.press(ESC).unwrap();
    list_is_back(&mut on).unwrap();
    assert!(first.log.take().is_empty());
    assert_eq!(focused(&on.bench.shown()), "Another address…");

    // Nobody answers a login of `other`: the next address has nothing of it, nor the same one again.
    starts(&mut on, &two, "ubnt");
    gives(&mut on, "other", "typed-here");
    tells(&mut on, "Connection error", "").unwrap();
    list_is_back(&mut on).unwrap();
    assert_eq!(logins(&silent), [login("other", "typed-here")]);
    for address in [&two, &one] {
        starts(&mut on, address, "ubnt");
        on.bench.press(ESC).unwrap();
        list_is_back(&mut on).unwrap();
    }

    // The user of a session is suggested for another address, and its password is not.
    starts(&mut on, &one, "ubnt");
    gives(&mut on, "admin", "typed-there");
    status_opens(&mut on).unwrap();
    disconnects(&mut on).unwrap();
    assert_eq!(logins(&first), [login("admin", "typed-there")]);
    starts(&mut on, &two, "admin");
    on.bench.press(ESC).unwrap();
    list_is_back(&mut on).unwrap();
    assert!(logins(&silent).is_empty());
}

/// E03-REQ-112: each other error is told, and then the list, whose box keeps the address.
#[test]
fn what_fails_is_told() {
    let _turn = speaking("en");
    let setup = json!({"setup_data": {"rd_countries": []}}).to_string();
    let waits = Site::v8().with("GET /api/info/public", [ok(setup)]);
    for (site, title, text) in [
        (None, "Connection error", "Could not connect to the device"),
        (
            Some(Site::v8().with(LOGIN, [NONE.to_vec()])),
            "Connection error",
            "cut the connection",
        ),
        (
            Some(waits),
            "Please Set Up Your Device",
            "waits for its first setup. This version cannot do it yet: use its web, or airos-tui 2.x.",
        ),
    ] {
        let web = site.map(|site| web(site).unwrap());
        let at = web.as_ref().map_or(NOBODY, |(_, at)| at);
        let address = format!("http://{at}");
        let line = Line {
            user: Some("ubnt"),
            password: Some("made-up"),
            ..Line::default()
        };
        let mut on = line.real("connecting-fails").unwrap();
        on.turns(1).unwrap();
        goes_to(&mut on, &address).unwrap();
        tells(&mut on, title, text).unwrap();
        list_is_back(&mut on).unwrap();
        on.bench.press(ENTER).unwrap();
        assert!(on.has(&format!(" {address} ")));
        assert!(remembered(&on.bench.data).is_empty());
    }
}

/// E03-REQ-114 to 114.2: `AIROS_PASSWORD` right, wrong, empty and none, with `--user`, with a recent device
/// and with a typed address.
#[test]
fn the_password_of_the_environment() {
    let _turn = speaking("en");
    for given in [Some("right"), Some("wrong"), Some(""), None] {
        for way in ["--user", "recent", "typed"] {
            let auth = if given == Some("right") {
                api(1)
            } else {
                refused()
            };
            let (web, at) = web(site().with(LOGIN, [auth])).unwrap();
            let address = format!("http://{at}");
            let line = Line {
                user: (way == "--user").then_some("ubnt"),
                password: given,
                ..Line::with(&[(&address, "ubnt")])
            };
            let mut on = line.real("connecting-password").unwrap();
            on.turns(1).unwrap();
            if way == "recent" {
                chooses(&mut on, &address).unwrap();
            } else {
                goes_to(&mut on, &address).unwrap();
            }
            let sent = given.map(|given| login("ubnt", given));
            if way == "typed" || given.is_none() {
                // The form, with the password's field filled.
                form(&mut on, &address).unwrap();
                assert!(logins(&web).is_empty());
                let dots = given.map_or(0, str::len);
                let shown = on.bench.shown().rows().concat();
                assert_eq!(shown.matches('•').count(), dots, "{given:?} {way}");
                let Some(sent) = sent else {
                    continue;
                };
                on.bench.presses(&[ENTER, ENTER]).unwrap(); // (the user, and then the password)
                on.bench
                    .until("its answer", |bench| {
                        bench.app.is_connected() || bench.shown().has("! Wrong")
                    })
                    .unwrap();
                assert_eq!(logins(&web), [sent]);
            } else {
                // No form until it is refused.
                on.bench
                    .until("its answer", |bench| {
                        let refused = bench.shown().has("! Wrong user or password");
                        assert!(refused || !bench.shown().has("─ Connect to"));
                        refused || bench.app.is_connected()
                    })
                    .unwrap();
                assert_eq!(logins(&web), [sent.unwrap()]);
            }
            assert_eq!(on.bench.app.is_connected(), given == Some("right"));
        }
    }
}

/// E03-REQ-114.3, 114.4: it is used until an antenna refuses it, and again after a session.
#[test]
fn the_password_of_the_environment_until_it_is_refused() {
    let _turn = speaking("en");
    let (takes, a) = web(site()).unwrap();
    let (refuses, b) = web(site().with(LOGIN, [refused()])).unwrap();
    let [a, b] = [a, b].map(|at| format!("http://{at}"));
    let line = Line {
        password: Some("given"),
        scheme: Some(Scheme::Http),
        ..Line::with(&[(NOBODY, "ubnt"), (&b, "ubnt")])
    };
    let given = || [login("ubnt", "given")];
    let mut on = line.clone().real("connecting-refused").unwrap();
    // (as another program leaves it: with its `http://`)
    remember_device(&on.bench.data, &a, "ubnt");
    on.turns(1).unwrap();
    chooses(&mut on, NOBODY).unwrap();
    tells(&mut on, "Connection error", "").unwrap();
    list_is_back(&mut on).unwrap();
    // To A, as nobody refused it.
    chooses(&mut on, &a).unwrap();
    status_opens(&mut on).unwrap();
    disconnects(&mut on).unwrap();
    assert_eq!(logins(&takes), given());
    // To B, which refuses it; so not to A, which asks for it.
    chooses(&mut on, &b).unwrap();
    on.bench
        .until_shown("! Wrong user or password", true)
        .unwrap();
    on.bench.press(ESC).unwrap();
    list_is_back(&mut on).unwrap();
    assert_eq!(logins(&refuses), given());
    let short = a.strip_prefix("http://").unwrap();
    chooses(&mut on, short).unwrap();
    form(&mut on, short).unwrap();
    assert!(!on.has("•") && logins(&takes).is_empty());
    on.bench.types("typed").unwrap();
    on.bench.press(ENTER).unwrap();
    status_opens(&mut on).unwrap();
    disconnects(&mut on).unwrap();
    assert_eq!(logins(&takes), [login("ubnt", "typed")]);
    // And to A after that session.
    chooses(&mut on, short).unwrap();
    status_opens(&mut on).unwrap();
    assert_eq!(logins(&takes), given());

    // A typed address, whose form gets another one in place of it, which is refused.
    let mut on = line.real("connecting-another").unwrap();
    remember_device(&on.bench.data, &a, "ubnt");
    on.turns(1).unwrap();
    goes_to(&mut on, &b).unwrap();
    form(&mut on, &b).unwrap();
    on.bench.press(ENTER).unwrap();
    for _ in 0..5 {
        on.bench.press(KeyCode::Backspace).unwrap();
    }
    on.bench.types("another").unwrap();
    on.bench.press(ENTER).unwrap();
    on.bench
        .until_shown("! Wrong user or password", true)
        .unwrap();
    on.bench.press(ESC).unwrap();
    list_is_back(&mut on).unwrap();
    assert_eq!(logins(&refuses), [login("ubnt", "another")]);
    chooses(&mut on, &a).unwrap();
    status_opens(&mut on).unwrap();
    assert_eq!(logins(&takes), given());
}

/// A program that connects at once, with nothing to ask.
fn at_once(address: &str) -> Line {
    Line {
        user: Some("ubnt"),
        password: Some("made-up"),
        device: Some(address.to_owned()),
        ..Line::with(&[("127.0.0.180:2", "one")])
    }
}

/// E03-REQ-115, 116.4: a status and a configuration that fail after the login, and Esc in "Reading…".
#[test]
fn back_to_the_list_after_the_login() {
    let _turn = speaking("en");
    let good = || ok(tower().to_string());
    for (site, title, text) in [
        (site().with(STATUS, [good(), page_of(500)]), "Error", "500"),
        (
            site().with("GET /getcfg.cgi", [page_of(500)]),
            "Error",
            "500",
        ),
        (
            site().with(STATUS, [good(), NONE.to_vec()]),
            "Error",
            "cut the connection",
        ),
    ] {
        let (_web, at) = web(site).unwrap();
        let mut on = at_once(&format!("http://{at}"))
            .real("connecting-back")
            .unwrap();
        on.bench.until_shown(&format!("─ {title} ─"), true).unwrap();
        tells(&mut on, title, text).unwrap();
        list_is_back(&mut on).unwrap();
        assert_eq!(remembered(&on.bench.data), [&*at, "127.0.0.180:2"]);
        // (`DEVICE` started it: the first row, which is that antenna's)
        assert!(focused(&on.bench.shown()).starts_with(&at));
    }

    let (web, at) = web(site()).unwrap();
    let mut on = at_once(&format!("http://{at}"))
        .real("connecting-esc")
        .unwrap();
    web.hold();
    on.turns(1).unwrap();
    for _ in 0..4 {
        web.wait().unwrap();
        web.let_one_go().unwrap();
    }
    web.wait().unwrap();
    on.bench.until_shown(READING, true).unwrap();
    assert!(on.has(" Status ") && on.bench.shown().row(0).starts_with(" Tower  LiteBeam 5AC"));
    on.bench.press(ESC).unwrap();
    web.let_go().unwrap();
    on.bench.until_idle().unwrap();
    list_is_back(&mut on).unwrap();
    assert!(!on.has("Got it"));
    assert_eq!(remembered(&on.bench.data), [&*at, "127.0.0.180:2"]);
    let asked = pages(&web.log);
    assert_eq!(asked, [PROBE[0], PROBE[1], LOGIN, STATUS, STATUS]);
}

/// E03-REQ-116 to 116.3, 120.1, 137, 138.3: the panel and the antenna's bar under "Reading…", which waits
/// for the second status; its two notices over them; and then Status with the focus, with no key.
#[test]
fn status_opens_by_itself() {
    let repeated = configuration("wireless.1.ssid=one\nwireless.1.ssid=other\n");
    every(|case| {
        for (waits, notices) in [(1.0, 2), (3.0, 2), (0.0, 0)] {
            let mut site = site();
            if notices > 0 {
                site = site.with("GET /getcfg.cgi", [waiting(&repeated)]);
            }
            let (web, at) = web(site).unwrap();
            let line = at_once(&format!("http://{at}")).of(case);
            web.hold();
            let mut on = line.real("connecting-opens").unwrap();
            on.turns(1).unwrap();
            for _ in 0..4 {
                web.wait().unwrap();
                web.let_one_go().unwrap();
            }
            web.wait().unwrap();
            let reading = spoken(case, READING, "Leyendo el estado y la");
            on.bench.until_shown(&reading, true).unwrap();
            // The panel, the bar and `…`, under it.
            let under = |on: &On| {
                let shown = on.bench.checked();
                let bar = shown.row(0);
                assert!(
                    bar.starts_with(" Tower ") && bar.contains(&at[..11]),
                    "{bar}"
                );
                assert_eq!(bar.contains("LiteBeam 5AC"), case.size.0 >= 80, "{bar}");
                let status = spoken(case, " Status ", " Estado ");
                assert_eq!(shown.has(&status), case.size.0 >= 80);
            };
            under(&on);
            assert!(on.has(&spoken(case, "─ Link ─", "─ Enlace ─")) && on.has("…"));
            on.clock.pass(waits);
            web.let_go().unwrap();
            if notices > 0 {
                let title = spoken(case, "─ Repeated keys ─", "─ Claves repetidas ─");
                on.bench.until_shown(&title, true).unwrap();
                under(&on);
                on.bench.press(ENTER).unwrap();
                let title = spoken(case, "─ Configuration ─", "─ Configuración ─");
                on.bench.until_shown(&title, true).unwrap();
                under(&on);
                // (its warnings come yet, and then what Status asks, which waits)
                web.hold();
                on.bench.press(ENTER).unwrap();
                web.wait().unwrap();
                web.let_one_go().unwrap();
            }
            on.bench
                .until("a session", |bench| bench.app.is_connected())
                .unwrap();
            on.turns(1).unwrap();
            let shown = on.bench.checked();
            let back = spoken(case, "Esc back", "Esc volver");
            assert!(on.bench.keys().contains(&back), "{}", on.bench.keys());
            let heading = spoken(case, "─ Link with shed", "─ Enlace con shed");
            assert!(shown.has(&heading), "{:#?}", shown.rows());
            let ago = spoken(case, " · 3 s ago ─", " · hace 3 s ─");
            assert_eq!(shown.has(&ago), waits >= 3.0, "{:#?}", shown.rows());
            // (the bar's signal goes with values that are not old)
            let row = shown.row(0);
            assert_eq!(row.contains("-62 dBm"), waits < 3.0, "{row}");
            if notices > 0 {
                web.wait().unwrap();
                web.let_go().unwrap();
                on.bench.until_shown(&ago, false).unwrap();
                on.bench.until_shown("-62 dBm ", true).unwrap();
            }
        }
    });
}

/// The board of an antenna with airView: its second radio is not in its web.
fn gen2() -> Value {
    json!({"radio.1.chains": 2, "radio.2.web_exclude": 1})
}

/// An airOS 6 with that board, and a status that Status shows.
fn six() -> Site {
    let host = json!({"hostname": "Tower", "fwversion": "v6.3.26"});
    let board = "radio.1.chains=2\nradio.2.web_exclude=1\n";
    Site::v6()
        .status(&with(&tower(), json!({ "host": host })))
        .with("GET /getboardinfo.sh", [ok(board)])
}

/// E03-REQ-121, 121.4 to 121.6, 121.9, 121.10: the panel as the first progress after the login is in sight, and as
/// Status opens, with the boards of the Python's `airview_offered`: airView is there both times, or neither;
/// or only as Status opens, where the login does not give its board.
#[test]
fn the_sections_of_each_board() {
    let _turn = speaking("en");
    let board = |board: &Value| site().with("POST /api/auth", [api_with(1, board)]);
    let gen3 = with(&gen2(), json!({"feature.g3": "1"}));
    let page = "radio.1.chains=2\nradio.2.web_exclude=1\n";
    let late = board(&json!(null)).with("GET /getboardinfo.sh", [ok(page)]);
    let never = board(&json!(null)).with("GET /getboardinfo.sh", [ok("radio.1.chains=2\n")]);
    let station = with(
        &tower(),
        json!({"wireless": made_status("sta-ptmp", &[made_station()])["wireless"]}),
    );
    let whole = [
        "Status",
        "Stations",
        "Graphs",
        "Alignment",
        "airView",
        "",
        "Program",
    ];
    let less = ["Status", "Stations", "Graphs", "Alignment", "", "Program"];
    let of_station = whole.map(|name| {
        if name == "Stations" {
            "Access point"
        } else {
            name
        }
    });
    let cases: [(Site, &[&str], &[&str]); 7] = [
        (board(&gen2()), &whole, &whole),
        (board(&gen2()).status(&station), &of_station, &of_station),
        (board(&json!({"radio.1.chains": 2})), &less, &less),
        (board(&gen3), &less, &less),
        (late, &less, &whole),
        (never, &less, &less),
        (
            six(),
            &["Status", "Alignment", "", "Program"],
            &["Status", "Alignment", "", "Program"],
        ),
    ];
    for (site, first, then) in cases {
        let (web, at) = web(site).unwrap();
        // (each request is kept, so that the panel is seen before the next one is answered)
        web.hold();
        let mut on = at_once(&format!("http://{at}"))
            .real("connecting-board")
            .unwrap();
        let named = |on: &On| panel(&on.bench.shown());
        let mut held = 0;
        on.bench
            .until("the panel", |bench| {
                if panel(&bench.shown()).is_empty() && web.wait_a_little() {
                    held += 1;
                    let _ = web.let_one_go();
                }
                !panel(&bench.shown()).is_empty()
            })
            .unwrap();
        assert!(on.has(READING) && !on.bench.app.is_connected(), "{held}");
        assert_eq!(named(&on), first);
        web.let_go().unwrap();
        status_opens(&mut on).unwrap();
        assert_eq!(named(&on), then);
        // (and as it reads on)
        on.passes("a reading", |_| web.log.len() > 12).unwrap();
        assert_eq!(named(&on), then);
    }
}

/// E03-REQ-120, 120.5, 121, 121.2, 121.8, 117, 117.1: the panel's rows on each airOS, and nothing asked for 5 s
/// while it has the focus, on each of them, with its sentence for those of the Python's Tools menu.
#[test]
fn the_panel_asks_nothing() {
    let _turn = speaking("en");
    let whole = site().with("POST /api/auth", [api_with(1, &gen2())]);
    let eight = [
        "Status",
        "Stations",
        "Graphs",
        "Alignment",
        "airView",
        "",
        "Program",
    ];
    let aligns = "Align the antenna: the signal of the link, live";
    let airview = "airView: the spectrum the device hears, live";
    for (site, expected) in [
        (whole, &eight[..]),
        (six(), &["Status", "Alignment", "", "Program"]),
    ] {
        let (web, at) = web(site).unwrap();
        let mut on = at_once(&format!("http://{at}"))
            .real("connecting-panel")
            .unwrap();
        status_opens(&mut on).unwrap();
        on.bench.press(ESC).unwrap();
        on.bench.until_shown(PANEL, true).unwrap();
        let rows = on.bench.shown().rows();
        let panel = rows[1..29].iter();
        let panel: Vec<String> = panel
            .map(|row| row.split('│').next().unwrap_or_default().trim().to_owned())
            .collect();
        let (its, after) = panel[1..].split_at(expected.len());
        assert_eq!(its, expected);
        assert!(after.iter().all(String::is_empty), "{panel:?}");
        // (the read under way, if there is one, ends)
        on.turns(20).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        web.log.take();
        let mut seen = Vec::new();
        for n in 0..10 {
            on.bench
                .press(if n < 5 { DOWN } else { KeyCode::Up })
                .unwrap();
            on.clock.pass(0.5);
            on.turns(5).unwrap();
            seen.extend([aligns, airview].into_iter().filter(|text| on.has(text)));
        }
        let its = match expected.len() {
            7 => vec![aligns, airview, airview, aligns],
            _ => vec![aligns; 2],
        };
        assert_eq!(seen, its);
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(pages(&web.log), [""; 0]);
    }
}

/// E03-REQ-122: what Status takes of the session: its configuration's NTP client and coordinates, its
/// board's GPS, and the full version of its login.
#[test]
fn status_has_what_the_session_knows() {
    let _turn = speaking("en");
    let mut status = tower();
    status["gps"] = json!({"fix": 0});
    let cfg = "ntpclient.status=enabled\nntpclient.1.status=enabled\nntpclient.1.server=ntp.example\n\
               system.latitude=10.5\nsystem.longitude=20.5\n";
    let info = json!({"boardinfo": {"feature.gps": "1"}, "fullVersion": FIRMWARE});
    let session = "X-CSRF-ID: made-up\r\nSet-Cookie: AIROS_1=made-up; Path=/\r\n";
    let site = site()
        .status(&status)
        .with("GET /getcfg.cgi", [ok(configuration(cfg))])
        .with(LOGIN, [common::page(200, session, info.to_string())]);
    let (_web, at) = web(site).unwrap();
    let mut on = at_once(&format!("http://{at}"))
        .real("connecting-knows")
        .unwrap();
    status_opens(&mut on).unwrap();
    let mut seen = on.bench.shown().rows();
    for _ in 0..4 {
        on.bench.press(KeyCode::PageDown).unwrap();
        seen.extend(on.bench.shown().rows());
    }
    let has = |text: &str| {
        assert!(
            seen.iter().any(|row| row.contains(text)),
            "{text}: {seen:#?}"
        )
    };
    has("Distance (coord.)");
    has("─ GPS ─");
    has("v8.7.19 (WA)"); // (its status says another one)
    let ntp = seen.iter().find(|row| row.contains(" NTP ")).unwrap();
    assert!(!ntp.contains("disabled"), "{ntp}");
}

/// E03-REQ-117 to 117.3, INV-5: the end of a session whose status waits, and where its antenna is in the
/// list: first, also as another program left it third.
#[test]
fn a_session_ends_in_the_list() {
    let _turn = speaking("en");
    let (web, at) = web(site()).unwrap();
    let mut on = at_once(&format!("http://{at}"))
        .real("connecting-ends")
        .unwrap();
    status_opens(&mut on).unwrap();
    for other in ["192.0.2.8", "192.0.2.9"] {
        remember_device(&on.bench.data, other, "other");
    }
    assert_eq!(remembered(&on.bench.data)[2], at);
    web.hold();
    on.clock.pass(1.0);
    web.wait().unwrap();
    on.bench.presses(&[ESC, ESC, KeyCode::Left, ENTER]).unwrap();
    assert!(on.has("Disconnecting…"), "{:#?}", on.bench.shown().rows());
    on.clock.pass(2.0);
    web.let_go().unwrap();
    list_is_back(&mut on).unwrap();
    let expected = [&*at, "192.0.2.9", "192.0.2.8", "127.0.0.180:2"];
    assert_eq!(remembered(&on.bench.data), expected);
    assert!(focused(&on.bench.shown()).starts_with(&at));

    // A folder that cannot be written: it is where it was, and the first row has the focus.
    on.bench.press(ENTER).unwrap();
    on.bench.until_shown(CLEAR, true).unwrap();
    on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
    status_opens(&mut on).unwrap();
    remember_device(&on.bench.data, "192.0.2.8", "other");
    let folder = on.bench.data.path().to_owned();
    let mode = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode)).unwrap();
    mode(0o500);
    let ended = disconnects(&mut on);
    mode(0o700);
    ended.unwrap();
    assert_eq!(remembered(&on.bench.data)[..2], ["192.0.2.8", &*at]);
    assert!(focused(&on.bench.shown()).starts_with("192.0.2.8"));
}

/// E03-REQ-117.3: an address with its port 80 is remembered with no port, and its row has the focus too.
/// It is in a namespace, where that port is free.
#[test]
fn an_address_that_is_remembered_shorter() {
    if outside("an_address_that_is_remembered_shorter").unwrap() {
        return;
    }
    let _turn = speaking("en");
    let _web = Holding::new("127.0.0.170:80", site()).unwrap();
    let mut on = at_once("http://127.0.0.170:80/")
        .real("connecting-port")
        .unwrap();
    status_opens(&mut on).unwrap();
    disconnects(&mut on).unwrap();
    assert_eq!(remembered(&on.bench.data)[0], "127.0.0.170");
    assert!(focused(&on.bench.shown()).starts_with("127.0.0.170 "));
}
