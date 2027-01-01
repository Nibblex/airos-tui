//! The page of groups of rows (E03-REQ-122.9 to 122.13, 122.18, 122.19, 138.2, 138.5): `ui::sheet`, which
//! knows nothing of an antenna. At 98×30, 80×22 and 60×18, in English and Spanish, with every look;
//! `screens::drawn` checks every drawing's colors and symbols.

mod screens;

use airos_tui::ui::figure::Figure;
use airos_tui::ui::frame::Frame;
use airos_tui::ui::glyphs;
use airos_tui::ui::said::Said;
use airos_tui::ui::sheet::{Group, METER, Row, Sheet, TWO, Value, WIDE_SPARK};
use airos_tui::ui::text::width;
use airos_tui::ui::theme::Token;
use airos_tui::ui::widget::{Answer, Draw as _, columns};
use airos_tui_io::data::DataDir;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Position, Rect};
use screens::{
    Case, DARK, Drawn, SIZES, content, drawn, every, key, letter, said, speaking, spoken,
};

/// Where a value starts beside its label.
const VALUE: u16 = 22;

fn group(title: &str, rows: Vec<Row>) -> Group {
    Group {
        title: title.to_owned(),
        rows,
    }
}

fn page(rows: Vec<Row>) -> Sheet {
    Sheet::new(vec![group("Wireless", rows)])
}

/// The content's place with the panel hidden.
fn alone(size: (u16, u16)) -> Rect {
    let mut frame = Frame::new(DARK, DataDir::at("/nonexistent/airos-tui"));
    frame.hide_panel(true);
    let zones = frame.zones(Rect::new(0, 0, size.0, size.1));
    zones.content.unwrap_or_default()
}

fn shown(case: &Case, area: Rect, sheet: &Sheet) -> Drawn {
    drawn(case.size, case.look, |_, buf, look| {
        sheet.draw(area, buf, look)
    })
}

/// The rows of its place, with no space at their ends.
fn rows(screen: &Drawn, area: Rect) -> Vec<String> {
    let row = |y| screen.span(area.x, y, area.width);
    let rows = (area.top()..area.bottom()).map(|y| row(y).trim_end().to_owned());
    rows.collect()
}

/// The columns of a value in half of a line of `across`.
fn room(across: u16) -> usize {
    usize::from((across - 1) / 2 - VALUE - 1)
}

/// E03-REQ-122.10, 122.11: two rows share a line where the content has 70 columns, with the panel in sight
/// or not, and each value fits its half; else each has its own, whole.
#[test]
fn two_rows_share_a_line_where_both_fit() {
    let mut seen = Vec::new();
    every(|case| {
        for area in [content(case.size), alone(case.size)] {
            seen.push((area.width, area.width >= TWO));
            let half = (area.width - 1) / 2;
            let fits = "x".repeat(room(area.width.max(TWO)));
            let wider = format!("{fits}x");
            for (first, second, both) in [
                (&fits, &fits, true),
                (&wider, &fits, false),
                (&fits, &wider, false),
            ] {
                let sheet = page(vec![
                    Row::new("Frequency", first.as_str()),
                    Row::new("Channel Width", second.as_str()),
                    Row::new("Mode", "Station"),
                ]);
                let screen = shown(case, area, &sheet);
                let rows = rows(&screen, area);
                assert!(rows[0].starts_with("─ Wireless ──"), "{rows:#?}");
                assert!(rows[1].starts_with(" Frequency            "), "{rows:#?}");
                assert_eq!(screen.cell(area.x + VALUE, area.y + 1).symbol(), "x");
                let label = screen.span(area.x + half + 1, area.y + 1, 13);
                assert_eq!(label == "Channel Width", both && area.width >= TWO);
                // (each value whole, and nothing in the scroll mark's place)
                let all: String = rows.concat();
                let written = all.chars().filter(|c| *c == 'x').count();
                assert_eq!(written, width(first) + width(second), "{rows:#?}");
                for y in area.top() + 1..area.bottom() {
                    assert_eq!(screen.span(area.right() - 2, y, 2), "  ");
                }
                assert!(screen.is((area.x + 1, area.y + 1), Token::Muted, Token::Surface));
                assert!(screen.is((area.x + VALUE, area.y + 1), Token::Ink, Token::Surface));
            }
        }
    });
    // (some of those places have 70 columns, and some do not)
    assert!(seen.iter().any(|(_, wide)| *wide) && seen.iter().any(|(_, wide)| !*wide));
}

