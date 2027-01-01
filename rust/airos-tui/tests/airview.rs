//! airView (E03-REQ-128 to 129.6, 137.14 to 137.16, 138.8 to 138.11, 141.7): as the program shows it, whose
//! session a script of the test runs, on a clock of the test; and its four views beside the Python's
//! `airview_text`. What it asks the antenna for, and when, is `live.rs`'. Every value here is made up.

mod real;
mod screens;
mod stage;

use std::process::Command;
use std::sync::Arc;

use airos_tui::ui::text::wrap;
use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::{AirView, Data, Failure, Reading};
use airos_tui_flows::look::AirviewSession;
use airos_tui_flows::prompt::{Field, Form, Kind, Prompt as _};
use airos_tui_io::clock::Clock as _;
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_testing::{made_station, made_status, python};
use ratatui::crossterm::event::{Event, KeyCode};
use ratatui::layout::Rect;
use real::{Line, fields, in_front, panel, said, signal};
use screens::{Case, Drawn, SIZES, every, speaking, spoken};
use serde_json::{Value, json};
use stage::{Loop, R};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const TAB: KeyCode = KeyCode::Tab;
const DOWN: KeyCode = KeyCode::Down;
const LEFT: KeyCode = KeyCode::Left;
const RIGHT: KeyCode = KeyCode::Right;

/// Its place in the panel.
const AIRVIEW: usize = 4;

/// What a sum of seconds may lack for a whole one.
const HAIR: f64 = 1e-6;

const SENTENCE: &str = "airView: the spectrum the device hears, live";
const WAITING: &str = "Waiting for its first data…";
const OFF: &str = "airView is disabled. It can be enabled in System tab.";
const NAMES: [&str; 4] = [
    "Waveform View",
    "Waterfall View",
    "Minute Peak",
    "Hour Average",
];

/// The status of a station whose signal is that, with its airView so and its management radio so.
fn status(signal: i64, airview: &Value, radio: i64) -> Value {
    let mut station = made_station();
    station["signal"] = json!(signal);
    let mut status = made_status("sta-ptmp", &[station]);
    status["services"] = json!({"airview": airview});
    status["provmode"] = json!({"status": radio, "timeout": 125});
    status
}

fn runs(signal: i64) -> Value {
    status(signal, &json!(2), -1)
}

/// The spectrum `n`, with so many frames of the power of the moment, and so many rows of each noise.
fn spectrum(n: i64, frames: i64, noise: i64) -> Value {
    const POINTS: i64 = 160;
    let labels: Vec<i64> = (0..POINTS).map(|i| 51_000_000 + 50_000 * i).collect();
    let row = |of: &dyn Fn(i64) -> i64| -> Vec<i64> { (0..POINTS).map(of).collect() };
    let histogram: Vec<Vec<i64>> = (0..64)
        .map(|u| row(&|i| (100 - 9 * (u - 14 - (i / 20 + n) % 7).abs()).max(0)))
        .collect();
    // (they grow with each one: the same total is the same spectrum)
    let totals = row(&|i| {
        let at = usize::try_from(i).unwrap_or(0);
        n + histogram.iter().map(|power| power[at]).sum::<i64>()
    });
    let frame = |f: i64| row(&|i| 12 + (i * (f + 3) + 5 * n) % 23);
    let rows = |of: i64| -> Vec<Vec<i64>> {
        (0..noise)
            .map(|r| row(&|i| 10 + (i / 9 + of * r) % 20))
            .collect()
    };
    json!({
        "stFreqGridNumPts": POINTS, "stFreqGridLabels": labels, "stPowrMin": -125, "stPowrNum": 64,
        "stPowrDel": 2, "pwrHistogram": histogram, "totalSamples": totals,
        "latestPower": row(&|i| 12 + (i / 8 + n) % 23),
        "instantPower": (0..frames).map(frame).collect::<Vec<_>>(),
        "mediumAnze": rows(3), "latestAnze": rows(5),
    })
}

/// What the flow has of what it read.
struct Air(AirviewSession);

impl Air {
    fn new(status: &Value) -> Self {
        Self(AirviewSession::new(fields(status)))
    }

    /// A spectrum comes: its views, as the flow gives them.
    fn gives(&mut self, on: &mut Loop, read: &Value) -> R<()> {
        self.0.give_read(Ok(read))?;
        let views = AirView::Views(Box::new(self.0.clone()));
        if self.0.blocked.is_none() {
            self.0.model.instant_frame();
        }
        answers(on, views)
    }

    /// A status comes before it.
    fn status(&mut self, on: &mut Loop, status: &Value) -> R<()> {
        self.0.give_status(on.now(), Some(fields(status)));
        answers(on, AirView::Status(Ok(Arc::new(fields(status)))))
    }
}

fn answers(on: &mut Loop, answer: AirView) -> R<()> {
    let (data, when) = (Data::AirView(answer), on.now());
    on.flows.sends(What::Reading(Reading { data, when }))?;
    on.bench.turn().map(|_| ())
}

/// In airView, whose command is under way, with nothing read.
fn entered(line: &Line) -> R<Loop> {
    let mut on = line.session("airview", &runs(-58), Flavor::V8)?;
    on.enters(AIRVIEW)?;
    assert_eq!(on.flows.ran()[2..], ["enter AirView"]);
    Ok(on)
}

