//! The list before connecting (E03-REQ-99 to 99.14, 100, 108 to 108.5, 109.1, 114.3, 114.4, 118.1, 119 to
//! 119.4, 120.4, 141.2, 141.3): `sections::connect` and `sections::program`, whose commands a script of the
//! test runs. Every user and password here is made up.

mod real;
mod screens;
mod stage;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use airos_tui::app::state::Over;
use airos_tui::ui::theme::Token;
use airos_tui_flows::channel::{End, What};
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_io::recent::{RECENT_FILE, forget_devices, remember_device};
use airos_tui_io::settings::Colors;
use ratatui::crossterm::event::{Event, KeyCode};
use real::{Line, focused, remembered, snapshot};
use screens::{Case, Drawn, every, speaking, spoken};
use serde_json::json;
use stage::{Loop, R};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const DOWN: KeyCode = KeyCode::Down;
const UP: KeyCode = KeyCode::Up;
const END: KeyCode = KeyCode::End;
const HOME: KeyCode = KeyCode::Home;

const ANOTHER: &str = "Another address…";
const FORGET: &str = "Forget these devices";
const PROGRAM: &str = "Program: colors and help";
const BOX: &str = "┌─ Connect ─";
const REMEMBERED: &str = "The address and the user are remembered, never the password.";

const THREE: [(&str, &str); 3] = [
    ("10.1.0.1", "ubnt"),
    ("10.1.0.2:8443", "admin"),
    ("tower", ""),
];

/// The window's rows, with no borders of the panel nor spaces at their ends.
fn rows(shown: &Drawn) -> Vec<String> {
    let rows = shown.rows().into_iter();
    rows.map(|row| row.trim().to_owned()).collect()
}

/// The text of the window from `from` on, its lines joined.
fn joined(shown: &Drawn) -> String {
    rows(shown).join(" ")
}

/// A text with no spaces.
fn bare(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The rows inside the box over the list, with no spaces.
fn inside(shown: &Drawn) -> Vec<String> {
    let rows = shown.rows().into_iter();
    let row = |row: String| {
        let (_, row) = row.split_once('│')?;
        row.rsplit_once('│').map(|(row, _)| bare(row))
    };
    rows.filter_map(row).collect()
}

fn no_answer() -> End {
    End::Failed(Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    })
}

