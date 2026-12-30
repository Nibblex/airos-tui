//! Graphs (E03-REQ-124 to 125.5, 137.8, 137.12, 138, 138.7, 141.4, 141.5): as the program shows it, whose
//! session a script of the test runs, on a clock of the test; and what it draws of 130 statuses beside the
//! Python's `graphs_screen`. What it asks the antenna for, and when, is `live.rs`'. Every value here is made
//! up.

mod real;
mod screens;
mod stage;

use std::sync::Arc;
use std::sync::mpsc::Receiver;

use airos_tui::ui::sheet::WIDE_SPARK;
use airos_tui::ui::theme::Token;
use airos_tui_core_config::port::config::Flavor;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::{End, What};
use airos_tui_flows::live::{Data, Ends, Failure, Reading};
use airos_tui_flows::look::{Charted, LinkGraphs, charts, others};
use airos_tui_flows::prompt::{Choice, Field, Form, Kind, Prompt as _};
use airos_tui_io::error::{Error, Refusal, Transport};
use airos_tui_testing::{Rng, made_station, made_status, python, with};
use ratatui::crossterm::event::{Event, KeyCode};
use real::{Line, content_of, fields, in_front, panel, said, signal};
use screens::{Drawn, every, speaking, spoken};
use serde_json::{Value, json};
use stage::{Loop, R};

const ENTER: KeyCode = KeyCode::Enter;
const ESC: KeyCode = KeyCode::Esc;
const TAB: KeyCode = KeyCode::Tab;
const DOWN: KeyCode = KeyCode::Down;

/// Its place in the panel.
const GRAPHS: usize = 2;

/// The status `n`, a second after the one before it, of an access point with stations of those names and
/// that local signal.
fn status(n: i64, names: &[&str], signal: i64) -> Value {
    let stations = names.iter().zip(1_i64..).map(|(name, i)| {
        let changes = json!({
            "mac": format!("02:00:00:00:02:{i:02}"), "signal": signal, "tx_latency": 2 + n % 3,
            "stats": {"rx_bytes": n * n * 9000 * i, "tx_bytes": n * 400_000},
        });
        let mut station = with(&made_station(), changes);
        station["remote"]["hostname"] = (*name).into();
        station
    });
    let mut status = made_status("ap-ptmp", &stations.collect::<Vec<_>>());
    status["host"]["timestamp"] = json!(5000 + n * 1000);
    status["host"]["uptime"] = json!(90_061 + n);
    status["interfaces"][1]["status"]["rx_bytes"] = json!(n * n * 30_000);
    status["interfaces"][1]["status"]["tx_bytes"] = json!(n * 7_000_000);
    status
}

/// What the flow has of the statuses that it read.
struct Read {
    of: Arc<Ends>,
    graphs: Arc<LinkGraphs>,
    n: i64,
}

impl Read {
    /// Of a first status, whose other end is the station at that place.
    fn of(first: &Value, other: usize) -> R<Self> {
        let others = others(&fields(first))?;
        Ok(Self {
            of: Arc::new(Ends {
                other: others.get(other).cloned(),
                average: first["wireless"]["mode"] == "ap-ptmp",
            }),
            graphs: Arc::default(),
            n: 0,
        })
    }

    fn reading(&self, status: &Value, graphs: Option<Arc<LinkGraphs>>, when: f64) -> What {
        What::Reading(Reading {
            data: Data::Graphs {
                status: Arc::new(fields(status)),
                of: Arc::clone(&self.of),
                graphs,
            },
            when,
        })
    }

    fn feeds(&mut self, status: &Value) -> R<()> {
        Arc::make_mut(&mut self.graphs).feed(&fields(status))
    }

    /// A second goes by, and the antenna answers with the next status, of those stations.
    fn goes_on(&mut self, on: &mut Loop, names: &[&str], signal: i64) -> R<()> {
        on.goes_by(1.0)?;
        self.answers(on, names, signal)
    }

    /// The same, with no time.
    fn answers(&mut self, on: &mut Loop, names: &[&str], signal: i64) -> R<()> {
        self.n += 1;
        let status = status(self.n, names, signal);
        self.feeds(&status)?;
        let reading = self.reading(&status, Some(Arc::clone(&self.graphs)), on.now());
        on.flows.sends(reading)?;
        on.bench.turn().map(|_| ())
    }
}

/// In Graphs, whose command is under way, with nothing read.
fn entered(line: &Line, names: &[&str]) -> R<Loop> {
    let mut on = line.session("graphs", &status(0, names, -58), Flavor::V8)?;
    on.enters(GRAPHS)?;
    assert_eq!(on.flows.ran()[2..], ["enter Graphs"]);
    Ok(on)
}