/// Its first status: it runs.
fn starts(on: &mut Loop) -> R<Air> {
    answers(on, AirView::Runs(Arc::new(fields(&runs(-58)))))?;
    Ok(Air::new(&runs(-58)))
}

/// The same, with so many spectra read, one each second.
fn within(line: &Line, reads: i64) -> R<(Loop, Air)> {
    let mut on = entered(line)?;
    let mut air = starts(&mut on)?;
    for n in 1..=reads {
        on.goes_by(1.0)?;
        air.status(&mut on, &runs(-58))?;
        air.gives(&mut on, &spectrum(n, 3, 6))?;
    }
    Ok((on, air))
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

/// The content of a window without its panel: all but the bar and the keys, and what is around it, which a small
/// window does not have.
fn place(shown: &Drawn) -> Rect {
    let area = shown.buffer.area;
    if area.width < 80 {
        Rect::new(0, 1, area.width - 1, area.height - 2)
    } else {
        Rect::new(1, 2, area.width - 2, area.height - 4)
    }
}

/// Its rows.
fn content(shown: &Drawn) -> Vec<String> {
    let at = place(shown);
    let rows = (at.y..at.bottom()).map(|y| shown.span(at.x, y, at.width));
    rows.map(|row| row.trim_end().to_owned()).collect()
}

/// `airview_text` of a session that read all that, at that time and in each of those places.
const TEXTS: &str = r#"
import copy
from airos_tui.core.i18n import set_language
from airos_tui.device.airview import AirviewSession, airview_text
class Device:
    def __init__(self, status, reads):
        self.now, self.reads = status, iter(reads)
    def status(self):
        return self.now
    def airview_data(self):
        return next(self.reads)
for language, status, reads, now, view, columns, rows in lines():
    set_language(language)
    session = AirviewSession(Device(status, reads), lambda: 0, status)
    for _ in reads:
        session.step()
    say([airview_text(copy.deepcopy(session), view, columns, n, now) for n in rows])
"#;

/// How many of the first lines of a view are its title and its legend.
fn head(lines: &[&str]) -> usize {
    let moment = tr("the power right now", &[]);
    let narrow = lines.get(2).is_some_and(|line| line.contains(&moment));
    if narrow { 3 } else { 2 }
}

/// What is to be drawn of the Python's text in `columns`, where `texts` has the one of each number of rows, from
/// `rows` down: its title and its legend whole, and the chart that they leave room for.
fn expected(texts: &Value, columns: usize) -> Vec<String> {
    let text = |n: usize| {
        texts[n]
            .as_str()
            .unwrap_or_default()
            .lines()
            .collect::<Vec<_>>()
    };
    let whole = text(0);
    let its = head(&whole);
    let mut out: Vec<String> = whole[..its]
        .iter()
        .flat_map(|line| wrap(line, columns))
        .collect();
    let more = out.len() - its;
    let chart = text(more)[its..]
        .iter()
        .flat_map(|line| wrap(line, columns))
        .collect::<Vec<_>>();
    out.extend(chart);
    out.iter().map(|line| line.trim_end().to_owned()).collect()
}

/// Tells the test below that the one after it started it.
const ZONE: &str = "AIROS_TUI_TEST_AIRVIEW_ZONE";

/// E03-REQ-128.4 to 128.6, 128.10: each view is the Python's text, line by line, for the columns and the rows
/// that the tabs leave, but where its title or its legend goes on in another line, which its chart gives up.
#[test]
#[ignore = "run in a process of its own by the test below: each one has one time zone"]
fn child_draws_what_the_pythons_draws() {
    if std::env::var_os(ZONE).is_none() {
        return;
    }
    let views = airos_tui_flows::look::AIRVIEW_VIEWS;
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let mut cases = Vec::new();
        for noise in [0, 1, 6, 60] {
            for (size, beside) in [
                ((98, 30), false),
                ((98, 30), true),
                ((80, 22), false),
                ((60, 18), false),
                ((200, 60), false),
            ] {
                cases.push((noise, size, beside));
            }
        }
        let mut inputs = Vec::new();
        let mut ours = Vec::new();
        for &(noise, size, beside) in &cases {
            let line = Line {
                size,
                ..Line::default()
            };
            let mut on = entered(&line).unwrap();
            let mut air = starts(&mut on).unwrap();
            let reads = [spectrum(1, 1, noise), spectrum(2, 1, noise)];
            for read in &reads {
                air.gives(&mut on, read).unwrap();
            }
            if beside {
                on.bench.press(TAB).unwrap();
            }
            for view in views {
                let shown = on.bench.checked();
                assert_eq!(!panel(&shown).is_empty(), beside);
                let at = place(&shown);
                // (after the panel, its divider and a space; and under the tabs)
                let x = if beside { 20 } else { at.x };
                let (columns, rows) = (at.right() - x, at.height - 1);
                let content: Vec<String> = (at.y + 1..at.bottom())
                    .map(|y| shown.span(x, y, columns).trim_end().to_owned())
                    .collect();
                ours.push((view, columns, content));
                let down: Vec<u16> = (0..5).map(|less| rows - less).collect();
                inputs.push(json!([
                    language,
                    runs(-58),
                    reads,
                    on.clock.now(),
                    view,
                    columns,
                    down
                ]));
                on.bench.press(RIGHT).unwrap();
            }
        }
        for ((view, columns, content), theirs) in ours.iter().zip(python(TEXTS, &inputs)) {
            let mut expected = expected(&theirs, usize::from(*columns));
            assert!(expected.len() <= content.len(), "{view}: {expected:#?}");
            if *view == "waveform" {
                assert_eq!(expected.len(), content.len()); // (its axis on the last row)
            }
            expected.resize(content.len(), String::new());
            assert_eq!(*content, expected, "{view} in {columns}, {language}");
            let bars = content
                .iter()
                .filter(|row| row.contains(['│', '┤']))
                .count();
            let gathers = even(&content[2..].concat());
            assert!(
                bars >= 4 || gathers.contains("...") || gathers.contains('…'),
                "{content:#?}"
            );
        }
    }
}