/// E03-REQ-99.1 to 99.4, 99.9, 99.14, 141 to 143: the rows of each `recent.json`, all of them through ↑↓, and
/// nothing connected.
#[test]
fn it_has_its_rows() {
    let many = |n: usize| -> Vec<(String, String)> {
        let device = |i| {
            let user = if i == 3 { "" } else { "ubnt" };
            (format!("10.1.0.{i}"), user.to_owned())
        };
        (1..=n).map(device).collect()
    };
    every(|case| {
        let another = spoken(case, ANOTHER, "Otra dirección…");
        let search = spoken(
            case,
            "Search for antennas on your network (no user or password)",
            "Buscar antenas en tu red (sin usuario ni contraseña)",
        );
        let forget = spoken(case, FORGET, "Olvidar estos equipos");
        let program = spoken(case, PROGRAM, "Programa: colores y ayuda");
        for (count, file) in [
            (0, None),
            (1, None),
            (10, None),
            (11, None),
            (0, Some("{no")),
        ] {
            let line = Line {
                recent: many(count),
                file,
                ..Line::default()
            };
            let mut on = line.of(case).scripted("list-rows").unwrap();
            on.bench.turn().unwrap();
            let shown = on.bench.checked();
            // The bar.
            let bar = shown.row(0);
            assert!(bar.starts_with(concat!(" airos-tui ", env!("CARGO_PKG_VERSION"), "  ")));
            let none = spoken(case, "  not connected ", "  sin conexión ");
            assert!(bar.ends_with(&none), "{bar}");
            let shown = rows(&shown);
            let recent = spoken(case, "─ Recent devices ──", "─ Recientes ──");
            let others = spoken(case, "─ Other ways ──", "─ Otras formas ──");
            let headed = |title: &str| shown.iter().filter(|row| row.starts_with(title)).count();
            assert_eq!(headed(&recent), usize::from(count > 0));
            let whole = case.size.1 > 20 || count < 10;
            assert!(headed(&others) == 1 || !whole, "{shown:#?}");
            let leaves = spoken(case, "Esc exit", "Esc salir");
            assert!(shown.last().unwrap().contains(&leaves), "{shown:#?}");

            // Every row, in its order.
            let mut expected: Vec<Vec<String>> = many(count.min(10))
                .into_iter()
                .map(|(at, user)| [at, user].into_iter().filter(|t| !t.is_empty()).collect())
                .collect();
            expected.push(vec![another.clone()]);
            expected.push(vec![search.clone()]);
            if count > 0 {
                expected.push(vec![forget.clone()]);
            }
            expected.push(vec![program.clone()]);
            for (i, row) in expected.iter().enumerate() {
                let now = on.bench.checked();
                let words: Vec<String> = (focused(&now).split("  "))
                    .map(|text| text.trim().to_owned())
                    .filter(|text| !text.is_empty())
                    .collect();
                let what = format!("{i} of {count} at {case:?}");
                if let Some(cut) = words[0].strip_suffix('…') {
                    // (whole in its help line)
                    assert!(row.len() == 1 && row[0].starts_with(cut), "{what}");
                    let all = bare(&joined(&now));
                    assert!(all.contains(&bare(&row[0])), "{what}: {all}");
                } else {
                    assert_eq!(words, *row, "{what}");
                }
                on.bench.press(DOWN).unwrap();
            }
            for _ in 0..expected.len() {
                on.bench.press(UP).unwrap();
            }
            assert!(focused(&on.bench.shown()).starts_with(&expected[0][0]));
            assert_eq!(on.flows.started(), 0);
        }
    });
}

/// E03-REQ-99.5, 99.6, 109.1, 114: what the help line says of a recent device, and the user and the
/// password that Enter gives.
#[test]
fn the_help_line_says_what_enter_does() {
    let password = "made-up-password";
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let case = Case {
            size: (98, 30),
            language: if language == "en" { "en" } else { "es" },
            look: screens::DARK,
        };
        let remembered = spoken(
            &case,
            REMEMBERED,
            "Se recuerdan la dirección y el usuario, nunca la contraseña.",
        );
        for given in [None, Some("root")] {
            for password in [None, Some(""), Some(password)] {
                for (row, (at, theirs)) in THREE.iter().enumerate() {
                    let line = Line {
                        user: given,
                        password,
                        ..Line::with(&THREE)
                    };
                    let mut on = line.scripted("list-help").unwrap();
                    on.bench.turn().unwrap();
                    on.bench.presses(&vec![DOWN; row]).unwrap();
                    let user = given.or(Some(*theirs).filter(|user| !user.is_empty()));
                    let all = joined(&on.bench.checked());
                    let asks = |user: &str| {
                        spoken(
                            &case,
                            &format!("Enter asks for the password of {user} at {at}. {remembered}"),
                            &format!("Intro pide la contraseña de {user} en {at}. {remembered}"),
                        )
                    };
                    match user.filter(|_| password.is_none()) {
                        Some(user) => assert!(all.contains(&asks(user)), "{all}"),
                        None => {
                            let first = spoken(&case, "Enter asks", "Intro pide");
                            assert!(all.contains(&remembered) && !all.contains(&first));
                        }
                    }
                    let does = spoken(&case, "Enter connect", "Intro conectar");
                    assert!(on.bench.keys().contains(&does), "{}", on.bench.keys());
                    on.bench.press(ENTER).unwrap();
                    stage::patiently("it", || on.flows.started() == 1).unwrap();
                    stage::patiently("it", || on.flows.ran().len() == 1).unwrap();
                    let to = on.flows.to().unwrap();
                    assert_eq!(to.target, *at);
                    assert_eq!(to.user.as_deref(), user);
                    assert!(to.password.as_deref() == password);
                    assert_eq!(to.suggested, "ubnt");
                }
            }
        }
    }
}

