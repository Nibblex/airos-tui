//! A question of a flow (AD-51, C17), drawn, with where its answer goes: `choose` is a list in a box,
//! `fill` a form, `decide` a confirmation and `tell` a notice (E03-REQ-49.2). It is a box over the
//! content, but for a form of several fields, which takes the content's place (E03-REQ-49.4).
//!
//! What is written in a form may be a password: it has no `Debug` (INV-4).

use std::sync::Arc;

use airos_tui_flows::channel::{Filled, Question, Reply};
use airos_tui_flows::prompt::{Level, Problem};
use ratatui::crossterm::event::KeyEvent;

use super::form::Form;
use super::notice::{Confirmation, notice};
use super::theme::Kind;
use super::valuebox::ChoiceBox;
use super::widget::{Answer, Draw, Hint};

/// An open question. Its `Reply` is taken only by its answer, so a panic at a key does not lose it;
/// dropped with it still there, it stops its command, as an interface that goes away.
pub struct Asked(Which);

enum Which {
    Choose(ChoiceBox, Option<Reply<usize>>),
    Fill(Box<Fill>, Option<Reply<Filled>>),
    Decide(Confirmation, Option<Reply<usize>>),
    Tell(Confirmation, Option<Reply<()>>),
}

struct Fill {
    form: Form,
    /// "Attention", over it: what its values were warned of (E03-REQ-49.15).
    attention: Option<Confirmation>,
}

impl Asked {
    /// `question`, as it opens. `last` is the form of the round before, which keeps what was written in
    /// it: the same one shows it again (E03-REQ-49.13).
    pub fn new(question: Question, last: Option<Form>) -> Self {
        Self(match question {
            Question::Choose(choice, reply) => {
                let list = ChoiceBox::of(&choice.title, choice.rows, choice.focus);
                Which::Choose(list.with_text(choice.text), Some(reply))
            }
            Question::Fill(form, problems, reply) => {
                let mut form = match last {
                    Some(last) if last.is(&form) => last,
                    _ => Form::new(Arc::clone(&form)),
                };
                let attention = warnings(&problems).map(|texts| Confirmation::attention(&texts));
                if attention.is_none() {
                    form.set_problems(&problems);
                }
                Which::Fill(Box::new(Fill { form, attention }), Some(reply))
            }
            Question::Decide(decision, reply) => {
                let (title, text) = (decision.title, decision.text);
                let decides = Confirmation::new(title, text, decision.buttons, decision.focus);
                let kind = if decision.warns {
                    Kind::Warning
                } else {
                    Kind::Plain
                };
                let decides = decides.kind(kind);
                Which::Decide(decides.with_warnings(&decision.warnings), Some(reply))
            }
            Question::Tell(told, reply) => Which::Tell(notice(told.title, told.text), Some(reply)),
        })
    }

    /// Whether its flow still waits for its answer: not once its time is over, nor if it panicked.
    pub fn waits(&self) -> bool {
        match &self.0 {
            Which::Choose(_, reply) | Which::Decide(_, reply) => waits(reply.as_ref()),
            Which::Fill(_, reply) => waits(reply.as_ref()),
            Which::Tell(_, reply) => waits(reply.as_ref()),
        }
    }

    /// A key: it gives its answer to its flow, once. Whether it was its key.
    pub fn key(&mut self, event: &KeyEvent) -> bool {
        match &mut self.0 {
            Which::Choose(list, reply) => answers(list.key(event), reply),
            Which::Fill(fill, reply) => fill.key(event, reply),
            Which::Decide(decides, reply) => answers(decides.key(event), reply),
            Which::Tell(told, reply) => {
                let seen = given(told.key(event), |_| ());
                answers(seen, reply)
            }
        }
    }

    /// Its form, for the next round, once it is answered or its flow waits no more.
    pub fn into_form(self) -> Option<Form> {
        match self.0 {
            Which::Fill(fill, _) => Some(fill.form),
            _ => None,
        }
    }

    /// What it draws in the content's place: a form of several fields.
    pub fn content(&self) -> Option<&dyn Draw> {
        match &self.0 {
            Which::Fill(fill, _) if !fill.form.is_box() => Some(&fill.form),
            _ => None,
        }
    }

    /// What it draws in a box: itself, or what a form of several fields opened over it.
    pub fn boxed(&self) -> Option<&dyn Draw> {
        match &self.0 {
            Which::Choose(list, _) => Some(list),
            Which::Decide(asks, _) | Which::Tell(asks, _) => Some(asks),
            Which::Fill(fill, _) => match (&fill.attention, fill.form.list()) {
                (Some(attention), _) => Some(attention),
                (None, Some(list)) => Some(list),
                (None, None) if fill.form.is_box() => Some(&fill.form),
                (None, None) => None,
            },
        }
    }

    /// Whether the focus is in a text, where `c` and `?` are letters.
    pub fn typing(&self) -> bool {
        match &self.0 {
            Which::Fill(fill, _) => fill.attention.is_none() && fill.form.typing(),
            _ => false,
        }
    }

    /// The keys that do something now.
    pub fn hints(&self) -> Vec<Hint> {
        match &self.0 {
            Which::Choose(list, _) => list.hints(),
            Which::Decide(asks, _) | Which::Tell(asks, _) => asks.hints(),
            Which::Fill(fill, _) => match &fill.attention {
                Some(attention) => attention.hints(),
                None => fill.form.hints(),
            },
        }
    }
}

impl Fill {
    fn key(&mut self, event: &KeyEvent, reply: &mut Option<Reply<Filled>>) -> bool {
        let Some(attention) = &mut self.attention else {
            return answers(given(self.form.key(event), Filled::Values), reply);
        };
        match attention.key(event) {
            Answer::Given(0) => answers(Answer::Given(Filled::Anyway), reply),
            Answer::Given(_) | Answer::Cancelled => {
                self.attention = None; // (back to the form, as it was typed: E03-REQ-49.16)
                true
            }
            Answer::Going => true,
            Answer::Ignored => false,
        }
    }
}

/// The answer with what `makes` gives of it.
fn given<T, U>(answer: Answer<T>, makes: impl FnOnce(T) -> U) -> Answer<U> {
    match answer {
        Answer::Given(it) => Answer::Given(makes(it)),
        Answer::Cancelled => Answer::Cancelled,
        Answer::Going => Answer::Going,
        Answer::Ignored => Answer::Ignored,
    }
}

/// Gives an answer to the flow, if it is one. Whether the key was the widget's.
fn answers<T>(answer: Answer<T>, reply: &mut Option<Reply<T>>) -> bool {
    match answer {
        Answer::Given(it) => {
            if let Some(reply) = reply.take() {
                reply.give(it);
            }
        }
        Answer::Cancelled => {
            if let Some(reply) = reply.take() {
                reply.cancel();
            }
        }
        Answer::Going => {}
        Answer::Ignored => return false,
    }
    true
}

/// Whether its flow still waits for its answer.
fn waits<T>(reply: Option<&Reply<T>>) -> bool {
    reply.is_some_and(Reply::waits)
}

/// The texts of the problems, if there are some and all are warnings.
fn warnings(problems: &[Problem]) -> Option<Vec<String>> {
    let warns = |problem: &Problem| problem.level == Level::Warning;
    let all = !problems.is_empty() && problems.iter().all(warns);
    all.then(|| {
        problems
            .iter()
            .map(|problem| problem.text.clone())
            .collect()
    })
}
