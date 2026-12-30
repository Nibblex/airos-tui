//! The widgets that stand in the content (E03-REQ-78 to 78.22): a heading, a list and its rows, the
//! help line, the scroll mark, a meter, the keys row, tabs and a page. Each at 98×30, 80×22 and
//! 60×18, in English and Spanish, with every look; `screens::drawn` checks every drawing's colors
//! and symbols. The boxes are `tests/boxes.rs`'s.

mod screens;

use airos_tui::ui::heading::Heading;
use airos_tui::ui::keys;
use airos_tui::ui::list::columns::Column;
use airos_tui::ui::list::{Body, LABEL, List, Row};
use airos_tui::ui::meter::Meter;
use airos_tui::ui::page::Page;
use airos_tui::ui::scroll::{self, Window};
use airos_tui::ui::still::Still;
use airos_tui::ui::tabs::Tabs;
use airos_tui::ui::text::{Narrow, Parts, width, wrap};
use airos_tui::ui::theme::Token;
use airos_tui::ui::widget::{Answer, Draw as _, ESC, Hint, columns, enter};
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Position, Rect};
use screens::{DARK, Drawn, content, drawn, every, key, letter, said, speaking, spoken};

/// The symbols down column `x`, from row `top` to `bottom`.
fn down(screen: &Drawn, x: u16, rows: std::ops::Range<u16>) -> Vec<String> {
    rows.map(|y| screen.cell(x, y).symbol().to_owned())
        .collect()
}

/// `↓ {count} more lines`, as the case speaks.
fn more(count: usize) -> String {
    let count = count.to_string();
    tr("↓ {count} more lines", &[("count", Arg::Str(&count))])
}

/// E03-REQ-78.3, E03-REQ-78.5: `─ Title ───` to the content's width, the title in
/// `{colors.accent}` and the rule in `{colors.line}`; a title wider than its place is cut.
#[test]
fn a_heading_is_its_title_in_a_rule() {
    every(|case| {
        let area = content(case.size);
        let heading = Heading::new("Inalámbrico");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            heading.draw(area, buf, look)
        });
        let rule = "─".repeat(usize::from(area.width) - 14);
        let row = screen.span(area.x, area.y, area.width);
        assert_eq!(row, format!("─ Inalámbrico {rule}"));
        assert!(screen.is((area.x, area.y), Token::Line, Token::Surface));
        assert!(screen.is((area.x + 2, area.y), Token::Accent, Token::Surface));
        assert!(screen.is((area.right() - 1, area.y), Token::Line, Token::Surface));
        let long = Heading::new("x".repeat(200));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            long.draw(area, buf, look)
        });
        let row = screen.span(area.x, area.y, area.width);
        assert!(row.starts_with("─ x") && row.ends_with("x… ─"), "{row}");
    });
}

/// Picture 3's rows, with one whose value does not fit.
fn wireless() -> List {
    let antenna = format!("Built in - 16 dBi {}", "y".repeat(100));
    List::new(vec![
        Row::new(["Radio (WLAN0)", "activado"]),
        Row::new(["Modo", "Punto de acceso PtMP"]),
        Row::new(["SSID", "South-Tower"])
            .mark("*")
            .help("El nombre de la red."),
        Row::new(["Lista de frecuencias", "desactivada"]),
        Row::new(["Antena", antenna.as_str()]),
    ])
}

/// E03-REQ-78.3, E03-REQ-78.7, E03-REQ-78.8, E03-REQ-78.21: a row on one line, its mark, its
/// label and its value; the values in one column; a long value cut with `…` in the list's last
/// column; the focused row in `{components.row-focused}`, with the cursor on its text.
#[test]
fn a_list_has_its_values_in_one_column() {
    every(|case| {
        let area = content(case.size);
        let list = wireless();
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        let text = area.x + 3;
        // ("Lista de frecuencias" takes 20 columns, and 2 after it: `{spacing.label}`)
        let values = text + columns(LABEL);
        for (row, y) in list.rows().iter().zip(area.y..) {
            let (label, value) = (&row.cells[0], &row.cells[1]);
            assert_eq!(screen.span(text, y, columns(width(label))), *label);
            assert_eq!(
                screen.span(values, y, 8),
                value.chars().take(8).collect::<String>()
            );
        }
        let last = area.right() - 1;
        assert_eq!(screen.cell(last, area.y + 4).symbol(), "…");
        assert_eq!(screen.span(area.x, area.y + 2, 3), " * ");
        assert!(screen.is((area.x, area.y), Token::OnAccent, Token::Accent));
        assert!(screen.is((last, area.y), Token::OnAccent, Token::Accent));
        assert!(screen.is((area.x, area.y + 1), Token::Ink, Token::Surface));
        assert_eq!(screen.cursor, Some(Position::new(text, area.y)));
        assert_eq!(screen.rows()[usize::from(area.y + 5)], "");
    });
}

/// E03-REQ-78.7, E03-REQ-78.8: the labels take what the longest needs, from 22 columns to half of
/// the row, and a longer label is cut with `…`.
#[test]
fn the_labels_take_from_22_columns_to_half_the_row() {
    every(|case| {
        let area = content(case.size);
        let text = usize::from(area.width - 3);
        let longer = "l".repeat(60);
        let labels = [
            ("IP", LABEL),
            ("Duración de la trama larga", 28.min(text / 2)),
            (longer.as_str(), text / 2),
        ];
        for (label, column) in labels {
            let list = List::new(vec![
                Row::new([label, "valor"]),
                Row::new(["Red", "Puente"]),
            ]);
            assert_eq!(list.widths(text)[0], column, "{label}");
            let screen = drawn(case.size, case.look, |_, buf, look| {
                list.draw(area, buf, look)
            });
            let x = area.x + 3 + columns(column);
            assert_eq!(screen.span(x, area.y, 5), "valor");
            assert_eq!(screen.span(x, area.y + 1, 6), "Puente");
            if width(label) > column - 2 {
                assert_eq!(screen.span(x - 3, area.y, 3), "…  ");
            }
        }
    });
}