/// Connects with the row in the focus, which ends so.
fn tries(on: &mut Loop, says: Option<What>, end: End) -> R<()> {
    let ran = on.flows.ran().len();
    on.bench.press(ENTER)?;
    stage::patiently("it", || on.flows.ran().len() > ran)?;
    if let Some(says) = says {
        on.flows.sends(says)?;
    }
    let told = matches!(end, End::Failed(_));
    on.flows.ends(end)?;
    if told {
        on.bench.until_shown("Got it", true)?;
        on.bench.press(ENTER)?;
    }
    on.bench.until_idle()?;
    Ok(())
}

/// E03-REQ-114.3, 114.4: `AIROS_PASSWORD` goes with each connection until an antenna refuses it, and again
/// after a session; and the help line says so.
#[test]
fn the_password_of_the_environment_until_it_is_refused() {
    let _turn = speaking("en");
    let line = Line {
        password: Some("made-up-password"),
        ..Line::with(&THREE)
    };
    let mut on = line.scripted("list-password").unwrap();
    on.bench.turn().unwrap();
    let has = |on: &Loop| on.flows.to().unwrap().password.is_some();
    let asks = |on: &Loop| on.has("Enter asks for the password of");
    assert!(!asks(&on));
    tries(&mut on, None, no_answer()).unwrap();
    assert!(has(&on) && !asks(&on));
    tries(&mut on, Some(What::Refused), End::NotConnected).unwrap();
    assert!(has(&on) && asks(&on));
    tries(&mut on, None, End::NotConnected).unwrap();
    assert!(!has(&on) && asks(&on));

    let ran = on.flows.ran().len();
    on.bench.press(ENTER).unwrap();
    stage::patiently("it", || on.flows.ran().len() > ran).unwrap();
    assert!(!has(&on));
    on.logs_in_tower(snapshot(&json!({}), 1000.0)).unwrap();
    on.flows.ends(End::Stay).unwrap(); // (Status's)
    on.bench.presses(&[ESC, ESC, KeyCode::Left, ENTER]).unwrap();
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_idle().unwrap();
    assert!(!asks(&on));
    tries(&mut on, None, End::NotConnected).unwrap();
    assert!(has(&on));
    // (the user of the session before, for who has none)
    on.bench.presses(&[DOWN, DOWN]).unwrap();
    tries(&mut on, None, End::NotConnected).unwrap();
    let to = on.flows.to().unwrap();
    assert_eq!((to.target.as_str(), to.user), ("tower", None));
    assert_eq!(to.suggested, "ubnt");
}

/// E03-REQ-99.7, 99.8, 99.14: the list that comes back is read again, the focus on the row that was
/// chosen, or on the first one if it is gone.
#[test]
fn it_comes_back_to_its_row() {
    let _turn = speaking("en");
    let mut on = Line::with(&THREE).scripted("list-back").unwrap();
    let data = on.bench.data.clone();
    on.bench.turn().unwrap();
    on.bench.press(DOWN).unwrap();
    let starts = |on: &Loop, text: &str| {
        let row = focused(&on.bench.shown());
        assert!(row.starts_with(text), "{row}, not {text}");
    };
    tries(&mut on, None, End::NotConnected).unwrap();
    starts(&on, "10.1.0.2:8443");
    // (another program connected to another antenna meanwhile)
    remember_device(&data, "192.0.2.9", "other");
    tries(&mut on, None, no_answer()).unwrap();
    starts(&on, "10.1.0.2:8443");
    assert!(on.has("192.0.2.9"));

    on.bench.press(END).unwrap();
    starts(&on, PROGRAM);
    remember_device(&data, "192.0.2.10", "other");
    on.bench.presses(&[ENTER, ESC]).unwrap();
    starts(&on, PROGRAM);
    assert!(on.has("192.0.2.10"));

    on.bench.presses(&[UP, UP, UP]).unwrap();
    starts(&on, ANOTHER);
    remember_device(&data, "192.0.2.11", "other");
    on.bench.press(ENTER).unwrap();
    assert!(on.has(BOX));
    on.bench.press(ESC).unwrap();
    starts(&on, ANOTHER);
    assert!(on.has("192.0.2.11"));

    // The one that was chosen is gone: the first row.
    on.bench.presses(&[HOME, DOWN, DOWN, DOWN, DOWN]).unwrap();
    starts(&on, "10.1.0.2:8443");
    let ran = on.flows.ran().len();
    on.bench.press(ENTER).unwrap();
    stage::patiently("it", || on.flows.ran().len() > ran).unwrap();
    forget_devices(&data).unwrap();
    remember_device(&data, "192.0.2.20", "");
    remember_device(&data, "192.0.2.21", "");
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_shown("192.0.2.21", true).unwrap();
    starts(&on, "192.0.2.21");
}