/// The same, with its first status and so many for the graphs.
fn within(line: &Line, names: &[&str], reads: usize) -> R<(Loop, Read)> {
    let mut on = entered(line, names)?;
    let read = first(&mut on, names, reads)?;
    Ok((on, read))
}

fn first(on: &mut Loop, names: &[&str], reads: usize) -> R<Read> {
    let first = status(0, names, -58);
    let mut read = Read::of(&first, 0)?;
    on.flows.sends(read.reading(&first, None, on.now()))?;
    read.answers(on, names, -58)?;
    for _ in 1..reads {
        read.goes_on(on, names, -58)?;
    }
    Ok(read)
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

/// The rows with a sparkline, each as its text: in both groups.
fn sparked(shown: &Drawn) -> Vec<String> {
    let labels = [
        tr("Capacity RX", &[]),
        tr("Capacity TX", &[]),
        tr("Throughput RX", &[]),
        tr("Throughput TX", &[]),
        tr("Latency", &[]),
    ];
    let content = content_of(shown).into_iter();
    let is_one = |row: &String| {
        let label: String = row.chars().take(15).collect();
        labels.iter().any(|its| label.trim() == its)
    };
    let rows = content.filter(is_one);
    rows.map(|row| row.trim_end_matches(['█', '░', ' ']).to_owned())
        .collect()
}

/// A line of the graphs as it is to be drawn: its label in 14 columns, its sparkline of `long`, and its value
/// 2 columns after it.
fn drawn_as(line: &Charted, long: u16) -> String {
    let spark = &line.sparks[usize::from(long == 30)];
    format!(" {:<14}{spark}  {}", line.label, line.value)
}

/// Its groups' headings, without their rules.
fn headings(shown: &Drawn) -> Vec<String> {
    let content = content_of(shown).into_iter();
    let headings = content.filter(|row| row.starts_with("─ "));
    headings
        .map(|row| row.trim_matches(['─', ' ', '█', '░']).to_owned())
        .collect()
}

/// Whether the sparklines are muted, with their values: all of them, or none.
fn is_muted(shown: &Drawn) -> bool {
    let muted = (1..shown.buffer.area.height - 1).flat_map(|y| {
        (0..shown.buffer.area.width - 2).filter_map(move |x| {
            let symbol = shown.cell(x, y).symbol();
            let is_its = ["▂", "▃", "▄", "▅", "▆", "▇"].contains(&symbol);
            is_its.then(|| shown.is((x, y), Token::Muted, Token::Surface))
        })
    });
    let muted: Vec<bool> = muted.collect();
    assert!(!muted.is_empty(), "{:#?}", shown.rows());
    let is_muted = muted[0];
    assert!(muted.iter().all(|muted| *muted == is_muted));
    let figure = shown.find("Mbps");
    let figure = figure.map(|at| shown.is(at, Token::Muted, Token::Surface));
    assert_eq!(figure, Some(is_muted));
    is_muted
}

const SENTENCE: &str = "Graphs: capacity, throughput and latency, live";

/// The note under the graphs.
fn note() -> String {
    tr(
        concat!(
            "The last {seconds} s, as its web: a point per read, from the third one; capacity and ",
            "throughput share the scale of each direction."
        ),
        &[("seconds", Arg::Str("120"))],
    )
}

fn even(text: &str) -> String {
    text.split_whitespace().collect()
}

/// E03-REQ-124.12, 124.2: until its first status for the graphs, this device alone, with blank sparklines and
/// zeros; under the line of who does not answer, or of the error; and then the graphs.
#[test]
fn nobody_answers_its_first_status() {
    let _turn = speaking("en");
    let mut on = entered(&Line::default(), &["shed"]).unwrap();
    let blank = |on: &Loop| {
        let shown = on.bench.checked();
        let content = content_of(&shown);
        assert_eq!(headings(&shown), ["This device"], "{content:#?}");
        let rows: Vec<Vec<&str>> = content[1..6]
            .iter()
            .map(|row| {
                row.split("  ")
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .collect();
        let none = charts(&LinkGraphs::default(), &Ends::default()).unwrap();
        for (row, line) in content[1..6].iter().zip(&none.local) {
            assert_eq!(*row, drawn_as(line, 40));
        }
        let values: Vec<&str> = rows.iter().map(|row| *row.last().unwrap()).collect();
        assert_eq!(values, ["0 bps", "0 bps", "0 bps", "0 bps", "0 ms"]);
        assert!(shown.has("The last 120 s, as its web"));
        assert_eq!(signal(&shown), "");
        said(&shown)
    };
    assert_eq!(blank(&on), None);
    on.goes_by(2.9).unwrap();
    assert_eq!(blank(&on), None);
    on.goes_by(0.1).unwrap();
    assert_eq!(blank(&on).unwrap(), "No answer for 3 s. Still trying.");
    fails(&mut on, no_answer(), false).unwrap();
    on.goes_by(1.0).unwrap();
    assert_eq!(blank(&on).unwrap(), "No answer for 4 s. Still trying.");
    let error = Error::AirOS("The made-up device says 500.".to_owned());
    fails(&mut on, error, false).unwrap();
    assert_eq!(blank(&on).unwrap(), "The made-up device says 500.");
    assert!(!on.has("Got it"));
    // Its first status, which is no point: nothing is said, and nothing is drawn of it.
    let one = status(0, &["shed"], -58);
    let read = Read::of(&one, 0).unwrap();
    on.flows.sends(read.reading(&one, None, on.now())).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(blank(&on), None);
    let mut read = read;
    read.answers(&mut on, &["shed"], -58).unwrap();
    let shown = on.bench.checked();
    assert_eq!(headings(&shown), ["This device", "The other end: shed"]);
    assert_eq!(signal(&shown), "-58 dBm");
    // (the next one that it cannot read, as `status.cgi`'s, is that of Status: `live.rs`)
    assert_eq!(on.flows.ran().len(), 3);
}

/// E03-REQ-124.3: the panel hides as Graphs is entered, at each size; Tab and the focus bring it back.
#[test]
fn it_takes_the_panels_place() {
    every(|case| {
        let (mut on, _) = within(&Line::default().of(case), &["shed"], 4).unwrap();
        let is_there = |on: &Loop| !panel(&on.bench.checked()).is_empty();
        let small = case.size.0 < 80;
        assert!(!is_there(&on));
        if small {
            // (there Tab goes to the panel, alone, as in each section, and leaves Graphs)
            on.bench.press(TAB).unwrap();
            assert!(on.bench.keys().contains(&tr("section", &[])));
            on.flows.ends(End::Stay).unwrap();
            on.enters(GRAPHS).unwrap();
            on.bench.hears(Event::Resize(98, 30)).unwrap();
            assert!(!is_there(&on));
            on.bench.press(TAB).unwrap();
            assert!(is_there(&on));
            return;
        }
        let shows = |on: &Loop| on.bench.checked().has(&tr("Throughput RX", &[]));
        for there in [true, false, true, false] {
            on.bench.press(TAB).unwrap();
            assert_eq!((is_there(&on), shows(&on)), (there, true));
        }
        on.goes_back().unwrap();
        assert!(is_there(&on) && !shows(&on));
        assert!(on.bench.keys().contains(&tr("section", &[])));
        on.enters(0).unwrap(); // (Status)
        assert!(is_there(&on));
        on.goes_back().unwrap();
        on.enters(GRAPHS).unwrap();
        assert!(!is_there(&on));
    });
}

/// `graphs_screen`, on those statuses, with that station chosen and sparklines of those columns: what it shows
/// after each of the reads that are looked at.
const SCREEN: &str = r#"
from types import SimpleNamespace
from airos_tui.core.i18n import set_language
from airos_tui.device.graphs import chart_lines
from airos_tui.screens import stations

language, *cases = lines()
set_language(language)
for statuses, which, looks in cases:
    out = []
    for width in (40, 30):
        stations.chart_lines = lambda chart, average=False: chart_lines(chart, width, average)
        app, reads, shown = stations.StationsScreens(), iter(statuses), []
        app.dev = SimpleNamespace(flavor="v8", status=lambda: given(next(reads)))
        def watch(title, render, interval):
            for n in range(1, len(statuses)):
                text = render()
                if n in looks:
                    shown.append(text)
        app.ui = SimpleNamespace(watch=watch, menu=lambda title, text, items: items[which][0])
        app.graphs_screen()
        out.append(shown)
    say(out)
say(None)
"#;

/// 131 statuses of a mode: counters that wrap, a first station that goes at the 60th one and comes back, and
/// one that changes its name.
fn many(mode: &str, names: &[&str], rng: &mut Rng) -> Vec<Value> {
    let mut out = Vec::new();
    let mut counts = [4_294_000_000_i64; 4];
    for n in 0..131 {
        for count in &mut counts {
            *count = (*count + rng.below(9_000_000) as i64) % 4_294_967_296;
        }
        let signal = -50 - rng.below(20) as i64;
        let mut status = status(n, names, signal);
        status["wireless"]["mode"] = mode.into();
        status["interfaces"][1]["status"]["rx_bytes"] = json!(counts[0]);
        status["interfaces"][1]["status"]["tx_bytes"] = json!(counts[1]);
        let capacity = |rng: &mut Rng| json!(1000 * rng.below(400));
        status["wireless"]["polling"]["dl_capacity"] = capacity(rng);
        status["wireless"]["polling"]["ul_capacity"] = capacity(rng);
        let none = &mut Vec::new();
        let all = status["wireless"]["sta"].as_array_mut().unwrap_or(none);
        for (i, station) in all.iter_mut().enumerate() {
            let [rx, tx] = [counts[2] / (1 + i as i64), counts[3]];
            station["stats"] = json!({"rx_bytes": rx, "tx_bytes": tx});
            station["airmax"]["dl_capacity"] = capacity(rng);
            station["airmax"]["ul_capacity"] = capacity(rng);
            station["tx_latency"] = json!(rng.below(40));
            if n > 20 {
                station["remote"]["hostname"] = "renamed".into();
            }
        }
        if (60..75).contains(&n) && !all.is_empty() {
            all.remove(0);
        }
        out.push(status);
    }
    out
}

/// E03-REQ-124.4 to 124.8, 124.11, 124.19: what it draws after a read is what the Python shows, in its order:
/// its groups, its five lines for each end, with sparklines of 40 columns and of 30, and its note.
#[test]
fn it_draws_what_the_pythons_shows() {
    let mut rng = Rng(0x6a7e_0124);
    let mut cases: Vec<(Vec<Value>, usize)> = ["ap-ptmp", "ap-ptp", "ap", "sta-ptmp"]
        .map(|mode| (many(mode, &["shed"], &mut rng), 0))
        .into();
    // (the second of three; one with no name; one that comes later; and a mode that changes)
    cases.push((many("ap-ptmp", &["shed", "tower", "barn"], &mut rng), 1));
    cases.push((many("ap-ptmp", &[""], &mut rng), 0));
    let mut late = many("ap-ptmp", &["shed"], &mut rng);
    for status in &mut late[..5] {
        status["wireless"]["sta"] = json!([]);
    }
    cases.push((late, 0));
    let mut changes = many("ap-ptmp", &["shed"], &mut rng);
    for status in &mut changes[10..] {
        status["wireless"]["mode"] = "ap-ptp".into();
    }
    cases.push((changes, 0));
    let looks = [1, 2, 3, 4, 5, 25, 60, 61, 80, 120, 130];
    for language in ["en", "es"] {
        let _turn = speaking(language);
        let mut inputs = vec![json!(language)];
        inputs.extend(cases.iter().map(|(all, which)| json!([all, which, looks])));
        let answers = python(SCREEN, &inputs);
        let first = status(0, &["shed"], -58);
        let on = Line::default().session("python", &first, Flavor::V8);
        let mut on = on.unwrap();
        for ((statuses, which), theirs) in cases.iter().zip(&answers) {
            on.enters(GRAPHS).unwrap();
            let mut read = Read::of(&statuses[0], *which).unwrap();
            let first = read.reading(&statuses[0], None, on.now());
            on.flows.sends(first).unwrap();
            let mut looked = 0;
            for (n, status) in statuses.iter().enumerate().skip(1) {
                read.feeds(status).unwrap();
                if !looks.contains(&n) {
                    continue;
                }
                let graphs = Some(Arc::clone(&read.graphs));
                on.flows
                    .sends(read.reading(status, graphs, on.now()))
                    .unwrap();
                for (at, (size, long)) in [((98, 30), 40), ((60, 30), 30)].into_iter().enumerate() {
                    on.bench.hears(Event::Resize(size.0, size.1)).unwrap();
                    let content = content_of(&on.bench.checked());
                    let theirs = theirs[at][looked].as_str().unwrap();
                    same(&content, theirs, long);
                }
                on.bench.hears(Event::Resize(98, 30)).unwrap();
                looked += 1;
            }
            on.goes_back().unwrap();
        }
    }
}

/// Compares the content with the Python's text, whose sparklines have `long` columns.
fn same(ours: &[String], theirs: &str, long: usize) {
    let mut ours = ours.iter().map(String::as_str).peekable();
    let mut theirs = theirs.split('\n').peekable();
    while let Some(line) = theirs.next() {
        if let Some(heading) = line.strip_prefix("── ") {
            let its = ours.next().unwrap_or_default().trim_matches(['─', ' ']);
            assert_eq!(its, heading.trim_end_matches(['─', ' ']));
        } else if line.is_empty() {
            assert_eq!(ours.next(), Some(""));
        } else if theirs.peek().is_none() {
            // (the note, on more lines, and nothing after it)
            let rest: Vec<&str> = ours.by_ref().collect();
            assert_eq!(even(&rest.concat()), even(line));
        } else {
            let label: String = line.chars().take(15).collect();
            let rest: String = line.chars().skip(15).collect();
            assert!(
                label.ends_with(' ') || label.chars().count() < 15,
                "{label}"
            );
            let expected = format!(" {:<14}{rest}", label.trim_end());
            assert_eq!(ours.next(), Some(expected.trim_end()));
            let spark = rest.chars().take(long);
            assert_eq!(spark.count(), long);
        }
    }
    assert_eq!(ours.next(), None);
}

/// E03-REQ-124.9, 124.10: at each width of the window, whole lines of 40 columns where the content has 69, and
/// of 30 where it has not, with the scroll mark and without it.
#[test]
fn a_sparkline_has_the_columns_of_its_content() {
    let _turn = speaking("en");
    let (mut on, read) = within(&Line::default(), &["shed"], 30).unwrap();
    let all = charts(&read.graphs, &read.of).unwrap();
    let all: Vec<Charted> = [all.local, all.other.unwrap().1].concat();
    let mut seen = [0; 2];
    for height in [30, 18] {
        if height == 18 {
            on.goes_by(4.0).unwrap(); // (that nobody answers leaves two rows less)
        }
        for across in 60..=98 {
            on.bench.hears(Event::Resize(across, height)).unwrap();
            let shown = on.bench.checked();
            let content = content_of(&shown);
            let scrolls = shown.has("░");
            assert_eq!(scrolls, height == 18, "{content:#?}");
            // (the heading's rule goes to the content's end, but for the mark and the gap before it)
            let rule = content[0].trim_end_matches(['█', '░', ' ']).chars().count();
            let wide = u16::try_from(rule).unwrap() + if scrolls { 2 } else { 0 };
            let long = if wide >= WIDE_SPARK { 40 } else { 30 };
            seen[usize::from(long == 40)] += 1;
            let rows = sparked(&shown);
            assert!(rows.len() == 10 || scrolls, "{content:#?}");
            for (row, line) in rows.iter().zip(&all) {
                assert_eq!(*row, drawn_as(line, long), "{across}");
            }
            assert!(rows.len() >= 5);
        }
    }
    assert!(seen.iter().all(|seen| *seen > 10), "{seen:?}");
}

/// E03-REQ-124.11, 124.16: with both groups, no mark at 98×30, and else the note is reached with End; what is in
/// sight stays as it reads.
#[test]
fn it_scrolls_as_it_reads() {
    every(|case| {
        let (mut on, mut read) = within(&Line::default().of(case), &["shed"], 4).unwrap();
        let shown = on.bench.checked();
        let scrolls = on.bench.keys().contains(&spoken(case, "scroll", "bajar"));
        assert_eq!(scrolls, case.size.1 < 22, "{:#?}", shown.rows());
        let whole = |on: &Loop| {
            let rows = in_front(&on.bench.checked());
            let rows: String = rows.iter().map(|row| even(row)).collect();
            rows.replace(['█', '░'], "").contains(&even(&note()))
        };
        assert_eq!(whole(&on), !scrolls);
        if !scrolls {
            return;
        }
        on.bench.press(DOWN).unwrap();
        let labels = |on: &Loop| -> Vec<String> {
            let rows = content_and_marks(&on.bench.checked()).into_iter();
            rows.map(|row| row.chars().take(15).collect()).collect()
        };
        let before = labels(&on);
        assert!(before[0].contains('↑'), "{before:#?}");
        for _ in 0..3 {
            read.goes_on(&mut on, &["shed"], -60).unwrap();
            assert_eq!(labels(&on), before);
        }
        on.bench.press(KeyCode::End).unwrap();
        assert!(whole(&on), "{:#?}", on.bench.shown().rows());
        read.goes_on(&mut on, &["shed"], -60).unwrap();
        assert!(whole(&on));
    });
}

/// The rows of a content that has the whole window, but for the bar and the keys row.
fn content_and_marks(shown: &Drawn) -> Vec<String> {
    let rows = shown.rows();
    let rows = &rows[1..rows.len() - 1];
    let first = rows.iter().position(|row| !row.is_empty()).unwrap_or(0);
    rows[first..].to_vec()
}

/// E03-REQ-124.13, 124.17, 124.6: beside the panel, its sentence; entered again, no points, and the station that
/// is there by then.
#[test]
fn entered_again_it_starts_anew() {
    let _turn = speaking("en");
    let (mut on, _) = within(&Line::default(), &[], 10).unwrap();
    assert_eq!(headings(&on.bench.checked()), ["This device"]);
    assert!(!is_muted(&on.bench.shown()));
    on.goes_back().unwrap();
    let shown = on.bench.checked();
    let content = content_of(&shown);
    assert!(content[0].starts_with("─ Graphs ──"), "{content:#?}");
    assert_eq!(content[1].trim(), SENTENCE);
    assert!(!shown.has("This device") && signal(&shown).is_empty());
    on.goes_by(30.0).unwrap();
    assert_eq!(content_of(&on.bench.checked()), content);

    on.enters(GRAPHS).unwrap();
    let zeros = |on: &Loop| {
        let rows = sparked(&on.bench.checked());
        rows.iter()
            .all(|row| row.ends_with(" 0 bps") || row.ends_with(" 0 ms"))
    };
    assert!(zeros(&on) && !on.has(" ago"));
    assert_eq!(said(&on.bench.shown()), None);
    let mut read = first(&mut on, &["shed"], 1).unwrap();
    assert_eq!(
        headings(&on.bench.checked()),
        ["This device", "The other end: shed"]
    );
    // (its first status, one, and another one: the point is of the next)
    read.goes_on(&mut on, &["shed"], -58).unwrap();
    assert!(zeros(&on));
    read.goes_on(&mut on, &["shed"], -58).unwrap();
    assert!(!zeros(&on));

    // (and at once from the panel, with no other section between)
    assert_eq!(signal(&on.bench.shown()), "-58 dBm");
    on.goes_back().unwrap();
    let before = on.flows.ran().len();
    on.bench.press(ENTER).unwrap();
    stage::patiently("Graphs", || on.flows.ran().len() > before).unwrap();
    let shown = on.bench.checked();
    assert_eq!(headings(&shown), ["This device"]);
    assert!(zeros(&on) && !shown.has(" ago") && signal(&shown).is_empty());
}

/// What the flow asks, with those stations: it is asked, and drawn.
fn asks(on: &mut Loop, names: &[&str]) -> R<Receiver<Option<usize>>> {
    let all = others(&fields(&status(0, names, -58)))?;
    let rows = all.iter().map(|other| {
        let name = if other.name.is_empty() {
            "?"
        } else {
            &other.name
        };
        format!("{name}  {}", other.mac.as_str().unwrap_or_default())
    });
    let rows = rows.collect();
    let answer = on.flows.asks(move |asking: &Asking<'_>| {
        asking.choose(Choice {
            title: tr("Graphs", &[]),
            text: tr("Which station, as the other end?", &[]),
            rows,
            focus: 0,
            filtered: false,
        })
    })?;
    on.bench.turn()?;
    Ok(answer)
}

/// Its question, with that many stations.
fn asked(on: &mut Loop, names: &[&str]) -> R<Receiver<Option<usize>>> {
    let answer = asks(on, names)?;
    assert!(on.has("Which station, as the other end?"));
    Ok(answer)
}

/// E03-REQ-125 to 125.5, 137.8: the question over the blank graphs, for 20 s, with nothing said of who does not
/// answer; the station chosen; and Esc, which gives the focus back to the panel.
#[test]
fn which_station() {
    let _turn = speaking("en");
    let names = ["shed", ""];
    let mut on = entered(&Line::default(), &names).unwrap();
    let answer = asked(&mut on, &names).unwrap();
    let shown = on.bench.checked();
    assert!(shown.has("shed  02:00:00:00:02:01") && shown.has("?  02:00:00:00:02:02"));
    for _ in 0..20 {
        on.goes_by(1.0).unwrap();
        let shown = on.bench.checked();
        assert!(!shown.has("No answer") && !shown.has("Still trying"));
        assert_eq!(signal(&shown), "");
    }
    on.bench.presses(&[DOWN, ENTER]).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(1));
    let one = status(0, &names, -58);
    let mut read = Read::of(&one, 1).unwrap();
    on.flows.sends(read.reading(&one, None, on.now())).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(said(&on.bench.checked()), None);
    for _ in 0..4 {
        read.goes_on(&mut on, &names, -58).unwrap();
    }
    let shown = on.bench.checked();
    let its = "The other end: 02:00:00:00:02:02";
    assert_eq!(headings(&shown), ["This device", its]);
    assert_eq!(signal(&shown), "2 stations");
    // (it goes from the antenna, and its group stays)
    read.goes_on(&mut on, &["shed"], -58).unwrap();
    assert_eq!(headings(&on.bench.checked()), ["This device", its]);

    // Entered again, it asks again; and Esc.
    on.goes_back().unwrap();
    on.enters(GRAPHS).unwrap();
    let answer = asked(&mut on, &names).unwrap();
    on.bench.press(ESC).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), None);
    on.flows.ends(End::Stay).unwrap();
    on.bench.until_shown("section", true).unwrap();
    let shown = on.bench.checked();
    assert!(!panel(&shown).is_empty() && shown.has(SENTENCE));
    assert!(!shown.has("Got it") && signal(&shown).is_empty());
    assert_eq!(on.flows.ran().len(), 4);

    // 41 stations: every one of them, in a box that scrolls.
    let many: Vec<String> = (1..=41).map(|n| format!("station-{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    on.enters(GRAPHS).unwrap();
    let answer = asked(&mut on, &many).unwrap();
    assert!(!on.has("station-41"));
    on.bench.press(KeyCode::End).unwrap();
    assert!(on.bench.checked().has("station-41  02:00:00:00:02:41"));
    on.bench.press(ENTER).unwrap();
    assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(40));
}

