//! The widgets that are written in, and the boxes (E03-REQ-78 to 78.22): a field, a password field,
//! a form, a value box, a confirmation, a notice and a progress. Each at 98×30, 80×22 and 60×18, in
//! English and Spanish, with every look; `screens::drawn` checks every drawing's colors and symbols.

mod screens;

use airos_tui::ui::boxes;
use airos_tui::ui::field::Field;
use airos_tui::ui::form::{FIELD, Form};
use airos_tui::ui::list::{List, Row};
use airos_tui::ui::notice::{Confirmation, notice};
use airos_tui::ui::page::Page;
use airos_tui::ui::progress::Progress;
use airos_tui::ui::text::width;
use airos_tui::ui::theme::{Kind, Token};
use airos_tui::ui::valuebox::{ChoiceBox, TextBox};
use airos_tui::ui::widget::{Answer, Draw, columns};
use airos_tui_core_i18n::port::catalog::tr;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Position, Rect};
use screens::{Case, Drawn, content, drawn, every, key, letter, said, spoken};

/// Writes `text` in what has the focus.
fn typed<T>(mut key_of: impl FnMut(&ratatui::crossterm::event::KeyEvent) -> T, text: &str) {
    for c in text.chars() {
        key_of(&letter(c));
    }
}

/// Where a box goes over the content of the case's window.
fn placed(case: &Case, widget: &dyn Draw) -> Rect {
    let room = content(case.size);
    boxes::place(room, widget.size(room))
}

/// The box drawn over the content.
fn boxed(case: &Case, widget: &dyn Draw) -> (Rect, Drawn) {
    let at = placed(case, widget);
    let screen = drawn(case.size, case.look, |_, buf, look| {
        widget.draw(at, buf, look)
    });
    (at, screen)
}

/// DESIGN.md's box: square corners, the title in the top border, the border in `kind`'s color.
fn has_border(screen: &Drawn, at: Rect, title: &str, kind: Token) {
    let (right, bottom) = (at.right() - 1, at.bottom() - 1);
    let start = if title.is_empty() {
        "┌──"
    } else {
        "┌─ "
    };
    assert_eq!(screen.span(at.x, at.y, 3), start);
    if !title.is_empty() {
        assert_eq!(
            screen.span(at.x + 3, at.y, columns(width(title)) + 2),
            format!("{title} ─")
        );
    }
    assert_eq!(screen.cell(right, at.y).symbol(), "┐");
    assert_eq!(screen.cell(at.x, bottom).symbol(), "└");
    assert_eq!(screen.cell(right, bottom).symbol(), "┘");
    assert_eq!(screen.cell(at.x, at.y + 1).symbol(), "│");
    assert_eq!(screen.cell(at.x + 1, at.y + 1).symbol(), " ");
    for corner in [(at.x, at.y), (right, bottom), (at.x, at.y + 1)] {
        assert!(screen.is(corner, kind, Token::Surface), "{corner:?}");
    }
}

