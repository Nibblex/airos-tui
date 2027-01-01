//! The window's frame (E03-REQ-78.23 to 78.34, E03-REQ-80 to 83): the bar, the panel, and the
//! frame that places them with the content, the help and the keys row, at every size of the story;
//! Tab, `?` and `c`, which writes `settings.json` in the test's Data folder. At 98×30 it is checked
//! against picture 2's columns (the plan's risk check).

mod screens;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use airos_tui::ui::bar::Bar;
use airos_tui::ui::form::Form;
use airos_tui::ui::frame::{Focus, Frame, Route, Situation, View};
use airos_tui::ui::keys;
use airos_tui::ui::list::{List, Row};
use airos_tui::ui::notice::Confirmation;
use airos_tui::ui::panel::Panel;
use airos_tui::ui::text::width;
use airos_tui::ui::theme::{Look, Token};
use airos_tui::ui::widget::{Answer, Draw, Hint};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::prompt::{self, Field, Kind};
use airos_tui_io::data::DataDir;
use airos_tui_io::settings::{Colors, SETTINGS_FILE, colors};
use airos_tui_testing::Scratch;
use ratatui::Terminal;
use ratatui::backend::{Backend as _, TestBackend};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Position, Rect};
use screens::{DARK, Drawn, LANGUAGES, drawn, every, key, letter, looks, speaking, spoken};

/// The bar of the tests: long enough to lose its parts at 80 and at 60 columns.
fn bar() -> Bar {
    Bar {
        device: "AP-North-Tower-East".to_owned(),
        model: "LiteBeam 5AC Gen2".to_owned(),
        firmware: "airOS 8.7.19".to_owned(),
        address: "192.168.100.200".to_owned(),
        signal: Some("-58 dBm".to_owned()),
    }
}

/// E03-REQ-78.23, E03-REQ-78.24: every part at 98; then the model leaves, then the firmware, then
/// the signal; at 60, picture 13's device and address. The bar's colors along its row, and nothing
/// under it.
#[test]
fn the_bar_drops_the_model_then_the_firmware_then_the_signal() {
    every(|case| {
        let (w, _) = case.size;
        let left = match w {
            98 => "AP-North-Tower-East  LiteBeam 5AC Gen2 · airOS 8.7.19 · 192.168.100.200",
            80 => "AP-North-Tower-East · airOS 8.7.19 · 192.168.100.200",
            _ => "AP-North-Tower-East · 192.168.100.200",
        };
        let bar = bar();
        let screen = drawn(case.size, case.look, |area, buf, look| {
            bar.draw(Rect { height: 1, ..area }, buf, look)
        });
        assert_eq!(
            screen.row(0),
            format!(" {left:w$} -58 dBm ", w = usize::from(w) - 10),
            "{w}"
        );
        assert!(screen.is((0, 0), Token::BarInk, Token::Bar));
        assert!(screen.is((w - 1, 0), Token::BarInk, Token::Bar));
        assert!(screen.rows()[1..].iter().all(String::is_empty));
        assert!(screen.is((0, 1), Token::Ink, Token::Surface));
    });
    let bar = bar();
    let (left, signal) = bar.parts(45);
    assert_eq!(
        (left.as_str(), signal),
        ("AP-North-Tower-East · 192.168.100.200", None)
    );
    let quiet = Bar {
        signal: None,
        ..bar
    };
    assert_eq!(quiet.parts(98).1, None);
    let full = "AP-North-Tower-East  LiteBeam 5AC Gen2 · airOS 8.7.19 · 192.168.100.200";
    assert_eq!(quiet.parts(80).0, full);
}

/// Picture 2's panel: four groups, one of them empty.
fn sections() -> Vec<Vec<String>> {
    let groups: [&[&str]; 5] = [
        &["Estado", "Estaciones", "Gráficas", "Alinear", "airView"],
        &[
            "Ajustes rápidos",
            "Inalámbrico",
            "Red",
            "Servicios",
            "Sistema",
        ],
        &["Herramientas", "Todas las claves"],
        &[],
        &["Cambios", "Programa"],
    ];
    let group = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    groups.into_iter().map(group).collect()
}