#[test]
fn it_draws_what_the_pythons_draws() {
    for zone in ["Asia/Kolkata", "America/St_Johns"] {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "child_draws_what_the_pythons_draws"])
            .env("TZ", zone)
            .env(ZONE, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&child.stdout);
        assert!(
            child.status.success() && said.contains("1 passed"),
            "{zone}: {said}"
        );
    }
}

/// `airview_tool`, on those reads: what it shows of its waveform after each one.
const WATCHED: &str = r#"
from airos_tui.device import airview
class Device:
    def status(self):
        return self.now
    def airview_data(self):
        return self.read
for status, reads, columns, rows in lines():
    dev = Device()
    dev.now = status
    session, out = airview.AirviewSession(dev, lambda: 0, status), []
    for dev.read in reads:
        session.step()
        out.append(airview.airview_text(session, "waveform", columns, rows, 0))
    say(out)
"#;

/// The marks of the power of the moment.
fn marks(rows: &[String]) -> Vec<(usize, usize)> {
    let of = |(y, row): (usize, &String)| {
        let marks = row.chars().enumerate().filter(|(_, c)| *c == '•');
        marks.map(move |(x, _)| (x, y)).collect::<Vec<_>>()
    };
    rows.iter().enumerate().skip(2).flat_map(of).collect()
}

/// E03-REQ-128.7: the marks of the waveform go to the next frame with each reading, a new spectrum's too, as the
/// Python's, and with nothing else.
#[test]
fn its_marks_move_with_each_reading() {
    let _turn = speaking("en");
    let reads = [
        spectrum(1, 3, 1),
        spectrum(1, 3, 1),
        spectrum(2, 3, 1),
        spectrum(3, 3, 1),
        spectrum(4, 3, 1),
        spectrum(5, 2, 1),
    ];
    let mut on = entered(&Line::default()).unwrap();
    let mut air = starts(&mut on).unwrap();
    let theirs = python(WATCHED, &[json!([runs(-58), reads, 96, 25])]).remove(0);
    let theirs = theirs.as_array().unwrap();
    assert_eq!(theirs.len(), reads.len());
    for (n, (read, theirs)) in reads.iter().zip(theirs).enumerate() {
        air.gives(&mut on, read).unwrap();
        let theirs: Vec<String> = theirs
            .as_str()
            .unwrap()
            .lines()
            .map(|l| l.trim_end().to_owned())
            .collect();
        let ours = |on: &Loop| content(&on.bench.checked())[1..].to_vec();
        assert_eq!(ours(&on), theirs, "{n}");
        assert!(marks(&theirs).len() > 20);
        let same = |on: &Loop| assert_eq!(ours(on), theirs, "{n}");
        for size in [(80, 22), (98, 30)] {
            on.bench.hears(Event::Resize(size.0, size.1)).unwrap();
        }
        same(&on);
        on.bench.press(KeyCode::Char('c')).unwrap();
        on.bench.press(KeyCode::Char('c')).unwrap();
        same(&on);
        on.bench.presses(&[KeyCode::Char('?'), ESC]).unwrap();
        same(&on);
        on.bench.presses(&[RIGHT, LEFT]).unwrap();
        same(&on);
        on.goes_by(1.0).unwrap();
        same(&on);
    }
}

/// Which of its tabs is in sight, by its name and by where it says so.
fn tab(shown: &Drawn, small: bool) -> usize {
    let row = content(shown)[0].clone();
    if small {
        let n = row.split('(').nth(1).and_then(|rest| rest.chars().next());
        return n.and_then(|n| n.to_digit(10)).unwrap_or(0) as usize - 1;
    }
    let names = NAMES.map(|name| tr(name, &[]));
    let accent = |name: &String| {
        let at = shown.find(name);
        assert!(at.is_some_and(|at| at.1 == 2), "{name}: {at:?}");
        shown.is(at.unwrap_or_default(), Token::OnAccent, Token::Accent)
    };
    let focused: Vec<usize> = (0..4).filter(|n| accent(&names[*n])).collect();
    assert_eq!(focused.len(), 1);
    focused[0]
}

/// Whether the four fit in a row.
fn one_by_one(case: &Case) -> bool {
    case.size.0 == 60 || (case.size.0 == 80 && case.language == "es")
}