/// E03-REQ-122.10, 122.18: 70 columns and 40, as they are written there: the other tests take both from
/// `ui::sheet`.
#[test]
fn it_shares_from_70_columns_and_a_meter_has_40() {
    let _turn = speaking("en");
    let meter = Row {
        label: "Local signal".to_owned(),
        value: Value::Meter("-58 dBm".to_owned(), 50),
    };
    let sheet = page(vec![
        Row::new("Mode", "Station"),
        Row::new("SSID", "link-1"),
        meter,
    ]);
    for (across, both, long) in [
        (69, false, 36),
        (70, true, 37),
        (73, true, 40),
        (120, true, 40),
    ] {
        let area = Rect::new(0, 0, across, 6);
        let mut buf = Buffer::empty(area);
        let _ = sheet.draw(area, &mut buf, &DARK);
        let row = |y| -> String { (0..across).map(|x| buf[(x, y)].symbol()).collect() };
        assert!(row(1).contains("Station"), "{}", row(1));
        assert_eq!(row(1).contains("SSID"), both, "{across}: {}", row(1));
        let all: String = (0..area.height).map(row).collect();
        let cells = all.matches(['█', '░']).count();
        assert_eq!(cells, long, "{across}: {all}");
    }
}

/// The same with characters of two columns, which the text console cannot draw.
#[test]
fn a_value_is_as_wide_as_its_columns() {
    let area = Rect::new(0, 0, 75, 6);
    let fits = "東".repeat(room(75) / 2);
    for (value, both) in [(fits.clone(), true), (format!("{fits}東"), false)] {
        let sheet = page(vec![Row::new("SSID", value), Row::new("Mode", "Station")]);
        let mut buf = Buffer::empty(area);
        let _ = sheet.draw(area, &mut buf, &DARK);
        let row: String = (0..75).map(|x| buf[(x, 1)].symbol()).collect();
        assert_eq!(row.contains("Mode"), both, "{row}");
        // (a cell for each one, and an empty one after it)
        let drawn = (0..area.height).flat_map(|y| (0..75).map(move |x| (x, y)));
        let drawn = drawn.filter(|at| buf[*at].symbol() == "東").count();
        assert_eq!(drawn, room(75) / 2 + usize::from(!both));
    }
}

/// E03-REQ-122.11, 122.19, INV-9: what does not fit goes on in the next lines, whole; a warning and a
/// sentence have lines of their own; and a label as long as its value too.
#[test]
fn what_does_not_fit_takes_more_lines() {
    every(|case| {
        for area in [content(case.size), alone(case.size)] {
            let name = "Tower-".repeat(24)[..140].to_owned();
            let warning = "⚠ Distance: the antenna says 1 km, and its place 12 km. Look at both.";
            let long = "Duración de la trama larga";
            let sheet = Sheet::new(vec![group(
                &format!("Link with {name}"),
                vec![
                    Row::new("Name", name.as_str()),
                    Row::alone(Value::Warns(warning.to_owned())),
                    Row::alone(Value::Says("Nobody is there, so far.".to_owned())),
                    Row::new(long, "20 ms"),
                    Row {
                        label: "00:15:6D:00:00:01  Tower".to_owned(),
                        value: Value::Under("-58 dBm · 12 km".to_owned()),
                    },
                ],
            )]);
            let screen = shown(case, area, &sheet);
            let rows = rows(&screen, area);
            // (the heading is cut, and its whole title goes under it)
            assert!(
                rows[0].starts_with("─ Link with Tower-") && rows[0].contains("… ─"),
                "{rows:#?}"
            );
            assert!(rows[1].starts_with(" Link with"), "{rows:#?}");
            let bare: String = rows.concat().split_whitespace().collect();
            assert_eq!(bare.matches(name.as_str()).count(), 2, "{rows:#?}");
            // (`⚠` is another symbol on the text console)
            let warns: String = warning.split_whitespace().skip(1).collect();
            assert!(bare.contains(&warns), "{rows:#?}");
            let at = screen.find("Distance: the").unwrap();
            assert_eq!(at.0, area.x + 3);
            assert!(screen.is(at, Token::Warn, Token::Surface));
            let at = screen.find("Nobody is there, so far.").unwrap();
            assert!(at.0 == area.x + 1 && screen.is(at, Token::Ink, Token::Surface));
            let at = screen.find(long).unwrap();
            assert_eq!(screen.span(area.x + VALUE, at.1 + 1, 5), "20 ms");
            let at = screen.find("00:15:6D:00:00:01  Tower").unwrap();
            assert_eq!(screen.span(area.x + 5, at.1 + 1, 15), "-58 dBm · 12 km");
        }
    });
}