/// What the address box starts with, opened from the list and left there.
fn offered(on: &mut Loop) -> R<String> {
    on.bench.press(HOME)?;
    while !focused(&on.bench.shown()).starts_with(ANOTHER) {
        on.bench.press(DOWN)?;
    }
    on.bench.press(ENTER)?;
    let shown = on.bench.checked();
    assert!(shown.has(BOX));
    let text = "IP or name of the device (http://IP:port or https://IP work too).";
    let inside = inside(&shown);
    let whole = "Leave it empty to search for antennas on your network, with no user or password:";
    for text in [text, whole] {
        assert!(inside.concat().contains(&bare(text)), "{inside:#?}");
    }
    // (the field is the row after the text)
    let last = inside.iter().rposition(|row| row.ends_with("password:"));
    let mut after = inside.iter().skip(last.ok_or("no text")? + 1);
    let field = after.find(|row| !row.is_empty()).ok_or("no field")?.clone();
    on.bench.press(ESC)?;
    assert!(!on.has(BOX));
    Ok(field)
}

/// E03-REQ-99.10, 99.11, 112: the address that the box starts with.
#[test]
fn the_address_box_starts_with_the_last_one() {
    let _turn = speaking("en");
    let mut on = Line::default().scripted("list-address").unwrap();
    on.bench.turn().unwrap();
    assert_eq!(offered(&mut on).unwrap(), "192.168.1.20");
    let mut on = Line::with(&THREE).scripted("list-address").unwrap();
    on.bench.turn().unwrap();
    assert_eq!(offered(&mut on).unwrap(), "10.1.0.1");
    on.bench.presses(&[HOME, DOWN, DOWN]).unwrap();
    tries(&mut on, None, no_answer()).unwrap();
    assert_eq!(offered(&mut on).unwrap(), "tower");

    // After a `DEVICE` that failed; and after forgetting.
    let given = Line {
        device: Some("192.0.2.5".to_owned()),
        ..Line::with(&THREE)
    };
    let mut on = given.scripted("list-address").unwrap();
    on.bench.turn().unwrap();
    on.flows.ends(no_answer()).unwrap();
    on.bench.until_shown("Got it", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert!(focused(&on.bench.shown()).starts_with("10.1.0.1"));
    assert_eq!(offered(&mut on).unwrap(), "192.0.2.5");
    for tried in [false, true] {
        let mut on = Line::with(&THREE).scripted("list-address").unwrap();
        on.bench.turn().unwrap();
        if tried {
            tries(&mut on, None, no_answer()).unwrap();
        }
        on.bench
            .presses(&[END, UP, ENTER, KeyCode::Left, ENTER])
            .unwrap();
        let expected = if tried { "10.1.0.1" } else { "192.168.1.20" };
        assert_eq!(offered(&mut on).unwrap(), expected);
    }
}

/// E03-REQ-99.13: an address has no spaces around it, as the Python's `strip` takes them. (An empty one
/// searches: `searching.rs`.)
#[test]
fn an_address_without_its_spaces() {
    let _turn = speaking("en");
    let mut on = Line::default().scripted("list-spaces").unwrap();
    on.bench.turn().unwrap();
    on.bench.press(ENTER).unwrap();
    for _ in 0.."192.168.1.20".len() {
        on.bench.press(KeyCode::Backspace).unwrap();
    }
    // (`c` and `?` are letters there)
    on.bench.types("  \u{a0}c?.example ").unwrap();
    assert!(on.has("c?.example"));
    on.bench.press(ENTER).unwrap();
    stage::patiently("it", || !on.flows.ran().is_empty()).unwrap();
    let to = on.flows.to().unwrap();
    assert_eq!((to.target.as_str(), to.user), ("c?.example", None));
}

/// Opens the question of forgetting, from the list.
fn asks_to_forget(on: &mut Loop) -> R<()> {
    on.bench.presses(&[END, UP])?;
    assert!(focused(&on.bench.shown()).starts_with(FORGET));
    on.bench.press(ENTER)?;
    Ok(())
}

/// E03-REQ-108 to 108.3, 108.5: the question with its text, "Keep them" first, and what each answer does.
#[test]
fn forgetting_asks_first() {
    every(|case| {
        for count in [1, 3] {
            let line = Line::with(&THREE[..count]).of(case);
            let mut on = line.scripted("list-forget").unwrap();
            let settings = on.bench.data.path().join("settings.json");
            fs::write(&settings, "{}").unwrap();
            let file = on.bench.data.path().join(RECENT_FILE);
            let before = fs::read(&file).unwrap();
            on.bench.turn().unwrap();
            on.bench.presses(&[END, UP, ENTER]).unwrap();
            let shown = on.bench.checked();
            let title = spoken(case, BOX, "┌─ Conectar ─");
            assert!(shown.has(&title));
            let path = file.display();
            let text = spoken(
                case,
                &format!("Forget the {count} recent device(s)? ({path} is removed.)"),
                &format!("¿Olvidar los {count} equipo(s) reciente(s)? (Se borra {path}.)"),
            );
            let all = inside(&shown).concat();
            assert!(all.contains(&bare(&text)), "{all}");
            let keep = spoken(case, "Keep them", "Conservarlos");
            let at = shown.find(&keep).unwrap();
            assert_eq!(shown.cell(at.0, at.1).bg, shown.look.color(Token::Accent));
            for keys in [&[ENTER][..], &[ESC], &[KeyCode::Left, ESC]] {
                on.bench.presses(keys).unwrap();
                assert!(!on.has(&title));
                assert_eq!(fs::read(&file).unwrap(), before);
                assert!(on.has("10.1.0.1"));
                on.bench.press(ENTER).unwrap();
                assert!(on.has(&title));
            }
            on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
            assert!(!file.exists());
            assert_eq!(fs::read_to_string(&settings).unwrap(), "{}");
            let recent = spoken(case, "Recent devices", "Recientes");
            assert!(!on.has(&title) && !on.has(&recent) && !on.has("10.1.0.1"));
            let another = spoken(case, ANOTHER, "Otra dirección…");
            assert!(focused(&on.bench.checked()).starts_with(&another));
            assert_eq!(on.flows.started(), 0);
        }
    });
}

/// E03-REQ-108.4: a folder that cannot be written, and a file that is already gone.
#[test]
fn forgetting_that_fails() {
    let _turn = speaking("en");
    let mut on = Line::with(&THREE).scripted("list-kept").unwrap();
    let folder = on.bench.data.path().to_owned();
    on.bench.turn().unwrap();
    asks_to_forget(&mut on).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).unwrap();
    let as_root = fs::write(folder.join("probe"), "").is_ok();
    on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).unwrap();
    if !as_root {
        assert!(on.has("┌─ Error ─") && on.has("Permission denied"));
        on.bench.press(ENTER).unwrap();
        assert!(!on.has("┌─ Error ─") && on.has("10.1.0.2:8443"));
        assert!(focused(&on.bench.shown()).starts_with(FORGET));
        assert_eq!(remembered(&on.bench.data).len(), 3);
        on.bench.press(ENTER).unwrap();
        forget_devices(&on.bench.data).unwrap();
        on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
    }
    assert!(!on.has("Error") && !on.has("10.1.0.2:8443"));
    assert!(focused(&on.bench.shown()).starts_with(ANOTHER));
}