/// E03-REQ-128.1 to 128.3, 128.6, 128.8, 128.10, 128.5: the four tabs in a row where they fit, and else one; ←→ go
/// from one to the next, and do nothing at each end; each view in ink, with its title and its legend whole and 4
/// rows of chart at least; entered again, the first one, with nothing of before.
#[test]
fn its_tabs() {
    every(|case| {
        let (mut on, mut air) = within(&Line::default().of(case), 2).unwrap();
        let small = one_by_one(case);
        let ran = on.flows.ran().len();
        let glyphs =
            |text: &str| airos_tui::ui::glyphs::shown(text, case.look.fallback).into_owned();
        let titles = [
            format!("{} · {}", tr(NAMES[0], &[]), tr("Power (dBm) per MHz", &[])),
            tr(NAMES[1], &[]),
            format!("{} · {}", tr("Ambient Noise Level", &[]), tr(NAMES[2], &[])),
            format!("{} · {}", tr("Ambient Noise Level", &[]), tr(NAMES[3], &[])),
        ];
        let looks = |on: &Loop, at: usize| {
            let shown = on.bench.checked();
            assert_eq!(tab(&shown, small), at);
            let rows = content(&shown);
            assert_eq!(
                rows[0].contains("(1 of 4)") || rows[0].contains("(1 de 4)"),
                small && at == 0
            );
            let all = even(&rows[1..].concat());
            assert!(all.starts_with(&even(&titles[at])), "{rows:#?}");
            let legend = if at == 0 {
                format!("• {}", tr("the power right now", &[]))
            } else {
                format!("{}: ", tr("Power (dBm) per MHz", &[]))
            };
            assert!(all.contains(&even(&legend)));
            let chart = rows.iter().filter(|row| row.contains(['│', '┤'])).count();
            assert!(
                chart >= 4
                    && rows
                        .iter()
                        .any(|row| row.contains("MHz") && row.contains("51")),
                "{rows:#?}"
            );
            let area = place(&shown);
            for y in area.y + 1..area.bottom() {
                for x in area.x..area.right() {
                    let blank = shown.cell(x, y).symbol() == " ";
                    assert!(blank || shown.is((x, y), Token::Ink, Token::Surface));
                }
            }
            let shades = |c: &str| rows.iter().any(|row| row.contains(c));
            if at == 0 {
                assert_eq!(
                    (shades("▓"), shades("#")),
                    (!case.look.fallback, case.look.fallback)
                );
                assert!(shades(&glyphs("▓")) && shades("█") && shades("·") && shades("▒"));
            }
        };
        looks(&on, 0);
        for at in [1, 2, 3, 3] {
            on.bench.press(RIGHT).unwrap();
            looks(&on, at);
        }
        on.goes_by(1.0).unwrap();
        air.gives(&mut on, &spectrum(3, 3, 6)).unwrap();
        looks(&on, 3);
        for at in [2, 1, 0, 0] {
            on.bench.press(LEFT).unwrap();
            looks(&on, at);
        }
        on.bench.presses(&[RIGHT, RIGHT]).unwrap();
        assert_eq!(on.flows.ran().len(), ran);
        on.goes_back().unwrap();
        on.enters(AIRVIEW).unwrap();
        let shown = on.bench.checked();
        assert_eq!(tab(&shown, small), 0);
        assert!(shown.has(&tr(WAITING, &[])) && !shown.has("│"));
    });
}

/// E03-REQ-128.3: the waterfall has its last 24 reads, though it was never in sight.
#[test]
fn every_view_has_all_that_was_read() {
    let _turn = speaking("en");
    let line = Line {
        size: (98, 40),
        ..Line::default()
    };
    let (mut on, air) = within(&line, 30).unwrap();
    assert_eq!(air.0.model.waterfall.len(), 24);
    on.bench.press(RIGHT).unwrap();
    let rows = content(&on.bench.checked());
    let reads = rows
        .iter()
        .filter(|row| row.contains(['│', '┤']) && row.contains(['░', '▒', '▓', '█']));
    assert_eq!(reads.count(), 24, "{rows:#?}");
}

/// E03-REQ-137.14, 129.4, 138.11: "Waiting for its first data…" under the tabs until its first spectrum, also after
/// its status, and under what is said of who does not answer; a status alone is an answer.
#[test]
fn it_waits_for_its_first_data() {
    let _turn = speaking("en");
    let mut on = entered(&Line::default()).unwrap();
    let waits = |on: &Loop, line: Option<&str>| {
        let shown = on.bench.checked();
        assert_eq!(said(&shown).as_deref(), line);
        assert!(panel(&shown).is_empty());
        let rows = content(&shown);
        assert!(rows[0].contains("Waveform View") && rows[0].contains("Hour Average"));
        let at = if line.is_some() { 3 } else { 1 };
        assert_eq!(rows[at], format!(" {WAITING}"));
        assert!(rows[at + 1..].iter().all(String::is_empty));
        assert!(!shown.has(" ago") && signal(&shown).is_empty());
    };
    waits(&on, None);
    on.goes_by(2.9).unwrap();
    waits(&on, None);
    fails(&mut on, no_answer(), false).unwrap();
    waits(&on, Some("No answer for 2 s. Still trying."));
    on.goes_by(1.1).unwrap();
    waits(&on, Some("No answer for 4 s. Still trying."));
    fails(
        &mut on,
        Error::AirOS("The made-up device says 500.".to_owned()),
        false,
    )
    .unwrap();
    waits(&on, Some("The made-up device says 500."));
    let mut air = starts(&mut on).unwrap();
    waits(&on, None);
    // (each answer in time, and none of them a spectrum)
    for _ in 0..3 {
        on.goes_by(2.0).unwrap();
        waits(&on, None);
        air.status(&mut on, &runs(-58)).unwrap();
        waits(&on, None);
    }
    on.goes_by(2.0).unwrap();
    air.gives(&mut on, &spectrum(1, 1, 1)).unwrap();
    let shown = on.bench.checked();
    assert!(!shown.has(WAITING) && shown.has("Waveform View · Power (dBm) per MHz"));
    assert_eq!(signal(&shown), "-58 dBm");
}

