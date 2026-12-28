//! Each question of a flow, drawn (E03-REQ-49 to 49.17, 49.21 to 49.24, 53.2): what `Prompt` asks on a
//! session's thread, in the interface's window, at 98×30, 80×22 and 60×18, in English and Spanish. A
//! field's own checks and keys are `boxes.rs`'.

mod screens;
mod stage;

use std::sync::{Arc, Mutex};

use airos_tui::ui::theme::Token;
use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_flows::asking::Asking;
use airos_tui_flows::channel::What;
use airos_tui_flows::prompt::{
    Choice, Decided, Decision, Field, Form, Held, Kind, Level, Notice, Problem, Progress, Prompt,
};
use ratatui::crossterm::event::{Event, KeyCode};
use screens::{LANGUAGES, SIZES, speaking};
use stage::{Loop, PATIENT, R, STATUS, locked};

const ENTER: KeyCode = KeyCode::Enter;

/// A text of some lines in any window.
const LONG: &str = "The antenna says that this takes a while: it stops what it does, looks for every \
                    other one that it hears, and only then goes on with its own link, which is down \
                    meanwhile.";

/// Runs `test` in a section of each window and language, the focus in the panel where it can be: in a
/// small window, Tab goes there while the section goes on.
fn every(name: &str, mut test: impl FnMut(&mut Loop, (u16, u16))) -> R<()> {
    for size in SIZES {
        for language in LANGUAGES {
            let _turn = speaking(language);
            let mut on = Loop::within(name, STATUS)?;
            on.bench.hears(Event::Resize(size.0, size.1))?;
            if size.0 < 80 {
                on.bench.press(KeyCode::Tab)?;
                assert!(!on.has("[Status]"));
            }
            test(&mut on, size);
        }
    }
    Ok(())
}

/// The window's text, with no borders and no spaces.
fn bare(text: &str) -> String {
    let border = |c: &char| !c.is_whitespace() && !"│─┌┐└┘█▒░▲▼".contains(*c);
    text.chars().filter(border).collect()
}

/// The texts are whole in the window, or in those that `key` goes through.
fn reads(on: &mut Loop, texts: &[&str], key: KeyCode) -> R<()> {
    let mut lines: Vec<String> = Vec::new();
    for _ in 0..40 {
        let shown = on.bench.shown().rows();
        lines.extend(shown.iter().map(|row| bare(row)));
        let window = bare(&shown.join(""));
        if texts.iter().all(|text| window.contains(&bare(text))) {
            return Ok(());
        }
        on.bench.press(key)?;
    }
    for text in texts {
        // (each word, in a line of some window)
        for word in text.split(' ') {
            let word = bare(word);
            if !lines.iter().any(|line| line.contains(&word)) {
                return Err(format!("no {word:?} of {text:?} in {lines:#?}"));
            }
        }
    }
    Ok(())
}

fn answered<T>(answer: &std::sync::mpsc::Receiver<T>) -> R<T> {
    let answer = answer.recv_timeout(PATIENT);
    answer.map_err(|error| error.to_string())
}

/// Whether that text is the title of a box.
fn titled(on: &Loop, title: &str) -> bool {
    on.has(&format!("┌─ {title} ─"))
}

/// E03-REQ-49.2 to 49.4, 49.6, 49.24: a list.
#[test]
fn a_choice() {
    every("asked-choose", |on, _| {
        let asks = |asking: &Asking<'_>| {
            asking.choose(Choice {
                title: "Which one".to_owned(),
                text: LONG.to_owned(),
                rows: ["The first", "The second", "The third"]
                    .map(str::to_owned)
                    .to_vec(),
                focus: 1,
                filtered: false,
            })
        };
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        assert!(titled(on, "Which one"));
        let shown = on.bench.shown();
        let second = shown.find("The second").unwrap();
        assert!(shown.is(second, Token::OnAccent, Token::Accent));
        reads(
            on,
            &["The first", "The second", "The third", LONG],
            KeyCode::PageUp,
        )
        .unwrap();
        let answer_now = answer.try_recv();
        assert!(answer_now.is_err());
        on.bench.press(ENTER).unwrap();
        assert!(answered(&answer).unwrap().is_some());

        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        on.bench.press(ENTER).unwrap();
        assert_eq!(answered(&answer).unwrap(), Some(1));
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        on.bench.press(KeyCode::Esc).unwrap();
        assert_eq!(answered(&answer).unwrap(), None);
    })
    .unwrap();
}