/// The rows of "Program", as they are.
fn program(on: &Loop) -> Vec<String> {
    let rows = rows(&on.bench.checked());
    let starts = |row: &&String| {
        let names = ["Colors: ", "Panel: ", "Help", "Version: "];
        let row = row.rsplit('│').next().unwrap_or_default().trim();
        names.iter().any(|name| row.starts_with(name))
    };
    let cut = |row: &String| row.rsplit('│').next().unwrap_or_default().trim().to_owned();
    rows.iter().filter(starts).map(cut).collect()
}

/// E03-REQ-119 to 119.4: "Program" from the list.
#[test]
fn program_from_the_list() {
    let _turn = speaking("en");
    const VERSION: &str = concat!("Version: airos-tui ", env!("CARGO_PKG_VERSION"));
    let mut on = Line::with(&THREE).scripted("list-program").unwrap();
    on.bench.turn().unwrap();
    on.bench.press(END).unwrap();
    assert!(joined(&on.bench.shown()).contains("The colors, the panel, the help and the version."));
    on.bench.press(ENTER).unwrap();
    assert_eq!(program(&on), ["Colors: dark", "Help", VERSION]);
    assert!(on.has("─ Program ──") && !on.has("Recent devices"));
    assert!(
        on.bench.keys().contains("Enter change it"),
        "{}",
        on.bench.keys()
    );
    // (each way that changes them says so there, and is kept)
    let settings = on.bench.data.path().join("settings.json");
    for (code, colors, name) in [
        (ENTER, Colors::Light, "light"),
        (KeyCode::Char('c'), Colors::Dark, "dark"),
        (KeyCode::Char('c'), Colors::Light, "light"),
        (ENTER, Colors::Dark, "dark"),
    ] {
        on.bench.press(code).unwrap();
        assert_eq!(program(&on)[0], format!("Colors: {name}"), "{code}");
        assert!(fs::read_to_string(&settings).unwrap().contains(name));
        assert_eq!(airos_tui_io::settings::colors(&on.bench.data), colors);
    }
    let before = on.bench.shown().rows();
    on.bench.press(KeyCode::Tab).unwrap();
    assert_eq!(on.bench.shown().rows(), before);
    on.bench.presses(&[DOWN, ENTER]).unwrap();
    assert!(on.has("The colors, the panel, the help and the version."));
    // (its keys, with none for a panel)
    assert!(on.has("c  colors") && !on.has("Tab  panel"));
    assert!(program(&on).is_empty());
    on.bench.press(ESC).unwrap();
    assert_eq!(program(&on).len(), 3);
    on.bench.press(DOWN).unwrap();
    let before = on.bench.shown().rows();
    assert!(focused(&on.bench.shown()).starts_with(VERSION));
    assert!(!on.bench.keys().contains("Enter"), "{}", on.bench.keys());
    on.bench.press(ENTER).unwrap();
    assert_eq!(on.bench.shown().rows(), before);
    on.bench.press(ESC).unwrap();
    assert!(focused(&on.bench.shown()).starts_with(PROGRAM));
    assert_eq!(on.flows.started(), 0);
}