/// `airview_off_text` of those statuses.
const WHY: &str = "
from airos_tui.core.i18n import set_language
from airos_tui.device.airview import airview_off_text, airview_running
for language, status in lines():
    set_language(language)
    say([airview_running(status), airview_off_text(status)])
";

/// E03-REQ-129.2, 129.3, 129.6: where it does not run, the Python's text of why under its tabs, which change, in
/// ink and with no age nor signal as the time goes by; and it asks nothing until it is entered again.
#[test]
fn it_says_why_it_does_not_run() {
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let kinds = [json!(0), json!(1), json!(3), json!(null), json!("made-up")];
        let statuses: Vec<Value> = (kinds.iter())
            .flat_map(|kind| [status(-58, kind, -1), status(-58, kind, 2)])
            .collect();
        let inputs: Vec<Value> = statuses.iter().map(|s| json!([language, s])).collect();
        let texts = python(WHY, &inputs);
        let mut on = Line::default()
            .session("airview-off", &runs(-58), Flavor::V8)
            .unwrap();
        for text in &texts {
            assert_eq!(text[0], false);
            let text = text[1].as_str().unwrap();
            on.enters(AIRVIEW).unwrap();
            let ran = on.flows.ran().len();
            // (one that nobody answered before, whose line goes away)
            fails(&mut on, no_answer(), false).unwrap();
            assert!(said(&on.bench.checked()).is_some());
            answers(&mut on, AirView::Off(text.to_owned())).unwrap();
            let is_there = |on: &Loop, at: usize| {
                let shown = on.bench.checked();
                assert_eq!(tab(&shown, false), at);
                assert_eq!(said(&shown), None);
                let rows = content(&shown);
                assert_eq!(even(&rows[1..].concat()), even(text));
                assert!(shown.is((2, 3), Token::Ink, Token::Surface));
                assert_eq!(signal(&shown), "");
            };
            is_there(&on, 0);
            on.flows.sends(What::Over).unwrap();
            on.flows.ends(End::Stay).unwrap();
            for (seconds, at) in [(0.0, 1), (5.0, 2), (60.0, 3)] {
                on.goes_by(seconds).unwrap();
                on.bench.press(RIGHT).unwrap();
                is_there(&on, at);
            }
            assert_eq!(on.flows.ran().len(), ran);
            on.bench.press(ESC).unwrap();
            assert!(!panel(&on.bench.checked()).is_empty());
        }
        assert!(
            texts
                .iter()
                .any(|text| text[1].as_str().unwrap().contains('5')),
            "its time"
        );
        // Entered again, once it runs: its views.
        on.enters(AIRVIEW).unwrap();
        assert!(on.has(&tr(WAITING, &[])));
        let mut air = starts(&mut on).unwrap();
        air.gives(&mut on, &spectrum(1, 1, 1)).unwrap();
        assert!(on.has("┤"));
    }
}

/// E03-REQ-129.5, 129.6: turned off while it is open, its message takes the place of each view until a reading has
/// none; then the view of that tab again, with its reads of before.
#[test]
fn turned_off_meanwhile() {
    let _turn = speaking("en");
    let radio = "Management radio is enabled. airView functionality will be restored in 2 minutes, 5 seconds.";
    for (turned, text) in [
        (status(-58, &json!(0), -1), OFF),
        (status(-58, &json!(3), 2), radio),
    ] {
        let (mut on, mut air) = within(&Line::default(), 4).unwrap();
        on.bench.press(RIGHT).unwrap();
        let falls = |on: &Loop| {
            let rows = content(&on.bench.checked());
            let is_one =
                |row: &&String| row.contains(['│', '┤']) && row.contains(['░', '▒', '▓', '█']);
            rows.iter().filter(is_one).count()
        };
        assert_eq!(falls(&on), 4);
        on.goes_by(1.0).unwrap();
        air.status(&mut on, &turned).unwrap();
        assert_eq!(falls(&on), 4);
        if text == OFF {
            air.gives(&mut on, &spectrum(5, 3, 6)).unwrap();
        } else {
            // (its spectrum comes empty, which is an error of its own)
            air.0.give_read(Err("made up".to_owned())).unwrap();
            answers(&mut on, AirView::Views(Box::new(air.0.clone()))).unwrap();
        }
        let is_over = |on: &Loop, at: usize| {
            let shown = on.bench.checked();
            assert_eq!(tab(&shown, false), at);
            assert_eq!(even(&content(&shown)[1..].concat()), even(text));
            assert_eq!(signal(&shown), "-58 dBm");
        };
        is_over(&on, 1);
        for (key, at) in [(LEFT, 0), (RIGHT, 1), (RIGHT, 2), (RIGHT, 3)] {
            on.bench.press(key).unwrap();
            is_over(&on, at);
        }
        // (muted, with its age, while nobody answers: E03-REQ-138.9)
        on.goes_by(3.0).unwrap();
        let shown = on.bench.checked();
        assert_eq!(said(&shown).unwrap(), "No answer for 3 s. Still trying.");
        let rows = content(&shown);
        assert_eq!(
            even(&rows[3..].concat()),
            even(&format!("{text} · 3 s ago"))
        );
        assert!(shown.is((2, 5), Token::Muted, Token::Surface));
        air.status(&mut on, &runs(-58)).unwrap();
        air.gives(&mut on, &spectrum(6, 3, 6)).unwrap();
        on.bench.presses(&[LEFT, LEFT, LEFT, RIGHT]).unwrap();
        assert_eq!((said(&on.bench.shown()), falls(&on)), (None, 5));
    }
}