/// E03-REQ-137.8: the bar's signal from its first status for the graphs, of each number of links; and none with
/// no answer.
#[test]
fn the_signal_in_the_bar() {
    let _turn = speaking("en");
    let mut on = entered(&Line::default(), &["shed"]).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
    let one = status(0, &["shed"], -58);
    let mut read = Read::of(&one, 0).unwrap();
    on.flows.sends(read.reading(&one, None, on.now())).unwrap();
    on.bench.turn().unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
    for (names, dbm, expected) in [
        (&["shed"][..], -58, "-58 dBm"),
        (&["shed"], -61, "-61 dBm"),
        (&[], -61, ""),
        (&["shed", "tower"], -61, "2 stations"),
        (&["shed"], -58, "-58 dBm"),
    ] {
        read.goes_on(&mut on, names, dbm).unwrap();
        assert_eq!(signal(&on.bench.checked()), expected);
    }
    on.goes_by(2.9).unwrap();
    assert_eq!(signal(&on.bench.checked()), "-58 dBm");
    on.goes_by(0.1).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
    // (its radio off; and a status whose rows only Status refuses, or whose link cannot be read)
    let mut off = status(20, &["shed"], -58);
    off["interfaces"][1]["enabled"] = json!(false);
    let mut words = status(21, &["shed"], -59);
    words["host"]["totalram"] = "many".into();
    words["host"]["freeram"] = "some".into();
    let mut no_link = status(22, &["shed"], -59);
    no_link["wireless"]["sta"][0]["remote"] = "made up".into();
    for (status, expected) in [(off, ""), (words, "-59 dBm"), (no_link, "")] {
        read.feeds(&status).unwrap();
        let graphs = Some(Arc::clone(&read.graphs));
        on.flows
            .sends(read.reading(&status, graphs, on.now()))
            .unwrap();
        on.bench.turn().unwrap();
        assert_eq!(signal(&on.bench.checked()), expected);
        assert_eq!(said(&on.bench.shown()), None);
    }
    on.bench.press(ESC).unwrap();
    assert_eq!(signal(&on.bench.checked()), "");
}