/// E03-REQ-119 to 119.4, 120.4, 121: the same in a session, with the panel's row; and its sentence beside
/// the panel.
#[test]
fn program_from_the_panel() {
    let _turn = speaking("en");
    const SENTENCE: &str = "The colors, the panel, the help and the version.";
    for size in screens::SIZES {
        let line = Line {
            size,
            ..Line::with(&THREE)
        };
        let mut on = line.scripted("list-program").unwrap();
        on.bench.turn().unwrap();
        on.bench.press(ENTER).unwrap();
        on.logs_in_tower(snapshot(&json!({}), 1000.0)).unwrap();
        on.flows.ends(End::Stay).unwrap();
        on.bench.press(ESC).unwrap();
        let small = size.0 < 80;
        let panel: Vec<String> = (on.bench.checked().rows()[1..usize::from(size.1) - 1].iter())
            .map(|row| {
                let of = row.split(['│', '▒', '┃']).next().unwrap_or_default();
                of.chars().take(20).collect::<String>().trim().to_owned()
            })
            .skip_while(String::is_empty)
            .collect();
        let expected = [
            "Status",
            "Stations",
            "Graphs",
            "Alignment",
            "airView",
            "",
            "Program",
        ];
        assert_eq!(panel[..7], expected, "{panel:#?}");
        assert!(panel[7..].iter().all(String::is_empty), "{panel:#?}");
        on.bench.presses(&[DOWN; 5]).unwrap();
        assert_eq!(joined(&on.bench.checked()).contains(SENTENCE), !small);
        assert!(program(&on).is_empty());
        on.bench.press(ENTER).unwrap();
        let rows = program(&on);
        assert_eq!(rows.len(), 4, "{rows:?}");
        assert_eq!(rows[0], "Colors: dark");
        let ran = on.flows.ran().len();

        // Its panel: as Tab does it, which beside it hides it, and in a small window goes to it.
        on.bench.press(DOWN).unwrap();
        if small {
            assert_eq!(program(&on)[1], "Panel: hidden");
            on.bench.press(ENTER).unwrap();
            assert!(program(&on).is_empty() && on.bench.keys().contains("section"));
            on.bench.press(ENTER).unwrap();
        } else {
            assert_eq!(program(&on)[1], "Panel: shown");
            on.bench.press(ENTER).unwrap();
            assert_eq!(program(&on)[1], "Panel: hidden");
            assert!(!on.has("Status"));
            on.bench.press(KeyCode::Tab).unwrap();
            assert_eq!(program(&on)[1], "Panel: shown");
            assert!(on.has("Status"));
        }
        on.bench.presses(&[HOME, DOWN, DOWN, ENTER]).unwrap();
        assert!(on.has(SENTENCE) && on.has("Tab  panel") && program(&on).is_empty());
        on.bench.press(ESC).unwrap();
        assert_eq!(program(&on).len(), 4);
        on.bench.press(ESC).unwrap();
        assert!(on.bench.keys().contains("section"), "{}", on.bench.keys());
        assert_eq!(joined(&on.bench.shown()).contains(SENTENCE), !small);
        assert_eq!(on.flows.ran().len(), ran);
    }
}

