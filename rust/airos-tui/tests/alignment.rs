//! Alignment (E03-REQ-125 to 127.3, 137.13, 137.15, 138, 138.8, 138.10, 141.6): as the program shows it,
//! whose session a script of the test runs, on a clock of the test; and what it draws of 200 random statuses
//! beside the Python's `align_text`. What it asks the antenna for, and when, is `live.rs`'. Every value here
//! is made up.

mod real;
mod screens;
mod stage;

use std::collections::BTreeMap;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use airos_tui::ui::glyphs::shown as shown_with;
use airos_tui::ui::scroll::{before, more};
use airos_tui::ui::text::{width, wrap};
use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::{Aligned, Data, Failure, Reading};
use airos_tui_flows::look::candidates;
use airos_tui_flows::prompt::{Choice, Field, Form, Kind, Prompt as _};
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_testing::{Rng, made_station, made_status, python, with};
use ratatui::crossterm::event::{Event, KeyCode};
use real::{Line, content_of, fields, in_front, panel, said, signal};
use screens::{Drawn, every, speaking, spoken};
use serde_json::{Value, json};
use stage::{Loop, R, locked};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const TAB: KeyCode = KeyCode::Tab;
const DOWN: KeyCode = KeyCode::Down;

/// Its place in the panel of an airOS 8.
const ALIGNMENT: usize = 3;
/// And in that of an airOS 6.
const V6: usize = 1;

const SENTENCE: &str = "Align the antenna: the signal of the link, live";
const NO_LINK: &str = concat!(
    "No link: the device is not connected (to an access point, or no station is connected to it). ",
    "The signal shows up as soon as there is one."
);
const COLORS: &str = concat!(
    "Green: 2 dB or less below the best signal since this section opened. Yellow: 3 dB or more ",
    "below it."
);

/// `align_link` and `align_text` of each status of a case, which share the bests: the link, them, and the
/// text.
const ALIGN: &str = r#"
from airos_tui.core.i18n import set_language
from airos_tui.device.tools import align_link, align_text
for language, flavor, mac, statuses in lines():
    set_language(language)
    best, out = {}, []
    for status in statuses:
        link = align_link(given(status), flavor, mac)
        text = align_text(link, best)
        out.append([back(link), dict(best), text])
    say(out)
"#;

/// What the flow gives of a status, and what the Python says of it.
struct Aim {
    status: Value,
    aligned: Aligned,
    text: String,
}

/// What the Python answers to those lines: each one is asked once in a run, as the same ones come at every
/// size and look.
fn asked(lines: &[Value]) -> Vec<Value> {
    static KNOWN: Mutex<BTreeMap<String, Value>> = Mutex::new(BTreeMap::new());
    let mut known = locked(&KNOWN);
    let new = |line: &&Value| !known.contains_key(&line.to_string());
    let new: Vec<Value> = lines.iter().filter(new).cloned().collect();
    if !new.is_empty() {
        let answers = python(ALIGN, &new);
        known.extend(new.iter().map(Value::to_string).zip(answers));
    }
    lines
        .iter()
        .map(|line| known[&line.to_string()].clone())
        .collect()
}

/// The statuses of each case, one after another, aligned with the first station of each.
fn aims_of(language: &str, flavor: Flavor, cases: &[&[Value]]) -> Vec<Vec<Aim>> {
    let flavor = if flavor == Flavor::V8 { "v8" } else { "v6" };
    let lines: Vec<Value> = cases
        .iter()
        .map(|statuses| json!([language, flavor, null, statuses]))
        .collect();
    let aim = |(answer, status): (&Value, &Value)| Aim {
        status: status.clone(),
        aligned: Aligned {
            link: answer[0].as_object().cloned(),
            best: fields(&answer[1]),
        },
        text: answer[2].as_str().unwrap_or_default().to_owned(),
    };
    let answers = asked(&lines);
    let all = answers.iter().zip(cases).map(|(answers, statuses)| {
        let answers = answers.as_array().cloned().unwrap_or_default();
        assert_eq!(answers.len(), statuses.len());
        answers.iter().zip(*statuses).map(aim).collect()
    });
    all.collect()
}

fn aims(language: &str, flavor: Flavor, statuses: &[Value]) -> Vec<Aim> {
    aims_of(language, flavor, &[statuses]).remove(0)
}

/// A status with a station whose signals are those, `[local, remote]`, each with both chains near it.
fn status(name: &str, signals: [i64; 2]) -> Value {
    let [local, remote] = signals;
    let mut status = made_status("sta-ptmp", &[station(name, local, remote)]);
    status["wireless"]["rx_chainmask"] = json!(3);
    status
}

/// A side with that signal, and with chains that many dB apart.
fn chained(side: &mut Value, signal: i64, apart: i64) {
    let rssi = (signal + 96).clamp(0, 60);
    side["signal"] = json!(signal);
    side["rssi"] = json!(rssi);
    side["chainrssi"] = json!([rssi - 1, rssi - 1 - apart, 0]);
}

fn station(name: &str, local: i64, remote: i64) -> Value {
    let mut station = made_station();
    station["remote"]["hostname"] = name.into();
    station["remote"]["rx_chainmask"] = json!(3);
    chained(&mut station, local, 3);
    chained(&mut station["remote"], remote, 2);
    station
}

/// Both sides with every warning.
fn warned(name: &str) -> Value {
    let mut status = status(name, [-20, -21]);
    chained(&mut status["wireless"]["sta"][0], -20, 9);
    chained(&mut status["wireless"]["sta"][0]["remote"], -21, 9);
    status
}

/// One of airOS 6.
fn v6(signal: i64) -> Value {
    let mut status = json!({"host": {"hostname": "tower", "fwversion": "v6.3.26"}, "wireless": {
        "essid": "link-6", "mode": "sta", "noisef": -95, "rx_chainmask": 3}});
    chained(&mut status["wireless"], signal, 2);
    status
}

/// In Alignment, whose command is under way, with nothing read.
fn entered(line: &Line, first: &Value, flavor: Flavor) -> R<Loop> {
    let mut on = line.session("alignment", first, flavor)?;
    on.enters(if flavor == Flavor::V8 { ALIGNMENT } else { V6 })?;
    assert_eq!(on.flows.ran()[2..], ["enter Alignment"]);
    Ok(on)
}

/// An answer, as soon as it is asked: airOS 8's first one has no signals.
fn gives(on: &mut Loop, status: &Value, aligned: Option<Aligned>) -> R<()> {
    gives_after(on, 0.0, status, aligned)
}

/// One that was asked those seconds before.
fn gives_after(on: &mut Loop, seconds: f64, status: &Value, aligned: Option<Aligned>) -> R<()> {
    let data = Data::Alignment {
        status: Arc::new(fields(status)),
        aligned,
    };
    let when = on.now() - seconds;
    on.flows.sends(What::Reading(Reading { data, when }))?;
    on.bench.turn().map(|_| ())
}

/// A second goes by, and it answers with that.
fn reads(on: &mut Loop, aim: &Aim) -> R<()> {
    on.goes_by(1.0)?;
    gives(on, &aim.status, Some(aim.aligned.clone()))
}

/// In it, with those statuses read.
fn within(line: &Line, language: &str, statuses: &[Value]) -> R<Loop> {
    let mut on = entered(line, &statuses[0], Flavor::V8)?;
    gives(&mut on, &statuses[0], None)?;
    for aim in aims(language, Flavor::V8, statuses) {
        reads(&mut on, &aim)?;
    }
    Ok(on)
}

fn fails(on: &mut Loop, error: Error, ends: bool) -> R<()> {
    let when = on.now();
    on.flows
        .sends(What::Failure(Failure { error, when, ends }))?;
    on.bench.turn().map(|_| ())
}