/// E03-REQ-124.14, 138 to 138.6, 138.7: with no answer, and with one that is an error, its last points stay,
/// muted with their values, under what Status says and with their age; and they go on with the next answer.
#[test]
fn nobody_answers() {
    let _turn = speaking("en");
    let (mut on, mut read) = within(&Line::default(), &["shed"], 13).unwrap();
    let before = content_of(&on.bench.shown());
    assert!(!is_muted(&on.bench.shown()));
    on.goes_by(2.9).unwrap();
    assert_eq!(content_of(&on.bench.shown()), before);
    let same_rows = |on: &Loop, line: &str, age: &str| {
        let shown = on.bench.checked();
        assert_eq!(said(&shown).as_deref(), Some(line));
        assert!(is_muted(&shown));
        let titles = headings(&shown);
        assert_eq!(titles[0], format!("This device · {age}"));
        assert_eq!(titles[1], "The other end: shed");
        assert_eq!(sparked(&shown), before_rows(&before));
        assert_eq!(signal(&shown), "");
    };
    on.goes_by(0.1).unwrap();
    same_rows(&on, "No answer for 3 s. Still trying.", "3 s ago");
    fails(&mut on, no_answer(), false).unwrap();
    on.goes_by(9.0).unwrap();
    same_rows(&on, "No answer for 12 s. Still trying.", "12 s ago");
    let error = Error::AirOS("The made-up device says 500.".to_owned());
    fails(&mut on, error, false).unwrap();
    same_rows(&on, "The made-up device says 500.", "12 s ago");
    on.goes_by(3.0).unwrap();
    same_rows(&on, "No answer for 3 s. Still trying.", "15 s ago");
    fails(&mut on, no_answer(), false).unwrap();
    same_rows(&on, "No answer for 3 s. Still trying.", "15 s ago");
    // The next one: plain again, and one point more, after the same ones.
    read.answers(&mut on, &["shed"], -58).unwrap();
    let shown = on.bench.checked();
    assert_eq!(said(&shown), None);
    assert!(!is_muted(&shown) && !shown.has(" ago"));
    let expected = charts(&read.graphs, &read.of).unwrap();
    for (row, line) in sparked(&shown).iter().zip(&expected.local) {
        assert_eq!(*row, drawn_as(line, 40));
    }
    // A web that refuses the connection says it at once.
    fails(&mut on, no_answer(), false).unwrap();
    let line = said(&on.bench.checked()).unwrap();
    assert_eq!(line, "No answer for 1 s. Still trying.");
}

