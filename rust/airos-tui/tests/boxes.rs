//! The widgets that are written in, and the boxes (E03-REQ-78 to 78.22): a field, a password field,
//! a form, also as a value box, on C17's (E03-REQ-49.5 to 49.12, 49.21 to 49.23), a list, a
//! confirmation, a notice and a progress. Each at 98×30, 80×22 and 60×18, in English and Spanish, with
//! every look; `screens::drawn` checks every drawing's colors and symbols.

mod screens;

use std::sync::Arc;

use airos_tui::ui::boxes;
use airos_tui::ui::field::Field;
use airos_tui::ui::form::{FIELD, Form};
use airos_tui::ui::list::{List, Row};
use airos_tui::ui::notice::{Confirmation, notice};
use airos_tui::ui::page::Page;
use airos_tui::ui::progress::Progress;
use airos_tui::ui::scroll::more;
use airos_tui::ui::text::{width, wrap};
use airos_tui::ui::theme::{Kind, Token};
use airos_tui::ui::valuebox::ChoiceBox;
use airos_tui::ui::widget::{Answer, Draw, columns};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::fields::{address, number};
use airos_tui_flows::prompt::{self, Held, Kind as Takes, Level, Problem};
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
        let mut field = Field::text("North");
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
        let mut long = Field::text("x".repeat(30) + "end");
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
        let nul = Field::text("a\0b\0c");
        assert_eq!(nul.value(), "abc");
        let screen = drawn(case.size, case.look, |_, buf, look| {
            nul.draw_value(row, buf, true, look)
        });
        assert_eq!(screen.span(area.x, area.y, 5), " abc ");
        assert_eq!(screen.cursor, Some(Position::new(area.x + 4, area.y)));
    });
}

