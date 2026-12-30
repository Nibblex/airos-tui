//! What the searches of the list found (E03-REQ-101.8 to 101.18, 104.14, 105.1, 106 to 107.2, 137.3 to 137.7,
//! 140 to 140.2): its heading, its rows, beside the Python's, and what is there with nobody; how it stays; and
//! a found device's data, and connecting to it. All of it is on a network of the test (`net`), with
//! commands that a script runs. Every name, user and password is made up.

mod looking;
mod net;
mod real;
mod screens;
mod stage;

use airos_tui::ui::text::width;
use airos_tui::ui::theme::Token;
use airos_tui::ui::widget::columns;
use airos_tui_device_discovery::port::device::Device;
use airos_tui_flows::channel::End;
use airos_tui_io::error::{Error, Transport};
use airos_tui_io::recent::remember_device;
use airos_tui_testing::{command, run};
use looking::{ACTIVELY, AGAIN, ANOTHER, FORGET, PROGRAM, each, normal, starts};
use net::{Announces, MadeUp, Name, Web, ap, unifi, web};
use ratatui::crossterm::event::KeyCode;
use real::{Line, snapshot};
use screens::{Case, DARK, LANGUAGES, SIZES, speaking, spoken};
use serde_json::{Value, json};
use stage::{Bench, Loop, R, patiently};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const DOWN: KeyCode = KeyCode::Down;
const RIGHT: KeyCode = KeyCode::Right;

const NOBODY: &str = "No airOS antenna answered on";
const HINT: &str = concat!(
    "The active search also finds antennas with discovery off: it asks each address for its web, ",
    "without a user or password."
);
const NO_IPV4: [&str; 2] = [
    concat!(
        "This computer has no IPv4 address, so it cannot search a network: connect it to one and give ",
        "it an address (by DHCP or by hand)."
    ),
    concat!(
        "Este PC no tiene ninguna dirección IPv4, así que no puede buscar en ninguna red: conéctalo a ",
        "una y dale una dirección (por DHCP o a mano)."
    ),
];
const SETUP: [&str; 2] = [
    concat!(
        "It waits for its first setup (country, language and its terms, and the administrator). This ",
        "version cannot do it yet: use its web, or airos-tui 2.x."
    ),
    concat!(
        "Espera su primera configuración (país, idioma y sus términos, y el administrador). Esta ",
        "versión todavía no la hace: usa su web, o airos-tui 2.x."
    ),
];
const FACTORY: [&str; 2] = [
    concat!(
        "It still has the factory user and password. This version cannot set new ones yet: use its ",
        "web, or airos-tui 2.x."
    ),
    concat!(
        "Conserva el usuario y la contraseña de fábrica. Esta versión todavía no puede poner otros: ",
        "usa su web, o airos-tui 2.x."
    ),
];

fn no_answer() -> End {
    End::Failed(Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    })
}

/// The case's one of a text in both languages.
fn of<'a>(case: &Case, texts: [&'a str; 2]) -> &'a str {
    texts[usize::from(case.language == "es")]
}

/// The first or the next command, which ends so; and its notice, if it has one.
fn ends(on: &mut Loop, ran: usize, end: End) -> R<()> {
    patiently("a connection", || on.flows.ran().len() > ran)?;
    let is_told = matches!(end, End::Failed(_));
    on.flows.ends(end)?;
    if is_told {
        on.bench.until_shown("Got it", true)?;
        on.bench.press(ENTER)?;
    }
    on.bench.until_idle()
}

/// A row without the scroll mark at its end.
fn unmarked(row: &str) -> String {
    row.trim_end_matches(['█', '░', ' ']).to_owned()
}

/// The rows of the window as they are read: a character of two columns hides the second one, where a
/// `TestBackend` still has what was there.
fn read(bench: &Bench) -> Vec<String> {
    let shown = bench.shown();
    let area = shown.buffer.area;
    let row = |y| {
        let (mut row, mut x) = (String::new(), 0);
        while x < area.width {
            let symbol = shown.cell(x, y).symbol();
            row.push_str(symbol);
            x += columns(width(symbol).max(1));
        }
        row
    };
    (0..area.height).map(row).collect()
}

/// Every line of the content, as ↓ shows them, without the scroll mark, what is left and the buttons, which
/// stay in sight.
fn reads(bench: &mut Bench) -> R<Vec<String>> {
    let mut lines = Vec::new();
    loop {
        let rows = bench.checked().rows();
        for row in rows.get(1..rows.len() - 1).unwrap_or_default() {
            let row = unmarked(row);
            let stays = ["Connect Back", "Back", "Conectar Volver", "Volver"];
            let stays = stays.contains(&&*normal(&row)) || row.trim_start().starts_with("↓ ");
            if !stays && !lines.contains(&row) {
                lines.push(row);
            }
        }
        bench.press(DOWN)?;
        if bench.shown().rows() == rows {
            return Ok(lines);
        }
    }
}

/// Whether those lines have `text` whole, wherever each one ends.
fn have(lines: &[String], text: &str) -> bool {
    let bare = |text: &str| -> String { text.split_whitespace().collect() };
    bare(&lines.concat()).contains(&bare(text))
}

/// The columns of a title in the heading of a window of that size.
fn room(size: (u16, u16)) -> usize {
    // (`─ ` and ` ─`, and an empty column at each side, or at the last one in a small window)
    usize::from(size.0) - if size.0 < 80 { 5 } else { 6 }
}