/// E03-REQ-122.9, 122.18: the meters start in one column, take what is left up to 40, and are in
/// `{colors.ink}`.
#[test]
fn a_meter_takes_what_is_left() {
    every(|case| {
        for area in [content(case.size), alone(case.size)] {
            for (percent, share) in [(0, 0.0), (50, 0.5), (100, 1.0), (300, 1.0)] {
                let meter = |label: &str, value: &str| Row {
                    label: label.to_owned(),
                    value: Value::Meter(value.to_owned(), percent),
                };
                let sheet = page(vec![meter("Local signal", "-58 dBm"), meter("Remote", "-")]);
                let screen = shown(case, area, &sheet);
                let from = area.x + VALUE + 9;
                let long = (area.right() - 2 - from).min(METER);
                assert!(long == METER || area.width < 73, "{area:?}");
                let full = (f64::from(long) * share).round_ties_even() as u16;
                for y in [area.y + 1, area.y + 2] {
                    let bar = screen.span(from, y, area.right() - from);
                    let expected = format!(
                        "{}{}",
                        "█".repeat(usize::from(full)),
                        "░".repeat(usize::from(long - full))
                    );
                    assert_eq!(bar.trim_end(), expected);
                    let color = if full > 0 { Token::Ink } else { Token::Line };
                    assert!(screen.is((from, y), color, Token::Surface));
                }
                assert_eq!(screen.span(area.x + VALUE, area.y + 1, 7), "-58 dBm");
                assert_eq!(screen.span(area.x + VALUE, area.y + 2, 2), "- ");
            }
        }
    });
}

/// E03-REQ-120.2, 138.2, 138.5: old data are muted, with their age in the first heading; what is said of
/// them stays over them.
#[test]
fn old_data_are_muted_with_their_age() {
    every(|case| {
        let area = content(case.size);
        let mut sheet = Sheet::new(vec![
            group(
                "Link",
                vec![
                    Row {
                        label: "Local signal".to_owned(),
                        value: Value::Meter("-58 dBm".to_owned(), 50),
                    },
                    Row::alone(Value::Warns("⚠ Too far.".to_owned())),
                ],
            ),
            group("Device", vec![Row::new("Name", "Tower")]),
        ]);
        let before = shown(case, area, &sheet);
        sheet.said = Said {
            text: Some("No answer for 12 s. Still trying.".to_owned()),
            age: Some("12 s ago".to_owned()),
            muted: true,
        };
        let screen = shown(case, area, &sheet);
        let said = "! No answer for 12 s. Still trying.";
        assert_eq!(screen.span(area.x + 1, area.y, columns(width(said))), said);
        assert!(screen.is((area.x + 1, area.y), Token::Bad, Token::Surface));
        assert_eq!(screen.span(area.x, area.y + 1, area.width).trim(), "");
        // (its rows as they were, two lines below)
        let (rows, was) = (rows(&screen, area), rows(&before, area));
        assert!(rows[2].starts_with("─ Link · 12 s ago ──"), "{rows:#?}");
        let same = usize::from(area.height) - 3;
        assert_eq!(rows[3..], was[1..=same]);
        assert!(rows[6].starts_with("─ Device ──"), "{rows:#?}");
        for (text, was) in [
            ("-58 dBm", Token::Ink),
            ("█", Token::Ink),
            ("Too far.", Token::Warn),
            ("Tower", Token::Ink),
        ] {
            assert!(before.is(before.find(text).unwrap(), was, Token::Surface));
            let at = screen.find(text).unwrap();
            assert!(screen.is(at, Token::Muted, Token::Surface), "{text}");
        }
        // (a title that does not fit keeps its age, and what is said goes on in more lines)
        sheet.set_groups(vec![group(&"Tower-".repeat(30), Vec::new())]);
        sheet.said.text = Some("word ".repeat(30).trim_end().to_owned());
        let screen = shown(case, area, &sheet);
        let rows = self::rows(&screen, area);
        let heading = rows.iter().position(|row| row.starts_with("─ Tower-"));
        assert!(heading.is_some(), "{rows:#?}");
        let heading = heading.unwrap();
        assert!(heading > 2 && rows[heading].contains("… · 12 s ago ─"));
        assert_eq!(rows[..heading].concat().matches("word").count(), 30);
        assert_eq!(rows[heading - 1], "");
    });
}