fn no_answer() -> Error {
    Error::Io {
        message: "made-up silence".to_owned(),
        error: Transport::Timeout,
    }
}

fn even(text: &str) -> String {
    text.split_whitespace().collect()
}

/// A wide character takes the cell after it too, which ratatui does not send, so the test's window keeps
/// there what it had.
fn as_a_terminal(mut shown: Drawn) -> Drawn {
    let area = shown.buffer.area;
    for at in area.rows().flat_map(|row| row.columns()) {
        if width(shown.buffer[(at.x, at.y)].symbol()) == 2 && at.right() < area.right() {
            shown.buffer[(at.right(), at.y)].set_symbol(" ");
        }
    }
    shown
}

/// The first heading, without its rule.
fn heading(shown: &Drawn) -> String {
    let content = content_of(shown);
    let heading = content.first().map(String::as_str).unwrap_or_default();
    heading.trim_matches(['─', ' ', '█', '░']).to_owned()
}

/// A side of the Python's text: its name, its figure, its best and its chains.
struct Said {
    name: String,
    figure: String,
    best: String,
    chains: Option<String>,
}

/// The Python's text in its parts: the title, the sides, the last line and the warnings.
fn parted(text: &str) -> (String, Vec<Said>, String, Vec<String>) {
    let bars = ['█', '░'];
    let (title, rest) = text.split_once("\n\n").unwrap_or(("", text));
    // (with no title its text starts with the sides)
    let (title, rest) = if title.contains(bars) {
        ("", text)
    } else {
        (title, rest)
    };
    let mut parts = (title.to_owned(), Vec::new(), String::new(), Vec::new());
    for line in rest.lines().filter(|line| !line.is_empty()) {
        if let Some(warning) = line.strip_prefix("⚠ ") {
            parts.3.push(warning.to_owned());
        } else if line.contains(bars) {
            let name: String = line.chars().take(16).collect();
            let figure: String = line.chars().skip(16).take(9).collect();
            let best = line.trim_start_matches(|c| !bars.contains(&c));
            parts.1.push(Said {
                name: name.trim().to_owned(),
                figure: figure.trim().to_owned(),
                best: best.trim_start_matches(bars).trim().to_owned(),
                chains: None,
            });
        } else if let Some(chains) = line.strip_prefix("  ") {
            let side = parts.1.last_mut();
            side.into_iter()
                .for_each(|side| side.chains = Some(chains.to_owned()));
        } else {
            line.clone_into(&mut parts.2);
        }
    }
    parts
}

fn below(n: i64) -> String {
    let n = Arg::Num(n.to_string());
    tr("{n} dB below the best", &[("n", n)])
}

/// The rows of an aim where each side has one, in a content of 96 columns that has no scroll mark.
fn small(aim: &Aim) -> Vec<String> {
    let (title, sides, last, warnings) = parted(&aim.text);
    let link = tr("Link", &[]);
    let title = if title.is_empty() { &link } else { &title };
    let mut out = vec![
        format!("─ {title} {}", "─".repeat(93))
            .chars()
            .take(96)
            .collect(),
    ];
    for (i, (side, key)) in sides.iter().zip(["local", "remote"]).enumerate() {
        if i > 0 {
            out.push(String::new());
        }
        let its = &aim.aligned.link.clone().unwrap_or_default()[key];
        let signal = its["signal"].as_i64();
        let percent = signal.and(its["percent"].as_f64()).unwrap_or(0.0);
        // (22 of its name, 7 of the longest figure and 2 before it)
        let long = 96 - 22 - 9 - usize::from(sides.iter().any(|side| side.figure.len() > 7));
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss
        )]
        let full = (percent * long as f64 / 100.0).round_ties_even() as usize;
        let meter = "█".repeat(full) + &"░".repeat(long - full);
        let figures = 96 - 22 - 2 - long;
        out.push(format!(
            " {:<21}{:<figures$}  {meter}",
            side.name, side.figure
        ));
        let best = aim.aligned.best.get(key).and_then(Value::as_i64);
        let far = signal.and_then(|signal| Some(format!(" · {}", below(best? - signal))));
        out.push(format!("   {}{}", side.best, far.unwrap_or_default()));
        out.extend(side.chains.iter().map(|chains| format!("   {chains}")));
    }
    for rows in [
        warnings.iter().map(|text| format!("! {text}")).collect(),
        (!last.is_empty())
            .then_some(last)
            .into_iter()
            .collect::<Vec<_>>(),
    ] {
        if !rows.is_empty() {
            out.push(String::new());
            // (from its second column, and 2 before the end)
            let rows = rows.iter().flat_map(|row| wrap(row, 93));
            out.extend(rows.map(|row| format!(" {row}")));
        }
    }
    out
}

/// The statuses of `tests/test_tools.py` that change what it says, and as many random ones.
fn many(rng: &mut Rng) -> Vec<Value> {
    let station = |change: &dyn Fn(&mut Value)| {
        let mut status = status("shed", [-60, -61]);
        change(&mut status["wireless"]["sta"][0]);
        status
    };
    let mut out = vec![
        status("shed", [-65, -66]),
        status("", [-65, -66]),
        station(&|its| its["mac"] = json!("")),
        station(&|its| {
            its["remote"]["hostname"] = json!("");
            its["mac"] = json!("");
        }),
        station(&|its| its["remote"] = json!({})),
        station(&|its| its["remote"] = json!(null)),
        station(&|its| its["remote"]["rx_chainmask"] = json!(1)),
        station(&|its| its["remote"]["rx_chainmask"] = json!(0)),
        station(&|its| its["noisefloor"] = json!(0)),
        station(&|its| its["noisefloor"] = json!(null)),
        station(&|its| its["airmax"]["rx"]["cinr"] = json!(3)),
        station(&|its| its["airmax"] = json!(null)),
        station(&|its| {
            its["noisefloor"] = json!(0);
            its["airmax"] = json!(null);
        }),
        station(&|its| its["signal"] = json!(0)),
        station(&|its| its["signal"] = json!(null)),
        station(&|its| its["remote"]["signal"] = json!(null)),
        station(&|its| its["rssi"] = json!(null)),
        warned("shed"),
    ];
    for apart in [5, 6] {
        out.push(station(&|its| chained(its, -60, apart)));
        out.push(station(&|its| chained(&mut its["remote"], -60, apart)));
    }
    for signal in [-25, -24, -100] {
        out.push(station(&|its| chained(its, signal, 0)));
        out.push(station(&|its| chained(&mut its["remote"], signal, 0)));
    }
    for rssi in [0, 18, 36, 60] {
        out.push(station(&|its| its["rssi"] = json!(rssi)));
    }
    for _ in 0..200 {
        let mut any = |of: &[Value]| of[rng.below(of.len())].clone();
        let names = [
            json!("shed"),
            json!(""),
            json!(null),
            json!("Tower - 9 dBm"),
            json!("⚠ -5  dBm"),
        ];
        let signals = [
            json!(-58),
            json!(-24),
            json!(-101),
            json!(-7),
            json!(0),
            json!(null),
        ];
        let mut its = station_with(&mut any, &signals);
        its["remote"] = station_with(&mut any, &signals);
        its["remote"]["hostname"] = any(&names);
        its["remote"]["rx_chainmask"] = any(&[json!(3), json!(1), json!(0), json!(null)]);
        its["mac"] = any(&[json!("02:00:00:00:00:02"), json!("")]);
        let cinr = [json!(28), json!(3), json!(null)];
        its["airmax"] = json!({"rx": {"cinr": any(&cinr)}, "tx": {"cinr": any(&cinr)}});
        if any(&[json!(0), json!(1), json!(2)]) == 0 {
            its["remote"] = json!({});
        }
        let mut status = made_status("sta-ptmp", &[its]);
        status["wireless"]["rx_chainmask"] = any(&[json!(3), json!(1), json!(0)]);
        out.push(status);
    }
    out
}