/// E03-REQ-78.11: a list with columns has a heading row in `{colors.muted}`, each column as wide as
/// it needs, and the last one the rest.
#[test]
fn a_list_with_columns_has_a_muted_heading_row() {
    every(|case| {
        let area = content(case.size);
        let rows = vec![
            Row::new([
                "AP-North-Tower",
                "192.168.1.20",
                "LiteBeam 5AC · AP · airOS 8.7.19",
            ]),
            Row::new(["ubnt", "192.168.1.35", "NanoStation M5"]),
        ];
        let list = List::new(rows).with_columns(["Equipo", "Dirección", "Modelo"]);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        let x = area.x + 3;
        assert_eq!(screen.span(x, area.y, 6), "Equipo");
        assert_eq!(screen.span(x + 16, area.y, 9), "Dirección");
        assert_eq!(screen.span(x + 30, area.y, 6), "Modelo");
        assert!(screen.is((x, area.y), Token::Muted, Token::Surface));
        assert_eq!(screen.span(x, area.y + 1, 14), "AP-North-Tower");
        assert_eq!(screen.span(x + 16, area.y + 2, 12), "192.168.1.35");
        assert_eq!(screen.span(x + 30, area.y + 2, 14), "NanoStation M5");
        assert!(screen.is((x, area.y + 1), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(x, area.y + 1)));
    });
}

/// The columns that story 13's list has, which the survey's is to have too (story 15).
fn titles() -> [Column; 5] {
    [
        Column::new("Name").is_cut(16),
        Column::new("MAC"),
        Column::new("Signal"),
        Column::new("Capacity ↓").at_the_end(),
        Column::new("IP").goes(),
    ]
}

const MAC: &str = "02:00:00:00:00:02";

/// Stations with those names, one of each two with that IP and the other one with none; and a last row
/// of its own.
fn stations(names: &[&str], ip: &str) -> List {
    let rows = names.iter().enumerate().map(|(i, name)| {
        let capacity = if i % 2 == 0 { "153.90 Mbps" } else { "0 bps" };
        let ip = if i % 2 == 0 { ip } else { "-" };
        Row::new([name, MAC, "-58 dBm", capacity, ip])
    });
    let again = Row::new(["Read them again, however long that row's text may be"]);
    let rows = rows.chain([again.enter("read").apart()]);
    List::new(rows.collect()).with_columns(titles())
}

/// E03-REQ-123.20: the cells of a column that ends together end where its widest one does, its title too,
/// and the others start together.
#[test]
fn a_column_whose_cells_end_together() {
    every(|case| {
        let area = content(case.size);
        let list = stations(&["Tower", "Shed"], "10.1.0.2");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        let rows: Vec<String> = (area.y..area.y + 6)
            .map(|y| {
                screen
                    .span(area.x + 3, y, area.width - 3)
                    .trim_end()
                    .to_owned()
            })
            .collect();
        assert_eq!(
            rows[0],
            "Name   MAC                Signal    Capacity ↓  IP"
        );
        assert_eq!(
            rows[1],
            format!("Tower  {MAC}  -58 dBm  153.90 Mbps  10.1.0.2")
        );
        assert_eq!(rows[2], format!("Shed   {MAC}  -58 dBm        0 bps  -"));
    });
}

/// E03-REQ-140 to 140.5: where the names do not fit, the column that goes does so once theirs would have
/// fewer than 16 columns, from every row and from the heading row; and only then they are cut below what
/// they need. The others are whole, and the help line has what a row lost.
#[test]
fn a_column_goes_and_then_another_is_cut() {
    let mut seen = [0; 4];
    let wide = "塔".repeat(16);
    let names: Vec<String> = [5, 15, 16, 17, 25, 64].map(|n| "n".repeat(n)).into();
    let names = names.iter().map(String::as_str).chain([wide.as_str()]);
    let _turn = speaking("en");
    for name in names {
        for ip in ["10.1.0.2", "192.168.1.2", "192.168.100.200"] {
            for (across, height) in (52..=98).flat_map(|across| [(across, 12), (across, 7)]) {
                let area = Rect::new(0, 0, across, height);
                let others = [name, name, name, name, "short"];
                let list = stations(if height == 7 { &others } else { &others[2..] }, ip);
                let scrolls = height == 7;
                let text = usize::from(across) - 3 - if scrolls { 2 } else { 0 };
                // (its columns, each with 2 after it: the MAC, the signal, the capacity and the IP)
                let without = text - (2 + 17 + 2 + 7 + 2 + 11);
                let with = without.saturating_sub(2 + ip.len());
                let (has_ip, room) = match width(name) {
                    needs if needs <= with => (true, needs),
                    _ if with >= 16 => (true, with),
                    needs => (false, needs.min(without)),
                };
                seen[usize::from(has_ip) * 2 + usize::from(room < width(name))] += 1;
                let mut buf = ratatui::buffer::Buffer::empty(area);
                let _ = list.draw(area, &mut buf, &DARK);
                let screen = Drawn {
                    buffer: buf,
                    cursor: None,
                    look: DARK,
                };
                let what = format!("{name}, {ip}, {across}: {:#?}", screen.rows());
                assert_eq!(screen.has("░"), scrolls, "{what}");
                assert_eq!(screen.row(0).contains("IP"), has_ip, "{what}");
                assert_eq!(screen.row(1).contains(ip), has_ip, "{what}");
                let mac = screen.find(MAC).expect(&what);
                assert_eq!(usize::from(mac.0), 3 + room.max(5) + 2, "{what}");
                let rest = screen.span(mac.0, 1, 39);
                assert_eq!(rest, format!("{MAC}  -58 dBm  153.90 Mbps"), "{what}");
                let cut = room < width(name);
                assert_eq!(screen.row(1).contains('…'), cut, "{what}");
                assert!(!cut || room >= 16 || !has_ip, "{what}");
                // (its five values, whole: E03-REQ-140.5)
                let whole = format!("{name} · {MAC} · -58 dBm · 153.90 Mbps · {ip}");
                let help = if cut || !has_ip { whole } else { String::new() };
                assert_eq!(list.help_text(text), help, "{what}");
            }
        }
    }
    // (with the column there and without it, each with whole names and with cut ones)
    assert!(seen.iter().all(|seen| *seen > 20), "{seen:?}");
}