fn before_rows(content: &[String]) -> Vec<String> {
    let is_one = |row: &&String| !row.is_empty() && !row.starts_with('─');
    let rows = content.iter().filter(is_one).take(10);
    rows.map(|row| row.trim_end().to_owned()).collect()
}

/// E03-REQ-124.15, 137.12, 138.7, 139 to 139.4: the password asked over it, for 10 s that are not told; the same
/// points once it is given; "Access denied" with none; and a slip, told once. Ended, it stays open until it is
/// left, and then it reads again.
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
        let (mut on, mut read) = within(&Line::default(), &["shed"], 10).unwrap();
        let before = before_rows(&content_of(&on.bench.shown()));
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
            on.goes_by(2.0).unwrap();
            assert_eq!(said(&on.bench.checked()), None);
            assert_eq!(sparked(&on.bench.shown()), before);
            read.answers(&mut on, &["shed"], -58).unwrap();
            let shown = on.bench.checked();
            assert!(!is_muted(&shown));
            assert_eq!(headings(&shown), ["This device", "The other end: shed"]);
            assert_ne!(sparked(&shown), before);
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
            assert_eq!(sparked(&shown), before, "{ends}");
            assert_eq!(said(&shown).is_some(), ends == "none");
            assert!(headings(&shown)[0].ends_with(" ago"));
            assert!(on.bench.keys().contains("Esc back"));
            assert_eq!(signal(&shown), "");
        }
        assert_eq!(on.flows.ran().len(), 3);
        on.bench.press(ESC).unwrap();
        assert!(on.has(SENTENCE));
        on.enters(GRAPHS).unwrap();
        first(&mut on, &["shed"], 4).unwrap();
        assert!(!is_muted(&on.bench.checked()), "{ends}");
        assert_eq!(said(&on.bench.shown()), None);
    }
    // One that ends it before its first points.
    let mut on = entered(&Line::default(), &["shed"]).unwrap();
    on.flows.ends(End::Failed(slip())).unwrap();
    on.bench.until_shown("─ Unexpected error ─", true).unwrap();
    on.bench.press(ENTER).unwrap();
    assert_eq!(headings(&on.bench.checked()), ["This device"]);
    assert!(on.bench.keys().contains("Esc back"));
}