fn station_with(any: &mut dyn FnMut(&[Value]) -> Value, signals: &[Value]) -> Value {
    let rssi = [json!(0), json!(18), json!(36), json!(60), json!(null)];
    let chain = [json!(20), json!(27), json!(null)];
    json!({
        "signal": any(signals), "rssi": any(&rssi), "chainrssi": [any(&chain), any(&chain), 0],
        "noisefloor": any(&[json!(-92), json!(0), json!(null)]),
    })
}

/// E03-REQ-126.6 to 126.8, 126.12, 126.13, 126.15 to 126.17: each text of the Python's `align_text`, once,
/// on its side, with the warnings before the last line; with a row for each side, and with big figures.
#[test]
fn it_says_what_the_pythons_says() {
    let mut rng = Rng(0x6a7e_0126);
    let statuses = many(&mut rng);
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let line = Line {
            size: (98, 28),
            ..Line::default()
        };
        let mut on = entered(&line, &statuses[0], Flavor::V8).unwrap();
        gives(&mut on, &statuses[0], None).unwrap();
        // (each one with bests of its own)
        let cases: Vec<&[Value]> = statuses.iter().map(std::slice::from_ref).collect();
        for aim in aims_of(language, Flavor::V8, &cases).into_iter().flatten() {
            reads(&mut on, &aim).unwrap();
            let shown = on.bench.checked();
            let mut content = content_of(&shown);
            while content.last().is_some_and(String::is_empty) {
                content.pop();
            }
            assert_eq!(content, small(&aim), "{}", aim.text);
            // (with no scroll mark, which would take its columns, whatever it warns)
            on.bench.hears(Event::Resize(98, 40)).unwrap();
            on_its_side(&on.bench.checked(), &aim);
            on.bench.hears(Event::Resize(98, 28)).unwrap();
        }
    }
}

/// Both sides next to each other, or one alone.
fn on_its_side(shown: &Drawn, aim: &Aim) {
    let (title, sides, last, warnings) = parted(&aim.text);
    let link = tr("Link", &[]);
    assert_eq!(
        heading(shown),
        even_edges(if title.is_empty() { &link } else { &title })
    );
    let content = content_of(shown);
    let columns = |row: &String, from: usize, long: usize| -> String {
        row.chars().skip(from).take(long).collect()
    };
    let wide = if sides.len() == 2 { 46 } else { 96 };
    let small = sides.iter().any(|side| side.figure.len() > 7);
    if small {
        return; // (-100 dBm, which is not big here)
    }
    for (i, (side, key)) in sides.iter().zip(["local", "remote"]).enumerate() {
        let its: Vec<String> = content[1..]
            .iter()
            .map(|row| columns(row, i * 50, wide))
            .collect();
        let name = its[1].trim_matches(['─', ' ']);
        assert_eq!(name, side.name, "{content:#?}");
        let link = &aim.aligned.link.clone().unwrap_or_default()[key];
        if link["signal"].is_null() {
            let one: Vec<&String> = its[3..13]
                .iter()
                .filter(|row| !row.trim().is_empty())
                .collect();
            assert_eq!(one.len(), 1);
            assert_eq!(one[0].trim(), "-");
        } else {
            assert!(
                its[12].trim_end().ends_with("█ dBm") || its[12].contains("    █"),
                "{its:#?}"
            );
        }
        let meter = &its[14];
        assert!(meter.chars().all(|c| "█░".contains(c)) && meter.chars().count() == wide);
        let mut under: Vec<&str> = Vec::new();
        for row in &its[15..] {
            if row.trim().is_empty() {
                break;
            }
            under.push(row.trim());
        }
        let mut expected = side.best.clone();
        if let Some(signal) = link["signal"].as_i64() {
            let best = aim.aligned.best[key].as_i64();
            expected.extend(best.map(|best| format!(" · {}", below(best - signal))));
        }
        expected.push_str(side.chains.as_deref().unwrap_or_default());
        assert_eq!(even(&under.concat()), even(&expected));
    }
    let all: String = content.iter().map(|row| even(row)).collect();
    let mut after = 0;
    for text in warnings
        .iter()
        .map(|text| format!("! {text}"))
        .chain([last])
    {
        let text = even(&text);
        let at = all[after..].find(&text);
        assert!(at.is_some(), "{text}: {content:#?}");
        after += at.unwrap_or(0) + text.len();
    }
    assert!(!all.contains('⚠') || title.contains('⚠'));
}

/// As `heading` gives it.
fn even_edges(title: &str) -> String {
    title.trim_matches(['─', ' ', '█', '░']).to_owned()
}

/// The shapes of the big digits, as the ticket has them (E03-REQ-126.11): each one 3 columns wide, 5 apart,
/// and the minus after them.
const SHAPES: [&str; 5] = [
    "███    █  ███  ███  █ █  ███  ███  ███  ███  ███",
    "█ █    █    █    █  █ █  █    █      █  █ █  █ █",
    "█ █    █  ███  ███  ███  ███  ███    █  ███  ███   ██",
    "█ █    █  █      █    █    █  █ █    █  █ █    █",
    "███    █  ███  ███    █  ███  ███    █  ███  ███",
];

/// The ten rows of a big signal, by that table: each pixel of 4 columns and 2 rows, 2 columns between two
/// digits.
fn big(signal: i64) -> Vec<String> {
    let digit = |c: char, row: &str| -> String {
        let (from, long) = c.to_digit(10).map_or((51, 2), |n| (5 * n as usize, 3));
        let pixels = row.chars().chain(std::iter::repeat(' '));
        let pixels = pixels.skip(from).take(long);
        pixels.map(|pixel| pixel.to_string().repeat(4)).collect()
    };
    let rows = SHAPES.iter().flat_map(|row| {
        let digits: Vec<String> = signal.to_string().chars().map(|c| digit(c, row)).collect();
        [digits.join("  "), digits.join("  ")]
    });
    let mut rows: Vec<String> = rows.collect();
    rows[9].push_str(" dBm");
    rows.iter().map(|row| row.trim_end().to_owned()).collect()
}

/// The columns of a row from `from` to `to`.
fn between(row: &str, from: usize, to: usize) -> String {
    row.chars().skip(from).take(to - from).collect()
}

/// Whether both signals are big, each on its side, with its name as a heading over it and a meter that ends
/// where its side does, which for the last one is the last column; else each has its row, one under the other. It
/// gives also how long the meters are.
fn is_big(shown: &Drawn, signals: &[i64]) -> (bool, usize) {
    let content = content_of(shown);
    let across = content[0].chars().count();
    let names = [tr("Local signal", &[]), tr("Remote signal", &[])];
    let wide = (across - 4 * (signals.len() - 1)) / signals.len();
    let big_one = |i: usize| {
        let from = i * (wide + 4);
        let to = if i + 1 == signals.len() {
            across
        } else {
            from + wide
        };
        let side: Vec<String> = content.iter().map(|row| between(row, from, to)).collect();
        assert!(
            side[2].starts_with(&format!("─ {} ──", names[i])),
            "{content:#?}"
        );
        let rows = big(signals[i]);
        let before = side[4]
            .find('█')
            .map_or(0, |at| side[4][..at].chars().count());
        let first = rows[0].chars().take_while(|c| *c == ' ').count();
        for (row, expected) in side[4..14].iter().zip(&rows) {
            let row: String = row.chars().skip(before - first).collect();
            assert_eq!(row.trim_end(), expected, "{content:#?}");
        }
        assert!(side[1].trim().is_empty() && side[3].trim().is_empty());
        let meter = &side[15];
        assert!(meter.chars().all(|c| "█░".contains(c)), "{meter}");
        assert_eq!(meter.chars().count(), to - from);
    };
    if shown.has(&format!("─ {} ──", names[0])) {
        (0..signals.len()).for_each(big_one);
        return (true, wide);
    }
    let rows: Vec<&String> = (names[..signals.len()].iter())
        .filter_map(|name| {
            content
                .iter()
                .find(|row| row.trim_start().starts_with(name))
        })
        .collect();
    assert_eq!(rows.len(), signals.len(), "{content:#?}");
    let mut long = 0;
    for (row, signal) in rows.iter().zip(signals) {
        assert!(row.contains(&format!("{signal} dBm ")), "{row}");
        assert_eq!(row.chars().count(), across, "{row}");
        long = row.chars().rev().take_while(|c| "█░".contains(*c)).count();
    }
    (false, long)
}