/// E03-REQ-118, 118.1, 141.2, 141.3: ← does nothing, `?` says what the list is, and Esc leaves.
#[test]
fn the_list_has_its_help_and_its_end() {
    every(|case| {
        for devices in [&THREE[..], &[]] {
            let mut on = Line::with(devices).of(case).scripted("list-end").unwrap();
            on.bench.turn().unwrap();
            on.bench.press(KeyCode::Left).unwrap();
            let another = spoken(case, ANOTHER, "Otra dirección…");
            assert!(on.has(&another));
            on.bench.press(KeyCode::Char('?')).unwrap();
            let shown = on.bench.checked();
            let all = joined(&shown);
            let lately = spoken(
                case,
                "Devices you connected to lately (their address and user; never a password):",
                "Equipos a los que te conectaste hace poco (su dirección y su usuario; nunca una \
                 contraseña):",
            );
            let remembered = spoken(
                case,
                REMEMBERED,
                "Se recuerdan la dirección y el usuario, nunca la contraseña.",
            );
            assert_eq!(all.contains(&lately), !devices.is_empty(), "{all}");
            assert!(all.contains(&remembered), "{all}");
            assert!(shown.has(&spoken(case, "Esc  exit", "Esc  salir")));
            assert!(shown.has(&spoken(case, "c  colors", "c  colores")));
            on.bench.press(ESC).unwrap();
            assert!(on.has(&another));
            assert_eq!(on.bench.press(ESC).unwrap(), Some(Over::Left));
            assert_eq!(on.flows.started(), 0);
        }
    });
}