/// E03-REQ-78.1, E03-REQ-78.21: a letter goes where the cursor is; Backspace, Delete, ←→, Home
/// and End; its value in `{components.row-focused}` with the cursor where the next letter goes, or
/// `{components.field}` without the focus.
#[test]
fn a_field_is_written_where_its_cursor_is() {
    every(|case| {
        let mut field = Field::text("SSID", "North");
        assert_eq!(field.key(&key(KeyCode::Home)), Answer::Going);
        typed(|event| field.key(event), "AP-");
        assert_eq!(field.key(&key(KeyCode::End)), Answer::Going);
        typed(|event| field.key(event), "-Tower");
        assert_eq!(field.value(), "AP-North-Tower");
        assert_eq!(field.key(&key(KeyCode::Left)), Answer::Going);
        assert_eq!(field.key(&key(KeyCode::Backspace)), Answer::Going);
        assert_eq!(field.key(&key(KeyCode::Delete)), Answer::Going);
        assert_eq!(field.value(), "AP-North-Tow");
        assert_eq!(field.key(&letter('ñ')), Answer::Going);
        assert_eq!(field.value(), "AP-North-Towñ");
        assert_eq!(field.key(&key(KeyCode::Enter)), Answer::Ignored);
        assert_eq!(field.key(&key(KeyCode::Esc)), Answer::Ignored);
        let area = content(case.size);
        let row = Rect::new(area.x, area.y, 20, 1);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            field.draw_value(row, buf, true, look)
        });
        assert_eq!(screen.span(area.x, area.y, 20), " AP-North-Towñ      ");
        assert!(screen.is((area.x, area.y), Token::OnAccent, Token::Accent));
        assert!(screen.is((area.x + 19, area.y), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(area.x + 14, area.y)));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            field.draw_value(row, buf, false, look)
        });
        assert!(screen.is((area.x, area.y), Token::RestingInk, Token::Resting));
        assert_eq!(screen.cursor, None);
        let mut long = Field::text("SSID", "x".repeat(30) + "end");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            long.draw_value(row, buf, true, look)
        });
        // (what is around the cursor, which stands after the text)
        let shown = format!(" {}end  ", "x".repeat(14));
        assert_eq!(screen.span(area.x, area.y, 20), shown);
        assert_eq!(screen.cursor, Some(Position::new(area.x + 18, area.y)));
        assert_eq!(long.key(&key(KeyCode::Home)), Answer::Going);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            long.draw_value(row, buf, false, look)
        });
        assert_eq!(
            screen.span(area.x, area.y, 20),
            format!(" {}… ", "x".repeat(17))
        );
        // (a NUL in its start value, which a row does not draw, goes: the cursor stays at the end)
        let nul = Field::text("SSID", "a\0b\0c");
        assert_eq!(nul.value(), "abc");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            nul.draw_value(row, buf, true, look)
        });
        assert_eq!(screen.span(area.x, area.y, 5), " abc ");
        assert_eq!(screen.cursor, Some(Position::new(area.x + 4, area.y)));
    });
}

/// E03-REQ-78.18: a password field starts empty and shows `•` for each character written.
#[test]
fn a_password_field_shows_a_bullet_for_each_character() {
    every(|case| {
        let mut field = Field::password("Contraseña");
        assert!(field.is_password());
        assert_eq!(field.value(), "");
        typed(|event| field.key(event), "sécret ñ");
        assert_eq!(field.value(), "sécret ñ");
        let area = content(case.size);
        let row = Rect::new(area.x, area.y, 20, 1);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            field.draw_value(row, buf, true, look)
        });
        assert_eq!(screen.span(area.x, area.y, 11), " ••••••••  ");
        assert_eq!(screen.cursor, Some(Position::new(area.x + 9, area.y)));
        assert!(!screen.has("sécret"));
    });
}

/// A check of an address, as C17 gives them: a long error for one value, a short one for another.
fn address(text: &str) -> Option<String> {
    match text {
        "192.168.1.300" => Some(format!(
            "«{text}» is not a valid IPv4 address (for example 192.168.1.20)."
        )),
        "x" => Some("wrong".to_owned()),
        _ => None,
    }
}

/// Picture 5's form: the IP, its mask and the gateway.
fn management() -> Form {
    let fields = vec![
        Field::text("IP", "192.168.1.20").with_check(address),
        Field::text("Máscara", "255.255.255.0"),
        Field::text("Gateway", "192.168.1.1").with_check(address),
    ];
    Form::new(fields, tr("Accept", &[]), tr("Cancel", &[]))
}

/// The gateway, if it is not in the IP's network, as a check of the form on "Accept".
fn same_network(values: &[String]) -> Vec<(usize, String)> {
    let network = |address: &str| address.rsplit_once('.').map(|(net, _)| net.to_owned());
    if network(&values[0]) == network(&values[2]) {
        Vec::new()
    } else {
        vec![
            (2, "out of the network".to_owned()),
            (0, "the IP's".to_owned()),
        ]
    }
}