/// E03-REQ-126.9 to 126.12: big and next to each other where the content has 25 rows and each side the columns
/// of its figure; else one under the other. With the panel in sight they have no room.
#[test]
fn the_size_of_its_figures() {
    let _turn = speaking("en");
    let near = [-58, -60];
    let far = [-100, -60];
    for (size, signals, expected) in [
        ((98, 30), near, true),
        ((98, 29), near, true),
        ((99, 30), near, true),
        ((98, 28), near, false),
        ((86, 29), near, true),
        ((85, 29), near, false),
        ((80, 22), near, false),
        ((60, 18), near, false),
        ((98, 30), far, false),
        ((130, 30), far, true),
        ((130, 30), near, true),
    ] {
        let line = Line {
            size,
            ..Line::default()
        };
        let mut on = within(&line, "en", &[status("shed", signals)]).unwrap();
        let (is, meter) = is_big(&on.bench.checked(), &signals);
        assert_eq!(is, expected, "{size:?} {signals:?}");
        if size == (98, 30) || size == (80, 22) {
            assert!(meter > 40, "{size:?}: {meter}");
        }
        if size == (98, 30) && is {
            on.bench.press(TAB).unwrap();
            let shown = on.bench.checked();
            assert!(!panel(&shown).is_empty() && !shown.has("─ Local signal ─"));
            on.bench.press(TAB).unwrap();
            assert!(is_big(&on.bench.checked(), &signals).0);
        }
    }
    for size in [(98, 30), (80, 30), (98, 28)] {
        let line = Line {
            size,
            ..Line::default()
        };
        let first = v6(-58);
        let mut on = entered(&line, &first, Flavor::V6).unwrap();
        let aim = aims("en", Flavor::V6, &[first]).remove(0);
        reads(&mut on, &aim).unwrap();
        let shown = on.bench.checked();
        assert_eq!(is_big(&shown, &[-58]).0, size.1 == 30);
        assert!(!shown.has("Remote signal"));
        assert_eq!(heading(&shown), "Link with link-6");
    }
}

/// E03-REQ-126.23, 126.25, 137.13: `…` before the first reading, and "-", have one row where a big figure is,
/// which nobody answering does not change; and each meter stays where it was.
#[test]
fn it_keeps_the_size_of_its_figures() {
    let _turn = speaking("en");
    let line = Line {
        size: (98, 29),
        ..Line::default()
    };
    let first = status("shed", [-58, -60]);
    let mut on = entered(&line, &first, Flavor::V8).unwrap();
    let blank = |on: &Loop, seconds: Option<&str>| {
        let shown = on.bench.checked();
        let content = content_of(&shown);
        assert_eq!(said(&shown).as_deref(), seconds);
        assert_eq!(heading(&shown), "Link");
        assert!(
            content[2].contains("─ Local signal ──") && content[2].contains("─ Remote signal ──")
        );
        let rows = || content[3..].iter().filter(|row| !row.trim().is_empty());
        assert_eq!(rows().count(), 1, "{content:#?}");
        assert_eq!(rows().map(|row| row.matches('…').count()).sum::<usize>(), 2);
        assert!(!shown.has("best") && !shown.has("█") && signal(&shown).is_empty());
        content
    };
    let before = blank(&on, None);
    gives(&mut on, &first, None).unwrap(); // (its first status has no signals)
    assert_eq!(blank(&on, None), before);
    on.goes_by(3.0).unwrap();
    let silent = blank(&on, Some("No answer for 3 s. Still trying."));
    assert_eq!(silent, before[..silent.len()]);

    let lost = status("shed", [0, -60]);
    for aim in aims("en", Flavor::V8, &[first, lost]) {
        reads(&mut on, &aim).unwrap();
    }
    let shown = on.bench.checked();
    let content = content_of(&shown);
    let left: Vec<String> = content[4..14]
        .iter()
        .map(|row| between(row, 0, 46))
        .collect();
    let texts: Vec<&str> = left
        .iter()
        .map(|row| row.trim())
        .filter(|row| !row.is_empty())
        .collect();
    assert_eq!(texts, ["-"]);
    assert_eq!(between(&content[15], 0, 46), "░".repeat(46));
    assert!(content[15].chars().skip(50).any(|c| c == '█'));
    assert!(content[16].starts_with(" best -58 dBm  "), "{content:#?}");
    let right: Vec<String> = content[4..14]
        .iter()
        .map(|row| between(row, 50, 96))
        .collect();
    on.goes_by(5.0).unwrap();
    let content = content_of(&on.bench.checked());
    assert!(on.has("No answer for 5 s."));
    let still: Vec<String> = content[4..14]
        .iter()
        .map(|row| between(row, 50, 96))
        .collect();
    assert_eq!(still, right);
}

/// E03-REQ-126.25: `…` before the first reading, where a side has no room for two digits: a row for each one.
#[test]
fn what_has_no_digits_is_as_big_as_they_would_be() {
    let _turn = speaking("en");
    for (size, big) in [((85, 29), false), ((86, 29), true)] {
        let line = Line {
            size,
            ..Line::default()
        };
        let on = entered(&line, &status("shed", [-58, -60]), Flavor::V8).unwrap();
        let shown = on.bench.checked();
        let content = content_of(&shown);
        assert_eq!(shown.has("─ Local signal ──"), big, "{content:#?}");
        assert_eq!(shown.has("─ Remote signal ──"), big);
        if !big {
            let row = |name| format!(" {name:<21}…");
            let rows = [row("Local signal"), String::new(), row("Remote signal")];
            assert_eq!(content[1..4], rows);
            assert!(content[4..].iter().all(String::is_empty));
        }
    }
}

/// E03-REQ-126.9, 126.23: big where each side has just the columns of its figure and a warning makes it scroll once
/// nobody answers: then too, and each one where it was.
#[test]
fn a_warning_leaves_the_figures_big() {
    let _turn = speaking("en");
    let line = Line {
        size: (86, 29),
        ..Line::default()
    };
    let mut on = within(&line, "en", &[status("shed", [-20, -60])]).unwrap();
    let figures = |on: &Loop| -> Vec<String> {
        let content = content_of(&on.bench.checked());
        assert_eq!(content.concat().matches("! ").count(), 1, "{content:#?}");
        assert!(
            content[2].starts_with("─ Local signal ──")
                && content[2].contains("─ Remote signal ──")
        );
        let rows = content[1..19]
            .iter()
            .map(|row| between(row, 0, 82).trim_end().to_owned());
        rows.collect()
    };
    let before = figures(&on);
    let digits = before[3..13]
        .iter()
        .map(|row| between(row, 0, 40).trim_end().to_owned());
    assert_eq!(digits.collect::<Vec<_>>(), big(-20));
    assert!(!on.bench.keys().contains("scroll"));
    on.goes_by(3.5).unwrap();
    assert_eq!(
        said(&on.bench.shown()).unwrap(),
        "No answer for 3 s. Still trying."
    );
    assert!(on.bench.keys().contains("scroll"));
    assert_eq!(figures(&on), before);
}