/// E03-REQ-49.2 to 49.4, 49.6, 49.17: a confirmation, with what it warns of and without.
#[test]
fn a_decision() {
    every("asked-decide", |on, _| {
        for warns in [false, true] {
            let warnings: Vec<String> = ["It is not encrypted.", "Nobody is there."]
                .into_iter()
                .filter(|_| warns)
                .map(str::to_owned)
                .collect();
            let asks = move |asking: &Asking<'_>| {
                let decision = Decision {
                    title: "Go on?".to_owned(),
                    text: LONG.to_owned(),
                    warnings,
                    buttons: vec!["Go on".to_owned(), "Leave it".to_owned()],
                    focus: 1,
                    limit: None,
                };
                asking.decide(decision, None)
            };
            let answer = on.flows.asks(asks).unwrap();
            on.bench.turn().unwrap();
            assert!(titled(on, "Go on?"));
            let shown = on.bench.shown();
            let border = if warns { Token::Warn } else { Token::Accent };
            let at = shown.find("┌─ Go on? ─").unwrap();
            assert_eq!(shown.cell(at.0, at.1).fg, shown.look.color(border));
            let button = shown.find("Leave it").unwrap();
            assert_eq!(
                shown.cell(button.0, button.1).bg,
                shown.look.color(Token::Accent)
            );
            let mut texts = vec![LONG, "Go on", "Leave it"];
            if warns {
                texts.extend(["It is not encrypted.", "Nobody is there."]);
            }
            reads(on, &texts, KeyCode::Down).unwrap();
            on.bench.press(ENTER).unwrap();
            assert_eq!(answered(&answer).unwrap(), Decided::Button(1));
            on.bench.turn().unwrap();
        }
    })
    .unwrap();
}

/// E03-REQ-49.2 to 49.4: a notice, and a progress.
#[test]
fn a_notice_and_a_progress() {
    every("asked-tell", |on, _| {
        let tells = |asking: &Asking<'_>| {
            asking.tell(Notice {
                title: "What it says".to_owned(),
                text: LONG.to_owned(),
            });
        };
        let answer = on.flows.asks(tells).unwrap();
        on.bench.turn().unwrap();
        assert!(titled(on, "What it says"));
        let got_it = tr("Got it", &[]);
        reads(on, &[LONG, &got_it], KeyCode::Down).unwrap();
        on.bench.press(ENTER).unwrap();
        answered(&answer).unwrap();

        let progress = Progress {
            doing: LONG.to_owned(),
            done: Some((3, 4)),
            stoppable: true,
        };
        on.flows.sends(What::Progress(progress, None)).unwrap();
        on.bench.turn().unwrap();
        reads(on, &[LONG, "0 s"], KeyCode::Down).unwrap();
        assert!(on.bench.keys().contains("Esc"));
    })
    .unwrap();
}

/// A form with that text, whose verbs are its own.
fn form(fields: Vec<Field>) -> Form {
    Form {
        title: "What to look for".to_owned(),
        text: LONG.to_owned(),
        fields,
        accept: "Look for it".to_owned(),
        back: "Forget it".to_owned(),
        focus: 0,
        enter_accepts: false,
    }
}

fn texts(values: Option<Vec<Held>>) -> Option<Vec<String>> {
    let text = |held: Held| match held {
        Held::Text(text) => text,
        Held::Row(row) => format!("row {row}"),
        Held::Is(is) => is.to_string(),
    };
    values.map(|values| values.into_iter().map(text).collect())
}

fn written(on: &mut Loop, text: &str) -> R<()> {
    for c in text.chars() {
        on.bench.press(KeyCode::Char(c))?;
    }
    Ok(())
}

/// E03-REQ-49.3 to 49.6, 49.24: a form of one field is a box, where the password that is asked again has
/// its label; one of two stands in the content's place. A letter goes to the field that its flow named.
#[test]
fn a_form() {
    every("asked-fill", |on, size| {
        let values = [
            ("user", Arg::Str("ubnt")),
            ("target", Arg::Str("192.0.2.1")),
        ];
        let label = tr("Password of {user} on {target}:", &values);
        let password = Field::new(label.clone(), Kind::Password(String::new()))
            .with_help("The one of its web.")
            .with_reason(Some("The last one was refused.".to_owned()));
        let asks = move |asking: &Asking<'_>| {
            texts(asking.fill(form(vec![password]), &mut |_| Vec::new()))
        };
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        assert!(titled(on, "What to look for"));
        let all = [
            LONG,
            &label,
            "The one of its web.",
            "The last one was refused.",
            "Look for it",
            "Forget it",
        ];
        reads(on, &all, KeyCode::PageUp).unwrap();
        written(on, "c?x").unwrap();
        assert!(on.has("•••") && !on.has("c?x"));
        on.bench.press(ENTER).unwrap();
        assert_eq!(answered(&answer).unwrap(), Some(vec!["c?x".to_owned()]));

        let asks = |asking: &Asking<'_>| {
            let first = Field::new("The first", Kind::Text("one".to_owned()));
            let second = Field::new("The second", Kind::Text("two".to_owned()));
            let fields = vec![
                first.with_help("The help of the first."),
                second.with_help("The help of the second."),
            ];
            let form = Form {
                focus: 1,
                ..form(fields)
            };
            texts(asking.fill(form, &mut |_| Vec::new()))
        };
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        assert!(!titled(on, "What to look for") && on.has("What to look for"));
        assert!(!on.has("[Status]"));
        // (beside the panel, where it is in sight)
        assert_eq!(on.has("Alignment"), size.0 >= 80);
        written(on, "x").unwrap();
        assert!(on.has("twox"));
        assert!(on.has("The help of the second.") && !on.has("The help of the first."));
        let shown = ["The first", "The second", "Look for it", "Forget it"];
        reads(on, &shown, KeyCode::Down).unwrap();
        for _ in 0..3 {
            on.bench.press(KeyCode::Up).unwrap();
        }
        let all = ["What to look for", LONG, "The help of the first."];
        reads(on, &all, KeyCode::PageUp).unwrap();
        for code in [KeyCode::Down, KeyCode::Down, KeyCode::Down, ENTER] {
            on.bench.press(code).unwrap();
        }
        let expected = ["one", "twox"].map(str::to_owned).to_vec();
        assert_eq!(answered(&answer).unwrap(), Some(expected));
    })
    .unwrap();
}