/// E03-REQ-78.3, E03-REQ-78.16, picture 5: each field, its label outside and its value inside,
/// then an empty row; its error beside it, or under it when it does not fit; then the buttons.
#[test]
fn a_form_shows_each_error_beside_or_under_its_field() {
    every(|case| {
        let area = content(case.size);
        let mut form = management();
        for _ in 0..12 {
            form.key(&key(KeyCode::Backspace));
        }
        typed(|event| form.key(event), "192.168.1.300");
        form.key(&key(KeyCode::Down));
        form.key(&key(KeyCode::Down));
        for _ in 0..11 {
            form.key(&key(KeyCode::Backspace));
        }
        form.key(&letter('x'));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            form.draw(area, buf, look)
        });
        let (x, text) = (area.x + 1, area.width - 1);
        let labels = 22;
        assert_eq!(screen.span(x, area.y, 2), "IP");
        assert!(screen.is((x, area.y), Token::Muted, Token::Surface));
        assert_eq!(screen.span(x + labels, area.y, 14), " 192.168.1.300");
        assert!(screen.is((x + labels, area.y), Token::RestingInk, Token::Resting));
        let long = address("192.168.1.300").unwrap_or_default();
        let beside = labels + FIELD.min(text - labels) + 2;
        let fits = |error: &str| columns(width(error) + 2) <= text - beside;
        assert!(!fits(&long));
        let under = format!("! {long}");
        let shown = screen.span(x, area.y + 1, columns(width(&under)).min(text));
        assert!(under.starts_with(shown.trim_end_matches('…')), "{shown}");
        assert!(screen.is((x, area.y + 1), Token::Bad, Token::Surface));
        assert_eq!(screen.span(x, area.y + 2, 7), "Máscara");
        let gateway = area.y + 4;
        if fits("wrong") {
            assert_eq!(screen.span(x + beside, gateway, 7), "! wrong");
            assert_eq!(screen.span(x, gateway + 1, 7), "       ");
        } else {
            assert_eq!(screen.span(x, gateway + 1, 7), "! wrong");
        }
        assert!(screen.is((x + labels, gateway), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(x + labels + 2, gateway)));
        let buttons = format!("  {}      {}  ", tr("Accept", &[]), tr("Cancel", &[]));
        assert_eq!(
            screen.span(x, area.y + 6, columns(width(&buttons))),
            buttons
        );
    });
}