/// E03-REQ-137.15, 137.16: the bar has what Status says of its last status, from its first spectrum on; and no
/// signal after one that failed, though the spectrum still comes.
#[test]
fn the_signal_in_the_bar() {
    let _turn = speaking("en");
    let (mut on, mut air) = within(&Line::default(), 1).unwrap();
    let bar = |on: &Loop| signal(&on.bench.checked());
    assert_eq!(bar(&on), "-58 dBm");
    on.goes_by(1.0).unwrap();
    air.gives(&mut on, &spectrum(2, 1, 1)).unwrap(); // (no status was due)
    assert_eq!(bar(&on), "-58 dBm");
    for error in [
        no_answer(),
        Error::AirOS("The made-up device says 500.".to_owned()),
    ] {
        answers(&mut on, AirView::Status(Err(error))).unwrap();
        air.gives(&mut on, &spectrum(3, 1, 1)).unwrap();
        assert_eq!(bar(&on), "");
        assert_eq!(said(&on.bench.shown()), None);
        air.status(&mut on, &runs(-61)).unwrap();
        assert_eq!(bar(&on), "-61 dBm");
    }
    let mut off = runs(-58);
    off["interfaces"][1]["enabled"] = json!(false);
    let mut words = runs(-58);
    words["host"]["totalram"] = "many".into();
    words["host"]["freeram"] = "some".into();
    let mut listed = runs(-58);
    listed["wireless"] = json!([1]);
    let mut two = made_status("ap-ptmp", &[made_station(), made_station()]);
    two["services"] = json!({"airview": 2});
    let none = with_no_station();
    for (status, expected) in [
        (off, ""),
        (words, "-58 dBm"),
        (listed, ""),
        (two, "2 stations"),
        (none, ""),
        (runs(-58), "-58 dBm"),
    ] {
        air.status(&mut on, &status).unwrap();
        air.gives(&mut on, &spectrum(4, 1, 1)).unwrap();
        assert_eq!(bar(&on), expected);
        assert_eq!(said(&on.bench.shown()), None);
    }
    on.goes_by(3.0).unwrap();
    assert_eq!(bar(&on), "");
}

fn with_no_station() -> Value {
    let mut status = made_status("ap-ptmp", &[]);
    status["services"] = json!({"airview": 2});
    status
}

/// Whether its view is muted: all of it, or none.
fn is_muted(shown: &Drawn, from: u16) -> bool {
    let area = place(shown);
    let mut muted = Vec::new();
    for y in from..area.bottom() {
        for x in area.x..area.right() {
            if shown.cell(x, y).symbol() != " " {
                muted.push(shown.is((x, y), Token::Muted, Token::Surface));
            }
        }
    }
    assert!(
        muted.len() > 40 && muted.iter().all(|is| *is == muted[0]),
        "{:#?}",
        shown.rows()
    );
    muted[0]
}