/// E03-REQ-78.25 to E03-REQ-78.27: one section per row, an empty row between two groups, none for
/// a group or a section that is missing; the open one focused, or resting with the focus in the
/// content; ↑↓, → and Enter, Esc.
#[test]
fn the_panel_has_its_groups_apart() {
    every(|case| {
        // (its place alone, from the bar to the keys row: 16 rows of picture 2's 17 at 60×18)
        let at = Rect::new(0, 1, 18, case.size.1 - 2);
        let mut panel = Panel::new(sections());
        let screen = drawn(case.size, case.look, |_, buf, look| {
            panel.draw(at, buf, look)
        });
        let picture_2 = [
            " Estado",
            " Estaciones",
            " Gráficas",
            " Alinear",
            " airView",
            "",
            " Ajustes rápidos",
            " Inalámbrico",
            " Red",
            " Servicios",
            " Sistema",
            "",
            " Herramientas",
            " Todas las claves",
            "",
            " Cambios",
            " Programa",
        ];
        let rows = picture_2.len().min(usize::from(at.height));
        let column = (at.y..)
            .take(rows)
            .map(|y| screen.span(0, y, 18).trim_end().to_owned());
        assert_eq!(column.collect::<Vec<_>>(), picture_2[..rows]);
        assert!(screen.is((0, 1), Token::OnAccent, Token::Accent));
        assert!(screen.is((17, 1), Token::OnAccent, Token::Accent));
        assert!(screen.is((0, 2), Token::Ink, Token::Surface));
        assert_eq!(screen.cursor, Some(Position::new(1, 1)));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            panel.draw_as(at, buf, look, false)
        });
        assert!(screen.is((0, 1), Token::RestingInk, Token::Resting));
        assert_eq!(screen.cursor, None);

        assert_eq!(panel.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(panel.key(&key(KeyCode::Down)), Answer::Going);
        assert_eq!(panel.key(&key(KeyCode::Enter)), Answer::Given(1));
        assert_eq!(panel.key(&key(KeyCode::Right)), Answer::Given(1));
        assert_eq!(panel.key(&key(KeyCode::Left)), Answer::Ignored);
        assert_eq!(panel.key(&key(KeyCode::Esc)), Answer::Cancelled);
        assert_eq!(panel.focus(), 1);
        for _ in 0..20 {
            panel.key(&key(KeyCode::Down));
        }
        assert_eq!(panel.sections()[panel.focus()], "Programa");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            panel.draw(at, buf, look)
        });
        let last = at.y + u16::try_from(rows).unwrap() - 1;
        assert_eq!(screen.span(0, last, 9), " Programa");
        let hints = spoken(
            case,
            "↑↓ section   Enter open   Esc disconnect",
            "↑↓ sección   Intro abrir   Esc desconectar",
        );
        assert_eq!(keys::line(&panel.hints()), hints);

        let one = Panel::new(vec![vec!["Estado".to_owned()]]);
        let hints = spoken(
            case,
            "Enter open   Esc disconnect",
            "Intro abrir   Esc desconectar",
        );
        assert_eq!(keys::line(&one.hints()), hints);
        let none = Panel::new(Vec::new());
        let hints = spoken(case, "Esc disconnect", "Esc desconectar");
        assert_eq!(keys::line(&none.hints()), hints);

        let mut airos_6 = sections();
        airos_6[0].retain(|name| name != "airView");
        let panel = Panel::new(airos_6);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            panel.draw(at, buf, look)
        });
        assert_eq!(screen.span(0, 4, 8), " Alinear");
        assert_eq!(screen.span(0, 5, 18).trim(), "");
        assert_eq!(screen.span(0, 6, 16), " Ajustes rápidos");
    });
}

/// E03-REQ-121.10: airView's row comes with the session open: the focus stays in its section, before that row and
/// after it; and goes to the first one if its own is not there any more.
#[test]
fn another_section_comes_to_the_panel() {
    let less = || {
        let mut groups = sections();
        groups[0].retain(|name| name != "airView");
        groups
    };
    let count = less().concat().len();
    for at in 0..count {
        let mut panel = Panel::new(less());
        panel.set_focus(at);
        let name = panel.sections()[at].to_owned();
        assert_eq!(panel.focus(), at);
        panel.set_groups(sections());
        assert_eq!(panel.sections().len(), count + 1);
        assert_eq!(panel.sections()[panel.focus()], name);
    }
    let mut panel = Panel::new(sections());
    panel.set_focus(4);
    assert_eq!(panel.sections()[4], "airView");
    panel.set_groups(less());
    assert_eq!(panel.focus(), 0);
}

/// What the screen of the tests holds: picture 3's list in the content, with its help line, and a
/// box over it or not.
struct Screen {
    bar: Bar,
    panel: Panel,
    list: List,
    boxed: Option<Confirmation>,
}