/// E03-REQ-78.1, E03-REQ-78.2, E03-REQ-78.17, E03-REQ-78.22: Enter goes to the next field and from
/// the last to "Accept", which gives every value only while no field has an error; the check of
/// the form names its first field; Esc and the button that goes back are cancelled.
#[test]
fn a_form_gives_every_value_or_none() {
    every(|case| {
        let mut form = management().with_check(same_network);
        let in_field = spoken(
            case,
            "↑↓ field   type to change it   Enter next   Esc leave it as it was",
            "↑↓ campo   escribe para cambiarlo   Intro siguiente   Esc dejarlo como estaba",
        );
        assert_eq!(said(&form.hints()), in_field);
        assert!(form.typing());
        assert_eq!(form.key(&key(KeyCode::Enter)), Answer::Going);
        assert_eq!(form.key(&key(KeyCode::Enter)), Answer::Going);
        assert_eq!(form.focused_field(), Some(2));
        typed(|event| form.key(event), "0");
        assert_eq!(form.fields()[2].value(), "192.168.1.10");
        assert_eq!(form.key(&key(KeyCode::Enter)), Answer::Going);
        assert!(!form.typing());
        let on_buttons = spoken(
            case,
            "←→ button   Enter choose   ↑ field   Esc leave it as it was",
            "←→ botón   Intro elegir   ↑ campo   Esc dejarlo como estaba",
        );
        assert_eq!(said(&form.hints()), on_buttons);
        let area = content(case.size);
        let screen = drawn(case.size, case.look, |_, buf, look| {
            form.draw(area, buf, look)
        });
        assert_eq!(screen.cursor, Some(Position::new(area.x + 3, area.y + 6)));
        assert!(screen.is((area.x + 1, area.y + 6), Token::OnAccent, Token::Accent));

        let field = Field::text("IP", "192.168.1.300").with_check(address);
        let mut wrong = Form::new(vec![field], tr("Accept", &[]), tr("Cancel", &[]));
        assert_eq!(wrong.key(&key(KeyCode::Enter)), Answer::Going);
        assert_eq!(wrong.key(&key(KeyCode::Enter)), Answer::Going);
        assert_eq!(wrong.focused_field(), Some(0));
        assert!(wrong.fields()[0].error().is_some());
        for _ in 0..3 {
            wrong.key(&key(KeyCode::Backspace));
        }
        typed(|event| wrong.key(event), "30");
        assert_eq!(wrong.fields()[0].error(), None);
        assert_eq!(wrong.key(&key(KeyCode::Down)), Answer::Going);
        let values = Answer::Given(vec!["192.168.1.30".to_owned()]);
        assert_eq!(wrong.key(&key(KeyCode::Enter)), values);

        let fields = vec![
            Field::text("IP", "192.168.1.20").with_check(address),
            Field::text("Máscara", "255.255.255.0"),
            Field::text("Gateway", "10.0.0.1").with_check(address),
        ];
        let back = tr("Cancel", &[]);
        let mut apart = Form::new(fields, tr("Accept", &[]), back).with_check(same_network);
        for _ in 0..3 {
            apart.key(&key(KeyCode::Down));
        }
        assert_eq!(apart.key(&key(KeyCode::Enter)), Answer::Going);
        assert_eq!(apart.focused_field(), Some(0));
        assert_eq!(apart.fields()[0].error(), Some("the IP's"));
        assert_eq!(apart.fields()[2].error(), Some("out of the network"));

        assert_eq!(form.key(&key(KeyCode::Right)), Answer::Going);
        assert_eq!(form.key(&key(KeyCode::Enter)), Answer::Cancelled);
        assert_eq!(form.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(form.focused_field(), Some(2));
        assert_eq!(form.key(&key(KeyCode::Esc)), Answer::Cancelled);
        let mut accepted = management();
        for _ in 0..3 {
            accepted.key(&key(KeyCode::Down));
        }
        let all = ["192.168.1.20", "255.255.255.0", "192.168.1.1"].map(String::from);
        assert_eq!(
            accepted.key(&key(KeyCode::Enter)),
            Answer::Given(all.to_vec())
        );
    });
}

/// E03-REQ-78.12, EXPERIENCE.md's forms: a form taller than its place scrolls with the focus.
#[test]
fn a_long_form_scrolls_with_its_focus() {
    every(|case| {
        let area = content(case.size);
        let fields = (1..=14).map(|i| Field::text(format!("Campo {i}"), i.to_string()));
        let mut form = Form::new(fields.collect(), tr("Accept", &[]), tr("Cancel", &[]));
        let screen = drawn(case.size, case.look, |_, buf, look| {
            form.draw(area, buf, look)
        });
        let mark = (area.y..area.bottom()).map(|y| screen.cell(area.right() - 1, y).symbol());
        assert!(mark.into_iter().all(|glyph| glyph == "█" || glyph == "░"));
        for _ in 0..14 {
            form.key(&key(KeyCode::Enter));
        }
        let screen = drawn(case.size, case.look, |_, buf, look| {
            form.draw(area, buf, look)
        });
        let accept = tr("Accept", &[]);
        assert_eq!(
            screen.cursor,
            Some(Position::new(area.x + 3, area.bottom() - 1))
        );
        let buttons = screen.span(area.x + 3, area.bottom() - 1, columns(width(&accept)));
        assert_eq!(buttons, accept);
        assert!(screen.has("Campo 14"));
        assert!(!screen.has("Campo 1 "));
    });
}

/// E03-REQ-78.2, E03-REQ-78.3, picture 4: a value box gives its text, an empty one too, or
/// cancelled; Enter in its field accepts; its error goes under the field.
#[test]
fn a_value_box_gives_its_text_or_cancelled() {
    every(|case| {
        let mut value = TextBox::new("SSID", Field::text("SSID", "South-Tower"));
        let (at, screen) = boxed(case, &value);
        assert_eq!((at.width, at.height), (48, 7));
        has_border(&screen, at, "SSID", Token::Accent);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 12), " South-Tower");
        assert!(screen.is((at.x + 2, at.y + 2), Token::OnAccent, Token::Accent));
        let accept = format!("  {}  ", tr("Accept", &[]));
        assert_eq!(
            screen.span(at.x + 2, at.y + 4, columns(width(&accept))),
            accept
        );
        assert!(screen.is((at.x + 2, at.y + 4), Token::RestingInk, Token::Resting));
        assert_eq!(screen.cursor, Some(Position::new(at.x + 14, at.y + 2)));
        let picture_4 = spoken(
            case,
            "type to change it   ↓ buttons   Enter accept   Esc leave it as it was",
            "escribe para cambiarlo   ↓ botones   Intro aceptar   Esc dejarlo como estaba",
        );
        assert_eq!(said(&value.hints()), picture_4);
        assert!(value.typing());
        assert_eq!(
            value.key(&key(KeyCode::Enter)),
            Answer::Given("South-Tower".to_owned())
        );
        assert_eq!(value.key(&letter('c')), Answer::Going);
        assert_eq!(value.field().value(), "South-Towerc");
        for _ in 0..12 {
            value.key(&key(KeyCode::Backspace));
        }
        assert_eq!(value.key(&key(KeyCode::Down)), Answer::Going);
        assert!(!value.typing());
        let (_, screen) = boxed(case, &value);
        assert!(screen.is((at.x + 2, at.y + 4), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(at.x + 4, at.y + 4)));
        let on_button = spoken(
            case,
            "Enter accept   ↑ field   Esc leave it as it was",
            "Intro aceptar   ↑ campo   Esc dejarlo como estaba",
        );
        assert_eq!(said(&value.hints()), on_button);
        assert_eq!(
            value.key(&key(KeyCode::Enter)),
            Answer::Given(String::new())
        );
        assert_eq!(value.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(value.key(&key(KeyCode::Esc)), Answer::Cancelled);

        let mut wrong = TextBox::new("IP", Field::text("IP", "192.168.1.30").with_check(address));
        typed(|event| wrong.key(event), "0");
        assert_eq!(wrong.key(&key(KeyCode::Enter)), Answer::Going);
        let (at, screen) = boxed(case, &wrong);
        assert_eq!(at.height, 8);
        assert_eq!(screen.span(at.x + 2, at.y + 3, 3), "! «");
        assert!(screen.is((at.x + 2, at.y + 3), Token::Bad, Token::Surface));
    });
}