/// E03-REQ-49.7, 49.10, 49.21: each kind of field gives its value, and the reason of the login stops
/// nothing.
#[test]
fn a_form_with_every_kind_of_field() {
    every("asked-kinds", |on, _| {
        let asks = |asking: &Asking<'_>| {
            let rows = ["Auto", "Fixed"].map(str::to_owned).to_vec();
            let (start, from, to) = ("5".to_owned(), 1, 10);
            let kinds = [
                Kind::Text("a text".to_owned()),
                Kind::Password("made-up".to_owned()),
                Kind::Number { start, from, to },
                Kind::OneOf { rows, start: 1 },
                Kind::YesNo(true),
            ];
            let fields = kinds.into_iter().zip(1..);
            let mut fields: Vec<Field> = fields
                .map(|(kind, n)| Field::new(format!("Field {n}"), kind))
                .collect();
            fields[1] = fields[1].clone().with_reason(Some("Refused".to_owned()));
            let form = Form {
                text: String::new(),
                ..form(fields)
            };
            texts(asking.fill(form, &mut |_| Vec::new()))
        };
        for changes in [false, true] {
            let answer = on.flows.asks(asks).unwrap();
            on.bench.turn().unwrap();
            assert!(on.has("Refused"));
            for n in 0..5 {
                if changes && n > 2 {
                    // (from "Fixed" to "Auto", and from "Yes" to "No")
                    on.bench.press(ENTER).unwrap();
                    let row = if n == 3 { KeyCode::Up } else { KeyCode::Down };
                    on.bench.press(row).unwrap();
                    on.bench.press(ENTER).unwrap();
                } else if changes {
                    on.bench.press(KeyCode::Backspace).unwrap();
                    written(on, "7").unwrap();
                }
                on.bench.press(KeyCode::Down).unwrap();
            }
            assert_eq!(on.has("Refused"), !changes);
            on.bench.press(ENTER).unwrap();
            let expected = if changes {
                ["a tex7", "made-u7", "7", "row 0", "false"]
            } else {
                ["a text", "made-up", "5", "row 1", "true"]
            };
            let expected = expected.map(str::to_owned).to_vec();
            assert_eq!(answered(&answer).unwrap(), Some(expected));
            on.bench.turn().unwrap();
        }
    })
    .unwrap();
}