/// E03-REQ-78.18: a password field shows `•` for each character, also of one that it starts with
/// (E03-REQ-49.7).
#[test]
fn a_password_field_shows_a_bullet_for_each_character() {
    every(|case| {
        let mut field = Field::password("");
        assert!(field.is_password());
        assert_eq!(field.value(), "");
        typed(|event| field.key(event), "sécret ñ");
        assert!(Field::password("sécret ñ").value() == field.value());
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

/// A field of C17.
fn text(label: &str, start: &str) -> prompt::Field {
    prompt::Field::new(label, Takes::Text(start.to_owned()))
}

/// One with the check of an address, in the words of the flows.
fn of_address(label: &str, start: &str) -> prompt::Field {
    text(label, start).with_check(|text| address(text, false).err())
}

/// A form with no title, whose Enter in its last field goes to the buttons.
fn form(fields: Vec<prompt::Field>) -> prompt::Form {
    prompt::Form {
        title: String::new(),
        text: String::new(),
        fields,
        accept: tr("Accept", &[]),
        back: tr("Cancel", &[]),
        focus: 0,
        enter_accepts: false,
    }
}

fn opened(form: prompt::Form) -> Form {
    Form::new(Arc::new(form))
}

/// Picture 5's form: the IP, its mask and the gateway.
fn management() -> Form {
    opened(form(vec![
        of_address("IP", "192.168.1.20"),
        text("Máscara", "255.255.255.0"),
        of_address("Gateway", "192.168.1.1"),
    ]))
}

fn held<const N: usize>(texts: [&str; N]) -> Vec<Held> {
    texts.map(|text| Held::Text(text.to_owned())).to_vec()
}

/// Whether it gave those values. (They have no `Debug`: one may be a password.)
fn gives(answer: Answer<Vec<Held>>, values: &[Held]) -> bool {
    matches!(answer, Answer::Given(given) if given == values)
}

fn goes_on(answer: Answer<Vec<Held>>) -> bool {
    matches!(answer, Answer::Going)
}

fn wiped(form: &mut Form, letters: usize) {
    for _ in 0..letters {
        form.key(&key(KeyCode::Backspace));
    }
}

/// The form drawn in the content's place.
fn placed_form(case: &Case, form: &Form) -> (Rect, Drawn) {
    let area = content(case.size);
    let screen = drawn(case.size, case.look, |_, buf, look| {
        form.draw(area, buf, look)
    });
    (area, screen)
}

/// The lines of `text` from the column `x`, whole, from that row on; the row after them.
fn paragraph(screen: &Drawn, text: &str, at: (u16, u16), across: u16) -> u16 {
    let mut y = at.1;
    for line in wrap(text, usize::from(across)) {
        assert_eq!(screen.span(at.0, y, columns(width(&line))), line);
        y += 1;
    }
    y
}

/// E03-REQ-78.3, E03-REQ-78.16, picture 5: each field, its label outside and its value inside,
/// then an empty row; its error beside it, or whole under it when it does not fit (E03-REQ-49.3); then
/// the buttons. E03-REQ-49.9: in the words of the flows, at each key.
#[test]
fn a_form_shows_each_error_beside_or_under_its_field() {
    every(|case| {
        let mut form = opened(prompt::Form {
            fields: vec![
                of_address("IP", "192.168.1.20"),
                text("Máscara", "255.255.255.0"),
                text("Gateway", "192.168.1.1")
                    .with_check(|text| (text == "x").then(|| "wrong".to_owned())),
            ],
            ..form(Vec::new())
        });
        wiped(&mut form, 12);
        typed(|event| form.key(event), "192.168.1.300");
        form.key(&key(KeyCode::Down));
        form.key(&key(KeyCode::Down));
        wiped(&mut form, 11);
        form.key(&letter('x'));
        let (area, screen) = placed_form(case, &form);
        let (x, text) = (area.x + 1, area.width - 1);
        let labels = 22;
        assert_eq!(screen.span(x, area.y, 2), "IP");
        assert!(screen.is((x, area.y), Token::Muted, Token::Surface));
        assert_eq!(screen.span(x + labels, area.y, 14), " 192.168.1.300");
        assert!(screen.is((x + labels, area.y), Token::RestingInk, Token::Resting));
        let long = address("192.168.1.300", false).unwrap_err();
        let beside = labels + FIELD.min(text - labels) + 2;
        let fits = |error: &str| columns(width(error) + 2) <= text - beside;
        assert!(!fits(&long));
        let mask = paragraph(&screen, &format!("! {long}"), (x, area.y + 1), text);
        assert!(screen.is((x, area.y + 1), Token::Bad, Token::Surface));
        assert_eq!(screen.span(x, mask, 7), "Máscara");
        let gateway = mask + 2;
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
            screen.span(x, gateway + 2, columns(width(&buttons))),
            buttons
        );
    });
}

/// E03-REQ-78.1, E03-REQ-78.2, E03-REQ-78.17, E03-REQ-78.22: Enter goes to the next field and from
/// the last to "Accept", which gives every value only while no field has an error; Esc and the button
/// that goes back are cancelled.
#[test]
fn a_form_gives_every_value_or_none() {
    every(|case| {
        let mut form = management();
        let in_field = spoken(
            case,
            "↑↓ field   type to change it   Enter next   Esc leave it as it was",
            "↑↓ campo   escribe para cambiarlo   Intro siguiente   Esc dejarlo como estaba",
        );
        assert_eq!(said(&form.hints()), in_field);
        assert!(form.typing());
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        assert_eq!(form.focused_field(), Some(2));
        typed(|event| form.key(event), "0");
        assert_eq!(form.values()[2].text(), "192.168.1.10");
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        assert!(!form.typing());
        let on_buttons = spoken(
            case,
            "←→ button   Enter choose   ↑ field   Esc leave it as it was",
            "←→ botón   Intro elegir   ↑ campo   Esc dejarlo como estaba",
        );
        assert_eq!(said(&form.hints()), on_buttons);
        let (area, screen) = placed_form(case, &form);
        assert_eq!(screen.cursor, Some(Position::new(area.x + 3, area.y + 6)));
        assert!(screen.is((area.x + 1, area.y + 6), Token::OnAccent, Token::Accent));

        // E03-REQ-49.9: "Accept" gives nothing until each one is right, from both fields.
        let mut wrong = opened(self::form(vec![
            of_address("IP", "192.168.1.300"),
            prompt::Field::new(
                "Pings",
                Takes::Number {
                    start: "11".to_owned(),
                    from: 1,
                    to: 10,
                },
            ),
        ]));
        assert!(wrong.errors(0).is_empty() && wrong.errors(1).is_empty());
        wrong.key(&key(KeyCode::Down));
        wrong.key(&key(KeyCode::Down));
        assert!(goes_on(wrong.key(&key(KeyCode::Enter))));
        assert_eq!(wrong.focused_field(), Some(0));
        let not_one = address("192.168.1.300", false).unwrap_err();
        assert_eq!(wrong.errors(0), [not_one]);
        assert_eq!(wrong.errors(1), [number("11", 1, 10).unwrap_err()]);
        wiped(&mut wrong, 3);
        assert_eq!(wrong.errors(0).len(), 1);
        typed(|event| wrong.key(event), "30");
        assert!(wrong.errors(0).is_empty());
        for _ in 0..2 {
            wrong.key(&key(KeyCode::Down));
        }
        assert!(goes_on(wrong.key(&key(KeyCode::Enter))));
        assert_eq!(wrong.focused_field(), Some(1));
        typed(|event| wrong.key(event), "x");
        assert_eq!(wrong.errors(1), [number("11x", 1, 10).unwrap_err()]);
        wiped(&mut wrong, 2);
        assert!(wrong.errors(1).is_empty());
        wrong.key(&key(KeyCode::Down));
        let values = held(["192.168.1.30", "1"]);
        assert!(gives(wrong.key(&key(KeyCode::Enter)), &values));

        assert!(goes_on(form.key(&key(KeyCode::Right))));
        assert!(matches!(form.key(&key(KeyCode::Enter)), Answer::Cancelled));
        assert!(goes_on(form.key(&key(KeyCode::Up))));
        assert_eq!(form.focused_field(), Some(2));
        assert!(matches!(form.key(&key(KeyCode::Esc)), Answer::Cancelled));
        let mut accepted = management();
        for _ in 0..3 {
            accepted.key(&key(KeyCode::Down));
        }
        let all = held(["192.168.1.20", "255.255.255.0", "192.168.1.1"]);
        assert!(gives(accepted.key(&key(KeyCode::Enter)), &all));
    });
}

fn problem(text: &str, fields: &[usize]) -> Problem {
    Problem {
        level: Level::Error,
        text: text.to_owned(),
        fields: fields.to_vec(),
    }
}

/// E03-REQ-49.14, 49.23: what the flow found: each beside the first field in sight that it names, the
/// focus on the first of those; those that name none in sight, whole above the buttons.
#[test]
fn a_form_shows_what_its_flow_found() {
    every(|case| {
        let shows = || {
            let hidden = text("Oculto", "").only_if(|_| false);
            opened(form(vec![
                of_address("IP", "192.168.1.20"),
                hidden,
                of_address("Gateway", "10.0.0.1"),
            ]))
        };
        let mut apart = shows();
        for _ in 0..2 {
            apart.key(&key(KeyCode::Down));
        }
        assert!(!apart.typing());
        apart.set_problems(&[
            problem("fuera de la red", &[2]),
            problem("la IP", &[1, 0]),
            problem("no nombra a nadie", &[]),
            problem("nombra al oculto", &[1]),
        ]);
        assert_eq!(apart.focused_field(), Some(0));
        assert_eq!(apart.errors(0), ["la IP"]);
        assert_eq!(apart.errors(2), ["fuera de la red"]);
        let (area, screen) = placed_form(case, &apart);
        let (_, buttons) = screen.find(&tr("Cancel", &[])).unwrap();
        for (said, above) in [("! no nombra a nadie", 3), ("! nombra al oculto", 2)] {
            assert_eq!(screen.find(said), Some((area.x + 1, buttons - above)));
            let at = (area.x + 1, buttons - above);
            assert!(screen.is(at, Token::Bad, Token::Surface));
        }
        assert!(screen.has("! la IP") && screen.has("! fuera de la red"));
        // (those of no field go with the next change of any, and each one with its own)
        typed(|event| apart.key(event), "1");
        let (_, screen) = placed_form(case, &apart);
        assert!(!screen.has("nombra") && !screen.has("! la IP"));
        assert!(screen.has("! fuera de la red"));
        // They stop nothing by themselves: the flow is asked again.
        wiped(&mut apart, 1);
        for _ in 0..2 {
            apart.key(&key(KeyCode::Down));
        }
        let values = held(["192.168.1.20", "", "10.0.0.1"]);
        assert!(gives(apart.key(&key(KeyCode::Enter)), &values));
        // With none of a field, the focus stays where it was.
        let mut stays = shows();
        for _ in 0..2 {
            stays.key(&key(KeyCode::Down));
        }
        stays.set_problems(&[problem("no nombra a nadie", &[])]);
        assert_eq!(stays.focused_field(), None);
    });
}

/// E03-REQ-49.10, 49.21, picture E3: the login's form, whose reason stays until its text changes, and
/// does not stop "Connect"; its title, and its help under a rule.
#[test]
fn a_reason_to_start_with_stops_nothing() {
    every(|case| {
        let help = tr(
            "The password is asked on screen or taken from AIROS_PASSWORD.",
            &[],
        );
        let reason = tr("Wrong user or password.", &[]);
        let password =
            prompt::Field::new(tr("Password", &[]), Takes::Password("made-up".to_owned()));
        let mut login = opened(prompt::Form {
            title: "Conectar con 192.168.1.20".to_owned(),
            fields: vec![
                text(&tr("User", &[]), "ubnt").with_help(&help),
                password.with_help(&help).with_reason(Some(reason.clone())),
            ],
            accept: tr("Connect", &[]),
            back: tr("Back", &[]),
            focus: 1,
            enter_accepts: true,
            ..form(Vec::new())
        });
        assert_eq!(login.focused_field(), Some(1));
        let (area, screen) = placed_form(case, &login);
        let title = "─ Conectar con 192.168.1.20 ─";
        assert_eq!(screen.find(title), Some((area.x + 1, area.y)));
        let shown = format!("! {reason}");
        let (_, at) = screen.find(&shown).unwrap();
        let (_, value) = screen.find(" ••••••• ").unwrap();
        assert!(at == value || at == value + 1);
        assert_eq!(screen.cursor.map(|at| at.y), Some(value));
        let rule = area.bottom() - 3;
        assert_eq!(screen.span(area.x, rule, 3), "───");
        paragraph(&screen, &help, (area.x + 1, rule + 1), area.width - 2);
        let accepts = spoken(case, "Enter accept", "Intro aceptar");
        assert!(said(&login.hints()).contains(&accepts));
        let values = held(["ubnt", "made-up"]);
        assert!(gives(login.key(&key(KeyCode::Enter)), &values));
        // (a key that writes nothing leaves it)
        login.key(&key(KeyCode::Left));
        login.key(&key(KeyCode::Up));
        assert!(placed_form(case, &login).1.has(&shown));
        login.key(&key(KeyCode::Down));
        login.key(&key(KeyCode::End));
        typed(|event| login.key(event), "c");
        assert!(!placed_form(case, &login).1.has(&shown));
        let values = held(["ubnt", "made-upc"]);
        assert!(gives(login.key(&key(KeyCode::Enter)), &values));
    });
}

/// C17's five kinds of field, each with its value.
fn kinds() -> prompt::Form {
    let bands = ["10 MHz", "20 MHz", "40 MHz"].map(str::to_owned).to_vec();
    let count = Takes::Number {
        start: "5".to_owned(),
        from: 1,
        to: 10,
    };
    form(vec![
        text("SSID", "Torre"),
        prompt::Field::new("Clave", Takes::Password("made-up".to_owned())),
        prompt::Field::new("Pings", count),
        prompt::Field::new(
            "Canal",
            Takes::OneOf {
                rows: bands,
                start: 1,
            },
        ),
        prompt::Field::new("Cifrado", Takes::YesNo(true)),
    ])
}

/// E03-REQ-49.7, 49.8: each kind starts with its value and gives it back as C17's; Enter opens the list
/// of the last two, where Esc leaves the field as it was.
#[test]
fn a_form_takes_the_five_kinds_of_field() {
    every(|case| {
        let mut form = opened(kinds());
        let (_, screen) = placed_form(case, &form);
        let [yes, no] = ["Yes", "No"].map(|text| tr(text, &[]));
        for shown in [
            " Torre ",
            " ••••••• ",
            " 5 ",
            " 20 MHz ",
            &format!(" {yes} "),
        ] {
            assert!(screen.has(shown), "{shown}: {:?}", screen.rows());
        }
        let mut values = held(["Torre", "made-up", "5"]);
        values.extend([Held::Row(1), Held::Is(true)]);
        assert!(form.values() == values);

        for _ in 0..3 {
            assert!(form.typing());
            form.key(&key(KeyCode::Enter));
        }
        assert!(!form.typing());
        assert!(matches!(form.key(&letter('c')), Answer::Ignored));
        let opens = spoken(
            case,
            "↑↓ field   Enter open   Esc leave it as it was",
            "↑↓ campo   Intro abrir   Esc dejarlo como estaba",
        );
        assert_eq!(said(&form.hints()), opens);
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        let list = form.list().unwrap();
        assert_eq!((list.list().focus(), list.list().rows().len()), (1, 3));
        let (at, screen) = boxed(case, list);
        has_border(&screen, at, "Canal", Token::Accent);
        assert!(!form.typing());
        form.key(&key(KeyCode::Down));
        assert!(goes_on(form.key(&key(KeyCode::Esc))));
        assert!(form.list().is_none());
        assert!(form.values() == values);
        form.key(&key(KeyCode::Enter));
        form.key(&key(KeyCode::Down));
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        assert!(form.list().is_none());
        assert!(form.values()[3] == Held::Row(2));

        form.key(&key(KeyCode::Down));
        form.key(&key(KeyCode::Enter));
        let rows = form.list().unwrap().list().rows();
        assert_eq!([&rows[0].cells[0], &rows[1].cells[0]], [&yes, &no]);
        form.key(&key(KeyCode::Down));
        form.key(&key(KeyCode::Enter));
        assert!(form.values()[4] == Held::Is(false));
        assert!(placed_form(case, &form).1.has(&format!(" {no} ")));
        form.key(&key(KeyCode::Enter));
        assert_eq!(form.list().unwrap().list().focus(), 1);
        form.key(&key(KeyCode::Esc));
        form.key(&key(KeyCode::Down));
        values.truncate(3);
        values.extend([Held::Row(2), Held::Is(false)]);
        assert!(gives(form.key(&key(KeyCode::Enter)), &values));
    });
}

/// E03-REQ-49.11, 49.12, 49.22: a field that applies only with the yes of the one before it.
#[test]
fn a_field_that_does_not_apply_is_not_shown() {
    let _turn = screens::speaking("en");
    let shows = |enter_accepts| {
        let gateway = of_address("Gateway", "192.168.1.1");
        opened(prompt::Form {
            enter_accepts,
            ..form(vec![
                text("IP", "192.168.1.20"),
                prompt::Field::new("Router", Takes::YesNo(true)),
                gateway.only_if(|values| values[1] == Held::Is(true)),
            ])
        })
    };
    let says = |form: &mut Form, yes: bool| {
        form.key(&key(KeyCode::Enter));
        form.key(&key(if yes { KeyCode::Home } else { KeyCode::End }));
        form.key(&key(KeyCode::Enter));
    };
    let case = Case {
        size: (80, 22),
        language: "en",
        look: screens::DARK,
    };
    for enter_accepts in [false, true] {
        let mut form = shows(enter_accepts);
        form.key(&key(KeyCode::Down));
        form.key(&key(KeyCode::Down));
        typed(|event| form.key(event), "x"); // (an error in it)
        assert_eq!(form.errors(2).len(), 1);
        assert!(goes_on(form.key(&key(KeyCode::Enter))));
        if enter_accepts {
            // (it accepts from there, and it is wrong)
            assert_eq!(form.focused_field(), Some(2));
            form.key(&key(KeyCode::Up));
        } else {
            assert_eq!(form.focused_field(), None);
            form.key(&key(KeyCode::Up));
            form.key(&key(KeyCode::Up));
        }
        assert_eq!(form.focused_field(), Some(1));
        says(&mut form, false);
        assert!(!placed_form(&case, &form).1.has("Gateway"));
        // (it is the last one in sight now: Enter opens its list, whatever the flow says)
        form.key(&key(KeyCode::Enter));
        assert!(form.list().is_some());
        form.key(&key(KeyCode::Esc));
        form.key(&key(KeyCode::Down));
        assert_eq!(form.focused_field(), None);
        let mut values = held(["192.168.1.20", "", "192.168.1.1x"]);
        values[1] = Held::Is(false);
        assert!(gives(form.key(&key(KeyCode::Enter)), &values));
        form.key(&key(KeyCode::Up));
        assert_eq!(form.focused_field(), Some(1));
        says(&mut form, true);
        let (_, screen) = placed_form(&case, &form);
        assert!(screen.has("Gateway") && screen.has("192.168.1.1x"));
        assert!(screen.has("! \"192.168.1.1x\" is not a valid"));
        form.key(&key(KeyCode::Down));
        wiped(&mut form, 1);
        let answer = form.key(&key(KeyCode::Enter));
        let mut values = held(["192.168.1.20", "", "192.168.1.1"]);
        values[1] = Held::Is(true);
        assert_eq!(gives(answer, &values), enter_accepts);
        assert_eq!(form.focused_field().is_none(), !enter_accepts);
    }
}

/// E03-REQ-78.12, EXPERIENCE.md's forms: a form taller than its place scrolls with the focus.
#[test]
fn a_long_form_scrolls_with_its_focus() {
    every(|case| {
        let fields = (1..=14).map(|i| text(&format!("Campo {i}"), &i.to_string()));
        let mut form = opened(form(fields.collect()));
        let (area, screen) = placed_form(case, &form);
        let mark = (area.y..area.bottom()).map(|y| screen.cell(area.right() - 1, y).symbol());
        assert!(mark.into_iter().all(|glyph| glyph == "█" || glyph == "░"));
        // (a row and an empty one for each field, and the buttons; the last row in sight says what is left)
        let left = more(14 * 2 + 1 - usize::from(area.height - 1));
        let last = area.bottom() - 1;
        assert_eq!(screen.find(&left), Some((area.x + 1, last)));
        for _ in 0..14 {
            form.key(&key(KeyCode::Enter));
        }
        let (_, screen) = placed_form(case, &form);
        let accept = tr("Accept", &[]);
        assert_eq!(screen.cursor, Some(Position::new(area.x + 3, last - 1)));
        let buttons = screen.span(area.x + 3, last - 1, columns(width(&accept)));
        assert_eq!(buttons, accept);
        assert_eq!(screen.span(area.x, last, area.width - 1).trim(), "");
        assert!(screen.has("Campo 14"));
        assert!(!screen.has("Campo 1 "));
    });
}

/// E03-REQ-49.23: what names no field is in sight with the last field, from which Enter accepts, and with
/// the buttons, also in a form that scrolls; the focus stays.
#[test]
fn what_names_no_field_is_in_sight() {
    every(|case| {
        for on_buttons in [false, true] {
            let fields = (1..=14).map(|i| text(&format!("Campo {i}"), &i.to_string()));
            let mut long = opened(prompt::Form {
                enter_accepts: true,
                ..form(fields.collect())
            });
            for _ in 0..13 {
                long.key(&key(KeyCode::Enter));
            }
            if on_buttons {
                long.key(&key(KeyCode::Down));
            }
            let _ = placed_form(case, &long);
            let accepted = long.key(&key(KeyCode::Enter));
            assert!(matches!(accepted, Answer::Given(_)));
            let problems = ["no nombra a nadie", "tampoco este"].map(|text| problem(text, &[]));
            long.set_problems(&problems);
            let focus = (!on_buttons).then_some(13);
            assert_eq!(long.focused_field(), focus);
            let (_, screen) = placed_form(case, &long);
            assert!(screen.has("! no nombra a nadie") && screen.has("! tampoco este"));
            assert!(screen.has("Campo 14") && screen.cursor.is_some());
        }
    });
}

/// Every line of `text` is in one of the windows that ↑ goes through, from the first one drawn.
fn scrolled_up(text: &str, across: usize, mut draws: impl FnMut() -> Drawn) {
    let mut left: Vec<String> = wrap(text, across);
    for _ in 0..200 {
        let screen = draws();
        left.retain(|line| !screen.has(line));
        if left.is_empty() {
            break;
        }
    }
    assert!(left.is_empty(), "never shown: {left:?}");
}

/// E03-REQ-49.3: a text longer than the window is read with ↑ from the first field or the first row,
/// and the next key goes back to the focus.
#[test]
fn what_is_above_the_focus_is_read_with_the_up_arrow() {
    let _turn = screens::speaking("en");
    for size in screens::SIZES {
        let case = &Case {
            size,
            language: "en",
            look: screens::DARK,
        };
        let long = license();
        let one = || vec![text("SSID", "Torre")];
        let two = || vec![text("SSID", "Torre"), text("Otro", "Dos")];
        for (fields, across) in [(two(), content(case.size).width - 3), (one(), 0)] {
            let mut form = opened(prompt::Form {
                title: "Condiciones".to_owned(),
                text: long.clone(),
                ..form(fields)
            });
            let draws = |form: &Form| match form.is_box() {
                true => boxed(case, form),
                false => placed_form(case, form),
            };
            let (at, screen) = draws(&form);
            assert!(screen.has("Torre") && screen.cursor.is_some());
            let across = if across == 0 { at.width - 6 } else { across };
            scrolled_up(&long, usize::from(across), || {
                let (_, screen) = draws(&form);
                form.key(&key(KeyCode::Up));
                screen
            });
            typed(|event| form.key(event), "e");
            let (_, screen) = draws(&form);
            assert!(screen.has("Torree") && screen.cursor.is_some());
        }
        let rows = ["10 MHz", "20 MHz"].map(str::to_owned).to_vec();
        let mut choice = ChoiceBox::of("Canal", rows, 1).with_text(long.clone());
        let (at, screen) = boxed(case, &choice);
        assert!(screen.has("20 MHz") && screen.cursor.is_some());
        assert!(matches!(choice.key(&key(KeyCode::Up)), Answer::Going));
        assert_eq!(choice.list().focus(), 0);
        scrolled_up(&long, usize::from(at.width - 4), || {
            let (_, screen) = boxed(case, &choice);
            choice.key(&key(KeyCode::Up));
            screen
        });
        assert!(matches!(choice.key(&key(KeyCode::Down)), Answer::Going));
        assert!(boxed(case, &choice).1.has("20 MHz"));
        assert!(matches!(choice.key(&key(KeyCode::Enter)), Answer::Given(1)));
    }
}

/// E03-REQ-49.5, 78.2, 78.3, picture 4: a form of one field is a value box: it gives its text, an empty
/// one too, or cancelled; Enter in its field accepts; its error goes under the field.
#[test]
fn a_value_box_gives_its_text_or_cancelled() {
    every(|case| {
        let of = |title: &str, field: prompt::Field| {
            opened(prompt::Form {
                title: title.to_owned(),
                ..form(vec![field])
            })
        };
        // (a label that is its title is said once)
        let mut value = of("SSID", text("SSID", "South-Tower"));
        assert!(value.is_box());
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
        let south = held(["South-Tower"]);
        assert!(gives(value.key(&key(KeyCode::Enter)), &south));
        assert!(goes_on(value.key(&letter('c'))));
        assert!(value.values() == held(["South-Towerc"]));
        wiped(&mut value, 12);
        assert!(goes_on(value.key(&key(KeyCode::Down))));
        assert!(!value.typing());
        let (_, screen) = boxed(case, &value);
        assert!(screen.is((at.x + 2, at.y + 4), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(at.x + 4, at.y + 4)));
        let on_button = spoken(
            case,
            "←→ button   Enter choose   ↑ field   Esc leave it as it was",
            "←→ botón   Intro elegir   ↑ campo   Esc dejarlo como estaba",
        );
        assert_eq!(said(&value.hints()), on_button);
        assert!(gives(value.key(&key(KeyCode::Enter)), &held([""])));
        assert!(goes_on(value.key(&key(KeyCode::Up))));
        assert!(matches!(value.key(&key(KeyCode::Esc)), Answer::Cancelled));

        // Its label over its value, its help under its buttons, and its error whole.
        let ip = of_address("Dirección del equipo", "192.168.1.30").with_help("Una IPv4.");
        let mut wrong = of("IP", ip);
        typed(|event| wrong.key(event), "0");
        assert!(goes_on(wrong.key(&key(KeyCode::Enter))));
        let (at, screen) = boxed(case, &wrong);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 20), "Dirección del equipo");
        assert!(screen.is((at.x + 2, at.y + 2), Token::Muted, Token::Surface));
        assert_eq!(screen.span(at.x + 2, at.y + 3, 14), " 192.168.1.300");
        let error = address("192.168.1.300", false).unwrap_err();
        let under = (at.x + 2, at.y + 4);
        assert!(screen.is(under, Token::Bad, Token::Surface));
        let y = paragraph(&screen, &format!("! {error}"), under, at.width - 4);
        assert_eq!(screen.find(&accept), Some((at.x + 2, y + 1)));
        assert_eq!(screen.find("Una IPv4."), Some((at.x + 2, y + 3)));
        assert_eq!(at.bottom(), y + 6);
    });
}

