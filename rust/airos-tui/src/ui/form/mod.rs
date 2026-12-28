//! A form (EXPERIENCE.md, Forms; DESIGN.md, Field and Button): C17's, with what is written in it.
//! Every field of a thing at once, each with its label outside and what is wrong with it beside it, or
//! under it when it does not fit (E03-REQ-78.16); then its buttons. Its checks are the flow's:
//! `Field::problem` at each key and on "Accept", and `Field::applies`, as no field that does not apply
//! is shown or checked (E03-REQ-49.9, 49.11).
//!
//! ↑↓ goes from field to field and, after the last, to the buttons; Enter goes to the next field, opens
//! the list of one that has it (E03-REQ-49.8), and from the last one accepts, where the flow says so
//! (E03-REQ-49.12). "Accept" gives every value only while no field has an error (E03-REQ-78.17). Esc
//! leaves everything as it was.
//!
//! With one field it is a value box (E03-REQ-49.5; picture 4), where Enter in a text accepts. With
//! several, it stands in the content's place. Taller than that, it scrolls with the focus, and up from
//! the first field.
//!
//! What is written may be a password: it has no `Debug` (INV-4).

mod drawn;

use std::sync::Arc;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_flows::prompt::{self, Held, Kind as Takes, Problem};
use ratatui::crossterm::event::{KeyCode, KeyEvent};

use super::buttons::Buttons;
use super::field::Field;
use super::glyphs;
use super::scroll::Tall;
use super::valuebox::ChoiceBox;
use super::widget::{Answer, ESC, Hint, enter, plain, up_down};

/// The most columns of a field's value, so that its error may go beside it.
pub const FIELD: u16 = 32;

/// What a field holds now.
#[derive(Clone)]
enum Input {
    /// A text, a password or a number.
    Text(Field),
    Row(usize),
    Is(bool),
}

/// What is said beside a field.
#[derive(Clone, Default)]
struct Told {
    /// The one that it started with, until its value changes. It stops nothing.
    reason: Option<String>,
    errors: Vec<String>,
}

/// Where the focus is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Field(usize),
    Buttons,
}

/// A form, and what is written in it.
#[derive(Clone)]
pub struct Form {
    form: Arc<prompt::Form>,
    inputs: Vec<Input>,
    told: Vec<Told>,
    /// What is wrong and names no field in sight.
    notes: Vec<String>,
    spot: Spot,
    /// Its verb ("Accept", "Connect") and the one that goes back ("Cancel", "Back").
    buttons: Buttons,
    /// The values of the field with the focus, open.
    list: Option<ChoiceBox>,
    tall: Tall,
}

impl Form {
    /// `form`, each field with its value, the focus on the one that it says.
    pub fn new(form: Arc<prompt::Form>) -> Self {
        let input = |field: &prompt::Field| match &field.kind {
            Takes::Text(start) | Takes::Number { start, .. } => Input::Text(Field::text(start)),
            Takes::Password(start) => Input::Text(Field::password(start)),
            Takes::OneOf { start, .. } => Input::Row(*start),
            Takes::YesNo(start) => Input::Is(*start),
        };
        let told = |field: &prompt::Field| Told {
            reason: field.reason.clone(),
            errors: Vec::new(),
        };
        let mut new = Self {
            inputs: form.fields.iter().map(input).collect(),
            told: form.fields.iter().map(told).collect(),
            notes: Vec::new(),
            spot: Spot::Buttons,
            buttons: Buttons::new(vec![form.accept.clone(), form.back.clone()], 0),
            list: None,
            tall: Tall::default(),
            form,
        };
        let shown = new.in_sight();
        let from = shown.iter().find(|i| **i >= new.form.focus);
        if let Some(i) = from.or(shown.last()) {
            new.spot = Spot::Field(*i);
        }
        new
    }

    /// Whether it is that one, as each round of a form is.
    pub fn is(&self, form: &Arc<prompt::Form>) -> bool {
        Arc::ptr_eq(&self.form, form)
    }

    /// Whether it is a value box: one field.
    pub fn is_box(&self) -> bool {
        self.form.fields.len() == 1
    }

    /// Every value, in the fields' order.
    pub fn values(&self) -> Vec<Held> {
        let held = |input: &Input| match input {
            Input::Text(field) => Held::Text(field.value().to_owned()),
            Input::Row(row) => Held::Row(*row),
            Input::Is(is) => Held::Is(*is),
        };
        self.inputs.iter().map(held).collect()
    }