impl Screen {
    fn new() -> Self {
        let rows = [
            ("Radio (WLAN0)", "activado"),
            ("Modo", "Punto de acceso PtMP"),
            ("SSID", "South-Tower"),
            ("Ancho de canal", "20 MHz"),
        ];
        let mut rows = rows.map(|(label, value)| Row::new([label, value])).to_vec();
        rows[3] = rows[3].clone().help(CHANNEL_WIDTH);
        let list = List::new(rows);
        Self {
            bar: Bar {
                signal: None,
                ..bar()
            },
            panel: Panel::new(sections()),
            list,
            boxed: None,
        }
    }

    fn view(&self, frame: &Frame) -> View<'_> {
        let hints = match (&self.boxed, frame.focus()) {
            (Some(boxed), _) => boxed.hints(),
            (None, Focus::Panel) => self.panel.hints(),
            (None, Focus::Content) => self.list.hints(),
        };
        View {
            bar: &self.bar,
            panel: &self.panel,
            content: self,
            boxed: self.boxed.as_ref().map(|boxed| boxed as &dyn Draw),
            hints: Box::new(move || hints.clone()),
            typing: false,
            help: "Here, the help of the section.",
        }
    }

    fn situation(&self) -> Situation<'static> {
        Situation {
            boxed: self.boxed.is_some(),
            typing: false,
            help: "Here, the help of the section.",
        }
    }
}

/// Picture 3's help of the channel width.
const CHANNEL_WIDTH: &str =
    "Más ancho da más caudal y recoge más ruido.\nLos dos extremos deben usar el mismo.";

/// The content: the list with its help line.
impl Draw for Screen {
    fn draw(&self, area: Rect, buf: &mut Buffer, look: &Look) -> Option<Position> {
        self.list.draw_with_help(area, buf, look)
    }
}

/// The window of `size` that `frame` draws.
fn window(size: (u16, u16), frame: &Frame, screen: &Screen) -> Drawn {
    let view = screen.view(frame);
    drawn(size, frame.look(), |area, buf, _| {
        frame.draw(area, buf, &view)
    })
}

fn frame(look: Look) -> Frame {
    Frame::new(look, DataDir::at("/nonexistent/airos-tui"))
}

/// The risk check, E03-REQ-78.28: at 98×30, picture 2's columns: the bar in row 0, an empty row,
/// the panel's 18 columns from row 2, its divider from row 1, one empty column, 77 of content and
/// one empty, the keys in the last row; the help line in the content's last rows, under its rule.
#[test]
fn at_98x30_the_frame_has_picture_2_s_columns() {
    every(|case| {
        let (w, h) = (98, 30);
        let mut screen = Screen::new();
        screen.list.set_focus(3);
        let frame = frame(case.look);
        let zones = frame.zones(Rect::new(0, 0, w, h));
        assert_eq!(zones.panel, Some(Rect::new(0, 2, 18, 26)));
        assert_eq!(zones.boundary, Some(Rect::new(18, 1, 1, 28)));
        assert_eq!(zones.content, Some(Rect::new(20, 2, 77, 26)));
        let drawn = window((w, h), &frame, &screen);
        assert!(drawn.row(0).starts_with(" AP-North-Tower-East  LiteBeam"));
        assert!(drawn.is((0, 0), Token::BarInk, Token::Bar));
        assert_eq!(drawn.rows()[1], format!("{:18}│", ""));
        assert_eq!(drawn.span(0, 2, 21), " Estado           │  ");
        assert_eq!(drawn.span(18, 2, 15), "│    Radio (WLA");
        assert_eq!(drawn.span(43, 3, 8), "  Punto ");
        // (the content's rows 2 to 27: its last three, the rule and the two lines of the help)
        assert_eq!(drawn.span(20, 25, 77), "─".repeat(77));
        assert!(drawn.is((20, 25), Token::Line, Token::Surface));
        assert_eq!(drawn.span(20, 24, 77).trim(), "");
        let help = CHANNEL_WIDTH.split('\n');
        for (line, y) in help.zip(26..) {
            assert_eq!(drawn.span(21, y, 76).trim_end(), line, "{y}");
        }
        for y in 1..h - 1 {
            assert_eq!(drawn.cell(18, y).symbol(), "│", "{y}");
            assert!(drawn.is((18, y), Token::Line, Token::Surface), "{y}");
            assert_eq!(drawn.cell(19, y).symbol(), " ", "{y}");
            assert_eq!(drawn.cell(97, y).symbol(), " ", "{y}");
        }
        let keys = spoken(
            case,
            " ↑↓ section   Enter open   Esc disconnect   Tab panel   c colors   ? help",
            " ↑↓ sección   Intro abrir   Esc desconectar   Tab panel   c colores   ? ayuda",
        );
        assert_eq!(drawn.rows()[29], keys);
        assert!(drawn.is((97, 29), Token::BarInk, Token::Bar));
        assert_eq!(drawn.cursor, Some(Position::new(1, 2)));
    });
}