/// E03-REQ-78.2, E03-REQ-78.18: a password box gives what was written, shown as `•`.
#[test]
fn a_password_box_gives_its_text() {
    every(|case| {
        let mut password = TextBox::new("Contraseña", Field::password("Contraseña"));
        typed(|event| password.key(event), "ñandú");
        let (at, screen) = boxed(case, &password);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 7), " ••••• ");
        assert!(!screen.has("ñandú"));
        assert_eq!(
            password.key(&key(KeyCode::Enter)),
            Answer::Given("ñandú".to_owned())
        );
    });
}

/// E03-REQ-78.2, E03-REQ-78.3: a list in a box gives the row chosen, or cancelled.
#[test]
fn a_choice_box_gives_the_row_chosen() {
    every(|case| {
        let rows = ["10 MHz", "20 MHz", "40 MHz", "80 MHz"].map(|row| Row::new([row]));
        let mut choice = ChoiceBox::new("Ancho de canal", List::new(rows.to_vec()));
        let (at, screen) = boxed(case, &choice);
        has_border(&screen, at, "Ancho de canal", Token::Accent);
        // (from border to border: a space, the mark, a space and the text)
        assert_eq!(screen.span(at.x + 4, at.y + 2, 6), "10 MHz");
        assert!(screen.is((at.x + 1, at.y + 2), Token::OnAccent, Token::Accent));
        assert!(screen.is((at.right() - 2, at.y + 2), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(at.x + 4, at.y + 2)));
        assert_eq!(screen.span(at.x + 4, at.y + 5, 6), "80 MHz");
        assert_eq!(choice.key(&key(KeyCode::Down)), Answer::Going);
        assert_eq!(choice.key(&key(KeyCode::Enter)), Answer::Given(1));
        assert_eq!(choice.list().focus(), 1);
        assert_eq!(choice.key(&key(KeyCode::Esc)), Answer::Cancelled);
        let hints = spoken(
            case,
            "↑↓ choose   Enter open   Esc back",
            "↑↓ elegir   Intro abrir   Esc volver",
        );
        assert_eq!(said(&choice.hints()), hints);
    });
}