/// E03-REQ-138, 138.8, 138.9, 138.11: with no answer, and with one that is an error, its last view stays, muted,
/// under what Status says, with its age in its title from when its spectrum was asked; a status that is answered
/// takes away that nobody answers, but not the text of an error of the spectrum.
#[test]
fn nobody_answers() {
    let _turn = speaking("en");
    let (mut on, mut air) = within(&Line::default(), 10).unwrap();
    on.bench.presses(&[RIGHT, RIGHT]).unwrap();
    let title = "Ambient Noise Level · Minute Peak";
    let before = content(&on.bench.shown());
    assert!(before[1].starts_with(title) && !is_muted(&on.bench.shown(), 3));
    on.goes_by(2.9).unwrap();
    assert_eq!(content(&on.bench.shown()), before);
    let old = |on: &Loop, line: &str, age: &str| {
        let shown = on.bench.checked();
        assert_eq!(said(&shown).as_deref(), Some(line));
        let rows = content(&shown);
        assert_eq!(tab(&shown, false), 2);
        assert_eq!(rows[3], format!("{title} · {age}"));
        assert_eq!(rows[4], before[2]);
        assert!(is_muted(&shown, 5));
        assert_eq!(signal(&shown), "");
    };
    on.goes_by(0.1 + HAIR).unwrap();
    old(&on, "No answer for 3 s. Still trying.", "3 s ago");
    fails(&mut on, no_answer(), false).unwrap();
    on.goes_by(9.0).unwrap();
    old(&on, "No answer for 12 s. Still trying.", "12 s ago");
    let error = || Error::AirOS("Its airView data is not what this program knows.".to_owned());
    fails(&mut on, error(), false).unwrap();
    old(
        &on,
        "Its airView data is not what this program knows.",
        "12 s ago",
    );
    on.goes_by(1.0).unwrap();
    air.status(&mut on, &runs(-58)).unwrap();
    old(
        &on,
        "Its airView data is not what this program knows.",
        "13 s ago",
    );
    on.goes_by(2.9).unwrap();
    old(
        &on,
        "Its airView data is not what this program knows.",
        "15 s ago",
    );
    fails(&mut on, no_answer(), false).unwrap();
    on.goes_by(1.0).unwrap();
    old(&on, "No answer for 3 s. Still trying.", "16 s ago");
    // (a status that fails with an error is an answer; one that nobody answers is none)
    answers(&mut on, AirView::Status(Err(no_answer()))).unwrap();
    old(&on, "No answer for 3 s. Still trying.", "16 s ago");
    answers(&mut on, AirView::Status(Err(error()))).unwrap();
    assert_eq!(said(&on.bench.checked()), None);
    air.gives(&mut on, &spectrum(11, 3, 6)).unwrap();
    let shown = on.bench.checked();
    assert_eq!(said(&shown), None);
    assert!(!is_muted(&shown, 3) && !shown.has(" ago"));
    // (from when it was asked, not from when it came)
    let late = AirView::Views(Box::new(air.0.clone()));
    let when = on.now() - 5.0;
    let data = Data::AirView(late);
    on.flows
        .sends(What::Reading(Reading { data, when }))
        .unwrap();
    on.bench.turn().unwrap();
    on.goes_by(3.0 + HAIR).unwrap();
    old(&on, "No answer for 3 s. Still trying.", "8 s ago");
}

/// E03-REQ-128.5, 138.8: what is said over a view takes its rows from the chart, whose axis stays on the last row.
#[test]
fn a_view_gives_up_its_rows_to_what_is_said() {
    let _turn = speaking("en");
    for size in SIZES {
        let line = Line {
            size,
            ..Line::default()
        };
        let (mut on, _) = within(&line, 2).unwrap();
        let before = content(&on.bench.checked());
        on.goes_by(3.0 + HAIR).unwrap();
        let shown = on.bench.checked();
        let after = content(&shown);
        assert_eq!(said(&shown).unwrap(), "No answer for 3 s. Still trying.");
        assert!(before.last().unwrap().contains("MHz"), "{before:#?}");
        assert_eq!(before.last(), after.last(), "{after:#?}");
        let chart = |rows: &[String]| rows.iter().filter(|row| row.contains(['│', '┤'])).count();
        assert_eq!(chart(&after) + 2, chart(&before), "{after:#?}");
    }
}

/// E03-REQ-138, 138.8: the hours beside the noise are those of its reading, however long nobody answers.
#[test]
fn the_hours_of_the_noise_stay() {
    let _turn = speaking("en");
    let (mut on, mut air) = within(&Line::default(), 2).unwrap();
    on.bench.presses(&[RIGHT, RIGHT]).unwrap();
    // (its rows with something in them: what is said takes some of the empty ones over them)
    let noise = |on: &Loop| -> Vec<String> {
        let drawn = |row: &String| {
            let after = row.split_once(['│', '┤']).map(|(_, after)| after.trim());
            after.is_some_and(|after| !after.is_empty())
        };
        let rows: Vec<String> = content(&on.bench.checked())
            .into_iter()
            .filter(drawn)
            .collect();
        let hours = rows.iter().filter(|row| row.contains('┤')).count();
        assert_eq!((rows.len(), hours), (6, 3), "{rows:#?}");
        rows
    };
    let before = noise(&on);
    on.goes_by(60.0).unwrap();
    assert!(said(&on.bench.shown()).is_some());
    assert_eq!(noise(&on), before);
    air.gives(&mut on, &spectrum(3, 3, 6)).unwrap();
    assert_ne!(noise(&on), before); // (a minute later)
}