/// E03-REQ-78.28, E03-REQ-78.29, E03-REQ-78.33: the zones from 80×22; below it and from 60×18, the
/// panel or the content alone, as the focus is; below 60×18, one sentence.
#[test]
fn each_window_has_its_zones() {
    let sizes = [
        ((98, 30), "beside"),
        ((80, 22), "beside"),
        ((79, 30), "alone"),
        ((98, 21), "alone"),
        ((60, 18), "alone"),
        ((59, 30), "small"),
        ((98, 17), "small"),
        ((59, 17), "small"),
    ];
    for language in ["en", "es"] {
        for look in looks() {
            let _turn = speaking(language);
            for ((w, h), kind) in sizes {
                let screen = Screen::new();
                let mut frame = frame(look);
                let area = Rect::new(0, 0, w, h);
                let drawn = window((w, h), &frame, &screen);
                let zones = frame.zones(area);
                match kind {
                    "beside" => {
                        assert_eq!(zones.content, Some(Rect::new(20, 2, w - 21, h - 4)));
                        assert_eq!(drawn.span(1, 2, 6), "Estado");
                        assert_eq!(drawn.span(23, 2, 5), "Radio");
                    }
                    "alone" => {
                        assert_eq!(zones.panel, Some(Rect::new(0, 1, w - 1, h - 2)));
                        assert_eq!((zones.content, zones.boundary), (None, None));
                        assert_eq!(drawn.span(1, 1, 6), "Estado");
                        assert!(!drawn.has("Radio"));
                        frame.to_content();
                        let drawn = window((w, h), &frame, &screen);
                        assert_eq!(
                            frame.zones(area).content,
                            Some(Rect::new(0, 1, w - 1, h - 2))
                        );
                        assert_eq!(drawn.span(3, 1, 5), "Radio");
                        assert!(!drawn.has("Estado"));
                    }
                    _ => {
                        assert!(zones.too_small);
                        let sentence = if language == "es" {
                            "Esta ventana es demasiado pequeña: agrándala al menos a 60×18."
                        } else {
                            "This window is too small: make it at least 60×18."
                        };
                        let text: String = drawn
                            .rows()
                            .iter()
                            .map(|row| row.trim())
                            .collect::<Vec<_>>()
                            .join(" ");
                        assert_eq!(text.trim(), sentence, "{w}×{h}");
                        assert_eq!(drawn.cursor, None);
                    }
                }
            }
        }
    }
}

/// E03-REQ-78.30: Tab beside the content hides the panel, the focus going to the content, and shows
/// it again with the focus where it was; in a small window, the panel alone and back; nothing with
/// a box open. The keys go where the focus is.
#[test]
fn tab_hides_and_shows_the_panel() {
    every(|case| {
        let mut screen = Screen::new();
        let mut frame = frame(case.look);
        let tab = key(KeyCode::Tab);
        let down = key(KeyCode::Down);
        assert_eq!(frame.key(&down, screen.situation()), Route::Panel);
        let _ = window((98, 30), &frame, &screen);
        assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
        assert!(frame.panel_hidden());
        assert_eq!(frame.focus(), Focus::Content);
        assert_eq!(frame.key(&down, screen.situation()), Route::Content);
        let drawn = window((98, 30), &frame, &screen);
        assert_eq!(
            frame.zones(Rect::new(0, 0, 98, 30)).content,
            Some(Rect::new(1, 2, 96, 26))
        );
        assert_eq!(drawn.span(4, 2, 5), "Radio");
        assert_eq!(drawn.cell(18, 5).symbol(), " ");
        assert_eq!(drawn.cursor, Some(Position::new(4, 2)));
        assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
        assert!(!frame.panel_hidden());
        assert_eq!(frame.focus(), Focus::Content);
        let drawn = window((98, 30), &frame, &screen);
        assert!(drawn.is((0, 2), Token::RestingInk, Token::Resting));
        frame.to_panel();
        assert_eq!(frame.focus(), Focus::Panel);

        let _ = window(case.size, &frame, &screen);
        let small = case.size.0 < 80;
        assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
        assert_eq!(frame.focus(), Focus::Content);
        assert_eq!(frame.panel_hidden(), !small);
        assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
        assert_eq!(
            frame.focus(),
            if small { Focus::Panel } else { Focus::Content }
        );

        screen.boxed = Some(Confirmation::new(
            "Aviso",
            "¿Seguro?",
            vec![tr("Cancel", &[])],
            0,
        ));
        let (hidden, focus) = (frame.panel_hidden(), frame.focus());
        assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
        assert_eq!((frame.panel_hidden(), frame.focus()), (hidden, focus));
        assert_eq!(frame.key(&down, screen.situation()), Route::Box);
        let view = screen.view(&frame);
        let line = keys::line(&frame.hints(&view));
        assert!(!line.contains("Tab"), "{line}");
        assert!(line.ends_with(&spoken(case, "c colors   ? help", "c colores   ? ayuda")));
        let typing = View {
            typing: true,
            ..screen.view(&frame)
        };
        let line = keys::line(&frame.hints(&typing));
        let (colors, help) = (
            spoken(case, "c colors", "c colores"),
            spoken(case, "? help", "? ayuda"),
        );
        assert!(!line.contains(&colors) && !line.contains(&help), "{line}");
    });
}