/// E03-REQ-78.7, E03-REQ-78.8, E03-REQ-78.11: a list in a box takes the columns that its labels
/// (from `{spacing.label}` to half of the row) and its values need, and a row for each row and for
/// its heading row: nothing cut and nothing to scroll where the room allows.
#[test]
fn a_choice_box_is_as_big_as_its_list() {
    every(|case| {
        let mode = "Punto de acceso PtMP airMAX ac";
        let rows = vec![
            Row::new(["Modo", mode]),
            Row::new(["Radio (WLAN0)", "activado"]),
            Row::new(["SSID", "South-Tower"]),
        ];
        let labelled = ChoiceBox::new("Inalámbrico", List::new(rows));
        let (at, screen) = boxed(case, &labelled);
        assert_eq!(at.height, 3 + 2 * boxes::EDGE);
        let x = at.x + 4 + 22;
        assert_eq!(screen.span(x, at.y + 2, columns(width(mode))), mode);
        let rows = vec![
            Row::new(["AP-North-Tower", "192.168.1.20", "LiteBeam 5AC"]),
            Row::new(["ubnt", "192.168.1.35", "NanoStation M5"]),
            Row::new(["Repetidor-Sur", "192.168.1.41", "PowerBeam 5AC"]),
            Row::new(["Cliente-7", "192.168.1.77", "LiteAP GPS"]),
        ];
        let list = List::new(rows).with_columns(["Equipo", "Dirección", "Modelo"]);
        let found = ChoiceBox::new("Equipos", list);
        let (at, screen) = boxed(case, &found);
        assert_eq!(at.height, 5 + 2 * boxes::EDGE);
        assert_eq!(screen.span(at.x + 4, at.y + 2, 6), "Equipo");
        assert_eq!(screen.span(at.x + 4, at.y + 6, 9), "Cliente-7");
        assert!(screen.has("NanoStation M5") && screen.has("PowerBeam 5AC"));
        for screen in [&boxed(case, &labelled).1, &screen] {
            for glyph in ["…", "█", "░", "↓"] {
                assert!(!screen.has(glyph), "{glyph} in {:?}", screen.rows());
            }
        }
    });
}

/// Every box and a page drawn in a place too small for them, down to none: nothing overflows.
#[test]
fn a_box_or_a_page_in_too_small_a_place_draws_what_fits() {
    let _turn = screens::speaking("en");
    let buttons = vec![tr("Cancel", &[]), "Acepto".to_owned()];
    let progress = Progress {
        done: Some((1, 2)),
        ..Progress::new("Subiendo el firmware…")
    };
    let widgets: [&dyn Draw; 5] = [
        &Confirmation::new("Términos de uso", license(), buttons, 1),
        &notice("Aviso", license()),
        &progress,
        &Page::new("Ayuda", license()),
        &Page::new("", license()),
    ];
    for widget in widgets {
        for w in 0..10 {
            for h in 0..10 {
                let mut buf = Buffer::empty(Rect::new(0, 0, 12, 12));
                let _ = widget.draw(Rect::new(1, 1, w, h), &mut buf, &screens::DARK);
            }
        }
    }
}

/// The license's text of picture 6, long enough for any window.
fn license() -> String {
    let sentence = "You have chosen a licensed country of the airOS firmware. The use of the \
                    licensed firmware is subject to the terms of its agreement. ";
    sentence.repeat(14)
}

/// E03-REQ-78.2, E03-REQ-78.3: a confirmation gives the button pressed, from the one given, or
/// cancelled; a warning's border is `{colors.warn}`.
#[test]
fn a_confirmation_gives_the_button_pressed() {
    every(|case| {
        let buttons = vec![tr("Cancel", &[]), "Acepto".to_owned()];
        let question = Confirmation::new("Aviso", "¿Seguro?", buttons, 1).kind(Kind::Warning);
        let mut question = question;
        let (at, screen) = boxed(case, &question);
        has_border(&screen, at, "Aviso", Token::Warn);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 8), "¿Seguro?");
        let cancel = tr("Cancel", &[]);
        let second = at.x + 2 + columns(width(&cancel)) + 6;
        assert_eq!(screen.span(second + 2, at.bottom() - 3, 6), "Acepto");
        assert!(screen.is((second, at.bottom() - 3), Token::OnAccent, Token::Accent));
        assert_eq!(
            screen.cursor,
            Some(Position::new(second + 2, at.bottom() - 3))
        );
        assert!(question.seen());
        let hints = spoken(
            case,
            "←→ button   Enter choose   Esc cancel",
            "←→ botón   Intro elegir   Esc cancelar",
        );
        assert_eq!(said(&question.hints()), hints);
        assert_eq!(question.key(&key(KeyCode::Enter)), Answer::Given(1));
        assert_eq!(question.key(&key(KeyCode::Left)), Answer::Going);
        assert_eq!(question.key(&key(KeyCode::Enter)), Answer::Given(0));
        assert_eq!(question.key(&key(KeyCode::Esc)), Answer::Cancelled);
        let error = Confirmation::new("Error", "No.", vec![tr("Got it", &[])], 0).kind(Kind::Error);
        let (at, screen) = boxed(case, &error);
        has_border(&screen, at, "Error", Token::Bad);
    });
}