/// E03-REQ-126.13, 126.14, 126.18, 126.19: the best of each side since it was entered and how far it is below,
/// also after no link; and none of before as it is entered again.
#[test]
fn its_best_signals() {
    let _turn = speaking("en");
    let mut statuses: Vec<Value> = [-60, -57, -59, -60, 0, -62]
        .map(|signal| status("shed", [signal, -70]))
        .into();
    statuses.push(made_status("sta-ptmp", &[]));
    statuses.extend([-58, -55].map(|signal| status("shed", [signal, -70])));
    let expected = [
        "best -60 dBm · 0 dB below the best",
        "best -57 dBm · 0 dB below the best",
        "best -57 dBm · 2 dB below the best",
        "best -57 dBm · 3 dB below the best",
        "best -57 dBm",
        "best -57 dBm · 5 dB below the best",
        "",
        "best -57 dBm · 1 dB below the best",
        "best -55 dBm · 0 dB below the best",
    ];
    let line = Line {
        size: (98, 28),
        ..Line::default()
    };
    let mut on = entered(&line, &statuses[0], Flavor::V8).unwrap();
    gives(&mut on, &statuses[0], None).unwrap();
    for (aim, expected) in aims("en", Flavor::V8, &statuses).iter().zip(expected) {
        reads(&mut on, aim).unwrap();
        let shown = on.bench.checked();
        let content = content_of(&shown);
        if expected.is_empty() {
            assert_eq!(heading(&shown), "Link");
            assert_eq!(even(&content[1..].concat()), even(NO_LINK));
            continue;
        }
        assert_eq!(content[2].trim(), expected, "{}", aim.text);
        assert_eq!(content[6].trim(), "best -70 dBm · 0 dB below the best");
        assert_eq!(content[1].contains(" -  "), expected == "best -57 dBm");
    }
    on.goes_back().unwrap();
    on.enters(ALIGNMENT).unwrap();
    let again = [status("shed", [-65, -70])];
    gives(&mut on, &again[0], None).unwrap();
    reads(&mut on, &aims("en", Flavor::V8, &again)[0]).unwrap();
    assert!(on.has("best -65 dBm · 0 dB below the best"));
}

/// The colors of the text of a row between two columns, but for its spaces.
fn colors(shown: &Drawn, text: &str) -> Vec<Token> {
    let at = shown.find(text);
    assert!(at.is_some(), "{text}: {:#?}", shown.rows());
    let (x, y) = at.unwrap_or_default();
    let long = u16::try_from(text.chars().count()).unwrap_or(0);
    let of = |x: u16| {
        let all = [Token::Ink, Token::Muted, Token::Ok, Token::Warn];
        let is = all
            .into_iter()
            .find(|token| shown.is((x, y), *token, Token::Surface));
        is.unwrap_or(Token::Bad)
    };
    let mut out: Vec<Token> = (x..x + long)
        .filter(|x| shown.cell(*x, y).symbol() != " ")
        .map(of)
        .collect();
    out.dedup();
    out
}

/// How many cells of each half of the window are in that color.
fn halves(shown: &Drawn, token: Token) -> [usize; 2] {
    let area = shown.buffer.area;
    let mut out = [0; 2];
    for y in 1..area.height - 1 {
        for x in 0..area.width {
            let drawn = shown.cell(x, y).symbol() != " ";
            if drawn && shown.is((x, y), token, Token::Surface) {
                out[usize::from(x >= 49)] += 1;
            }
        }
    }
    out
}

/// E03-REQ-127 to 127.3: a side is green up to 2 dB below its best, yellow from 3, and ink with no signal, each
/// one on its own: its figure, its meter and the line of its best; the warnings are yellow, and nothing else.
#[test]
fn its_colors() {
    every(|case| {
        if case.size == (60, 18) {
            return;
        }
        let of = |signal| [status("shed", [-50, -70]), status("shed", [signal, -70])];
        for (signal, token) in [
            (-50, Token::Ok),
            (-52, Token::Ok),
            (-53, Token::Warn),
            (-80, Token::Warn),
            (0, Token::Ink),
        ] {
            let mut on = within(&Line::default().of(case), case.language, &of(signal)).unwrap();
            let shown = on.bench.checked();
            let best = tr("best {signal}", &[("signal", Arg::Str("-50 dBm"))]);
            assert_eq!(colors(&shown, &best), [token], "{signal}");
            let other = tr("best {signal}", &[("signal", Arg::Str("-70 dBm"))]);
            assert_eq!(
                colors(&shown, &format!("{other} · {}", below(0))),
                [Token::Ok]
            );
            if case.size == (98, 30) {
                let (ok, warn) = (halves(&shown, Token::Ok), halves(&shown, Token::Warn));
                assert_eq!(warn[1], 0, "{:#?}", shown.rows());
                // (the figure, the meter and the line)
                assert!(ok[1] > 100);
                assert_eq!(
                    (ok[0] > 100, warn[0] > 100),
                    (token == Token::Ok, token == Token::Warn)
                );
                assert_eq!(
                    (ok[0] == 0, warn[0] == 0),
                    (token != Token::Ok, token != Token::Warn)
                );
            } else {
                let value = if signal == 0 {
                    "- ".to_owned()
                } else {
                    format!("{signal} dBm")
                };
                let row = content_of(&shown)[1].clone();
                assert!(row.contains(&value));
                let y = shown.find(&tr("Local signal", &[])).unwrap().1;
                assert!(shown.is((1 + 22, y), token, Token::Surface));
                if signal != 0 {
                    assert!(shown.is((1 + 22 + 9, y), token, Token::Surface));
                }
            }
            let chains = tr(
                "CINR RX/TX {rx} / {tx} dB",
                &[("rx", Arg::Str("27")), ("tx", Arg::Str("25"))],
            );
            assert_eq!(colors(&shown, &chains), [Token::Ink]);
            let _ = on.goes_by(0.0);
        }
        let on = within(&Line::default().of(case), case.language, &[warned("shed")]).unwrap();
        let shown = on.bench.checked();
        assert!(!shown.has("⚠"));
        let content = content_of(&shown);
        let warnings = content
            .iter()
            .filter(|row| row.trim_start().starts_with("! "));
        let warnings: Vec<&String> = warnings.collect();
        assert!(warnings.len() >= 2, "{content:#?}");
        for warning in warnings {
            let text: String = warning.trim().chars().take(40).collect();
            assert_eq!(colors(&shown, text.trim()), [Token::Warn]);
        }
    });
}