/// E03-REQ-78.2, E03-REQ-78.18: a password box gives what was written, shown as `•`.
#[test]
fn a_password_box_gives_its_text() {
    every(|case| {
        let field = prompt::Field::new("Contraseña", Takes::Password(String::new()));
        let mut password = opened(prompt::Form {
            title: "Contraseña".to_owned(),
            ..form(vec![field])
        });
        typed(|event| password.key(event), "ñandú");
        let (at, screen) = boxed(case, &password);
        assert_eq!(screen.span(at.x + 2, at.y + 2, 7), " ••••• ");
        assert!(!screen.has("ñandú"));
        assert!(gives(password.key(&key(KeyCode::Enter)), &held(["ñandú"])));
    });
}

/// E03-REQ-49.8: a form whose one field is a list, or of yes or no, opens it with Enter.
#[test]
fn a_value_box_of_a_list_opens_it() {
    every(|case| {
        let field = kinds().fields.swap_remove(3);
        let mut value = opened(form(vec![field]));
        assert!(!value.typing());
        let opens = spoken(
            case,
            "↓ buttons   Enter open   Esc leave it as it was",
            "↓ botones   Intro abrir   Esc dejarlo como estaba",
        );
        assert_eq!(said(&value.hints()), opens);
        assert!(goes_on(value.key(&key(KeyCode::Enter))));
        value.key(&key(KeyCode::Up));
        value.key(&key(KeyCode::Enter));
        assert!(boxed(case, &value).1.has(" 10 MHz "));
        value.key(&key(KeyCode::Down));
        let answer = value.key(&key(KeyCode::Enter));
        assert!(gives(answer, &[Held::Row(0)]));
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

/// E03-REQ-78.12: a list under a text, taller than its place: a page is what is in sight, its rows end
/// before the scroll mark, as those of a list by itself, and the last row says what is left.
#[test]
fn a_long_list_under_a_text_goes_by_pages() {
    every(|case| {
        let mut rows: Vec<String> = (1..=40).map(|i| format!("Canal {i}")).collect();
        rows[1] = "x".repeat(50);
        let mut choice = ChoiceBox::of("Canal", rows, 0).with_text("Elige uno.");
        let (at, screen) = boxed(case, &choice);
        let (first, mark) = (at.y + 4, at.right() - 2);
        assert_eq!(screen.span(at.x + 4, first, 7), "Canal 1");
        assert!(screen.is((mark - 2, first), Token::OnAccent, Token::Accent));
        assert!(screen.is((mark - 1, first), Token::Ink, Token::Surface));
        let widest = screen.span(at.x + 4, first + 1, mark - at.x - 4);
        let shown = usize::from(mark - at.x - 4) - 1;
        assert_eq!(widest, format!("{}… ", "x".repeat(shown - 1)));
        for y in at.y + 2..at.bottom() - 2 {
            assert!(["█", "░"].contains(&screen.cell(mark, y).symbol()), "{y}");
        }
        // (the text, an empty row and 40 rows)
        let page = usize::from(at.height - 2 * boxes::EDGE) - 1;
        let left = screen.find(&more(2 + 40 - page));
        assert_eq!(left, Some((at.x + 2, at.bottom() - 3)));

        choice.key(&key(KeyCode::PageDown));
        assert_eq!(choice.list().focus(), page);
        let (_, screen) = boxed(case, &choice);
        assert!(screen.has(&format!("Canal {} ", page + 1)) && screen.cursor.is_some());
        choice.key(&key(KeyCode::PageDown));
        let last = (2 * page).min(39);
        assert_eq!(choice.list().focus(), last);
        let _ = boxed(case, &choice);
        choice.key(&key(KeyCode::PageUp));
        assert_eq!(choice.list().focus(), last - page);
    });
}

/// E03-REQ-78.7: a title that its border or its heading cuts is whole in the first lines.
#[test]
fn a_title_wider_than_its_border_is_whole() {
    every(|case| {
        let title = "Dirección, máscara y puerta de enlace de la interfaz de gestión del equipo";
        assert_eq!(width(title), 74);
        let of = |fields| {
            opened(prompt::Form {
                title: title.to_owned(),
                ..form(fields)
            })
        };
        let two = of(vec![text("IP", "192.0.2.1"), text("Máscara", "255.0.0.0")]);
        let (area, screen) = placed_form(case, &two);
        let y = paragraph(&screen, title, (area.x + 1, area.y + 1), area.width - 1);
        assert_eq!(screen.find("192.0.2.1").map(|at| at.1), Some(y + 1));

        let value = of(vec![text("IP", "192.0.2.1")]);
        let rows = ["10 MHz", "20 MHz"].map(str::to_owned).to_vec();
        let choice = ChoiceBox::of(title, rows, 0);
        let buttons = vec![tr("Cancel", &[])];
        let asks = Confirmation::new(title, "¿Seguro?", buttons, 0);
        let widgets: [(&dyn Draw, &str); 3] =
            [(&value, "192.0.2.1"), (&choice, "10 MHz"), (&asks, "¿Seg")];
        for (widget, then) in widgets {
            let (at, screen) = boxed(case, widget);
            assert!(screen.row(at.y).contains('…'));
            let y = paragraph(&screen, title, (at.x + 2, at.y + 2), at.width - 4);
            assert!(screen.find(then).unwrap().1 > y, "{then}");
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

/// E03-REQ-49.17: what a decision warns of, whole and in its color, after its text; with none, a plain
/// box. E03-REQ-49.15: "Attention", which says first what it warns of.
#[test]
fn a_confirmation_says_what_it_warns_of() {
    every(|case| {
        let buttons = || vec!["Sí".to_owned(), tr("Cancel", &[])];
        let asks = || Confirmation::new("Aplicar", "¿Aplicar los cambios?", buttons(), 0);
        let warnings = [
            "La antena perderá su enlace si la otra no cambia también su canal.",
            "Segundo.",
        ]
        .map(str::to_owned);
        let warned = asks().with_warnings(&warnings);
        let (at, screen) = boxed(case, &warned);
        has_border(&screen, at, "Aplicar", Token::Warn);
        assert_eq!(screen.find("¿Aplicar"), Some((at.x + 2, at.y + 2)));
        assert!(screen.is((at.x + 2, at.y + 2), Token::Ink, Token::Surface));
        let mut y = at.y + 4;
        for warning in &warnings {
            assert!(screen.is((at.x + 2, y), Token::Warn, Token::Surface));
            y = paragraph(
                &screen,
                &format!("! {warning}"),
                (at.x + 2, y),
                at.width - 4,
            );
        }
        let (at, screen) = boxed(case, &asks().with_warnings(&[]));
        has_border(&screen, at, "Aplicar", Token::Accent);

        let mut attention = Confirmation::attention(&warnings);
        let (at, screen) = boxed(case, &attention);
        let title = spoken(case, "Attention", "Atención");
        has_border(&screen, at, &title, Token::Warn);
        assert!(screen.is((at.x + 2, at.y + 2), Token::Warn, Token::Surface));
        let asks = spoken(
            case,
            "Use this value anyway?",
            "¿Usar este valor igualmente?",
        );
        let (x, y) = screen.find(&asks).unwrap();
        assert!(y > screen.find("! Segundo.").unwrap().1);
        assert!(screen.is((x, y), Token::Ink, Token::Surface));
        let labels = [
            spoken(case, "Use it", "Usarlo"),
            spoken(case, "Change it", "Cambiarlo"),
        ];
        assert_eq!(attention.buttons().labels(), labels);
        assert!(matches!(
            attention.key(&key(KeyCode::Enter)),
            Answer::Given(1)
        ));
    });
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

/// The page drawn in the content's place.
fn paged(case: &Case, page: &Confirmation) -> (Rect, Drawn) {
    let area = content(case.size);
    let screen = drawn(case.size, case.look, |_, buf, look| {
        page.draw(area, buf, look)
    });
    (area, screen)
}

/// E03-REQ-106 to 106.3, picture E1: a page is its title as a heading, its text and its buttons right under
/// it, in the content's place, and Esc goes back.
#[test]
fn a_page_with_buttons() {
    every(|case| {
        let buttons = vec!["Connect".to_owned(), "Back".to_owned()];
        let mut page = Confirmation::new("AP-North", "IP:   10.1.0.1\nMode: AP", buttons, 0).page();
        let (at, screen) = paged(case, &page);
        assert!(screen.span(at.x, at.y, 13).starts_with("─ AP-North ──"));
        assert_eq!(screen.span(at.x, at.y + 1, at.width).trim(), "");
        assert_eq!(screen.span(at.x, at.y + 2, 17), "   IP:   10.1.0.1");
        assert_eq!(screen.span(at.x, at.y + 3, 11), "   Mode: AP");
        assert_eq!(screen.span(at.x, at.y + 4, at.width).trim(), "");
        assert_eq!(screen.span(at.x + 3, at.y + 5, 11), "  Connect  ");
        assert!(screen.is((at.x + 3, at.y + 5), Token::OnAccent, Token::Accent));
        assert_eq!(screen.cursor, Some(Position::new(at.x + 5, at.y + 5)));
        assert!(!screen.has("┌") && page.seen());
        let hints = spoken(
            case,
            "←→ button   Enter choose   Esc back",
            "←→ botón   Intro elegir   Esc volver",
        );
        assert_eq!(said(&page.hints()), hints);
        assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Given(0));
        assert_eq!(page.key(&key(KeyCode::Right)), Answer::Going);
        assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Given(1));
        assert_eq!(page.key(&key(KeyCode::Esc)), Answer::Cancelled);
    });
}

/// E03-REQ-106.7: a page that does not fit scrolls, its buttons in its last row: Enter goes down until its
/// end was seen; and a title wider than its heading is whole in its text.
#[test]
fn a_long_page_pages_down_before_it_presses() {
    every(|case| {
        let buttons = vec!["Connect".to_owned(), "Back".to_owned()];
        let mut page = Confirmation::new("AP-North", license(), buttons.clone(), 0).page();
        let (at, screen) = paged(case, &page);
        let last = at.bottom() - 1;
        assert!(!page.seen());
        assert_eq!(screen.span(at.x + 3, last, 11), "  Connect  ");
        assert_eq!(screen.span(at.x + 3, last - 2, 2), "↓ ");
        let mark = (at.y + 2..last - 2).map(|y| screen.cell(at.right() - 1, y).symbol());
        assert!(mark.into_iter().all(|glyph| glyph == "█" || glyph == "░"));
        let mut pages = 0;
        while !page.seen() {
            assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Going);
            let _ = paged(case, &page);
            pages += 1;
            assert!(pages < 20);
        }
        assert!(pages >= 1);
        assert_eq!(page.key(&key(KeyCode::Enter)), Answer::Given(0));

        let room = usize::from(at.width) - 4;
        for (columns, is_whole) in [(room, true), (room + 1, false)] {
            let title = "t".repeat(columns);
            let page = Confirmation::new(title.clone(), "Its text.", buttons.clone(), 0).page();
            let (at, screen) = paged(case, &page);
            assert_eq!(screen.row(at.y).contains(&title), is_whole);
            let text: String = (at.y + 2..at.bottom())
                .map(|y| screen.span(at.x + 3, y, at.width - 3).trim().to_owned())
                .collect();
            assert_eq!(text.starts_with("Its text."), is_whole, "{text}");
            assert_eq!(text.starts_with(&title), !is_whole, "{text}");
        }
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
        // E03-REQ-88.5: that of a stopped command, which no key stops.
        let mut stopping = Progress::stopping();
        let (_, screen) = boxed(case, &stopping);
        assert!(screen.has(&spoken(case, "Stopping…", "Deteniendo…")));
        assert_eq!(stopping.key(&key(KeyCode::Esc)), Answer::Ignored);
        assert_eq!(said(&stopping.hints()), "");
    });
}