/// E03-REQ-78.12, E03-REQ-78.14, E03-REQ-78.15, picture 6: a confirmation taller than its place
/// shows its scroll mark and what is left; Enter goes a page down until its end was seen, and
/// only then presses.
#[test]
fn a_long_confirmation_pages_down_before_it_presses() {
    every(|case| {
        let buttons = vec![tr("Cancel", &[]), "Acepto".to_owned()];
        let mut terms = Confirmation::new("Términos de uso", license(), buttons, 1);
        let (at, screen) = boxed(case, &terms);
        assert_eq!(at.height, content(case.size).height);
        assert!(!terms.seen());
        // (the text's rows, then `↓` with what is left, an empty row, the buttons and an empty row)
        let mark = (at.y + 2..at.bottom() - 5).map(|y| screen.cell(at.right() - 3, y).symbol());
        assert!(mark.into_iter().all(|glyph| glyph == "█" || glyph == "░"));
        let left = screen.span(at.x + 2, at.bottom() - 5, 2);
        assert_eq!(left, "↓ ");
        let hints = spoken(
            case,
            "↑↓ read   Enter page down   ←→ button   Esc cancel",
            "↑↓ leer   Intro bajar   ←→ botón   Esc cancelar",
        );
        assert_eq!(said(&terms.hints()), hints);
        let mut pages = 0;
        while !terms.seen() {
            assert_eq!(terms.key(&key(KeyCode::Enter)), Answer::Going);
            let _ = boxed(case, &terms);
            pages += 1;
            assert!(pages < 20);
        }
        assert!(pages >= 1);
        let (_, screen) = boxed(case, &terms);
        assert_eq!(screen.span(at.x + 2, at.bottom() - 5, 2), "  ");
        assert!(said(&terms.hints()).contains(&spoken(case, "Enter choose", "Intro elegir")));
        assert_eq!(terms.key(&key(KeyCode::Up)), Answer::Going);
        assert_eq!(terms.key(&key(KeyCode::Enter)), Answer::Given(1));
    });
}

/// E03-REQ-78.2: a notice has "Got it" alone, and gives that it was seen, Esc too.
#[test]
fn a_notice_is_seen() {
    every(|case| {
        let mut seen = notice("Aviso", "La antena se ha reiniciado.");
        let (at, screen) = boxed(case, &seen);
        let got_it = spoken(case, "  Got it  ", "  Entendido  ");
        assert_eq!(
            screen.span(at.x + 2, at.bottom() - 3, columns(width(&got_it))),
            got_it
        );
        let hints = spoken(case, "Enter close   Esc close", "Intro cerrar   Esc cerrar");
        assert_eq!(said(&seen.hints()), hints);
        assert_eq!(seen.key(&key(KeyCode::Esc)), Answer::Given(0));
        assert_eq!(seen.key(&key(KeyCode::Enter)), Answer::Given(0));
    });
}

/// E03-REQ-78.2, E03-REQ-78.3: a progress says what it does, how much is done as a meter, and the
/// seconds; Esc stops it only when it can be stopped.
#[test]
fn a_progress_says_what_it_does_and_the_seconds() {
    every(|case| {
        let mut progress = Progress {
            doing: "Subiendo el firmware…".to_owned(),
            done: Some((1, 2)),
            seconds: 12,
            stoppable: true,
        };
        let (at, screen) = boxed(case, &progress);
        has_border(&screen, at, "", Token::Accent);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 21), "Subiendo el firmware…");
        let inside = at.width - 4;
        let meter = screen.span(at.x + 2, at.y + 3, inside);
        let half = usize::from(inside / 2);
        assert_eq!(
            meter,
            "█".repeat(half) + &"░".repeat(usize::from(inside) - half)
        );
        assert!(screen.is((at.x + 2, at.y + 3), Token::Ok, Token::Surface));
        assert_eq!(screen.span(at.x + 2, at.y + 4, 4), "12 s");
        assert_eq!(screen.cursor, None);
        assert_eq!(
            said(&progress.hints()),
            spoken(case, "Esc stop", "Esc detener")
        );
        assert_eq!(progress.key(&key(KeyCode::Enter)), Answer::Ignored);
        assert_eq!(progress.key(&key(KeyCode::Esc)), Answer::Cancelled);
        progress.stoppable = false;
        assert_eq!(progress.key(&key(KeyCode::Esc)), Answer::Ignored);
        assert_eq!(said(&progress.hints()), "");
    });
}