/// E03-REQ-123.20, 140.3: of two columns that go, the last one is the first to do so, and the other one
/// only if the name still has fewer than its columns; and a last column whose cells end together has what
/// it needs, and not the rest of the row.
#[test]
fn two_columns_that_go_and_one_that_ends() {
    let titles = [
        Column::new("Name").is_cut(16),
        Column::new("One").goes(),
        Column::new("Two").goes(),
    ];
    let row = Row::new([&*"n".repeat(20), "1111", "2222"]);
    let list = List::new(vec![row]).with_columns(titles);
    for (text, has) in [
        (32, [true, true, true]),
        (28, [true, true, true]),
        (27, [true, true, false]),
        (22, [true, true, false]),
        (21, [true, false, false]),
    ] {
        let widths = list.widths(text);
        let there: Vec<bool> = widths.iter().map(|columns| *columns > 0).collect();
        assert_eq!(there, has, "{text}: {widths:?}");
    }
    let rows = [["a", "5"], ["b", "1200"]].map(Row::new);
    let list = List::new(rows.into())
        .with_columns([Column::new("Name"), Column::new("Size").at_the_end()]);
    assert_eq!(list.widths(40), [6, 4]);
}

/// E03-REQ-123.10: a row of one cell has the whole row, among columns too, and an empty row before it if it
/// is apart; and with no other row there is no heading row.
#[test]
fn a_last_row_apart_among_columns() {
    every(|case| {
        let area = content(case.size);
        let last = "Read them again, however long that row's text may be";
        let mut list = stations(&["Tower", "Shed"], "10.1.0.2");
        for (key_, focus) in [(KeyCode::Home, 0), (KeyCode::End, 2)] {
            list.key(&key(key_));
            assert_eq!(list.focus(), focus);
            let screen = drawn(case.size, case.look, |_, buf, look| {
                list.draw(area, buf, look)
            });
            let y = area.y + 4;
            assert_eq!(screen.span(area.x, y - 1, area.width).trim(), "");
            assert_eq!(screen.span(area.x + 3, y, columns(width(last))), last);
            let ink = [
                (Token::Ink, Token::Surface),
                (Token::OnAccent, Token::Accent),
            ];
            let (fg, bg) = ink[usize::from(focus == 2)];
            for x in [area.x, area.right() - 1] {
                assert!(screen.is((x, y), fg, bg));
            }
        }
        assert_eq!(said(&list.hints()), {
            let back = spoken(case, "Esc back", "Esc volver");
            let choose = spoken(case, "choose", "elegir");
            format!("↑↓ {choose}   {} read   {back}", enter())
        });
        assert_eq!(list.key(&key(KeyCode::Enter)), Answer::Given(2));
        // Alone.
        let list = stations(&[], "");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        assert_eq!(screen.span(area.x + 3, area.y, columns(width(last))), last);
        assert!(!screen.has("MAC"));
        // (cut where it does not fit, and whole in the help line)
        let narrow = usize::from(area.width).min(30);
        assert_eq!(list.help_text(narrow), last);
        assert_eq!(list.help_text(60), "");
    });
}

/// E03-REQ-123.9, 123.13: a heading and a text stay over the rows, with the heading row, as they scroll; and
/// another heading takes the first one's place and keeps the rest.
#[test]
fn what_stays_over_a_list() {
    every(|case| {
        let content = content(case.size);
        let names: Vec<String> = (1..=30).map(|n| format!("station-{n:02}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let text = "30 station(s) connected, which is a sentence that may take more than one line.";
        let title = |age: &str| {
            Parts::new([
                ("Stations".to_owned(), Narrow::IsCut),
                (format!(" · {age}"), Narrow::Stays),
            ])
        };
        let lines = wrap(text, usize::from(content.width) - 2);
        for height in [content.height, 9] {
            let area = Rect { height, ..content };
            let list = stations(&names, "10.1.0.2");
            let mut list = list.under(title("0 s ago"), text);
            assert!(!list.set_over(title("0 s ago")));
            assert!(list.set_over(title("59 s ago")));
            for focus in [0, 14, 29, 30] {
                list.set_focus(focus);
                let screen = drawn(case.size, case.look, |_, buf, look| {
                    list.draw(area, buf, look)
                });
                let row = |y: u16| {
                    let row = screen.span(area.x, area.y + y, area.width);
                    row.trim_end().to_owned()
                };
                assert!(row(0).starts_with("─ Stations · 59 s ago ──"), "{}", row(0));
                for (line, y) in lines.iter().zip(1..) {
                    assert_eq!(row(y), format!(" {line}"));
                }
                let after = columns(lines.len()) + 1;
                assert_eq!(row(after), "");
                assert!(row(after + 1).starts_with("   Name        MAC"));
                let muted = (area.x + 3, area.y + after + 1);
                assert!(screen.is(muted, Token::Muted, Token::Surface));
                assert!(screen.is((area.x + 1, area.y + 1), Token::Ink, Token::Surface));
                let at = screen.cursor.unwrap();
                assert!(at.y > area.y + after + 1 && at.y < area.bottom());
                let its = names.get(focus).copied().unwrap_or("Read them ");
                assert_eq!(screen.span(at.x, at.y, 10), its);
                assert!(screen.has("░"));
            }
            // (PgUp goes over the rows that are in sight, and not over those above them)
            list.key(&key(KeyCode::Home));
            drawn(case.size, case.look, |_, buf, look| {
                list.draw(area, buf, look)
            });
            list.key(&key(KeyCode::PageDown));
            let page = usize::from(height) - lines.len() - 4;
            assert_eq!(list.focus(), page, "{case:?}");
        }
        // Where there is no room for a row, nothing is drawn.
        let area = Rect {
            height: columns(lines.len()) + 3,
            ..content
        };
        let list = stations(&names, "10.1.0.2").under(title("0 s ago"), text);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        assert!(screen.cursor.is_none() && !screen.has("Stations"));
        // A help line that would take every row leaves them, and the row with the focus.
        let list = stations(&[&"n".repeat(3000)], "10.1.0.2").under(title("0 s ago"), text);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw_with_help(content, buf, look)
        });
        let at = screen.cursor.unwrap();
        assert_eq!(screen.span(at.x, at.y, 5), "nnnnn");
        assert!(screen.has("─ Stations · 0 s ago ──") && screen.has("Capacity ↓"));
    });
}