/// E03-REQ-78.30: Tab in a small window takes the focus to the panel, which no longer hides: back at
/// 98×30, the panel beside the content, with the focus and the cursor.
#[test]
fn tab_in_a_small_window_shows_the_panel_it_goes_to() {
    for language in LANGUAGES {
        for look in looks() {
            let _turn = speaking(language);
            let screen = Screen::new();
            let mut frame = frame(look);
            let tab = key(KeyCode::Tab);
            let _ = window((98, 30), &frame, &screen);
            assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
            assert!(frame.panel_hidden());
            assert_eq!(frame.focus(), Focus::Content);
            let _ = window((60, 18), &frame, &screen);
            assert_eq!(frame.key(&tab, screen.situation()), Route::Taken);
            assert_eq!(frame.focus(), Focus::Panel);
            assert!(!frame.panel_hidden());
            let drawn = window((98, 30), &frame, &screen);
            assert!(frame.zones(Rect::new(0, 0, 98, 30)).panel.is_some());
            assert_eq!(drawn.span(0, 2, 19), " Estado           │");
            assert!(drawn.is((0, 2), Token::OnAccent, Token::Accent));
            assert_eq!(drawn.cursor, Some(Position::new(1, 2)));
        }
    }
}

/// E03-REQ-78.31, E03-REQ-78.32: `?` shows the help as a page that fills the window, over a box
/// too; Esc shows again what was there; in a text field, `?` and `c` are letters.
#[test]
fn the_help_fills_the_window_and_esc_shows_the_box_again() {
    let scratch = Scratch::new("help").unwrap();
    let dir = DataDir::at(scratch.path("airos-tui"));
    every(|case| {
        let mut screen = Screen::new();
        screen.boxed = Some(Confirmation::new(
            "Aviso",
            "¿Seguro?",
            vec![tr("Cancel", &[])],
            0,
        ));
        let mut frame = Frame::new(case.look, dir.clone());
        // (a box's keys are those of its last drawing: what it has shown)
        let _ = window(case.size, &frame, &screen);
        let before = window(case.size, &frame, &screen);
        assert!(before.has("¿Seguro?"));
        assert_eq!(frame.key(&letter('?'), screen.situation()), Route::Taken);
        assert!(frame.help_open());
        let help = window(case.size, &frame, &screen);
        let (w, h) = case.size;
        let title = format!("─ {} ─", spoken(case, "Help", "Ayuda"));
        let columns = u16::try_from(title.chars().count()).unwrap();
        assert_eq!(help.span(0, 1, columns), title);
        assert_eq!(help.span(1, 2, 9), "Here, the");
        assert!(!help.has("¿Seguro?"));
        assert!(!help.has("Radio"));
        assert!(help.row(0).starts_with(" AP-North-Tower-East"));
        let keys = spoken(case, " Esc back   c colors", " Esc volver   c colores");
        assert_eq!(help.rows()[usize::from(h - 1)], keys);
        assert_eq!(help.cursor, Some(Position::new(1, 2)));
        assert_eq!(help.cell(w - 1, 2).symbol(), " ");

        // (E03-REQ-80.1: `c` in the help, which stays, drawn in the other colors)
        assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
        assert!(frame.help_open());
        assert_eq!(frame.look().colors, case.look.colors.other());
        assert_eq!(colors(&dir), frame.look().colors);
        let other = window(case.size, &frame, &screen);
        assert_eq!(other.rows(), help.rows());
        assert!(other.is((1, 2), Token::Ink, Token::Surface));
        assert_ne!(other.cell(1, 2).bg, help.cell(1, 2).bg);
        assert!(other.is((0, h - 1), Token::BarInk, Token::Bar));
        assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
        assert_eq!(frame.look(), case.look);
        assert_eq!(colors(&dir), case.look.colors);

        assert_eq!(
            frame.key(&key(KeyCode::Down), screen.situation()),
            Route::Taken
        );
        assert_eq!(
            frame.key(&key(KeyCode::Esc), screen.situation()),
            Route::Taken
        );
        assert!(!frame.help_open());
        let after = window(case.size, &frame, &screen);
        assert_eq!(after.buffer, before.buffer);
        assert_eq!(after.cursor, before.cursor);

        let typing = Situation {
            typing: true,
            ..screen.situation()
        };
        assert_eq!(frame.key(&letter('?'), typing), Route::Box);
        assert_eq!(frame.key(&letter('c'), typing), Route::Box);
        assert!(!frame.help_open());
        assert_eq!(frame.look(), case.look);
    });
}