    /// The fields that apply to what the others hold: those shown and checked.
    fn in_sight(&self) -> Vec<usize> {
        let values = self.values();
        let fields = self.form.fields.iter().enumerate();
        let applying = fields.filter(|(_, field)| field.applies(&values));
        applying.map(|(i, _)| i).collect()
    }

    /// Whether the focus is in a text, where `c` and `?` are letters.
    pub fn typing(&self) -> bool {
        self.list.is_none() && self.focused_field().is_some_and(|i| self.is_text(i))
    }

    fn is_text(&self, i: usize) -> bool {
        matches!(self.inputs.get(i), Some(Input::Text(_)))
    }

    /// The field with the focus, if it is in one.
    pub fn focused_field(&self) -> Option<usize> {
        match self.spot {
            Spot::Field(i) => Some(i),
            Spot::Buttons => None,
        }
    }

    /// The list of values that is open over it.
    pub fn list(&self) -> Option<&ChoiceBox> {
        self.list.as_ref()
    }

    /// What is wrong with a field, as it is shown.
    pub fn errors(&self, field: usize) -> &[String] {
        self.told.get(field).map_or(&[], |told| &told.errors)
    }

    /// What the flow found wrong in the values that it was given: each error beside the first field in
    /// sight that it names, the focus on the first of those fields; or above the buttons, if it names
    /// none (E03-REQ-49.14, 49.23).
    pub fn set_problems(&mut self, problems: &[Problem]) {
        self.settled();
        let shown = self.in_sight();
        let mut first: Option<usize> = None;
        for problem in problems {
            let place = problem.fields.iter().find(|field| shown.contains(field));
            match place.and_then(|i| Some((*i, self.told.get_mut(*i)?))) {
                Some((i, told)) => {
                    told.errors.push(problem.text.clone());
                    first = Some(first.map_or(i, |first| first.min(i)));
                }
                None => self.notes.push(problem.text.clone()),
            }
        }
        if let Some(i) = first {
            self.spot = Spot::Field(i);
        }
        self.tall.follow();
    }

    /// Nothing is wrong in what is in sight, until it is checked.
    fn settled(&mut self) {
        self.notes.clear();
        for i in self.in_sight() {
            if let Some(told) = self.told.get_mut(i) {
                told.errors.clear();
            }
        }
    }

    /// What is wrong with what field `i` holds, by itself.
    fn problem(&self, i: usize) -> Option<String> {
        let Input::Text(field) = self.inputs.get(i)? else {
            return None;
        };
        let held = Held::Text(field.value().to_owned());
        self.form.fields.get(i)?.problem(&held)
    }

    /// Field `i` holds another value: its reason to start with goes, and it is checked.
    fn changed(&mut self, i: usize) {
        self.notes.clear();
        let errors = self.problem(i).into_iter().collect();
        if let Some(told) = self.told.get_mut(i) {
            *told = Told {
                reason: None,
                errors,
            };
        }
    }

    pub fn key(&mut self, event: &KeyEvent) -> Answer<Vec<Held>> {
        if let Some(list) = &mut self.list {
            let answer = list.key(event);
            return self.listed(answer);
        }
        let answer = match self.spot {
            Spot::Field(i) => self.field_key(i, event),
            Spot::Buttons => self.buttons_key(event),
        };
        // (it stays where it was scrolled up until another key goes on)
        let scrolls = matches!(plain(event), Some(KeyCode::Up | KeyCode::PageUp));
        if !scrolls && answer != Answer::Ignored {
            self.tall.follow();
        }
        answer
    }

    /// A key of the open list: its row is the field's value, and Esc leaves the field as it was.
    fn listed(&mut self, answer: Answer<usize>) -> Answer<Vec<Held>> {
        match answer {
            Answer::Given(row) => {
                self.list = None;
                if let Spot::Field(i) = self.spot {
                    let changed = match self.inputs.get_mut(i) {
                        Some(Input::Row(held)) => std::mem::replace(held, row) != row,
                        Some(Input::Is(held)) => std::mem::replace(held, row == 0) != (row == 0),
                        _ => false,
                    };
                    if changed {
                        self.changed(i);
                    }
                }
            }
            Answer::Cancelled => self.list = None,
            Answer::Going => {}
            Answer::Ignored => return Answer::Ignored,
        }
        Answer::Going
    }