/// E03-REQ-124.9, 124.10, 124.20: from 69 columns a sparkline has 40, and below them 30; its label, itself
/// and its value are whole on one line, in `{colors.ink}` but for the label, with the scroll mark and
/// without. Old, they are muted.
#[test]
fn a_sparkline_is_whole_on_its_line() {
    assert_eq!(WIDE_SPARK, 69);
    let sparks = [40, 30].map(|across| "▁▂▃▄▅▆▇█".repeat(5)[..3 * across].to_owned());
    let row = |label: &str, value: &str| Row {
        label: label.to_owned(),
        value: Value::Spark(sparks.clone(), value.to_owned()),
    };
    let lines = vec![
        row("Capacity RX", "100.0 kbps"),
        row("Throughput TX", "9999 Mbps"),
        row("Fourteen of it", "0 ms"),
    ];
    every(|case| {
        for (across, long) in [(59, 30), (68, 30), (69, 40), (96, 40)] {
            for (height, muted) in [(12, false), (12, true), (3, false)] {
                let area = Rect::new(0, 0, across, height);
                let mut sheet = Sheet::new(vec![group("This device", lines.clone())]);
                sheet.said.muted = muted;
                let screen = drawn((98, 30), case.look, |_, buf, look| {
                    sheet.draw(area, buf, look)
                });
                assert_eq!(
                    screen.has("more lines") || screen.has("líneas más"),
                    height == 3
                );
                let shown = if height == 3 { 1 } else { 3 };
                let all = [
                    ("Capacity RX", "100.0 kbps"),
                    ("Throughput TX", "9999 Mbps"),
                    ("Fourteen of it", "0 ms"),
                ];
                for ((label, value), y) in all.into_iter().zip(1..).take(shown) {
                    assert_eq!(screen.span(1, y, 14), format!("{label:<14}"));
                    // (the text console draws it in four steps)
                    let spark = &sparks[usize::from(long == 30)];
                    let spark = glyphs::shown(spark, case.look.fallback);
                    assert_eq!(screen.span(15, y, long), spark, "{across}");
                    // (but for the scroll mark's columns)
                    let after = screen.span(15 + long, y, across - 17 - long);
                    assert_eq!(after.trim_end(), format!("  {value}"), "{across}");
                    let its = if muted { Token::Muted } else { Token::Ink };
                    for x in [15, 14 + long, 17 + long] {
                        assert!(screen.is((x, y), its, Token::Surface), "{x}");
                    }
                    assert!(screen.is((1, y), Token::Muted, Token::Surface));
                }
            }
        }
    });
}

/// E03-REQ-124.11: a group with no title has no heading: its rows, after an empty one, on as many lines as
/// they need. The age stays in the first heading.
#[test]
fn a_group_with_no_heading() {
    every(|case| {
        let area = content(case.size);
        let note = "The last points, as its web: ".to_owned() + &"a word ".repeat(20);
        let mut sheet = Sheet::new(vec![
            group("This device", vec![Row::new("Mode", "Station")]),
            group("", vec![Row::alone(Value::Says(note.trim().to_owned()))]),
        ]);
        sheet.said.age = Some("3 s ago".to_owned());
        let screen = shown(case, area, &sheet);
        let rows = rows(&screen, area);
        assert!(
            rows[0].starts_with("─ This device · 3 s ago ──"),
            "{rows:#?}"
        );
        assert_eq!(rows[2], "");
        assert!(
            rows[3].starts_with(" The last points, as its web: a word"),
            "{rows:#?}"
        );
        assert_eq!(rows.concat().matches("word").count(), 20);
        assert_eq!(rows.concat().matches("─ ").count(), 2, "{rows:#?}");
        assert!(screen.is((area.x + 1, area.y + 3), Token::Ink, Token::Surface));
    });
}