// -- the group -----------------------------------------------------------------------------------

/// E03-REQ-101.8, 101.9, 104.14: a search replaces what there was, and an active one adds to it, each device
/// once, with its web; and where the focus is after each.
#[test]
fn a_search_replaces_and_an_active_one_adds() {
    let _turn = speaking("en");
    let (a, b) = (ap("10.9.0.20", "First"), ap("10.9.0.21", "Second"));
    let network = MadeUp::new();
    let mut on = starts(&network, Line::with(&[("10.1.0.1", "ubnt")])).unwrap();
    network.finds(&[b.clone(), a.clone()]);
    on.searches().unwrap();
    assert_eq!(on.heading().unwrap(), "Found on your network: 2 · 0 s ago");
    assert!(on.focused().contains("First"));

    network.finds(&[web("10.9.0.22"), web("10.9.0.21")]);
    on.searches_actively("", "443, 80").unwrap();
    assert_eq!(on.heading().unwrap(), "Found on your network: 3 · 0 s ago");
    assert!(on.focused().contains("First"));
    let shown = on.bench.shown();
    let order = ["First", "Second", "68:D7:9A:00:00:16"].map(|name| shown.find(name).unwrap().1);
    assert!(order[0] < order[1] && order[1] < order[2], "{order:?}");
    on.chooses("Second").unwrap();
    assert!(
        on.joined().contains("Web http://10.9.0.21 "),
        "{}",
        on.joined()
    );
    on.bench.press(ESC).unwrap();

    network.finds(&[b]);
    on.searches().unwrap();
    assert_eq!(on.heading().unwrap(), "Found on your network: 1 · 0 s ago");
    assert!(on.focused().contains("Second") && !on.has("First"));
    on.chooses("Second").unwrap();
    assert!(!on.joined().contains("Web http"));
    on.bench.press(ESC).unwrap();

    on.searches().unwrap();
    assert_eq!(
        on.heading().unwrap(),
        "Found on your network: none · 0 s ago"
    );
    assert_eq!(on.focused(), AGAIN);
}

/// E03-REQ-101.10 to 101.13: the heading, for each place and both, with devices and with none.
#[test]
fn the_heading_names_where_it_looked() {
    let long = "antenna-with-a-very-long-made-up-name-of-sixty-letters.examp";
    assert_eq!(long.len(), 60);
    let yours = [
        "Found on your networks, 127.0.0.160/30",
        "Encontradas en tus redes, 127.0.0.160/30",
    ];
    let network_alone = ["Found on your network", "Encontradas en tu red"];
    let here = ["Found on 127.0.0.160", "Encontradas en 127.0.0.160"];
    let far = [
        "Found on antenna-with-a-very-long-made-up-name-of-sixty-letters.examp",
        "Encontradas en antenna-with-a-very-long-made-up-name-of-sixty-letters.examp",
    ];
    for size in SIZES {
        for language in LANGUAGES {
            let _turn = speaking(language);
            let case = Case {
                size,
                language,
                look: DARK,
            };
            let another = spoken(&case, "Search at an address", "Buscar en una dirección");
            let actively = spoken(&case, "Active search: ", "Búsqueda activa: ");
            for (at, then, expected) in [
                ("", None, network_alone),
                ("127.0.0.160", None, here),
                ("", Some("127.0.0.160/30"), yours),
                ("", Some(""), network_alone),
                ("127.0.0.160", Some("127.0.0.160"), here),
                ("255.255.255.255", None, network_alone),
                (long, None, far),
            ] {
                for count in [2, 0] {
                    let network = MadeUp::new();
                    network.names(long, &[Name::Is("127.0.0.160")]);
                    let found = [ap("10.9.0.20", "First"), ap("10.9.0.21", "Second")];
                    let found = &found[..count];
                    let line = Line::default().of(&case);
                    let mut on = starts(&network, line).unwrap();
                    let first = spoken(&case, "Search for antennas on", "Buscar antenas en");
                    on.chooses(&first).unwrap();
                    on.until_over().unwrap();
                    network.finds(found);
                    on.chooses(&another).unwrap();
                    on.writes(at).unwrap();
                    on.until_over().unwrap();
                    if let Some(then) = then {
                        on.chooses(&actively).unwrap();
                        on.writes(then).unwrap();
                        on.bench.presses(&[ENTER, ENTER]).unwrap();
                        on.until_over().unwrap();
                    }
                    let count = match count {
                        0 => spoken(&case, "none", "ninguna"),
                        count => count.to_string(),
                    };
                    let ago = spoken(&case, "0 s ago", "hace 0 s");
                    let after = format!(": {count} · {ago}");
                    let heading = on.heading().unwrap();
                    let whole = format!("{}{after}", of(&case, expected));
                    let room = room(size);
                    if width(&whole) <= room {
                        assert_eq!(heading, whole, "{case:?}");
                    } else {
                        let cut = heading.strip_suffix(&after).unwrap();
                        let cut = cut.strip_suffix('…').unwrap();
                        assert!(of(&case, expected).starts_with(cut), "{heading}");
                        assert_eq!(width(&heading), room, "{heading}");
                    }
                }
            }
        }
    }
}