/// E03-REQ-78.33, E03-REQ-78.34: below 60×18 the sentence, and nothing lost: back at 98×30, the
/// same drawing and the same focus.
#[test]
fn nothing_is_lost_while_the_window_is_too_small() {
    every(|case| {
        let mut screen = Screen::new();
        let mut frame = frame(case.look);
        frame.to_content();
        screen.list.set_focus(2);
        let before = window((98, 30), &frame, &screen);
        let pressed = [
            key(KeyCode::Tab),
            letter('?'),
            letter('c'),
            key(KeyCode::Down),
            key(KeyCode::Enter),
            key(KeyCode::Esc),
        ];
        for size in [(59, 17), case.size, (59, 30), (98, 17)] {
            let _ = window(size, &frame, &screen);
            if size.0 >= 60 && size.1 >= 18 {
                continue;
            }
            // (while it waits, every key is the frame's, and changes nothing)
            for event in &pressed {
                assert_eq!(frame.key(event, screen.situation()), Route::Taken);
            }
            assert_eq!(frame.focus(), Focus::Content);
            assert!(!frame.panel_hidden() && !frame.help_open());
            assert_eq!(frame.look(), case.look);
        }
        let after = window((98, 30), &frame, &screen);
        assert_eq!(after.buffer, before.buffer);
        assert_eq!(after.cursor, before.cursor);
        assert_eq!(after.cursor, Some(Position::new(23, 4)));
        assert_eq!(frame.focus(), Focus::Content);
    });
}

/// A Data folder of the test, holding `settings` if given.
fn data(scratch: &Scratch, settings: Option<&str>) -> Result<DataDir, String> {
    if let Some(text) = settings {
        scratch.write(&format!("airos-tui/{SETTINGS_FILE}"), text)?;
    }
    Ok(DataDir::at(scratch.path("airos-tui")))
}