/// E03-REQ-100, 100.1, 99.14: `DEVICE` connects at once, with no list before that ends, and only once.
#[test]
fn a_device_given_connects_at_once() {
    let _turn = speaking("en");
    let line = Line {
        device: Some("10.1.0.2:8443".to_owned()),
        user: Some("root"),
        ..Line::with(&THREE)
    };
    let mut on = line.scripted("list-device").unwrap();
    on.bench.turn().unwrap();
    stage::patiently("it", || on.flows.ran().len() == 1).unwrap();
    let to = on.flows.to().unwrap();
    assert_eq!(to.target, "10.1.0.2:8443");
    assert_eq!(to.user.as_deref(), Some("root"));
    for _ in 0..5 {
        on.bench.turn().unwrap();
        assert!(!on.has("Other ways") && on.has("not connected"));
    }
    on.flows.ends(no_answer()).unwrap();
    on.bench.until_shown("made-up silence", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert!(focused(&on.bench.shown()).starts_with("10.1.0.1"));
    on.bench.hears(Event::Resize(60, 18)).unwrap();
    assert!(on.has("Recent devices"));
    assert_eq!(on.flows.ran().len(), 1);
}

/// E03-REQ-100.1: a session's thread that cannot start, with `DEVICE` and from the list: it says why over the
/// list, which then has its keys.
#[test]
fn a_connection_that_cannot_start_leaves_the_list() {
    let _turn = speaking("en");
    for device in [Some("10.1.0.2:8443".to_owned()), None] {
        // (the first row, or the one that was chosen)
        let row = usize::from(device.is_none());
        let line = Line {
            device,
            ..Line::with(&THREE)
        };
        let mut bench = line.with_no_thread("list-no-thread").unwrap();
        bench.turn().unwrap();
        if row == 1 {
            bench.presses(&[DOWN, ENTER]).unwrap();
        }
        let shown = bench.checked();
        assert!(shown.has("made-up lack of threads") && shown.has("Recent devices"));
        bench.press(ENTER).unwrap();
        assert!(!bench.shown().has("made-up lack of threads"));
        assert!(focused(&bench.checked()).starts_with(THREE[row].0));
        bench.press(DOWN).unwrap();
        assert!(focused(&bench.shown()).starts_with(THREE[row + 1].0));
        assert_eq!(bench.press(ESC).unwrap(), Some(Over::Left));
    }
}

/// E03-REQ-88, INV-1: the list is still in sight until the connection says something: none of its keys
/// leaves the program, nor connects again.
#[test]
fn a_connection_that_starts_has_the_keys() {
    let _turn = speaking("en");
    for code in [ESC, ENTER] {
        let mut on = Line::with(&THREE).scripted("list-starts").unwrap();
        on.bench.turn().unwrap();
        on.bench.press(ENTER).unwrap();
        for _ in 0..3 {
            assert!(on.has("Recent devices"));
            assert_eq!(on.bench.press(code).unwrap(), None, "{code}");
            assert!(!on.has("Stopping…"), "{code}");
        }
        on.logs_in_tower(snapshot(&json!({}), 1000.0)).unwrap();
        on.bench.turn().unwrap();
        assert!(on.bench.app.is_connected() && !on.has("Disconnecting…"));
        assert!(on.bench.keys().contains("Esc back"), "{}", on.bench.keys());
        assert_eq!((on.flows.started(), on.flows.ran().len()), (1, 2));
    }
}

/// A refusal of the password that was typed is not told to who keeps `AIROS_PASSWORD`: only what the flow
/// says is.
#[test]
fn another_refusal_leaves_the_password() {
    let _turn = speaking("en");
    let line = Line {
        password: Some("made-up-password"),
        ..Line::with(&THREE)
    };
    let mut on = line.scripted("list-refusal").unwrap();
    on.bench.turn().unwrap();
    let denied = End::Failed(Error::Auth {
        message: "made-up refusal".to_owned(),
        detail: String::new(),
        which: Refusal::Refused,
    });
    tries(&mut on, None, denied).unwrap();
    tries(&mut on, None, End::NotConnected).unwrap();
    assert!(on.flows.to().unwrap().password.is_some());
}