/// E03-REQ-101.14, 101.17: the age of what was found, which stays, as its places and its ports, after a
/// connection that failed, "Program", the devices forgotten and a session.
#[test]
fn what_was_found_stays() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    let line = Line::with(&[("10.1.0.1", "ubnt")]);
    let mut on = starts(&network, line).unwrap();
    on.searches().unwrap();
    network.finds(&[ap("10.9.0.20", "First"), ap("10.9.0.21", "Second")]);
    on.searches_at("127.0.0.161").unwrap();
    network.asked();
    let stays = |on: &Loop, age: &str| {
        let heading = format!("Found on 127.0.0.161: 2 · {age}");
        assert_eq!(on.heading().unwrap(), heading);
        assert!(on.has("First") && on.has("Second"));
    };
    for (passes, age) in [
        (0.0, "0 s ago"),
        (59.0, "59 s ago"),
        (1.0, "1 min ago"),
        (65.0, "2 min ago"),
    ] {
        on.clock.pass(passes);
        on.bench.turn().unwrap();
        stays(&on, age);
        // (and it is drawn again only as it changes)
        on.bench.drawn();
        on.bench.turn().unwrap();
        assert_eq!(on.bench.drawn(), 0);
    }

    // Another active search starts it again.
    on.searches_actively("127.0.0.170", "8080").unwrap();
    assert_eq!(network.asked(), ["scan 8080 127.0.0.170"]);
    let title = "Found on 127.0.0.161, 127.0.0.170: 2 · ";
    let stays = |on: &Loop, age: &str| {
        assert_eq!(on.heading().unwrap(), format!("{title}{age}"));
        assert!(on.has("First") && on.has("Second"));
    };
    stays(&on, "0 s ago");
    on.chooses("10.1.0.1").unwrap();
    ends(&mut on, 0, no_answer()).unwrap();
    on.clock.pass(10.0);
    on.bench.turn().unwrap();
    stays(&on, "10 s ago");
    on.chooses(PROGRAM).unwrap();
    assert!(on.has("Colors: ") && on.heading().is_none());
    on.clock.pass(10.0);
    on.bench.press(ESC).unwrap();
    on.bench.turn().unwrap();
    stays(&on, "20 s ago");
    on.chooses(FORGET).unwrap();
    on.bench.presses(&[KeyCode::Left, ENTER]).unwrap();
    assert!(!on.has("Recent devices"));
    stays(&on, "20 s ago");

    // A session of 10 minutes, from the first one.
    on.chooses("First").unwrap();
    let ran = on.flows.ran().len();
    on.bench.press(ENTER).unwrap();
    patiently("a connection", || on.flows.ran().len() > ran).unwrap();
    assert_eq!(on.flows.to().unwrap().target, "10.9.0.20");
    remember_device(&on.bench.data, "10.9.0.20", "ubnt"); // (as its flow does)
    on.logs_in_tower(snapshot(&json!({}), 1000.0)).unwrap();
    on.clock.pass(600.0);
    on.flows.ends(End::Stay).unwrap(); // (Status's)
    on.bench.presses(&[ESC, ESC, KeyCode::Left, ENTER]).unwrap();
    on.flows.ends(End::NotConnected).unwrap();
    on.bench.until_idle().unwrap();
    stays(&on, "10 min ago");
    assert!(on.has("Recent devices"));
    assert_eq!(
        on.focused().split_whitespace().collect::<Vec<_>>(),
        ["10.9.0.20", "ubnt"]
    );
    assert!(network.asked().is_empty());

    on.chooses(ACTIVELY).unwrap();
    assert_eq!(on.field("Where"), "127.0.0.170");
    assert_eq!(on.field("Ports"), "8080");
    on.bench.press(ESC).unwrap();
    on.searches().unwrap();
    assert_eq!(network.asked(), ["discover 127.0.0.161"]);
}

// -- its rows, and a device's data, beside the Python's ------------------------------------------

/// What the Python's screen says of the devices that answered with those packets and those webs: its text
/// over the list, each row, and the data of each one.
const FOUND: &str = r#"
from airos_tui.core.i18n import set_language, tr
from airos_tui.device import discovery
for language, packets, webs, where, scanned in lines():
    set_language(language)
    found = []
    for ip, packet in packets:
        found.append(dict(discovery.parse_discovery(bytes.fromhex(packet), ip), local="eth0"))
    active = [discovery._active_entry(web["url"].split("//")[1].split(":")[0], "eth0", web, "")
              for web in webs]
    shown = discovery.airos_only(discovery.merge_active(found, active))
    marked = any(discovery._setup_warning(d) for d in shown)
    where = where or tr("your networks")
    if scanned:
        where = tr("{where} and, with the active search, {scanned}", where=where, scanned=scanned)
    text = tr("{count} device(s) on {where}. Choose one to see its data; no user or password needed.",
              count=len(shown), where=where) + discovery.setup_legend(shown)
    say([text, [discovery.discovery_line(d, marked) for d in shown],
         [discovery.format_discovered(d) for d in shown]])
"#;