/// E03-REQ-80, E03-REQ-80.1, E03-REQ-80.2, E03-REQ-82: `c` turns the colors light and writes them,
/// keeping the other names, 0600; the next start is light; `c` again, dark.
#[test]
fn c_changes_the_colors_and_remembers_them() {
    let _turn = speaking("en");
    let scratch = Scratch::new("c").unwrap();
    let dir = data(&scratch, Some(r#"{"colors": "dark", "other": "kept ñ"}"#)).unwrap();
    let look = Look {
        colors: colors(&dir),
        ..DARK
    };
    assert_eq!(look.colors, Colors::Dark);
    let screen = Screen::new();
    let mut frame = Frame::new(look, dir.clone());
    assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
    assert_eq!(frame.look().colors, Colors::Light);
    let file = dir.path().join(SETTINGS_FILE);
    let written = fs::read_to_string(&file).unwrap();
    assert_eq!(
        written,
        "{\n \"colors\": \"light\",\n \"other\": \"kept ñ\"\n}"
    );
    let mode = fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o7777, 0o600);
    assert_eq!(colors(&dir), Colors::Light);
    let drawn = window((98, 30), &frame, &screen);
    assert_eq!(drawn.cell(50, 20).bg, frame.look().color(Token::Surface));
    assert!(drawn.is((50, 20), Token::Ink, Token::Surface));

    assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
    assert_eq!(frame.look().colors, Colors::Dark);
    assert_eq!(colors(&dir), Colors::Dark);
}

/// E03-REQ-81, E03-REQ-83: with no file, or one that says no colors, the colors are dark; where
/// `settings.json` cannot be written, `c` changes them for this run, with no message.
#[test]
fn c_changes_the_colors_also_where_they_cannot_be_kept() {
    let _turn = speaking("en");
    let scratch = Scratch::new("c-not-kept").unwrap();
    for settings in [
        None,
        Some(r#"{"colors": "blue"}"#),
        Some("[1]"),
        Some("not JSON"),
    ] {
        let _ = fs::remove_dir_all(scratch.path("airos-tui"));
        assert_eq!(
            colors(&data(&scratch, settings).unwrap()),
            Colors::Dark,
            "{settings:?}"
        );
    }
    scratch.write("blocked", "").unwrap();
    let dir = DataDir::at(scratch.path("blocked/airos-tui"));
    let screen = Screen::new();
    let mut frame = Frame::new(DARK, dir.clone());
    assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
    assert_eq!(frame.look().colors, Colors::Light);
    assert!(!dir.path().exists());
    let drawn = window((98, 30), &frame, &screen);
    assert!(drawn.is((50, 20), Token::Ink, Token::Surface));
    assert_eq!(drawn.cell(50, 20).bg, frame.look().color(Token::Surface));
    assert!(drawn.row(0).starts_with(" AP-North-Tower-East"));
    assert_eq!(colors(&dir), Colors::Dark);

    let _ = fs::remove_dir_all(scratch.path("folder"));
    let folder = DataDir::at(scratch.path("folder"));
    fs::create_dir_all(folder.path().join(SETTINGS_FILE)).unwrap();
    let mut frame = Frame::new(DARK, folder.clone());
    assert_eq!(frame.key(&letter('c'), screen.situation()), Route::Taken);
    assert_eq!(frame.look().colors, Colors::Light);
    assert!(folder.path().join(SETTINGS_FILE).is_dir());
}

/// E03-REQ-78.21: on a terminal's frame, as the event loop draws, the same window, and the
/// terminal's cursor where the focus is.
#[test]
fn rendered_on_a_terminal_it_draws_the_same() {
    let _turn = speaking("es");
    let screen = Screen::new();
    let frame = frame(DARK);
    let drawn = window((98, 30), &frame, &screen);
    let Ok(mut terminal) = Terminal::new(TestBackend::new(98, 30));
    let view = screen.view(&frame);
    let Ok(_) = terminal.draw(|on| frame.render(on, &view));
    assert_eq!(terminal.backend().buffer(), &drawn.buffer);
    let Ok(cursor) = terminal.backend_mut().get_cursor_position();
    assert_eq!(Some(cursor), drawn.cursor);
    assert!(terminal.backend().cursor_visible());
}

/// The keys row of the frame with no box: the focus's keys, then Tab, `c` and `?`.
#[test]
fn the_keys_row_has_the_frame_s_keys_after_the_focus_s() {
    let _turn = speaking("en");
    let screen = Screen::new();
    let mut frame = frame(DARK);
    frame.to_content();
    let hints: Vec<Hint> = frame.hints(&screen.view(&frame));
    let line = keys::line(&hints);
    assert_eq!(
        line,
        "↑↓ choose   Enter open   Esc back   Tab panel   c colors   ? help"
    );
}

/// E03-REQ-78.22: with no section in the panel, Tab is not offered.
#[test]
fn an_empty_panel_has_no_tab() {
    let _turn = speaking("en");
    let mut screen = Screen::new();
    screen.panel = Panel::default();
    let mut frame = frame(DARK);
    frame.to_content();
    let line = keys::line(&frame.hints(&screen.view(&frame)));
    assert_eq!(
        line,
        "↑↓ choose   Enter open   Esc back   c colors   ? help"
    );
}

/// E03-REQ-78.27: the panel beside a box, which has the focus, that was in the panel.
#[test]
fn the_panel_under_a_box_rests() {
    every(|case| {
        if case.size.0 < 80 {
            return;
        }
        let mut screen = Screen::new();
        let frame = frame(case.look);
        assert_eq!(frame.focus(), Focus::Panel);
        let before = window(case.size, &frame, &screen);
        assert!(before.is((0, 2), Token::OnAccent, Token::Accent));
        let buttons = vec![tr("Cancel", &[])];
        screen.boxed = Some(Confirmation::new("Aviso", "¿Seguro?", buttons, 0));
        let drawn = window(case.size, &frame, &screen);
        assert_eq!(drawn.span(0, 2, 7), " Estado");
        assert!(drawn.is((0, 2), Token::RestingInk, Token::Resting));
        assert!(drawn.is((17, 2), Token::RestingInk, Token::Resting));
    });
}

/// The help scrolled to its end at 60×18, then the window at 98×30: its lines fill the page up to
/// their end, and ↑ scrolls at once.
#[test]
fn the_help_scrolled_in_a_small_window_fills_a_bigger_one() {
    let _turn = speaking("en");
    // (each line wraps in two at 60 columns, and fits at 98)
    let words = "word ".repeat(12);
    let lines: Vec<String> = (1..=30)
        .map(|i| format!("Line {i:02}: {}", words.trim_end()))
        .collect();
    let text = lines.join("\n");
    let screen = Screen::new();
    let situation = Situation {
        help: &text,
        ..screen.situation()
    };
    let mut frame = frame(DARK);
    let _ = window((60, 18), &frame, &screen);
    assert_eq!(frame.key(&letter('?'), situation), Route::Taken);
    let _ = window((60, 18), &frame, &screen);
    assert_eq!(frame.key(&key(KeyCode::End), situation), Route::Taken);
    let end = window((60, 18), &frame, &screen);
    assert!(end.rows()[15].starts_with(" word"), "{:?}", end.rows());
    let grown = window((98, 30), &frame, &screen);
    assert!(
        grown.rows()[2].starts_with(" Line 05:"),
        "{:?}",
        grown.rows()
    );
    assert!(
        grown.rows()[27].starts_with(" Line 30:"),
        "{:?}",
        grown.rows()
    );
    assert_eq!(frame.key(&key(KeyCode::Up), situation), Route::Taken);
    let up = window((98, 30), &frame, &screen);
    assert!(up.rows()[2].starts_with(" Line 04:"), "{:?}", up.rows());
    assert!(up.rows()[27].starts_with(" Line 29:"), "{:?}", up.rows());
}

/// The maintainer's rule for a keys row wider than the window (picture 13): `c` leaves first, then
/// Tab; `? help` never leaves, and the focus's keys are cut with `…` before it.
#[test]
fn a_keys_row_too_wide_loses_c_then_tab_and_keeps_help() {
    let (en, es) = (LANGUAGES[0], LANGUAGES[1]);
    // (what has the focus, the window's width, the language, and the row as drawn)
    let rows = [
        (
            "panel",
            80,
            en,
            " ↑↓ section   Enter open   Esc disconnect   Tab panel   c colors   ? help",
        ),
        (
            "panel",
            80,
            es,
            " ↑↓ sección   Intro abrir   Esc desconectar   Tab panel   c colores   ? ayuda",
        ),
        (
            "panel",
            60,
            en,
            " ↑↓ section   Enter open   Esc disconnect   ? help",
        ),
        (
            "panel",
            60,
            es,
            " ↑↓ sección   Intro abrir   Esc desconectar   ? ayuda",
        ),
        (
            "form",
            80,
            en,
            " ←→ button   Enter choose   ↑ field   Esc leave it as it was   ? help",
        ),
        (
            "form",
            80,
            es,
            " ←→ botón   Intro elegir   ↑ campo   Esc dejarlo como estaba   ? ayuda",
        ),
        (
            "form",
            60,
            en,
            " ←→ button   Enter choose   ↑ field   Esc leave i…   ? help",
        ),
        (
            "form",
            60,
            es,
            " ←→ botón   Intro elegir   ↑ campo   Esc dejarlo…   ? ayuda",
        ),
    ];
    for (focus, w, language, row) in rows {
        let _turn = speaking(language);
        let screen = Screen::new();
        let mut frame = frame(DARK);
        let field = |label: &str| Field::new(label, Kind::Text("South-Tower".to_owned()));
        let mut form = Form::new(Arc::new(prompt::Form {
            title: String::new(),
            text: String::new(),
            fields: vec![field("SSID"), field("Name")],
            accept: tr("Accept", &[]),
            back: tr("Cancel", &[]),
            focus: 1,
            enter_accepts: false,
        }));
        assert!(form.key(&key(KeyCode::Down)) == Answer::Going);
        let hints = if focus == "form" {
            frame.to_content();
            form.hints()
        } else {
            screen.panel.hints()
        };
        let view = View {
            hints: Box::new(move || hints.clone()),
            ..screen.view(&frame)
        };
        let h = if w == 80 { 22 } else { 18 };
        let drawn = drawn((w, h), DARK, |area, buf, _| frame.draw(area, buf, &view));
        let last = drawn.row(h - 1);
        assert_eq!(last.trim_end(), row, "{focus} at {w} in {language}");
        assert!(width(last.trim_end()) <= usize::from(w - 1), "{last}");
    }
}