/// The list before connecting, as `ui` has it: a group with two cells in each row, and one with a cell.
fn grouped(devices: usize) -> List {
    let device = |i| Row::new([format!("10.1.0.{i}"), "ubnt".to_owned()]).enter("connect");
    let others = [
        "Another address…",
        "Program: colors, panel, help and version",
    ];
    List::grouped([
        ("Recent".to_owned(), (1..=devices).map(device).collect()),
        ("Nothing".to_owned(), Vec::new()),
        (
            "Other ways".to_owned(),
            vec![Row::new([others[0]]), Row::new([others[1]]).enter("")],
        ),
    ])
}

/// E03-REQ-99.1, 141.1: each group under its heading, an empty row between two, and none for a group with
/// no row; the focus goes through the rows alone.
#[test]
fn a_list_in_groups() {
    every(|case| {
        let area = content(case.size);
        let mut list = grouped(2);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        let rows: Vec<String> = (area.y..area.y + 9)
            .map(|y| screen.span(area.x, y, area.width).trim_end().to_owned())
            .collect();
        assert!(rows[0].starts_with("─ Recent ──"), "{rows:#?}");
        // (the labels of a group of one cell do not widen the column of the others)
        assert_eq!(rows[1], format!("   {:22}ubnt", "10.1.0.1"));
        assert_eq!(rows[2], format!("   {:22}ubnt", "10.1.0.2"));
        assert_eq!(rows[3], "");
        assert!(rows[4].starts_with("─ Other ways ──"), "{rows:#?}");
        assert_eq!(rows[5], "   Another address…");
        assert_eq!(rows[6], "   Program: colors, panel, help and version");
        assert_eq!(rows[7], "");
        let (x, end) = (area.x, area.right() - 1);
        assert!(screen.is((x + 2, area.y), Token::Accent, Token::Surface));
        assert!(screen.is((end, area.y + 1), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(x + 3, area.y + 1)));

        for (row, does) in [(1, "connect"), (2, "open"), (3, ""), (3, "")] {
            assert_eq!(list.key(&key(KeyCode::Down)), Answer::Going);
            assert_eq!(list.focus(), row);
            let hints = list.hints();
            let hint = hints.iter().find(|hint| hint.key == enter());
            let open = spoken(case, "open", "abrir");
            let does = if does == "open" { open.as_str() } else { does };
            assert_eq!(hint.map_or("", |hint| hint.does.as_str()), does);
        }
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        assert_eq!(screen.cursor, Some(Position::new(x + 3, area.y + 6)));
        assert_eq!(list.key(&key(KeyCode::Enter)), Answer::Given(3));
        list.back = "exit".to_owned();
        assert_eq!(
            list.hints().last(),
            Some(&Hint::new(ESC, "exit".to_owned()))
        );

        // One with no device starts in the other group.
        let list = grouped(0);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        assert!(screen.span(x, area.y, 13).starts_with("─ Other ways "));
        assert_eq!(screen.cursor, Some(Position::new(x + 3, area.y + 1)));
    });
}

/// E03-REQ-78.12: groups that do not fit scroll with the focus, and the first row of a group comes with its
/// heading.
#[test]
fn a_long_list_in_groups_scrolls() {
    every(|case| {
        let area = Rect {
            height: 8,
            ..content(case.size)
        };
        let mut list = grouped(10);
        let shows = |list: &List| {
            let screen = drawn(case.size, case.look, |_, buf, look| {
                list.draw(area, buf, look)
            });
            let row = |y| screen.span(area.x, y, area.width - 2).trim().to_owned();
            let rows: Vec<String> = (area.y..area.bottom()).map(row).collect();
            let at = screen.cursor.unwrap();
            let focused = screen.span(at.x, at.y, 12).trim().to_owned();
            (rows, focused)
        };
        let (rows, focused) = shows(&list);
        assert!(rows[0].starts_with("─ Recent ") && focused.starts_with("10.1.0.1"));
        assert_eq!(rows[7], more(8)); // (15 lines, 7 in sight)
        for _ in 0..10 {
            list.key(&key(KeyCode::Down));
        }
        let (rows, focused) = shows(&list);
        assert_eq!(focused, "Another addr");
        assert!(rows[5].starts_with("─ Other ways "), "{rows:#?}");
        list.key(&key(KeyCode::Down));
        let (rows, focused) = shows(&list);
        assert_eq!((focused.as_str(), rows[7].as_str()), ("Program: col", ""));
        // (and up again, to the first heading)
        list.key(&key(KeyCode::Home));
        let (rows, focused) = shows(&list);
        assert!(rows[0].starts_with("─ Recent ") && focused.starts_with("10.1.0.1"));
    });
}