/// The devices of E03-REQ-101.15 that answer discovery, in no order.
const ANSWERS: [Announces<'_>; 5] = [
    Announces {
        ip: "10.9.0.23",
        name: "",
        ..Announces::AP
    },
    Announces {
        ip: "10.9.0.22",
        name: "Old-Tower",
        model: "NanoStation M5",
        firmware: "XW.ar934x.v6.3.11.33396",
        ..Announces::AP
    },
    Announces {
        ip: "10.9.0.50",
        name: "Switch",
        model: "USW-24",
        mode: None,
        firmware: "US.6.5.59",
        ssid: "",
        ..Announces::AP
    },
    Announces::AP,
    Announces {
        ip: "10.9.0.21",
        name: "Client-North-01",
        model: "NanoBeam 5AC",
        mode: Some(2),
        ..Announces::AP
    },
];

/// Two that the active search finds: one waits for its first setup, and the other one keeps its factory
/// password.
const WAITS: Web<'_> = Web {
    ip: "10.9.0.30",
    url: "http://10.9.0.30",
    first_setup: true,
    ..Web::AT_80
};
const KEEPS: Web<'_> = Web {
    ip: "10.9.0.31",
    url: "http://10.9.0.31",
    factory_password: true,
    ..Web::AT_80
};

/// What the Python says of those.
fn theirs(
    language: &str,
    answers: &[Announces<'_>],
    webs: &[Web<'_>],
    scanned: Option<&str>,
) -> R<(String, Vec<String>, Vec<String>)> {
    let hex = |packet: Vec<u8>| -> String { packet.iter().map(|b| format!("{b:02x}")).collect() };
    let packets = answers.iter().map(|of| json!([of.ip, hex(of.packet())]));
    let webs = webs.iter().map(|web| web.device()["web"].clone());
    let input = json!([
        language,
        packets.collect::<Vec<_>>(),
        webs.collect::<Vec<_>>(),
        Value::Null,
        scanned
    ]);
    let says = run(command(FOUND), &[input])?;
    let says = says.first().ok_or("the Python said nothing")?;
    let text = |says: &Value| says.as_str().map(str::to_owned).ok_or("no text");
    let texts = |says: &Value| -> R<Vec<String>> {
        let says = says.as_array().ok_or("no texts")?;
        Ok(says.iter().map(text).collect::<Result<_, _>>()?)
    };
    Ok((text(&says[0])?, texts(&says[1])?, texts(&says[2])?))
}

/// The program once those were found: the ones that answer, by a search, and the webs, by an active one
/// there.
fn found(line: Line, answers: &[Device], webs: &[Web<'_>], place: &str) -> R<Loop> {
    let network = MadeUp::new();
    network.finds(answers);
    let forgets = !line.recent.is_empty();
    let mut on = starts(&network, line)?;
    // (the last search is over "Program", and over "Forget these devices", if there are some)
    let ups = vec![KeyCode::Up; if forgets { 2 } else { 1 }];
    on.bench.press(KeyCode::End)?;
    on.bench.presses(&ups)?;
    on.bench.press(ENTER)?;
    on.until_over()?;
    if !webs.is_empty() {
        let webs: Vec<Device> = webs.iter().map(Web::device).collect();
        network.finds(&webs);
        on.bench.press(KeyCode::End)?;
        on.bench.presses(&ups)?;
        on.bench.press(ENTER)?;
        on.writes(place)?;
        on.bench.presses(&[ENTER, ENTER])?;
        on.until_over()?;
    }
    on.bench.press(KeyCode::Home)?;
    Ok(on)
}

/// E03-REQ-101.15, 101.16, 104.14: the rows and the help line are the Python's, in its order, with no
/// device that is no antenna, and with what its mark means.
#[test]
fn the_rows_are_the_pythons() {
    let answers: Vec<Device> = ANSWERS.iter().map(Announces::device).collect();
    for language in LANGUAGES {
        let _turn = speaking(language);
        for webs in [&[][..], &[WAITS], &[KEEPS], &[WAITS, KEEPS]] {
            for place in ["", "10.9.0.0/26"] {
                let scanned = match (webs.is_empty(), place) {
                    (true, _) => None,
                    (_, "") if language == "es" => Some("tus redes"),
                    (_, "") => Some("your networks"),
                    (_, place) => Some(place),
                };
                let (text, rows, _) = theirs(language, &ANSWERS, webs, scanned).unwrap();
                assert_eq!(rows.len(), 4 + webs.len());
                let mut on = found(Line::default(), &answers, webs, place).unwrap();
                let count = format!(": {} · ", rows.len());
                assert!(on.heading().unwrap().contains(&count));
                let shown = on.bench.checked().rows();
                let from = shown.iter().position(|row| row.contains(&count)).unwrap();
                for (ours, theirs) in shown[from + 1..].iter().zip(&rows) {
                    assert_eq!(ours.strip_prefix("    ").unwrap(), theirs);
                }
                assert_eq!(shown[from + 1 + rows.len()], "");
                assert!(!on.has("Switch") && !on.has("10.9.0.50"));
                for _ in &rows {
                    let all = on.joined();
                    assert!(all.contains(&normal(&text)), "{text}\nis not in {all}");
                    on.bench.press(DOWN).unwrap();
                }
                assert!(!on.joined().contains(&normal(&text)));
            }
        }
    }
}

/// E03-REQ-106 to 106.3, 107 to 107.2: the data of each device, whole at each size, are the Python's, but for
/// the note of what this version cannot do; and its buttons.
#[test]
fn its_data_are_the_pythons() {
    let long = "a-name-of-sixty-four-characters-".repeat(2);
    let tall = Announces {
        ip: "10.9.0.24",
        name: &long,
        ssid: &long.replace('a', "b"),
        more: 6,
        ..Announces::AP
    };
    let far = Announces {
        ip: "169.254.1.9",
        name: "No-Address",
        ..Announces::AP
    };
    // (one that waits for its first setup, and has no address that can be used)
    let waits = Web {
        ip: "169.254.1.9",
        url: "http://169.254.1.9",
        ..WAITS
    };
    let given: Vec<Announces<'_>> = ANSWERS.into_iter().chain([tall, far]).collect();
    let answers: Vec<Device> = given.iter().map(Announces::device).collect();
    let webs = [WAITS, KEEPS, waits];
    let expected = LANGUAGES.map(|language| {
        let _turn = speaking(language);
        let (_, rows, data) = theirs(language, &given, &webs, None).unwrap();
        rows.into_iter().zip(data).collect::<Vec<_>>()
    });
    each(|case| {
        let expected = &expected[usize::from(case.language == "es")];
        assert_eq!(expected.len(), 8);
        let line = Line::default().of(case);
        let mut on = found(line, &answers, &webs, "").unwrap();
        for (i, (row, data)) in expected.iter().enumerate() {
            let what = format!("{row} in {case:?}");
            on.bench.press(KeyCode::Home).unwrap();
            on.bench.presses(&vec![DOWN; i]).unwrap();
            on.bench.press(ENTER).unwrap();
            let shown = on.bench.checked();
            let note = if row.contains("10.9.0.30") || row.contains("169.254.1.9") {
                Some(of(case, SETUP))
            } else {
                row.contains("10.9.0.31").then(|| of(case, FACTORY))
            };
            // Its buttons.
            let (connect, back) = (
                spoken(case, "  Connect  ", "  Conectar  "),
                spoken(case, "  Back  ", "  Volver  "),
            );
            let at = shown.find(&back).expect(&what);
            assert_eq!(shown.has(&connect), note.is_none(), "{what}");
            let focus = shown.find(&connect).unwrap_or(at);
            assert!(shown.is(focus, Token::OnAccent, Token::Accent), "{what}");
            let goes_back = spoken(case, "Esc back", "Esc volver");
            assert!(on.bench.keys().contains(&goes_back));

            // Its name, or its address, over its rows and its notes.
            let name = [
                &*long,
                "AP-North-Tower",
                "Client-North-01",
                "Old-Tower",
                "No-Address",
            ];
            let name = name.into_iter().find(|name| data.contains(name));
            let name = name.unwrap_or_else(|| row.split(' ').next().unwrap());
            let is_whole = width(name) <= room(case.size);
            let lines = reads(&mut on.bench).unwrap();
            let headed = format!("─ {name} ");
            let headed = lines
                .iter()
                .any(|line| line.trim_start().starts_with(&headed));
            assert_eq!(headed, is_whole, "{what}");
            assert!(is_whole || have(&lines, name), "{what}");
            let (rows, notes) = data.rsplit_once("\n\n").unwrap();
            // (`reads` gives once what is there twice)
            let rows = rows.replacen(name, "", usize::from(!is_whole));
            assert!(have(&lines, &rows), "{rows}\nis not in {lines:#?}");
            let notes = match note {
                None => notes.to_owned(),
                Some(note) if row.contains("169.254.1.9") => {
                    let (_, unusable) = notes.split_once('\n').unwrap();
                    format!("{note}\n{unusable}")
                }
                Some(note) => note.to_owned(),
            };
            assert!(have(&lines, &notes), "{notes}\nis not in {lines:#?}");
            if note.is_some() {
                let text = normal(&lines.join(" "));
                for promise in [
                    "connecting to it",
                    "you can connect",
                    "conectarte",
                    "puedes conectar",
                ] {
                    assert!(!text.contains(promise), "{promise}: {text}");
                }
            }
            on.bench.press(ESC).unwrap();
            assert!(
                on.focused().contains(row.split(' ').next().unwrap()),
                "{what}"
            );
        }
        assert_eq!(on.flows.started(), 0);
    });
}

/// E03-REQ-106.7: Enter in the data of a device that do not fit goes down first, and connects only once
/// their end was in sight.
#[test]
fn enter_reads_before_it_connects() {
    let _turn = speaking("en");
    let long = "a-name-of-sixty-four-characters-".repeat(2);
    let tall = Announces {
        name: &long,
        ssid: &long,
        more: 9,
        ..Announces::AP
    };
    for (size, fits) in [((98, 30), true), ((60, 18), false)] {
        let line = Line {
            size,
            ..Line::default()
        };
        let mut on = found(line, &[tall.device()], &[], "").unwrap();
        on.bench.press(ENTER).unwrap();
        let ends = |on: &Loop| on.joined().ends_with("you can connect. Connect Back");
        assert_eq!(ends(&on), fits);
        assert_eq!(on.has("more lines"), !fits);
        let mut pages = 0;
        while !ends(&on) {
            assert!(
                on.bench.keys().contains("Enter page down"),
                "{}",
                on.bench.keys()
            );
            on.bench.press(ENTER).unwrap();
            assert_eq!(on.flows.started(), 0);
            pages += 1;
            assert!(pages < 10);
        }
        assert_eq!(pages == 0, fits);
        assert!(on.bench.keys().contains("Enter choose"));
        on.bench.press(ENTER).unwrap();
        patiently("a connection", || on.flows.ran().len() == 1).unwrap();
    }
}

// -- from it, and back to it ---------------------------------------------------------------------

/// E03-REQ-101.18, 106.6: from the data of a device, and from a connection to it that opens no session, back to
/// its row, wherever it is.
#[test]
fn it_comes_back_to_the_devices_row() {
    let _turn = speaking("en");
    let (a, c) = (ap("10.9.0.20", "First"), ap("10.9.0.29", "Third"));
    let second = ap("10.9.0.21", "Second");
    let twin = Announces {
        ip: "10.9.0.20",
        name: "Second",
        mac: Some([9, 9]),
        ..Announces::AP
    };
    let elsewhere = Web {
        ip: "10.9.0.21",
        url: "http://10.9.0.21:8080",
        port: 8080,
        ..Web::AT_80
    };
    let named = "68:D7:9A:00:00:15"; // (the active search tells no name)
    for (what, answers, webs, recent, row, address) in [
        (
            "alone",
            vec![second.clone()],
            vec![],
            None,
            "Second",
            "10.9.0.21",
        ),
        (
            "a port",
            vec![],
            vec![elsewhere],
            None,
            named,
            "http://10.9.0.21:8080",
        ),
        (
            "a twin",
            vec![twin.device()],
            vec![],
            None,
            "Second",
            "10.9.0.20",
        ),
        (
            "a recent one",
            vec![second.clone()],
            vec![],
            Some(("10.9.0.21", "admin")),
            "Second",
            "10.9.0.21",
        ),
    ] {
        let answers = [vec![a.clone()], answers, vec![c.clone()]].concat();
        let recent: Vec<(&str, &str)> = recent.into_iter().collect();
        let mut on = found(Line::with(&recent), &answers, &webs, "").unwrap();
        for meanwhile in [false, true] {
            let is_there = |on: &Loop| {
                let rows = on.bench.shown().rows();
                let devices = rows.iter().skip_while(|row| !row.contains("─ Found on "));
                let devices: Vec<&String> = devices.skip(1).take(3).collect();
                assert!(on.focused().contains(row), "{what}: {}", on.focused());
                assert_eq!(devices[1].trim(), on.focused(), "{what}");
            };
            for keys in [&[ESC][..], &[RIGHT, ENTER]] {
                on.chooses(row).unwrap();
                assert!(!on.has("Other ways"));
                on.bench.presses(keys).unwrap();
                is_there(&on);
            }
            let ran = on.flows.ran().len();
            for (i, end) in [no_answer(), End::NotConnected].into_iter().enumerate() {
                on.chooses(row).unwrap();
                assert_eq!(on.flows.ran().len(), ran + i);
                on.bench.press(ENTER).unwrap();
                if meanwhile {
                    let other = format!("192.0.2.{}", 9 + i);
                    remember_device(&on.bench.data, &other, "other");
                }
                ends(&mut on, ran + i, end).unwrap();
                assert_eq!(on.flows.to().unwrap().target, address, "{what}");
                assert_eq!(on.has("192.0.2.9"), meanwhile);
                is_there(&on);
            }
            on.chooses(ANOTHER).unwrap();
            assert_eq!(on.in_box("password:"), address, "{what}");
            on.bench.press(ESC).unwrap();
        }
    }
}

/// E03-REQ-106.4, 106.5: what connecting to each one takes: its IP, or its web's URL where its port is not the
/// usual one; and the user of the command line alone, whoever logged in there before.
#[test]
fn connecting_to_a_found_device() {
    let _turn = speaking("en");
    let https = |port, url| Web {
        ip: "10.9.0.20",
        url,
        scheme: "https",
        port,
        ..Web::AT_80
    };
    for (answers, webs, target) in [
        (vec![ap("10.9.0.20", "First")], vec![], "10.9.0.20"),
        (vec![], vec![Web::AT_80], "10.9.0.20"),
        (vec![], vec![https(443, "https://10.9.0.20")], "10.9.0.20"),
        (
            vec![],
            vec![https(8443, "https://10.9.0.20:8443")],
            "https://10.9.0.20:8443",
        ),
    ] {
        for user in [None, Some("root")] {
            for password in [None, Some("made-up-password")] {
                for recent in [&[][..], &[("10.9.0.20", "admin")]] {
                    let line = Line {
                        user,
                        password,
                        ..Line::with(recent)
                    };
                    let mut on = found(line, &answers, &webs, "").unwrap();
                    on.bench.presses(&vec![DOWN; recent.len()]).unwrap();
                    on.bench.presses(&[ENTER, ENTER]).unwrap();
                    patiently("it", || on.flows.ran().len() == 1).unwrap();
                    let to = on.flows.to().unwrap();
                    assert_eq!((to.target.as_str(), to.user.as_deref()), (target, user));
                    assert_eq!(to.suggested, "ubnt");
                    assert!(to.password.as_deref() == password);
                }
            }
        }
    }
}

/// E03-REQ-107 to 107.2: a device that waits for what this version cannot do has "Back" alone; found again with
/// discovery alone, which does not tell it, it has "Connect".
#[test]
fn a_device_that_waits_for_its_first_setup() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    let mut on = starts(&network, Line::default()).unwrap();
    on.searches().unwrap();
    network.finds(&[WAITS.device(), KEEPS.device()]);
    on.searches_actively("", "80").unwrap();
    for (row, note) in [("10.9.0.30", SETUP[0]), ("10.9.0.31", FACTORY[0])] {
        on.chooses(row).unwrap();
        assert!(
            on.joined().ends_with(&format!("{note} Back")),
            "{}",
            on.joined()
        );
        on.bench.press(ENTER).unwrap();
        assert!(on.focused().starts_with(row));
    }
    assert_eq!(on.flows.started(), 0);
    network.finds(&[ap("10.9.0.30", "Waits")]);
    on.searches().unwrap();
    on.chooses("Waits").unwrap();
    assert!(on.joined().ends_with("you can connect. Connect Back"));
    on.bench.press(ENTER).unwrap();
    patiently("a connection", || on.flows.ran().len() == 1).unwrap();
    assert_eq!(on.flows.to().unwrap().target, "10.9.0.30");
}

// -- with nobody ---------------------------------------------------------------------------------

/// E03-REQ-137.3, 137.4: with nobody, where it looked and why it may be; and the hint of the active search until
/// one is over.
#[test]
fn nobody_and_why() {
    let _turn = speaking("en");
    let network = MadeUp::new();
    let line = Line {
        target: Some("127.0.0.170"),
        ..Line::default()
    };
    let mut on = starts(&network, line).unwrap();
    const REASONS: &str = "No answer may be because: · the antenna has discovery turned off";
    let says = |on: &Loop, place: &str, has_hint: bool| {
        let text = on.joined();
        let nobody = format!("{NOBODY} {place}. {REASONS}");
        assert!(text.contains(&nobody), "{nobody}\nis not in {text}");
        assert!(text.contains("· a firewall on your PC blocks UDP 10001."));
        assert_eq!(text.contains(HINT), has_hint, "{text}");
    };
    on.searches().unwrap();
    says(&on, "127.0.0.170", true);
    on.searches_actively("127.0.0.170", "80").unwrap();
    let both = "127.0.0.170 and, with the active search, 127.0.0.170";
    says(&on, both, false);
    on.searches().unwrap();
    says(&on, "127.0.0.170", true);
    // (what answered, but is no antenna, is nobody)
    network.finds(&[unifi("10.9.0.50")]);
    on.searches().unwrap();
    says(&on, "127.0.0.170", true);
    assert!(!on.has("Switch"));
}

/// E03-REQ-137.5 to 137.7, 105.1: with nobody, all of it in a large window and its first sentence in a small one,
/// the ways to search again in sight; with no IPv4, why, at every size; and all of it in the help.
#[test]
fn nobody_in_each_window() {
    let hint = concat!(
        "La búsqueda activa encuentra también las antenas con el descubrimiento apagado: pregunta a ",
        "cada dirección por su web, sin usuario ni contraseña."
    );
    let reasons = [
        concat!(
            "No answer may be because:\n",
            "  · the antenna has discovery turned off (in its web: Services → Discovery);\n",
            "  · it is on another network behind a router: search for it by its IP or by that network's ",
            "range (for example 10.3.0.0/24);\n",
            "  · a firewall on your PC blocks UDP 10001."
        ),
        concat!(
            "Sin respuesta puede ser porque:\n",
            "  · la antena tiene apagado el descubrimiento (en su web: Services → Discovery);\n",
            "  · está en otra red detrás de un router: búscala por su IP o por el rango de esa red ",
            "(por ejemplo 10.3.0.0/24);\n",
            "  · un firewall de tu PC bloquea UDP 10001."
        ),
    ];
    each(|case| {
        for count in [0, 1, 10] {
            for alone in [false, true] {
                let network = MadeUp::new();
                if alone {
                    network.has(&[]);
                }
                let recent = (1..=count).map(|i| (format!("10.1.0.{i}"), "ubnt".to_owned()));
                let line = Line {
                    recent: recent.collect(),
                    ..Line::default()
                };
                let mut on = starts(&network, line.of(case)).unwrap();
                let first = spoken(case, "Search for antennas on", "Buscar antenas en");
                on.chooses(&first).unwrap();
                on.until_over().unwrap();
                assert_eq!(network.asked().is_empty(), alone);
                let again = spoken(case, AGAIN, "Buscar otra vez");
                assert_eq!(on.focused(), again, "{case:?}");
                let shown = on.bench.checked().rows();
                let shown = shown.iter().map(|row| unmarked(row));
                let shown: Vec<String> = shown.collect();
                let nobody = [
                    "No airOS antenna answered on your networks.",
                    "No respondió ninguna antena airOS en tus redes.",
                ];
                let what = format!("{count}, {alone} in {case:?}: {shown:#?}");
                assert!(have(&shown, of(case, nobody)), "{what}");
                let (reasons, hint) = (of(case, reasons), of(case, [HINT, hint]));
                let large = case.size.1 == 30;
                if alone {
                    assert!(have(&shown, of(case, NO_IPV4)), "{what}");
                }
                assert_eq!(have(&shown, reasons), large && !alone, "{what}");
                assert_eq!(have(&shown, hint), large && !alone, "{what}");
                if large && !alone {
                    // (what follows the first line of a reason, under its text)
                    let router = shown
                        .iter()
                        .position(|row| row.contains(" router: "))
                        .unwrap();
                    let its =
                        |row: &String| row.chars().take_while(|c| [' ', '·'].contains(c)).count();
                    assert!(shown[router].trim_start().starts_with("· "), "{what}");
                    assert!(shown[router + 1].trim_start().ends_with(");"), "{what}");
                    assert_eq!(its(&shown[router + 1]), its(&shown[router]), "{what}");
                }

                on.bench.press(KeyCode::Char('?')).unwrap();
                let lines = reads(&mut on.bench).unwrap();
                let has = |text: &str| have(&lines, text);
                assert!(has(of(case, nobody)), "{lines:#?}");
                assert_eq!(has(of(case, NO_IPV4)), alone, "{lines:#?}");
                assert_eq!(has(reasons), !alone, "{lines:#?}");
                assert_eq!(has(hint), !alone, "{lines:#?}");
            }
        }
    });
}

// -- in a narrow window --------------------------------------------------------------------------

/// E03-REQ-140 to 140.2: a row that does not fit loses its version, then its mode, and then has its name cut,
/// alone; and it is whole in its help line.
#[test]
fn a_row_that_does_not_fit() {
    let _turn = speaking("en");
    const ROOM: usize = 56; // (of 60 columns)
    // (`10.9.0.20       `, its name, and ` · LiteBeam 5AC · AP · airOS 8.7.19`)
    let whole = |name: &str| {
        format!(
            "{:16}{name} · LiteBeam 5AC · AP · airOS 8.7.19",
            "10.9.0.20"
        )
    };
    let fits = ROOM - width(&whole(""));
    let line = Line {
        size: (60, 18),
        ..Line::default()
    };
    for (over, expected) in [
        (0, "{} · LiteBeam 5AC · AP · airOS 8.7.19"),
        (1, "{} · LiteBeam 5AC · AP"),
        (5, "{} · LiteBeam 5AC · AP"),
        (15, "{} · LiteBeam 5AC · AP"),
        (16, "{} · LiteBeam 5AC"),
        (20, "{} · LiteBeam 5AC"),
        (21, "… · LiteBeam 5AC"),
        (30, "… · LiteBeam 5AC"),
    ] {
        for wide in [false, true] {
            // (three characters of two columns, and a `·` as the ones between two parts)
            let start = if wide { "塔塔塔 · " } else { "" };
            let Some(more) = (fits + over).checked_sub(width(start)) else {
                continue;
            };
            let name = format!("{start}{}", "n".repeat(more));
            assert_eq!(width(&name), fits + over);
            let devices = [ap("10.9.0.20", &name), ap("10.9.0.21", "B")];
            let on = found(line.clone(), &devices, &[], "").unwrap();
            let row = on.focused();
            let row = row
                .strip_prefix(&format!("{:16}", "10.9.0.20"))
                .unwrap()
                .to_owned();
            match expected.strip_prefix('…') {
                None => assert_eq!(row, expected.replace("{}", &name), "{over}"),
                Some(after) => {
                    let cut = row.strip_suffix(after).unwrap();
                    let cut = cut.strip_suffix('…').unwrap();
                    assert!(name.starts_with(cut), "{row}");
                    assert!((ROOM - 1..=ROOM).contains(&(16 + width(&row))), "{row}");
                }
            }
            let short = format!("{:16}B · LiteBeam 5AC · AP · airOS 8.7.19", "10.9.0.21");
            assert!(on.has(&short));
            // Its help line.
            let sentence = "2 device(s) on your networks. Choose one";
            let help = format!("{} {sentence}", normal(&whole(&name)));
            let said = normal(&read(&on.bench).join(" "));
            assert_eq!(said.contains(&help), over > 0, "{over}: {said}");
            assert!(said.contains(sentence));
        }
    }

    // With the mark of what one of them lacks, in a column of its own.
    let name = "n".repeat(40);
    let devices = [ap("10.9.0.20", &name), ap("10.9.0.21", "B")];
    let on = found(line.clone(), &devices, &[KEEPS], "").unwrap();
    let rows = on.bench.shown().rows().into_iter();
    let row = |ip: &str| {
        let its = |row: String| row.trim_start().strip_prefix(ip).map(unmarked);
        rows.clone().find_map(its).unwrap()
    };
    let cut = row(&format!("{:18}", "10.9.0.20"));
    let cut = cut.strip_suffix("… · LiteBeam 5AC").unwrap();
    assert!(cut.len() >= 20 && name.starts_with(cut), "{cut}");
    let whole = "B · LiteBeam 5AC · AP · airOS 8.7.19";
    assert_eq!(row(&format!("{:18}", "10.9.0.21")), whole);
    assert!(row(&format!("{:16}", "10.9.0.31")).starts_with("⚠ 68:D7:9A:"));
    // (which stays with nothing left of its name)
    let model = "M".repeat(35);
    let device = Announces {
        ip: KEEPS.ip,
        name: &name,
        model: &model,
        ..Announces::AP
    };
    let on = found(line, &[device.device()], &[KEEPS], "").unwrap();
    let row = format!("{:16}⚠ … · MMM", KEEPS.ip);
    assert!(on.focused().starts_with(&row), "{}", on.focused());
}