/// E03-REQ-78, 79, 137, 141.4, 141.5, 143: each state, drawn at each size, language and look: beside the panel,
/// blank, the question, the graphs, in the text console's four steps too, and its help.
#[test]
fn every_state_is_drawn() {
    every(|case| {
        let names = ["shed", "tower"];
        let one = status(0, &names, -58);
        let on = Line::default().of(case).session("drawn", &one, Flavor::V8);
        let mut on = on.unwrap();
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
            on.bench.presses(&[DOWN, DOWN]).unwrap();
            says(&on, &tr(SENTENCE, &[]));
        }
        on.enters(GRAPHS).unwrap();
        says(&on, &spoken(case, "─ This device ─", "─ Este equipo ─"));
        let answer = asks(&mut on, &names).unwrap();
        says(&on, &tr("Which station, as the other end?", &[]));
        says(&on, "shed  02:00:00:00:02:01");
        on.bench.press(ENTER).unwrap();
        assert_eq!(answer.recv_timeout(stage::PATIENT).unwrap(), Some(0));
        let mut read = first(&mut on, &names, 12).unwrap();
        let shown = on.bench.checked();
        let far = tr("── The other end: {name} ──", &[("name", Arg::Str("shed"))]);
        assert!(headings(&shown).contains(&far.trim_matches(['─', ' ']).to_owned()));
        // (the sparklines in ink; the console has them in four steps, which `checked` allows)
        let long = if case.size.0 < 80 { 30 } else { 40 };
        let of = charts(&read.graphs, &read.of).unwrap();
        for line in &of.local {
            let expected = drawn_as(line, long);
            let expected = airos_tui::ui::glyphs::shown(&expected, case.look.fallback);
            let at = shown.find(expected.trim_start()).expect(&expected);
            for x in [at.0 + 14, at.0 + 13 + long, at.0 + 16 + long] {
                assert!(shown.is((x, at.1), Token::Ink, Token::Surface));
            }
            assert!(shown.is(at, Token::Muted, Token::Surface));
        }
        on.bench.press(KeyCode::Char('?')).unwrap();
        says(&on, &tr(SENTENCE, &[]));
        // (in the smallest window the help scrolls)
        let its = [
            note(),
            format!("↑↓  {}", spoken(case, "scroll", "bajar")),
            format!("Esc  {}", spoken(case, "back", "volver")),
            "Tab  panel".to_owned(),
        ];
        for text in its {
            says(&on, &text);
        }
        on.bench.press(ESC).unwrap();
        read.goes_on(&mut on, &names, -58).unwrap();
        on.goes_by(3.0).unwrap();
        let nobody = tr(
            "No answer for {seconds} s. Still trying.",
            &[("seconds", Arg::Str("3"))],
        );
        says(&on, &nobody);
        says(&on, &spoken(case, "· 3 s ago ─", "· hace 3 s ─"));
    });
}