/// E03-REQ-137.7: what follows the first line of a `·` starts where its text does, whatever its words are,
/// and not where it would have no room.
#[test]
fn a_bullet_has_its_lines_under_its_text() {
    let text = "Why:\n  · the first reason;\n  · one\nA 1 · 2 b c";
    let lines = [
        "Why:",
        "  · the first",
        "    reason;",
        "  · one",
        "A 1 · 2 b c",
    ];
    assert_eq!(wrap(text, 13), lines);
    assert_eq!(
        wrap("· abcdefghijkl m", 6),
        ["·", "  abcd", "  efgh", "  ijkl", "  m"]
    );
    assert_eq!(wrap("  · ab cd", 7), ["  · ab", "cd"]);
    assert_eq!(wrap("·ab cd", 4), ["·ab", "cd"]);
}

/// E03-REQ-101.13, 140, 140.1: a text in parts loses the last one that goes, then the others, and then the
/// one that is cut; by columns, and not by characters.
#[test]
fn a_text_in_parts_loses_the_least() {
    let parts = |name: &str| {
        Parts::new([
            ("10.1.0.1 ", Narrow::Stays),
            (name, Narrow::IsCut),
            (" · M5", Narrow::Stays),
            (" · AP", Narrow::Goes),
            (" · v8", Narrow::Goes),
        ])
    };
    let its = parts("Tower");
    assert_eq!(its.whole(), "10.1.0.1 Tower · M5 · AP · v8");
    for (columns, expected) in [
        (40, "10.1.0.1 Tower · M5 · AP · v8"),
        (29, "10.1.0.1 Tower · M5 · AP · v8"),
        (28, "10.1.0.1 Tower · M5 · AP"),
        (24, "10.1.0.1 Tower · M5 · AP"),
        (23, "10.1.0.1 Tower · M5"),
        (19, "10.1.0.1 Tower · M5"),
        (18, "10.1.0.1 Tow… · M5"),
        (15, "10.1.0.1 … · M5"),
        (10, "10.1.0.1 … · M5"),
    ] {
        assert_eq!(its.fitted(columns), expected, "{columns}");
    }
    let wide = parts("塔塔塔");
    assert_eq!(wide.fitted(20), "10.1.0.1 塔塔塔 · M5");
    assert_eq!(wide.fitted(19), "10.1.0.1 塔塔… · M5");
    assert_eq!(wide.fitted(18), "10.1.0.1 塔… · M5");
}

/// Two devices, what is in the place of what was found, and other ways.
fn with_still(still: Still) -> List {
    let rows = |texts: &[&str]| Body::Rows(texts.iter().map(|text| Row::new([*text])).collect());
    List::of_groups([
        ("Recent".to_owned().into(), rows(&["one", "two"])),
        ("Found".to_owned().into(), Body::Still(still)),
        ("Other ways".to_owned().into(), rows(&["three", "four"])),
    ])
}

/// E03-REQ-137.5: a group of text, which the focus passes by: whole, or short where it does not fit with
/// what comes after it, wherever the list is.
#[test]
fn a_text_among_the_groups() {
    every(|case| {
        let content = content(case.size);
        let whole = "Nobody.\n\nIt may be:\n  · this;\n  · that.";
        // (14 lines, 10 of them from the text's heading on; a row says what is left, if some is)
        for (height, short, is_whole, scrolls) in [
            (14, Some("Nobody."), true, false),
            (11, Some("Nobody."), true, true),
            (10, Some("Nobody."), false, false),
            (9, Some("Nobody."), false, true),
            (10, None, true, true),
        ] {
            let mut list = with_still(Still::Text {
                whole: whole.to_owned(),
                short: short.map(str::to_owned),
            });
            let area = Rect { height, ..content };
            for (row, text) in ["one", "two", "three", "four"].iter().enumerate() {
                let what = format!("{height}, {short:?}, {text} in {case:?}");
                assert_eq!(list.focus(), row);
                let screen = drawn(case.size, case.look, |_, buf, look| {
                    list.draw(area, buf, look)
                });
                let at = screen.cursor.unwrap();
                assert!(screen.span(at.x, at.y, 6).starts_with(text), "{what}");
                assert_eq!(screen.has("░"), scrolls, "{what}");
                let said = screen.find("Nobody.").expect(&what);
                assert_eq!(said.0, area.x + 3);
                assert!(screen.is(said, Token::Ink, Token::Surface));
                assert_eq!(screen.has("It may be:"), is_whole, "{what}");
                if height > 10 {
                    assert!(screen.has("  · this;") && screen.has("  · that."), "{what}");
                }
                list.key(&key(KeyCode::Down));
            }
            assert_eq!(list.key(&key(KeyCode::Enter)), Answer::Given(3));
        }
    });
}

/// E03-REQ-101.7: a progress among the groups is whole in sight wherever the focus is and however many rows
/// there are; and another title or progress keeps the rest as it is, and says whether it is another one.
#[test]
fn a_progress_among_the_groups() {
    let going = |done: u64| Still::Progress {
        doing: "Asking…".to_owned(),
        done: Some((done, 4)),
        left: Some("3 s left".to_owned()),
    };
    every(|case| {
        for (before, after) in [(1, 1), (30, 1), (1, 30), (30, 30)] {
            let rows = |n: usize| Body::Rows((0..n).map(|i| Row::new([format!("r{i}")])).collect());
            let mut list = List::of_groups([
                ("Recent".to_owned().into(), rows(before)),
                ("Search".to_owned().into(), Body::Still(going(0))),
                ("Other ways".to_owned().into(), rows(after)),
            ]);
            list.focused = false;
            let area = content(case.size);
            for focus in [0, before + after - 1] {
                list.set_focus(focus);
                let screen = drawn(case.size, case.look, |_, buf, look| {
                    list.draw_with_help(area, buf, look)
                });
                let what = format!("{before}, {after}, {focus} in {case:?}");
                assert_eq!(screen.cursor, None, "{what}");
                let heading = screen.find("─ Search ─").expect(&what);
                for (row, text) in (heading.1 + 1..).zip(["Asking…", "░", "3 s left"]) {
                    let its = screen.span(area.x + 3, row, columns(width(text)));
                    assert_eq!(its, text, "{what}");
                }
                let left = (area.x + 3, heading.1 + 3);
                assert!(screen.is(left, Token::Muted, Token::Surface));
                let accent = case.look.color(Token::Accent);
                let cells = screen.buffer.content().iter();
                assert!(cells.into_iter().all(|cell| cell.bg != accent), "{what}");
            }
            assert!(!list.set_still(1, going(0)) && list.set_still(1, going(2)));
            assert!(!list.set_still(0, going(1)) && !list.set_still(3, going(1)));
            let title = |text: &str| Parts::from(text.to_owned());
            assert!(!list.set_title(1, title("Search")) && list.set_title(1, title("Again")));
            assert!(!list.set_title(3, title("None")));
            assert_eq!(list.focus(), before + after - 1);
            let screen = drawn(case.size, case.look, |_, buf, look| {
                list.draw(area, buf, look)
            });
            assert!(screen.has("─ Again ─") && screen.has("█"));
        }
    });
}