/// E03-REQ-137.17, 138.10, 139 to 139.4: the password asked over it; the same tab and the same waterfall once it is
/// given; "Access denied" with none; and a slip, told once. Ended, it stays open until it is left.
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
        class: "OverflowError".to_owned(),
        message: "made up".to_owned(),
    };
    for ends in ["given", "none", "slip"] {
        let (mut on, mut air) = within(&Line::default(), 10).unwrap();
        on.bench.press(RIGHT).unwrap();
        let before = content(&on.bench.shown());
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
            on.bench
                .press(if ends == "given" { ENTER } else { ESC })
                .unwrap();
            let gave = answer.recv_timeout(stage::PATIENT).unwrap();
            assert_eq!(gave, ends == "given");
        }
        if ends == "given" {
            on.bench.turn().unwrap();
            // (the same one, which is old by then)
            let mut same = content(&on.bench.checked());
            same[1] = same[1].replace(" · 10 s ago", "");
            assert_eq!(same, before);
            air.gives(&mut on, &spectrum(11, 3, 6)).unwrap();
            let shown = on.bench.checked();
            assert_eq!(tab(&shown, false), 1);
            assert!(!is_muted(&shown, 3));
            let rows = |of: &[String]| {
                let is_one =
                    |row: &&String| row.contains(['│', '┤']) && row.contains(['░', '▒', '▓', '█']);
                of.iter().filter(is_one).count()
            };
            assert_eq!((rows(&before), rows(&content(&shown))), (10, 11));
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
            let line = (ends == "none").then_some("Access denied");
            assert_eq!(said(&shown).as_deref(), line);
            assert!(!shown.has("Got it") && is_muted(&shown, if line.is_some() { 5 } else { 3 }));
            let rows = content(&shown);
            let title = &rows[if line.is_some() { 3 } else { 1 }];
            assert!(
                title.starts_with("Waterfall View · ") && title.ends_with(" ago"),
                "{title}"
            );
            assert_eq!(signal(&shown), "");
        }
        assert_eq!(on.flows.ran().len(), 3);
        on.bench.press(ESC).unwrap();
        assert!(on.has(SENTENCE));
        on.enters(AIRVIEW).unwrap();
        assert!(on.has(WAITING) && !on.has("Access denied"));
    }
    // One that ends it before its first spectrum.
    let mut on = entered(&Line::default()).unwrap();
    starts(&mut on).unwrap();
    on.flows.ends(End::Failed(slip())).unwrap();
    on.bench.until_shown("─ Unexpected error ─", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert!(on.has(WAITING) && !on.has(" ago") && on.bench.keys().contains("Esc back"));
}

/// E03-REQ-126.5, 121.8: the panel hides as it is entered; Tab shows it, and what is drawn takes what is left; Esc
/// goes back to it, with its sentence beside it.
#[test]
fn it_takes_the_panels_place() {
    every(|case| {
        let (mut on, _) = within(&Line::default().of(case), 5).unwrap();
        let is_there = |on: &Loop| !panel(&on.bench.checked()).is_empty();
        let title = tr(NAMES[0], &[]);
        assert!(!is_there(&on) && on.has(&title));
        if case.size.0 < 80 {
            on.bench.press(TAB).unwrap();
            assert!(on.bench.keys().contains(&tr("section", &[])));
            return;
        }
        for there in [true, false, true] {
            on.bench.press(TAB).unwrap();
            assert_eq!((is_there(&on), on.has(&title)), (there, true));
            let shown = on.bench.shown();
            let chart = shown.rows().iter().filter(|row| row.contains('┤')).count();
            assert!(chart > 0);
        }
        on.goes_back().unwrap();
        let shown = on.bench.checked();
        assert!(is_there(&on) && !shown.has(&title) && shown.has("─ airView ─"));
        let bare: String = in_front(&shown).concat();
        assert!(even(&bare).contains(&even(&tr(SENTENCE, &[]))));
        assert_eq!(signal(&shown), "");
    });
}

/// E03-REQ-78, 79, 137, 141.7, 143: each state, drawn at each size, language and look: beside the panel, waiting,
/// each view with no noise yet, off, no answer, and its help.
#[test]
fn every_state_is_drawn() {
    every(|case| {
        let line = Line::default().of(case);
        let mut on = line
            .session("airview-drawn", &runs(-58), Flavor::V8)
            .unwrap();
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
            on.bench.presses(&[DOWN; AIRVIEW]).unwrap();
            says(&on, &tr(SENTENCE, &[]));
        }
        on.enters(AIRVIEW).unwrap();
        says(&on, &tr(WAITING, &[]));
        assert!(on.bench.keys().contains(&format!("←→ {}", tr("view", &[]))));
        let mut air = starts(&mut on).unwrap();
        air.gives(&mut on, &spectrum(1, 1, 0)).unwrap();
        on.bench.presses(&[RIGHT, RIGHT]).unwrap();
        let gathers = "Gathering data... This may take up to 1 hour to populate.";
        says(&on, &tr(gathers, &[]));
        on.goes_by(3.0).unwrap();
        let seconds = [("seconds", Arg::Str("3"))];
        says(
            &on,
            &tr("No answer for {seconds} s. Still trying.", &seconds),
        );
        says(&on, &spoken(case, "· 3 s ago", "· hace 3 s"));
        air.0
            .give_status(0.0, Some(fields(&status(-58, &json!(0), -1))));
        air.gives(&mut on, &spectrum(2, 1, 0)).unwrap();
        says(&on, &tr(OFF, &[]));
        on.bench.press(KeyCode::Char('?')).unwrap();
        let noise = |name: &str| format!("{}: {}", tr("Ambient Noise Level", &[]), tr(name, &[]));
        let its = [
            tr(SENTENCE, &[]),
            tr(
                "Waveform View: how often each power is heard, per frequency",
                &[],
            ),
            tr(
                "Waterfall View: its last 24 reads, the newest at the bottom",
                &[],
            ),
            noise("Minute Peak"),
            noise("Hour Average"),
        ];
        for text in its {
            says(&on, &text);
        }
        if case.size.0 < 80 {
            on.bench.press(KeyCode::End).unwrap(); // (there the help may scroll)
        }
        for text in [
            format!("←→  {}", tr("view", &[])),
            format!("Esc  {}", spoken(case, "back", "volver")),
            "Tab  panel".to_owned(),
        ] {
            says(&on, &text);
        }
    });
}