/// `count` rows of their own: `Row 1`, `Row 2`…
fn many(count: usize) -> Vec<Group> {
    let rows = (1..=count).map(|i| Row::new(format!("Row {i}"), "x".repeat(30)));
    vec![group("Wireless", rows.collect())]
}

/// Its first line in sight: 0 is the heading.
fn first(screen: &Drawn, area: Rect) -> usize {
    let rows = rows(screen, area);
    let row = rows.iter().find_map(|row| {
        let row = row.strip_prefix(" Row ")?;
        row.split(' ').next()?.parse().ok()
    });
    if rows.iter().any(|row| row.starts_with("─ Wireless")) {
        0
    } else {
        row.unwrap_or(usize::MAX)
    }
}

/// E03-REQ-122.12: each key scrolls, with how many lines are before and after.
#[test]
fn it_scrolls_with_its_marks() {
    every(|case| {
        // (one row a line, also where two would fit)
        let area = Rect {
            width: 60,
            height: 15,
            ..alone((60, 18))
        };
        let mut sheet = Sheet::new(many(40));
        let marks = |screen: &Drawn| {
            let (top, bottom) = (area.y, area.bottom() - 1);
            let number = |y: u16| {
                let row = screen.span(area.x, y, area.width - 2);
                let row = row.trim().to_owned();
                (row.starts_with('↑') || row.starts_with('↓')).then_some(row)
            };
            (number(top), number(bottom))
        };
        let before = |n: usize| {
            Some(spoken(
                case,
                &format!("↑ {n} lines before"),
                &format!("↑ {n} líneas antes"),
            ))
        };
        let after = |n: usize| {
            Some(spoken(
                case,
                &format!("↓ {n} more lines"),
                &format!("↓ {n} líneas más"),
            ))
        };
        let screen = shown(case, area, &sheet);
        assert_eq!(
            (first(&screen, area), marks(&screen)),
            (0, (None, after(27)))
        );
        assert_eq!(screen.cursor, Some(Position::new(area.x + 1, area.y)));
        let column = |screen: &Drawn| -> String {
            (area.top()..area.bottom())
                .map(|y| screen.cell(area.right() - 1, y).symbol().to_owned())
                .collect()
        };
        assert!(column(&screen).starts_with("█") && column(&screen).ends_with("░"));

        // (41 lines: 13 in sight between both marks, and 14 at each end. From line 1 nothing else would be
        // in sight than from 0, so no key stops there)
        for (code, line, above, below) in [
            (KeyCode::Down, 2, before(2), after(26)),
            (KeyCode::Down, 3, before(3), after(25)),
            (KeyCode::Up, 2, before(2), after(26)),
            (KeyCode::Up, 0, None, after(27)),
            (KeyCode::Up, 0, None, after(27)),
            (KeyCode::PageDown, 14, before(14), after(14)),
            (KeyCode::PageUp, 0, None, after(27)),
            (KeyCode::End, 27, before(27), None),
            (KeyCode::Down, 27, before(27), None),
            (KeyCode::PageDown, 27, before(27), None),
            (KeyCode::PageUp, 14, before(14), after(14)),
            (KeyCode::Home, 0, None, after(27)),
        ] {
            assert_eq!(sheet.key(&key(code)), Answer::Going);
            let screen = shown(case, area, &sheet);
            assert_eq!(first(&screen, area), line, "{code}");
            assert_eq!(marks(&screen), (above, below), "{code}");
        }
        assert!(sheet.key(&key(KeyCode::End)) == Answer::Going);
        let screen = shown(case, area, &sheet);
        assert!(column(&screen).starts_with("░") && column(&screen).ends_with("█"));
        assert!(rows(&screen, area).last().unwrap().starts_with(" Row 40 "));

        let scrolls = spoken(case, "↑↓ scroll   Esc back", "↑↓ bajar   Esc volver");
        assert_eq!(said(&sheet.hints()), scrolls);
        for code in [KeyCode::Esc, KeyCode::Left] {
            assert_eq!(sheet.key(&key(code)), Answer::Cancelled);
        }
        for event in [letter('x'), key(KeyCode::Enter)] {
            assert_eq!(sheet.key(&event), Answer::Ignored);
        }
        assert_eq!(sheet.offset(), 27);
    });
}