/// E03-REQ-140.2: a row in parts that does not fit is whole in the help line, before its help.
#[test]
fn the_help_line_has_a_row_in_parts_whole() {
    every(|case| {
        let area = content(case.size);
        let name = "n".repeat(70);
        let row = Row::of_parts(Parts::new([
            ("10.1.0.1 ".to_owned(), Narrow::Stays),
            (name.clone(), Narrow::IsCut),
            (" · M5".to_owned(), Narrow::Stays),
            (" · v8".to_owned(), Narrow::Goes),
        ]));
        let list = List::new(vec![row.help("Its help.")]);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw_with_help(area, buf, look)
        });
        let text: String = screen.rows().concat().split_whitespace().collect();
        let whole = format!("10.1.0.1{name}·M5·v8Itshelp.");
        let room = usize::from(area.width) - 3;
        let is_cut = room < 9 + 70 + 5 + 5;
        assert_eq!(text.contains(&whole), is_cut, "{case:?}: {text}");
        assert!(text.contains("Itshelp."));
        assert!(
            screen
                .span(area.x + 3, area.y, area.width - 3)
                .contains(" · M5")
        );
    });
}

/// E03-REQ-78.12: a list taller than its place shows its scroll mark down its last column and what
/// is left in its last row; its focused row stays in sight.
#[test]
fn a_long_list_shows_its_scroll_mark_and_what_is_left() {
    every(|case| {
        let area = content(case.size);
        let rows = (1..=40).map(|i| Row::new([format!("Fila {i}"), i.to_string()]));
        let mut list = List::new(rows.collect());
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        let shown = usize::from(area.height) - 1;
        let left = more(40 - shown);
        let bottom = area.bottom() - 1;
        assert_eq!(screen.span(area.x + 3, bottom, columns(width(&left))), left);
        assert!(screen.is((area.x + 3, bottom), Token::Muted, Token::Surface));
        let mark = down(&screen, area.right() - 1, area.y..area.bottom());
        assert_eq!(mark[0], "█");
        assert_eq!(mark[mark.len() - 1], "░");
        assert!(
            mark.iter().all(|glyph| glyph == "█" || glyph == "░"),
            "{mark:?}"
        );
        assert!(screen.is((area.right() - 1, area.y), Token::Muted, Token::Surface));
        assert!(screen.is((area.right() - 1, bottom), Token::Line, Token::Surface));

        assert_eq!(list.key(&key(KeyCode::End)), Answer::Going);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw(area, buf, look)
        });
        assert_eq!(screen.cursor, Some(Position::new(area.x + 3, bottom - 1)));
        assert_eq!(screen.span(area.x + 3, bottom - 1, 7), "Fila 40");
        assert_eq!(screen.span(area.x + 3, bottom, 3), "   ");
        assert_eq!(
            down(&screen, area.right() - 1, bottom..area.bottom()),
            ["█"]
        );
        assert_eq!(list.key(&key(KeyCode::PageUp)), Answer::Going);
        assert_eq!(list.focus(), 39 - shown);
    });
}