/// E03-REQ-49.13, 49.14, 49.23: what a check of all the fields finds, and the same form with it.
#[test]
fn a_form_sent_back_with_its_errors() {
    every("asked-errors", |on, _| {
        let asks = |asking: &Asking<'_>| {
            let field = |label: &str| Field::new(label, Kind::Text(String::new()));
            let fields = vec![
                field("One"),
                Field::new("Two", Kind::Password(String::new())),
                field("Three"),
                field("Hidden").only_if(|_| false),
            ];
            let form = Form {
                text: String::new(),
                enter_accepts: true,
                ..form(fields)
            };
            let mut rounds = 0;
            let mut checks = |values: &[Held]| {
                rounds += 1;
                assert_eq!(values.len(), 4);
                let error = |text: &str, fields: &[usize]| Problem {
                    level: Level::Error,
                    text: text.to_owned(),
                    fields: fields.to_vec(),
                };
                if rounds > 1 {
                    return Vec::new();
                }
                vec![
                    error("wrong third", &[2]),
                    error("wrong second", &[1, 2]),
                    error("wrong again", &[2]),
                    error("wrong as a whole", &[]),
                    error("wrong where nobody sees", &[3]),
                ]
            };
            texts(asking.fill(form, &mut checks))
        };
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        for text in ["a", "bb", "c"] {
            written(on, text).unwrap();
            on.bench.press(ENTER).unwrap(); // (from the last one in sight, it accepts)
        }
        on.bench.until_shown("wrong second", true).unwrap();
        let shown = on.bench.shown();
        let row = |text: &str| shown.find(text).unwrap().1;
        // (each in its field's rows, and the last two above the buttons)
        assert!((row("Two")..row("Three")).contains(&row("wrong second")));
        assert!((row("Three")..row("wrong again")).contains(&row("wrong third")));
        assert!(row("wrong again") < row("wrong as a whole"));
        assert!(row("wrong as a whole") < row("wrong where nobody sees"));
        assert!(row("wrong where nobody sees") < row("Look for it"));
        assert!(!shown.has("Hidden"));
        // (as it was typed, the focus on the second field: neither the first nor the last error's)
        assert!(shown.has("••") && !shown.has("bb"));
        written(on, "b").unwrap();
        assert!(on.has("•••") && !on.has("wrong second") && on.has("wrong third"));
        on.bench.press(ENTER).unwrap();
        on.bench.press(ENTER).unwrap();
        let expected = ["a", "bbb", "c", ""].map(str::to_owned).to_vec();
        assert_eq!(answered(&answer).unwrap(), Some(expected));
    })
    .unwrap();
}

/// E03-REQ-49, 49.15, 49.16, INV-9: the warnings of a form's values.
#[test]
fn a_form_whose_values_are_warned_of() {
    every("asked-warnings", |on, _| {
        let given = Arc::<Mutex<Vec<String>>>::default();
        let checked = Arc::clone(&given);
        let asks = move |asking: &Asking<'_>| {
            let fields = vec![Field::new("Word", Kind::Text(String::new()))];
            let mut checks = |values: &[Held]| {
                locked(&checked).push(values[0].text().to_owned());
                let warning = |text: &str| Problem {
                    level: Level::Warning,
                    text: text.to_owned(),
                    fields: vec![0],
                };
                vec![warning("It is short."), warning("It is common.")]
            };
            texts(asking.fill(form(fields), &mut checks))
        };
        let answer = on.flows.asks(asks).unwrap();
        on.bench.turn().unwrap();
        written(on, "a").unwrap();
        on.bench.press(ENTER).unwrap();
        let attention = tr("Attention", &[]);
        let (use_it, change_it) = (tr("Use it", &[]), tr("Change it", &[]));
        let question = tr("Use this value anyway?", &[]);
        for (i, back) in [ENTER, KeyCode::Esc].into_iter().enumerate() {
            on.bench.until_shown(&attention, true).unwrap();
            assert!(titled(on, &attention));
            let texts = [
                "It is short.",
                "It is common.",
                &question,
                &use_it,
                &change_it,
            ];
            reads(on, &texts, KeyCode::Down).unwrap();
            let shown = on.bench.shown();
            let button = shown.find(&change_it).unwrap();
            assert_eq!(
                shown.cell(button.0, button.1).bg,
                shown.look.color(Token::Accent)
            );
            assert!(answer.try_recv().is_err());
            on.bench.press(back).unwrap();
            // (the form, as it was typed)
            assert!(!titled(on, &attention) && titled(on, "What to look for"));
            assert!(on.has(&"abc"[..=i]));
            written(on, &"abc"[i + 1..i + 2]).unwrap();
            on.bench.press(ENTER).unwrap();
        }
        on.bench.until_shown(&attention, true).unwrap();
        on.bench.press(KeyCode::Left).unwrap();
        on.bench.press(ENTER).unwrap();
        assert_eq!(answered(&answer).unwrap(), Some(vec!["abc".to_owned()]));
        assert_eq!(*locked(&given), ["a", "ab", "abc"]);
        on.bench.turn().unwrap();
        assert!(!titled(on, "What to look for"));
    })
    .unwrap();
}

/// INV-9: the texts of the warnings' box, as the Python has them or as the maintainer gave them.
#[test]
fn the_texts_in_spanish() {
    let _turn = speaking("es");
    for (english, spanish) in [
        ("Attention", "Atención"),
        ("Use this value anyway?", "¿Usar este valor igualmente?"),
        ("Use it", "Usarlo"),
        ("Change it", "Cambiarlo"),
        ("Stopping…", "Deteniendo…"),
        ("Disconnecting…", "Desconectando…"),
        (
            "The screens need a terminal.",
            "Las pantallas necesitan una terminal.",
        ),
    ] {
        assert_eq!(tr(english, &[]), spanish);
    }
}