/// E03-REQ-122.12: page by page, from the top to the end and from the end to the top, every line is in
/// sight, however many there are.
#[test]
fn no_page_skips_a_line() {
    let _turn = speaking("en");
    let area = Rect::new(0, 0, 60, 15);
    let seen = |sheet: &Sheet| -> Vec<usize> {
        let screen = drawn((60, 18), DARK, |_, buf, look| sheet.draw(area, buf, look));
        let row = |row: &String| -> Option<usize> {
            let row = row.strip_prefix(" Row ")?;
            row.split(' ').next()?.parse().ok()
        };
        rows(&screen, area).iter().filter_map(row).collect()
    };
    for count in 15..60 {
        for (starts, code) in [
            (KeyCode::Home, KeyCode::PageDown),
            (KeyCode::End, KeyCode::PageUp),
        ] {
            let mut sheet = Sheet::new(many(count));
            let mut all = seen(&sheet);
            assert!(!all.is_empty());
            sheet.key(&key(starts));
            all = seen(&sheet);
            loop {
                let before = sheet.offset();
                sheet.key(&key(code));
                if sheet.offset() == before {
                    break;
                }
                assert_ne!(sheet.offset(), 1, "{count}");
                all.extend(seen(&sheet));
            }
            all.sort_unstable();
            all.dedup();
            assert_eq!(all, (1..=count).collect::<Vec<_>>(), "{count}, {code}");
        }
    }
}

/// E03-REQ-122.13: other rows leave the same first line in sight, or the last page; and where all of them
/// fit there is no mark, nor key that scrolls.
#[test]
fn other_rows_keep_the_scroll() {
    let _turn = speaking("en");
    let case = Case {
        size: (60, 18),
        language: "en",
        look: DARK,
    };
    let area = content(case.size);
    let mut sheet = Sheet::new(many(40));
    shown(&case, area, &sheet);
    for _ in 0..4 {
        sheet.key(&key(KeyCode::Down)); // (to the third line, and then one by one)
    }
    for (count, line) in [(40, 5), (30, 5), (60, 5)] {
        sheet.set_groups(many(count));
        assert_eq!(first(&shown(&case, area, &sheet), area), line, "{count}");
    }
    // (fewer than the scroll: the last page, and from there one line up; and again as they were)
    let shorter = usize::from(area.height) + 1;
    sheet.set_groups(many(shorter));
    let screen = shown(&case, area, &sheet);
    let last = shorter + 1 - (usize::from(area.height) - 1);
    assert_eq!(first(&screen, area), last);
    let row = format!(" Row {shorter} ");
    assert!(rows(&screen, area).last().unwrap().starts_with(&row));
    sheet.set_groups(many(40));
    assert_eq!(first(&shown(&case, area, &sheet), area), 5);
    sheet.set_groups(many(shorter));
    shown(&case, area, &sheet);
    sheet.key(&key(KeyCode::Up));
    assert_eq!(first(&shown(&case, area, &sheet), area), last - 1);

    for size in SIZES {
        let area = content(size);
        for count in [usize::from(area.height) - 1, 1] {
            let sheet = Sheet::new(many(count));
            let screen = drawn(size, DARK, |_, buf, look| sheet.draw(area, buf, look));
            let rows = rows(&screen, area).concat();
            assert!(!rows.contains(['↑', '↓', '█', '░']), "{rows}");
            assert_eq!(said(&sheet.hints()), "Esc back");
        }
    }
}

/// A side with that signal, and what is under it.
fn side(name: &str, value: &str, color: Token) -> Figure {
    Figure {
        name: name.to_owned(),
        value: value.to_owned(),
        full: Some(50),
        color,
        first: Some("best -57 dBm".to_owned()),
        then: Some("chains 0 / 1: -59 dBm / -62 dBm (difference 3 dB)".to_owned()),
    }
}

fn sides(of: Vec<Figure>) -> Sheet {
    Sheet::new(vec![group("Link", vec![Row::alone(Value::Figures(of))])])
}