/// E03-REQ-78.1, E03-REQ-78.2, E03-REQ-78.22: ↑↓ moves, Enter gives the row, Esc and ← are
/// cancelled and leave its row; the keys row has only what does something.
#[test]
fn a_list_gives_the_row_chosen_or_cancelled() {
    every(|case| {
        let mut list = wireless();
        assert_eq!(list.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(list.focus(), 0);
        assert_eq!(list.key(&key(KeyCode::Down)), Answer::Going);
        assert_eq!(list.key(&key(KeyCode::Down)), Answer::Going);
        assert_eq!(list.key(&key(KeyCode::Enter)), Answer::Given(2));
        assert_eq!(list.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(list.key(&letter('x')), Answer::Ignored);
        assert_eq!(list.key(&key(KeyCode::Esc)), Answer::Cancelled);
        assert_eq!(list.key(&key(KeyCode::Left)), Answer::Cancelled);
        assert_eq!(list.focus(), 1);
        assert_eq!(list.key(&key(KeyCode::End)), Answer::Going);
        assert_eq!(list.key(&key(KeyCode::Down)), Answer::Going);
        assert_eq!(list.key(&key(KeyCode::Enter)), Answer::Given(4));
        let hints = spoken(
            case,
            "↑↓ choose   Enter open   Esc back",
            "↑↓ elegir   Intro abrir   Esc volver",
        );
        assert_eq!(said(&list.hints()), hints);
        let one = List::new(vec![Row::new(["Red", "Puente"])]);
        let hints = spoken(case, "Enter open   Esc back", "Intro abrir   Esc volver");
        assert_eq!(said(&one.hints()), hints);
        let mut none = List::new(Vec::new());
        assert_eq!(said(&none.hints()), spoken(case, "Esc back", "Esc volver"));
        assert_eq!(none.key(&key(KeyCode::Enter)), Answer::Ignored);
    });
}

/// E03-REQ-78.9, E03-REQ-78.10: under a rule, the help line has the focused row's help, and the
/// row whole first when it is cut, taking from the list the lines it needs, the focused row in
/// sight.
#[test]
fn the_help_line_shows_the_focused_row_whole() {
    every(|case| {
        let area = content(case.size);
        let mut list = wireless();
        list.set_focus(2);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw_with_help(area, buf, look)
        });
        let rule = area.bottom() - 3;
        assert_eq!(
            screen.span(area.x, rule, area.width),
            "─".repeat(usize::from(area.width))
        );
        assert_eq!(
            screen.span(area.x + 1, rule + 1, 20),
            "El nombre de la red."
        );

        list.set_focus(4);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            list.draw_with_help(area, buf, look)
        });
        let whole = format!("Antena: Built in - 16 dBi {}", "y".repeat(100));
        let lines = wrap(&whole, usize::from(area.width - 2));
        assert!(lines.len() >= 2, "{lines:?}");
        let rule = area.bottom() - 1 - columns(lines.len());
        assert_eq!(screen.span(area.x, rule, 3), "───");
        for (line, y) in lines.iter().zip(rule + 1..) {
            assert_eq!(screen.span(area.x + 1, y, columns(width(line))), *line);
        }
        assert_eq!(screen.cursor, Some(Position::new(area.x + 3, area.y + 4)));

        let rows = (1..=40).map(|i| Row::new([format!("Fila {i}"), "x".repeat(i * 4)]));
        let mut long = List::new(rows.collect());
        assert_eq!(long.key(&key(KeyCode::End)), Answer::Going);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            long.draw_with_help(area, buf, look)
        });
        let at = screen.cursor.unwrap_or_default();
        let lines = wrap(
            &format!("Fila 40: {}", "x".repeat(160)),
            usize::from(area.width - 2),
        );
        let rule = area.bottom() - 1 - columns(lines.len());
        assert!(at.y < rule, "{at:?}, the rule at {rule}");
        assert_eq!(screen.span(at.x, at.y, 7), "Fila 40");
    });
}

/// E03-REQ-78.19: `█` for its share, in the color of its value, and `░` for the rest of its width
/// in `{colors.line}`, rounded as the Python's `round`.
#[test]
fn a_meter_fills_its_share() {
    assert_eq!(Meter::new(1, 4).filled(10), 2);
    assert_eq!(Meter::new(7, 20).filled(10), 4);
    assert_eq!(Meter::new(1, 3).filled(40), 13);
    assert_eq!(Meter::new(0, 0).filled(10), 0);
    assert_eq!(Meter::new(9, 3).filled(10), 10);
    every(|case| {
        let area = content(case.size);
        let row = Rect { height: 1, ..area };
        let meter = Meter::new(2, 3);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            meter.draw(row, buf, look)
        });
        let full = area.x + meter.filled(area.width);
        for x in area.x..area.right() {
            let (glyph, value) = if x < full {
                ("█", Token::Ok)
            } else {
                ("░", Token::Line)
            };
            assert_eq!(screen.cell(x, area.y).symbol(), glyph, "{x}");
            assert!(screen.is((x, area.y), value, Token::Surface), "{x}");
        }
    });
}

/// E03-REQ-78.22, picture 4: the keys row, in the bar's colors, each key with what it does; a hint
/// with no key is its text alone; cut with `…` where it does not fit.
#[test]
fn the_keys_row_says_each_key_and_what_it_does() {
    every(|case| {
        let (w, h) = case.size;
        let hints = [
            Hint::new("", tr("type to change it", &[])),
            Hint::new("↓", tr("buttons", &[])),
            Hint::new(&enter(), tr("accept", &[])),
            Hint::new(ESC, tr("leave it as it was", &[])),
        ];
        let line = spoken(
            case,
            "type to change it   ↓ buttons   Enter accept   Esc leave it as it was",
            "escribe para cambiarlo   ↓ botones   Intro aceptar   Esc dejarlo como estaba",
        );
        assert_eq!(said(&hints), line);
        let row = Rect::new(0, h - 1, w, 1);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            keys::draw(row, buf, &hints, look);
            None
        });
        let shown = screen.span(0, h - 1, w);
        if width(&line) <= usize::from(w - 2) {
            assert_eq!(shown.trim_end(), format!(" {line}"));
        } else {
            assert_eq!(screen.cell(w - 2, h - 1).symbol(), "…");
            assert_eq!(screen.cell(w - 1, h - 1).symbol(), " ");
        }
        assert!(screen.is((0, h - 1), Token::BarInk, Token::Bar));
        assert!(screen.is((w - 1, h - 1), Token::BarInk, Token::Bar));
    });
}

/// E03-REQ-78.20, picture 12: the views in a row, the one in sight focused; one,
/// `← {view} ({n} of {count}) →`, where they do not fit; ←→ gives the view, Esc is cancelled.
#[test]
fn tabs_that_do_not_fit_become_one() {
    every(|case| {
        let (w, _) = case.size;
        let names = [
            "Forma de onda",
            "Cascada",
            "Ruido por minuto",
            "Ruido por hora",
        ];
        let mut tabs = Tabs::new(names.map(String::from).to_vec());
        let row = Rect::new(0, 1, w, 1);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            tabs.draw(row, buf, look)
        });
        if w >= 65 {
            let row = screen.span(0, 1, 34);
            assert_eq!(row, "  Forma de onda    Cascada    Ruid");
            assert!(screen.is((2, 1), Token::OnAccent, Token::Accent));
            assert!(screen.is((19, 1), Token::Ink, Token::Surface));
        } else {
            let one = spoken(
                case,
                "← Forma de onda (1 of 4) →",
                "← Forma de onda (1 de 4) →",
            );
            let shown = screen.span(1, 1, columns(width(&one)) + 2);
            assert_eq!(shown, format!(" {one} "));
            assert!(screen.is((2, 1), Token::OnAccent, Token::Accent));
        }
        assert_eq!(screen.cursor, Some(Position::new(2, 1)));
        assert_eq!(tabs.key(&key(KeyCode::Left)), Answer::Going);
        assert_eq!(tabs.key(&key(KeyCode::Right)), Answer::Given(1));
        assert_eq!(tabs.key(&key(KeyCode::Right)), Answer::Given(2));
        assert_eq!(tabs.key(&key(KeyCode::Right)), Answer::Given(3));
        assert_eq!(tabs.key(&key(KeyCode::Right)), Answer::Going);
        assert_eq!(tabs.key(&key(KeyCode::Left)), Answer::Given(2));
        assert_eq!(tabs.key(&key(KeyCode::Down)), Answer::Ignored);
        assert_eq!(tabs.key(&key(KeyCode::Esc)), Answer::Cancelled);
        assert_eq!(tabs.selected(), 2);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            tabs.draw(row, buf, look)
        });
        if w < 65 {
            let one = spoken(
                case,
                "Ruido por minuto (3 of 4)",
                "Ruido por minuto (3 de 4)",
            );
            assert!(screen.row(1).contains(&one), "{}", screen.row(1));
        }
        let hints = spoken(case, "←→ view   Esc back", "←→ vista   Esc volver");
        assert_eq!(said(&tabs.hints()), hints);
    });
}