    fn field_key(&mut self, i: usize, event: &KeyEvent) -> Answer<Vec<Held>> {
        if let Some(Input::Text(field)) = self.inputs.get_mut(i) {
            let before = field.value().to_owned();
            if field.key(event) == Answer::Going {
                if field.value() != before {
                    self.changed(i);
                }
                return Answer::Going;
            }
        }
        let shown = self.in_sight();
        let next = shown.iter().find(|next| **next > i).copied();
        let before = shown.iter().rfind(|before| **before < i).copied();
        match plain(event) {
            Some(KeyCode::Up) => match before {
                Some(before) => self.go(Spot::Field(before)),
                None => self.tall.up(1),
            },
            Some(KeyCode::PageUp) => self.tall.up(self.tall.shown().max(1)),
            Some(KeyCode::Down) => self.go(next.map_or(Spot::Buttons, Spot::Field)),
            Some(KeyCode::Enter) if !self.is_text(i) => self.open(i),
            Some(KeyCode::Enter) if self.enter_accepts(next.is_none()) => return self.accept(),
            Some(KeyCode::Enter) => self.go(next.map_or(Spot::Buttons, Spot::Field)),
            Some(KeyCode::Esc) => return Answer::Cancelled,
            _ => return Answer::Ignored,
        }
        Answer::Going
    }

    fn buttons_key(&mut self, event: &KeyEvent) -> Answer<Vec<Held>> {
        match (plain(event), self.buttons.key(event)) {
            (Some(KeyCode::Up), _) => match self.in_sight().last() {
                Some(last) => self.go(Spot::Field(*last)),
                None => self.tall.up(1),
            },
            (Some(KeyCode::PageUp), _) => self.tall.up(self.tall.shown().max(1)),
            (Some(KeyCode::Esc), _) | (_, Answer::Given(1..)) => return Answer::Cancelled,
            (_, Answer::Given(_)) => return self.accept(),
            (_, Answer::Going) => {}
            _ => return Answer::Ignored,
        }
        Answer::Going
    }

    fn go(&mut self, spot: Spot) {
        self.spot = spot;
        self.tall.follow();
        if spot == Spot::Buttons {
            self.buttons.set_focus(0);
        }
    }

    /// Whether Enter in a text accepts: in a value box, and in the last field, where the flow says so.
    fn enter_accepts(&self, last: bool) -> bool {
        self.is_box() || (last && self.form.enter_accepts)
    }

    /// Opens the list of values of field `i`, the focus on the one that it holds.
    fn open(&mut self, i: usize) {
        let Some(field) = self.form.fields.get(i) else {
            return;
        };
        let (rows, focus) = match (&field.kind, self.inputs.get(i)) {
            (Takes::OneOf { rows, .. }, Some(Input::Row(row))) => (rows.clone(), *row),
            (_, Some(Input::Is(is))) => (vec![tr("Yes", &[]), tr("No", &[])], usize::from(!is)),
            _ => return,
        };
        self.list = Some(ChoiceBox::of(&field.label, rows, focus));
    }

    /// "Accept": each field in sight checked; every value, or the focus on the first one with an error.
    fn accept(&mut self) -> Answer<Vec<Held>> {
        self.settled();
        let mut wrong = None;
        for i in self.in_sight() {
            if let Some(error) = self.problem(i) {
                if let Some(told) = self.told.get_mut(i) {
                    told.errors.push(error);
                }
                wrong = wrong.or(Some(i));
            }
        }
        match wrong {
            Some(i) => {
                self.go(Spot::Field(i));
                Answer::Going
            }
            None => Answer::Given(self.values()),
        }
    }

    /// The keys that do something now.
    pub fn hints(&self) -> Vec<Hint> {
        if let Some(list) = &self.list {
            return list.hints();
        }
        let back = Hint::new(ESC, tr("leave it as it was", &[]));
        let Spot::Field(i) = self.spot else {
            let mut out = self.buttons.hints(tr("choose", &[]));
            if !self.in_sight().is_empty() {
                out.push(Hint::new(glyphs::UP, tr("field", &[])));
            }
            out.push(back);
            return out;
        };
        let last = self.in_sight().last() == Some(&i);
        let does = if !self.is_text(i) {
            tr("open", &[])
        } else if self.enter_accepts(last) {
            tr("accept", &[])
        } else {
            tr("next", &[])
        };
        let mut out = Vec::new();
        if !self.is_box() {
            out.push(Hint::new(up_down(), tr("field", &[])));
        }
        if self.is_text(i) {
            out.push(Hint::new("", tr("type to change it", &[])));
        }
        if self.is_box() {
            out.push(Hint::new(glyphs::DOWN, tr("buttons", &[])));
        }
        out.push(Hint::new(&enter(), does));
        out.push(back);
        out
    }
}