/// E03-REQ-126.9, 126.11, 126.24: the figures of the system's picture 10, which has them so at 98×30, each under
/// its name.
#[test]
fn the_figures_of_the_picture() {
    let _turn = speaking("en");
    let picture = "
              ████████████  ████████████                        ████████████  ████████████
              ████████████  ████████████                        ████████████  ████████████
              ████          ████    ████                        ████          ████    ████
              ████          ████    ████                        ████          ████    ████
    ████████  ████████████  ████████████              ████████  ████████████  ████    ████
    ████████  ████████████  ████████████              ████████  ████████████  ████    ████
                      ████  ████    ████                        ████    ████  ████    ████
                      ████  ████    ████                        ████    ████  ████    ████
              ████████████  ████████████                        ████████████  ████████████
              ████████████  ████████████ dBm                    ████████████  ████████████ dBm";
    let picture: Vec<&str> = picture.lines().skip(1).collect();
    let area = alone((98, 30));
    let sheet = sides(vec![
        side("LOCAL", "-58 dBm", Token::Ok),
        side("REMOTA", "-60 dBm", Token::Warn),
    ]);
    let screen = drawn((98, 30), DARK, |_, buf, look| sheet.draw(area, buf, look));
    let rows = rows(&screen, area);
    let names = format!("─ LOCAL {}    ─ REMOTA {}", "─".repeat(38), "─".repeat(37));
    assert_eq!(rows[2], names);
    assert_eq!(rows[4..14], picture, "{rows:#?}");
    assert_eq!(rows[15].matches('█').count(), 46);
    let half = format!("{}{}", "█".repeat(23), "░".repeat(23));
    assert_eq!(rows[15], format!("{half}    {half}"));
    assert_eq!(rows[16], format!(" {:<49} best -57 dBm", "best -57 dBm"));
    // (each side in its own color, but for its chains)
    let top = area.y;
    for (x, token) in [(area.x + 1, Token::Ok), (area.x + 51, Token::Warn)] {
        assert!(screen.is((x + 13, top + 4), token, Token::Surface));
        assert!(screen.is((x, top + 15), token, Token::Surface));
        assert!(screen.is((x, top + 16), token, Token::Surface));
        assert!(screen.is((x, top + 17), Token::Ink, Token::Surface));
    }
}

/// E03-REQ-126.11: the ten digits and the minus, in the shapes of the ticket's table.
#[test]
fn the_shape_of_each_digit() {
    let _turn = speaking("en");
    let table = [
        "███    █  ███  ███  █ █  ███  ███  ███  ███  ███",
        "█ █    █    █    █  █ █  █    █      █  █ █  █ █",
        "█ █    █  ███  ███  ███  ███  ███    █  ███  ███",
        "█ █    █  █      █    █    █  █ █    █  █ █    █",
        "███    █  ███  ███    █  ███  ███    █  ███  ███",
    ];
    let area = Rect::new(0, 0, 60, 25);
    for digit in 0..10_u16 {
        let sheet = sides(vec![side(
            "Local",
            &format!("-{digit}{digit} dBm"),
            Token::Ink,
        )]);
        let screen = drawn((60, 25), DARK, |_, buf, look| sheet.draw(area, buf, look));
        // (40 columns, that end 2 before the side does)
        let from = 60 - 2 - 40;
        for y in 0..10 {
            let row = table[usize::from(y / 2)]
                .chars()
                .skip(5 * usize::from(digit));
            let pixels: Vec<char> = row.chain([' '; 3]).take(3).collect();
            for x in 0..12 {
                for start in [10, 24] {
                    let cell = screen.cell(from + start + x, 4 + y).symbol();
                    let pixel = pixels[usize::from(x / 4)].to_string();
                    assert_eq!(cell, pixel, "{digit}: {x}, {y}");
                }
            }
            let minus = screen.span(from, 4 + y, 10);
            let expected = if y / 2 == 2 {
                "████████  "
            } else {
                "          "
            };
            assert_eq!(minus, expected);
        }
        assert_eq!(screen.span(from + 36, 13, 4), " dBm");
    }
}