/// E03-REQ-78.12, E03-REQ-78.13: a page shows its first lines, its scroll mark and what is left;
/// Enter goes into it, to scroll; ← and Esc go back.
#[test]
fn a_page_taller_than_its_place_takes_the_focus_to_scroll() {
    every(|case| {
        let area = content(case.size);
        let mut short = Page::new("Ayuda", "Una línea.");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            short.draw(area, buf, look)
        });
        assert_eq!(screen.span(area.x, area.y, 9), "─ Ayuda ─");
        assert_eq!(screen.span(area.x + 1, area.y + 1, 10), "Una línea.");
        assert_eq!(screen.cell(area.right() - 1, area.y + 1).symbol(), " ");
        assert_eq!(screen.cursor, None);
        assert_eq!(said(&short.hints()), spoken(case, "Esc back", "Esc volver"));
        assert_eq!(short.key(&key(KeyCode::Enter)), Answer::Ignored);
        assert_eq!(short.key(&key(KeyCode::Esc)), Answer::Cancelled);

        let text: Vec<String> = (1..=60).map(|i| format!("Línea {i}.")).collect();
        let mut page = Page::new("Ayuda", text.join("\n"));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            page.draw(area, buf, look)
        });
        let shown = usize::from(area.height) - 2;
        let bottom = area.bottom() - 1;
        assert_eq!(screen.span(area.x + 1, area.y + 1, 9), "Línea 1. ");
        let left = more(60 - shown);
        assert_eq!(screen.span(area.x + 1, bottom, columns(width(&left))), left);
        let mark = down(&screen, area.right() - 1, area.y + 1..area.bottom());
        assert!(
            mark.iter().all(|glyph| glyph == "█" || glyph == "░"),
            "{mark:?}"
        );
        assert_eq!(screen.cursor, None);
        let hints = spoken(case, "Enter scroll   Esc back", "Intro bajar   Esc volver");
        assert_eq!(said(&page.hints()), hints);

        assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Going);
        assert!(page.scrolling());
        assert_eq!(page.key(&key(KeyCode::Down)), Answer::Going);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            page.draw(area, buf, look)
        });
        assert_eq!(screen.span(area.x + 1, area.y + 1, 9), "Línea 2. ");
        assert_eq!(screen.cursor, Some(Position::new(area.x + 1, area.y + 1)));
        let hints = spoken(case, "↑↓ scroll   Esc back", "↑↓ bajar   Esc volver");
        assert_eq!(said(&page.hints()), hints);
        assert_eq!(page.key(&key(KeyCode::End)), Answer::Going);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            page.draw(area, buf, look)
        });
        assert_eq!(screen.span(area.x + 1, bottom - 1, 9), "Línea 60.");
        assert_eq!(screen.span(area.x + 1, bottom, 3), "   ");
        // (← and Esc go back out of it: Enter goes in again)
        assert_eq!(page.key(&key(KeyCode::Left)), Answer::Cancelled);
        assert!(!page.scrolling());
        let screen = drawn(case.size, case.look, |_, buf, look| {
            page.draw(area, buf, look)
        });
        assert_eq!(screen.cursor, None);
        let hints = spoken(case, "Enter scroll   Esc back", "Intro bajar   Esc volver");
        assert_eq!(said(&page.hints()), hints);
        assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Going);
        assert!(page.scrolling());
        assert_eq!(page.key(&key(KeyCode::Esc)), Answer::Cancelled);
        assert!(!page.scrolling());
        // (a page made with the focus, as the help, keeps it)
        let mut help = Page::new("Ayuda", text.join("\n")).entered();
        assert_eq!(help.key(&key(KeyCode::Esc)), Answer::Cancelled);
        assert!(help.scrolling());
    });
}

/// E03-REQ-78.12: the mark leaves the top row as soon as a line is above, and reaches the bottom
/// only at the end.
#[test]
fn the_scroll_mark_leaves_the_top_once_a_line_is_above() {
    let _turn = speaking("en");
    let column = Rect::new(0, 0, 1, 10);
    let marked = |offset: usize| {
        let window = Window {
            offset,
            shown: 10,
            total: 100,
        };
        let screen = drawn((1, 10), DARK, |_, buf, look| {
            scroll::mark(column, buf, window, look);
            None
        });
        let rows = screen.rows();
        rows.iter().position(|row| row == "█")
    };
    assert_eq!(marked(0), Some(0));
    assert_eq!(marked(1), Some(1));
    assert_eq!(marked(9), Some(1));
    assert_eq!(marked(10), Some(1));
    assert_eq!(marked(50), Some(5));
    assert_eq!(marked(89), Some(8));
    assert_eq!(marked(90), Some(9));
}