/// The text of its whole page, each line of it once, scrolled from its top to its end: with no spaces, meters nor
/// marks.
fn read_through(on: &mut Loop, drawn: &dyn Fn(&Loop) -> Drawn) -> String {
    let bare = |text: &str| -> String {
        let text = text.replace(['█', '░'], "");
        even(&text).chars().filter(|c| !c.is_numeric()).collect()
    };
    let mut page: Vec<String> = Vec::new();
    loop {
        let shown = drawn(on);
        let note = |text: String| bare(&shown_with(&text, shown.look.fallback));
        let notes = [note(before(0)), note(more(0))];
        let rows = shown.rows();
        // (the bar and the keys, and the empty row beside each one that a wide window has)
        let around = if shown.buffer.area.width < 80 { 1 } else { 2 };
        let rows = rows[around..rows.len() - around].iter();
        let rows: Vec<String> = rows
            .filter(|row| !notes.contains(&bare(row)))
            .map(|row| even(&row.replace(['█', '░'], "")))
            .collect();
        let same = (0..=rows.len().min(page.len()))
            .rev()
            .find(|n| page.ends_with(&rows[..*n]))
            .unwrap_or(0);
        if same == rows.len() {
            return page.concat();
        }
        assert!(
            page.is_empty() || rows.len() - same <= 2,
            "{page:#?} {rows:#?}"
        );
        page.extend_from_slice(&rows[same..]);
        if on.bench.press(DOWN).is_err() {
            return String::new();
        }
    }
}

/// E03-REQ-126.20, 126.21: long names, wide ones and every warning, whole, on more lines or by scrolling; and the
/// same first line as it reads. There is no mark at 98×30 with no warnings.
#[test]
fn nothing_is_cut() {
    every(|case| {
        let names = ["n".repeat(32), "n".repeat(64), "塔".repeat(20)];
        // (the text console's font has no wide character: its fallback has no such case, and the others
        // are not checked against it)
        for name in &names[..if case.look.fallback { 2 } else { 3 }] {
            let drawn = |on: &Loop| match name.is_ascii() {
                true => on.bench.checked(),
                false => as_a_terminal(on.bench.shown()),
            };
            for warns in [false, true] {
                let status = if warns {
                    warned(name)
                } else {
                    status(name, [-58, -60])
                };
                let line = Line::default().of(case);
                let mut on = within(&line, case.language, std::slice::from_ref(&status)).unwrap();
                let aim = aims(case.language, Flavor::V8, &[status]).remove(0);
                let (title, sides, last, warnings) = parted(&aim.text);
                let warnings = warnings.iter().map(|text| format!("! {text}"));
                let texts: Vec<String> = [title, last].into_iter().chain(warnings).collect();
                let scrolls = on.bench.keys().contains(&spoken(case, "scroll", "bajar"));
                assert!(
                    !scrolls || warns || case.size.1 < 30,
                    "{:#?}",
                    on.bench.shown().rows()
                );
                let page = read_through(&mut on, &drawn);
                let count = |text: &String| page.matches(&even(text)).count();
                for text in &texts {
                    let times = texts.iter().filter(|other| *other == text).count();
                    assert_eq!(count(text), times, "{text}: {page}");
                }
                // (next to each other, each side has its own columns)
                for side in sides {
                    for text in [side.best, side.chains.unwrap()] {
                        let words = || text.split(' ').all(|word| page.contains(&even(word)));
                        assert!(count(&text) > 0 || words(), "{text}: {page}");
                    }
                }
                if scrolls && case.size == (60, 18) {
                    on.bench.press(KeyCode::Home).unwrap();
                    on.bench.press(DOWN).unwrap();
                    let row = |on: &Loop| in_front(&drawn(on))[1..4].to_vec();
                    let before = row(&on);
                    for _ in 0..3 {
                        reads(&mut on, &aim).unwrap();
                        assert_eq!(row(&on), before);
                    }
                }
            }
        }
    });
}

/// E03-REQ-126.4, 137.13: with nobody answering its first status, `…` under what is said; or under the text of
/// an error.
#[test]
fn nobody_answers_its_first_status() {
    let _turn = speaking("en");
    for flavor in [Flavor::V8, Flavor::V6] {
        let first = if flavor == Flavor::V8 {
            status("shed", [-58, -60])
        } else {
            v6(-58)
        };
        let mut on = entered(&Line::default(), &first, flavor).unwrap();
        let blank = |on: &Loop| {
            let shown = on.bench.checked();
            assert_eq!(heading(&shown), "Link");
            let figures: usize = shown.rows()[1..]
                .iter()
                .map(|row| row.matches('…').count())
                .sum();
            assert_eq!(figures, if flavor == Flavor::V8 { 2 } else { 1 });
            assert!(!shown.has("best") && !shown.has("░") && signal(&shown).is_empty());
            said(&shown)
        };
        assert_eq!(blank(&on), None);
        on.goes_by(2.9).unwrap();
        assert_eq!(blank(&on), None);
        fails(&mut on, no_answer(), false).unwrap();
        on.goes_by(1.1).unwrap();
        assert_eq!(blank(&on).unwrap(), "No answer for 4 s. Still trying.");
        let error = Error::AirOS("The made-up device says 500.".to_owned());
        fails(&mut on, error, false).unwrap();
        assert_eq!(blank(&on).unwrap(), "The made-up device says 500.");
        if flavor == Flavor::V8 {
            gives(&mut on, &first, None).unwrap();
            assert_eq!(blank(&on), None);
        }
        reads(&mut on, &aims("en", flavor, &[first])[0]).unwrap();
        let shown = on.bench.checked();
        assert_eq!(said(&shown), None);
        assert!(shown.has("0 dB below the best") && !shown.has("…"));
        assert_eq!(signal(&shown), "-58 dBm");
    }
}

/// E03-REQ-126.5, 126.22, 121.8: the panel hides as it is entered; Tab shows it, and so do Esc and ←, which go
/// back to it, with its sentence beside it.
#[test]
fn it_takes_the_panels_place() {
    every(|case| {
        let line = Line::default().of(case);
        let mut on = within(&line, case.language, &[status("shed", [-58, -60])]).unwrap();
        let is_there = |on: &Loop| !panel(&on.bench.checked()).is_empty();
        let shows = |on: &Loop| on.bench.checked().has(&below(0));
        let small = case.size.0 < 80;
        assert!(!is_there(&on) && shows(&on));
        if small {
            // (there Tab goes to the panel, alone, as in each section, and leaves it)
            on.bench.press(TAB).unwrap();
            assert!(on.bench.keys().contains(&tr("section", &[])));
            return;
        }
        for there in [true, false, true] {
            on.bench.press(TAB).unwrap();
            assert_eq!((is_there(&on), shows(&on)), (there, true));
        }
        for key in [ESC, KeyCode::Left] {
            on.bench.press(key).unwrap();
            on.flows.ends(End::Stay).unwrap();
            let shown = on.bench.checked();
            assert!(is_there(&on) && !shows(&on));
            assert!(shown.has(&spoken(case, "─ Alignment ─", "─ Alinear ─")));
            assert!(shown.has(&tr(SENTENCE, &[])) && signal(&shown).is_empty());
            on.enters(ALIGNMENT).unwrap();
            assert!(!is_there(&on));
        }
    });
}

/// What the flow asks, with those stations: it is asked, and drawn.
fn asks(on: &mut Loop, status: &Value) -> R<Receiver<Option<usize>>> {
    let rows = candidates(&fields(status))?;
    let rows = rows.into_iter().map(|one| one.row).collect();
    let answer = on.flows.asks(move |asking: &Asking<'_>| {
        asking.choose(Choice {
            title: tr("Antenna alignment", &[]),
            text: tr("The link to align:", &[]),
            rows,
            focus: 0,
            filtered: false,
        })
    })?;
    on.bench.turn()?;
    Ok(answer)
}

/// An access point with that many stations.
fn several(count: i64) -> Value {
    let stations: Vec<Value> = (1..=count)
        .map(|n| {
            let mac = format!("02:00:00:00:02:{n:02}");
            with(
                &station(&format!("station-{n}"), -50 - n % 9, -60),
                json!({"mac": mac}),
            )
        })
        .collect();
    made_status("ap-ptmp", &stations)
}