/// E03-REQ-126.9, 126.10, 126.20, 126.23: the figures are as big with what is said over them, and where they
/// scroll they leave the scroll mark its columns; what does not fit its side goes on in the next line.
#[test]
fn the_figures_and_their_room() {
    let _turn = speaking("en");
    let is_big = |rows: &[String]| rows[2].starts_with("─ Local ──");
    let both = || {
        vec![
            side("Local", "-58 dBm", Token::Ok),
            side("Remote", "-9 dBm", Token::Ok),
        ]
    };
    let silent = || Said {
        text: Some("No answer for 3 s. Still trying.".to_owned()),
        ..Said::default()
    };
    for (across, height, big) in [(84, 25, true), (83, 25, false), (84, 24, false)] {
        let area = Rect::new(0, 0, across, height);
        for said in [Said::default(), silent()] {
            let (mut sheet, over) = (sides(both()), said.text.is_some());
            sheet.said = said;
            let screen = drawn((across, height), DARK, |_, buf, look| {
                sheet.draw(area, buf, look)
            });
            let rows = rows(&screen, area);
            let rows = &rows[if over { 2 } else { 0 }..];
            assert_eq!(is_big(rows), big, "{across}×{height}: {rows:#?}");
            let meter = if big { &rows[15] } else { &rows[1] };
            assert_eq!(width(meter), usize::from(across), "{rows:#?}");
            let text: String = rows.concat().split_whitespace().collect();
            let chains = "chains 0 / 1: -59 dBm / -62 dBm (difference 3 dB)";
            if big {
                // (on two lines, each in the columns of its side)
                let its = |from| -> String {
                    let part = |row: &String| row.chars().skip(from).take(40).collect::<String>();
                    rows[17..19].iter().map(part).collect::<String>()
                };
                let bare = |text: &str| text.split_whitespace().collect::<String>();
                assert_eq!(
                    [bare(&its(0)), bare(&its(44))],
                    [bare(chains), bare(chains)]
                );
            } else {
                assert_eq!(text.matches("(difference3dB)").count(), 2);
            }
        }
    }
    // With more under them than fits, two columns less, for the mark.
    let mut sheet = sides(both());
    let mut groups = sheet.groups().to_vec();
    groups.push(group(
        "",
        vec![Row::alone(Value::Says("word ".repeat(120)))],
    ));
    sheet.set_groups(groups);
    let area = Rect::new(0, 0, 98, 26);
    let screen = drawn((98, 26), DARK, |_, buf, look| sheet.draw(area, buf, look));
    let rows = rows(&screen, area);
    assert!(is_big(&rows) && rows[15].chars().count() == 98);
    assert_eq!(screen.span(95, 15, 3), "░ █");
    assert!(rows[25].contains("more lines"));
}

/// E03-REQ-126.9, 126.20, 126.23: where both sides have just the columns of their figures, those of the scroll mark
/// are taken from between them: big, and in the same columns, with a line more or less, and with what is said over
/// them; and what is under the last side is whole, before the mark.
#[test]
fn big_figures_leave_room_for_the_mark() {
    let _turn = speaking("en");
    for (across, apart) in [(84, 2), (85, 3)] {
        let area = Rect::new(0, 0, across, 25);
        let mut all = Vec::new();
        for (total, over) in [(24, false), (24, true), (25, false), (25, true)] {
            let both = vec![
                side("Local", "-58 dBm", Token::Ok),
                side("Remote", "-60 dBm", Token::Ok),
            ];
            // (19 lines with the heading, and an empty one)
            let rest = (20..total).map(|n| Row::alone(Value::Says(format!("Row {n}"))));
            let mut groups = sides(both).groups().to_vec();
            groups.push(group("", rest.collect()));
            let mut sheet = Sheet::new(groups);
            if over {
                sheet.said.text = Some("No answer for 3 s. Still trying.".to_owned());
            }
            let screen = drawn((across, 25), DARK, |_, buf, look| {
                sheet.draw(area, buf, look)
            });
            let top = if over { 2 } else { 0 };
            let mark = screen.cell(across - 1, 24).symbol() != " ";
            assert_eq!(mark, over, "{total}");
            for y in top + 1..25 {
                assert_eq!(screen.cell(across - 2, y).symbol(), " ");
                assert_eq!(screen.cell(across - 1, y).symbol() != " ", mark);
            }
            let figures: Vec<String> = (top + 1..top + 19)
                .map(|y| screen.span(0, y, across - 2))
                .collect();
            assert!(figures[1].starts_with("─ Local ──"), "{figures:#?}");
            let side = "█".repeat(20) + &"░".repeat(20);
            assert_eq!(figures[14], format!("{side}{}{side}", " ".repeat(apart)));
            let last = figures[15..].iter();
            let last: String = last.flat_map(|row| row.chars().skip(40 + apart)).collect();
            let bare = |text: &str| text.split_whitespace().collect::<String>();
            let under = "best -57 dBm chains 0 / 1: -59 dBm / -62 dBm (difference 3 dB)";
            assert_eq!(bare(&last), bare(under));
            all.push(figures);
        }
        assert!(all.iter().all(|figures| *figures == all[0]), "{all:#?}");
    }
}