/// E03-REQ-125, 125.6, 125.7, 137.15: the question over `…`, for 20 s with nothing said of who does not answer;
/// the station chosen; and Esc, which gives the focus back to the panel.
#[test]
fn which_station() {
    let _turn = speaking("en");
    let first = several(3);
    let mut on = entered(&Line::default(), &first, Flavor::V8).unwrap();
    let answer = asks(&mut on, &first).unwrap();
    let shown = on.bench.checked();
    for text in ["Antenna alignment", "The link to align:"] {
        assert!(shown.has(text));
    }
    assert!(shown.has("station-2  (02:00:00:00:02:02, -52 dBm)"));
    for _ in 0..20 {
        on.goes_by(1.0).unwrap();
        let shown = on.bench.checked();
        assert!(!shown.has("Still trying") && signal(&shown).is_empty());
    }
    on.bench.presses(&[DOWN, ENTER]).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(1));
    gives(&mut on, &first, None).unwrap();
    assert_eq!(said(&on.bench.checked()), None);
    reads(
        &mut on,
        &aims("en", Flavor::V8, std::slice::from_ref(&first))[0],
    )
    .unwrap();
    assert_eq!(signal(&on.bench.checked()), "3 stations");

    on.goes_back().unwrap();
    on.enters(ALIGNMENT).unwrap();
    let answer = asks(&mut on, &first).unwrap();
    on.bench.press(ESC).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), None);
    on.flows.ends(End::Stay).unwrap();
    on.bench.until_shown(SENTENCE, true).unwrap();
    let shown = on.bench.checked();
    assert!(!panel(&shown).is_empty() && on.bench.keys().contains("section"));
    assert!(!shown.has("Got it") && signal(&shown).is_empty());

    let many = several(41);
    on.enters(ALIGNMENT).unwrap();
    let answer = asks(&mut on, &many).unwrap();
    assert!(!on.has("station-41"));
    on.bench.press(KeyCode::End).unwrap();
    assert!(on.bench.checked().has("station-41  (02:00:00:00:02:41, "));
    on.bench.press(ENTER).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(40));
}

/// E03-REQ-137.15, 137.18: what the bar says of each status of its readings, and nothing before the first one or
/// with no answer; a status that Status or the bar cannot take ends nothing.
#[test]
fn the_signal_in_the_bar() {
    let _turn = speaking("en");
    let near = status("shed", [-58, -60]);
    let mut on = entered(&Line::default(), &near, Flavor::V8).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
    gives(&mut on, &near, None).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
    let mut off = near.clone();
    off["interfaces"][1]["enabled"] = json!(false);
    let mut words = near.clone();
    words["host"]["totalram"] = "many".into();
    words["host"]["freeram"] = "some".into();
    let cases = [
        (near.clone(), "-58 dBm"),
        (status("shed", [-61, -60]), "-61 dBm"),
        (made_status("ap-ptmp", &[]), ""),
        (several(2), "2 stations"),
        (off, ""),
        (words, "-58 dBm"),
        (near, "-58 dBm"),
    ];
    let statuses = cases.clone().map(|(status, _)| status);
    for (aim, (_, expected)) in aims("en", Flavor::V8, &statuses).iter().zip(cases) {
        reads(&mut on, aim).unwrap();
        assert_eq!(signal(&on.bench.checked()), expected);
        assert_eq!(said(&on.bench.shown()), None);
    }
    on.goes_by(2.9).unwrap();
    assert_eq!(signal(&on.bench.checked()), "-58 dBm");
    on.goes_by(0.1).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
}

/// Whether all that it shows of a link in yellow, with its warnings, is muted; or none of it.
fn is_muted(shown: &Drawn) -> bool {
    let toned = halves(shown, Token::Ok).iter().sum::<usize>()
        + halves(shown, Token::Warn).iter().sum::<usize>();
    let figure = colors(shown, "best -10 dBm");
    let warning = colors(shown, "! Local signal: above -25 dBm");
    let muted = figure == [Token::Muted];
    assert_eq!(warning == [Token::Muted], muted);
    assert_eq!(toned == 0, muted, "{:#?}", shown.rows());
    muted
}

/// A side in yellow, with its warnings.
fn far() -> Vec<Value> {
    vec![status("shed", [-10, -60]), warned("shed")]
}

/// E03-REQ-138, 138.8: with no answer, and with one that is an error, its last figures stay, muted with their
/// meters and their warnings, under what Status says and with their age in the heading; and plain again with
/// the next answer.
#[test]
fn nobody_answers() {
    let _turn = speaking("en");
    let line = Line {
        size: (98, 40), // (with all that it says in sight)
        ..Line::default()
    };
    let mut on = within(&line, "en", &far()).unwrap();
    let before = content_of(&on.bench.shown());
    assert!(!is_muted(&on.bench.shown()));
    on.goes_by(2.9).unwrap();
    assert_eq!(content_of(&on.bench.shown()), before);
    let same = |on: &Loop, line: &str, age: &str| {
        let shown = on.bench.checked();
        assert_eq!(said(&shown).as_deref(), Some(line));
        assert!(is_muted(&shown));
        assert_eq!(heading(&shown), format!("Link with shed · {age}"));
        let content = content_of(&shown);
        assert_eq!(content[1..20], before[1..20]);
        assert_eq!(signal(&shown), "");
    };
    on.goes_by(0.1).unwrap();
    same(&on, "No answer for 3 s. Still trying.", "3 s ago");
    fails(&mut on, no_answer(), false).unwrap();
    on.goes_by(9.0).unwrap();
    same(&on, "No answer for 12 s. Still trying.", "12 s ago");
    let error = Error::AirOS("The made-up device says 500.".to_owned());
    fails(&mut on, error, false).unwrap();
    same(&on, "The made-up device says 500.", "12 s ago");
    on.goes_by(3.0).unwrap();
    same(&on, "No answer for 3 s. Still trying.", "15 s ago");
    reads(&mut on, &aims("en", Flavor::V8, &far())[1]).unwrap();
    let shown = on.bench.checked();
    assert_eq!(said(&shown), None);
    assert!(!is_muted(&shown) && !shown.has(" ago"));
    fails(&mut on, no_answer(), false).unwrap();
    let line = said(&on.bench.checked()).unwrap();
    assert_eq!(line, "No answer for 1 s. Still trying.");
    // (its age is from when it was asked, and the seconds from when it came)
    let late = aims("en", Flavor::V8, &far()).remove(1);
    gives_after(&mut on, 2.0, &late.status, Some(late.aligned)).unwrap();
    assert_eq!(said(&on.bench.checked()), None);
    on.goes_by(3.5).unwrap();
    same(&on, "No answer for 3 s. Still trying.", "5 s ago");
}

/// E03-REQ-126.14, 137.15: left and entered at once, it has nothing of before: no signal in the bar until its first
/// reading, and no age while nobody answers.
#[test]
fn it_is_entered_anew() {
    let _turn = speaking("en");
    let first = status("shed", [-58, -60]);
    let mut on = within(&Line::default(), "en", std::slice::from_ref(&first)).unwrap();
    assert_eq!(signal(&on.bench.checked()), "-58 dBm");
    on.goes_back().unwrap();
    // (with no other section in between, which would leave another one in its place)
    let ran = on.flows.ran().len();
    on.bench.press(ENTER).unwrap();
    stage::patiently("its command", || on.flows.ran().len() > ran).unwrap();
    let is_new = |on: &Loop, line: Option<&str>| {
        let shown = on.bench.checked();
        assert_eq!(said(&shown).as_deref(), line);
        assert_eq!(
            (heading(&shown), signal(&shown)),
            ("Link".to_owned(), String::new())
        );
        assert!(shown.has("…") && !shown.has("best") && !shown.has(" ago"));
    };
    is_new(&on, None);
    gives(&mut on, &first, None).unwrap();
    is_new(&on, None);
    on.goes_by(3.5).unwrap();
    is_new(&on, Some("No answer for 3 s. Still trying."));
}

/// E03-REQ-137.17, 138.10, 139 to 139.4: the password asked over it, for 10 s that are not told; the same figures
/// once it is given; "Access denied" with none; and a slip, told once. Ended, it stays open until it is left, and
/// then it reads again.
#[test]
fn the_password_and_a_slip() {
    let _turn = speaking("en");
    let password = |asking: &Asking<'_>| {
        let form = Form {
            title: "Connect".to_owned(),
            text: "Password of ubnt on 192.0.2.1:".to_owned(),
            fields: vec![Field::new("", Kind::Password(String::new()))],
            accept: "Connect".to_owned(),
            back: "Cancel".to_owned(),
            focus: 0,
            enter_accepts: true,
        };
        asking.fill(form, &mut |_| Vec::new()).is_some()
    };
    let refused = || Error::Auth {
        message: "The made-up device said no.".to_owned(),
        detail: String::new(),
        which: Refusal::Refused,
    };
    let slip = || Error::Bug {
        class: "TypeError".to_owned(),
        message: "made up".to_owned(),
    };
    let line = Line {
        size: (98, 40),
        ..Line::default()
    };
    for ends in ["given", "none", "slip"] {
        let mut on = within(&line, "en", &far()).unwrap();
        let before = content_of(&on.bench.shown())[1..20].to_vec();
        if ends == "slip" {
            on.goes_by(1.0).unwrap();
            on.flows.ends(End::Failed(slip())).unwrap();
            on.bench.until_shown("─ Unexpected error ─", true).unwrap();
        } else {
            let answer = on.flows.asks(password).unwrap();
            on.bench.turn().unwrap();
            for _ in 0..10 {
                on.goes_by(1.0).unwrap();
                assert!(on.has("Password of ubnt on") && !on.has("Still trying"));
            }
            on.bench.press(KeyCode::Char('x')).unwrap();
            let key = if ends == "given" { ENTER } else { ESC };
            on.bench.press(key).unwrap();
            let gave = answer.recv_timeout(stage::PATIENT).unwrap();
            assert_eq!(gave, ends == "given");
        }
        if ends == "given" {
            on.bench.turn().unwrap();
            on.goes_by(2.0).unwrap();
            assert_eq!(said(&on.bench.checked()), None);
            reads(&mut on, &aims("en", Flavor::V8, &far())[1]).unwrap();
            let shown = on.bench.checked();
            assert!(!is_muted(&shown));
            assert_eq!(content_of(&shown)[1..20], before);
            continue;
        }
        if ends == "none" {
            fails(&mut on, refused(), true).unwrap();
            on.flows.ends(End::Stay).unwrap();
            on.bench.until_shown("─ Access denied ─", true).unwrap();
        }
        on.bench.press(ENTER).unwrap();
        for seconds in [0.0, 4.0, 60.0] {
            on.goes_by(seconds).unwrap();
            let shown = on.bench.checked();
            assert!(!shown.has("Got it") && is_muted(&shown), "{ends}");
            assert_eq!(content_of(&shown)[1..20], before, "{ends}");
            assert_eq!(
                said(&shown).as_deref(),
                (ends == "none").then_some("Access denied")
            );
            assert!(heading(&shown).ends_with(" ago"));
            assert_eq!(signal(&shown), "");
        }
        assert_eq!(on.flows.ran().len(), 3);
        on.bench.press(ESC).unwrap();
        assert!(on.has(SENTENCE));
        on.enters(ALIGNMENT).unwrap();
        reads(&mut on, &aims("en", Flavor::V8, &far())[0]).unwrap();
        assert_eq!(said(&on.bench.shown()), None);
        assert!(on.has("best -10 dBm · 0 dB below the best"), "{ends}");
    }
    // One that ends it before its first reading.
    let mut on = entered(&line, &far()[0], Flavor::V8).unwrap();
    on.flows.ends(End::Failed(slip())).unwrap();
    on.bench.until_shown("─ Unexpected error ─", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert_eq!(heading(&on.bench.checked()), "Link");
    assert!(on.has("…") && on.bench.keys().contains("Esc back"));
}

/// E03-REQ-78, 79, 126.6, 126.18, 137, 141.6, 143: each state, drawn at each size, language and look: beside the
/// panel, `…`, the question, the figures, no link, no answer, and its help.
#[test]
fn every_state_is_drawn() {
    every(|case| {
        let first = several(2);
        let line = Line::default().of(case);
        let mut on = line.session("drawn", &first, Flavor::V8).unwrap();
        let says = |on: &Loop, text: &str| {
            let shown = on.bench.checked();
            let bare: String = in_front(&shown).concat();
            assert!(
                even(&bare).contains(&even(text)),
                "{text}: {:#?}",
                shown.rows()
            );
        };
        if case.size.0 >= 80 {
            on.bench.presses(&[DOWN; ALIGNMENT]).unwrap();
            says(&on, &tr(SENTENCE, &[]));
            says(&on, &spoken(case, "─ Alignment ─", "─ Alinear ─"));
        }
        on.enters(ALIGNMENT).unwrap();
        says(&on, &spoken(case, "─ Link ─", "─ Enlace ─"));
        let answer = asks(&mut on, &first).unwrap();
        says(&on, &tr("The link to align:", &[]));
        says(&on, "station-1  (02:00:00:00:02:01, -51 dBm)");
        on.bench.press(ENTER).unwrap();
        assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(0));
        let none = made_status("ap-ptmp", &[]);
        let all = aims(case.language, Flavor::V8, &[first, none, warned("shed")]);
        reads(&mut on, &all[0]).unwrap();
        says(
            &on,
            &spoken(case, "─ Link with station-1 ─", "─ Enlace con station-1 ─"),
        );
        says(
            &on,
            &spoken(case, "0 dB below the best", "a 0 dB de la mejor"),
        );
        assert!(on.has("█"));
        reads(&mut on, &all[1]).unwrap();
        says(&on, &tr(NO_LINK, &[]));
        says(&on, &spoken(case, "─ Link ─", "─ Enlace ─"));
        reads(&mut on, &all[2]).unwrap();
        on.goes_by(3.0).unwrap();
        let seconds = [("seconds", Arg::Str("3"))];
        says(
            &on,
            &tr("No answer for {seconds} s. Still trying.", &seconds),
        );
        says(&on, &spoken(case, "· 3 s ago ─", "· hace 3 s ─"));
        on.bench.press(KeyCode::Char('?')).unwrap();
        for text in [
            tr(SENTENCE, &[]),
            tr(COLORS, &[]),
            format!("↑↓  {}", spoken(case, "scroll", "bajar")),
            format!("Esc  {}", spoken(case, "back", "volver")),
            "Tab  panel".to_owned(),
        ] {
            says(&on, &text);
        }
    });
}

/// E03-REQ-79, 142.4: in the look of the text console too, and in Spanish, its three new texts.
#[test]
fn its_new_texts() {
    let _turn = speaking("es");
    let of = [status("shed", [-50, -60]), status("shed", [-53, -60])];
    let mut on = within(&Line::default(), "es", &of).unwrap();
    assert!(on.has("mejor -50 dBm · a 3 dB de la mejor"));
    on.bench.press(KeyCode::Char('?')).unwrap();
    assert!(on.has("Verde: 2 dB o menos por debajo de la mejor señal"));
    on.bench.press(ESC).unwrap();
    on.goes_back().unwrap();
    assert!(panel(&on.bench.shown()).contains(&"Alinear".to_owned()));
}
