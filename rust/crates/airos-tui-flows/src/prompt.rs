//! What a flow may ask (AD-51, C17), whoever answers it: the interface, through `asking`, or a test.
//!
//! What can hold a password (`Kind`, `Held` and what has them) has no `Debug` (INV-4).

use std::sync::Arc;

use airos_tui_io::error::Error;

use crate::fields;
use crate::live::Data;

/// The five calls. If nobody is there to answer, or the command was left, each question is cancelled
/// at once and each progress is stopped.
pub trait Prompt {
    /// The row chosen, or none if it was cancelled.
    fn choose(&self, choice: Choice) -> Option<usize>;

    /// Every value of the form, in its fields' order, or none if it was cancelled: never some of them,
    /// nor one that its field or `check_all` refuses. `check_all` checks all of them together, on this
    /// thread, as a limit may ask the antenna.
    fn fill(&self, form: Form, check_all: &mut CheckAll<'_>) -> Option<Vec<Held>>;

    /// What was decided. While it is open, `reading` is called on this thread: 1 s after it opened, and
    /// then 1 s after the last one started, or at once if that is late. One that fails does not end
    /// the decision.
    fn decide(&self, decision: Decision, reading: Option<&mut Read<'_>>) -> Decided;

    /// Tells something, and waits until it was seen.
    fn tell(&self, notice: Notice);

    /// Shows what is under way, and gives whether to go on: false once the user stopped it.
    fn progress(&self, progress: Progress) -> bool;
}

/// The check of all the values of a form together, in its fields' order.
pub type CheckAll<'a> = dyn FnMut(&[Held]) -> Vec<Problem> + 'a;

/// What a decision reads while it is open.
pub type Read<'a> = dyn FnMut() -> Result<Data, Error> + 'a;

/// One of some rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub title: String,
    pub text: String,
    pub rows: Vec<String>,
    /// The row where the focus starts.
    pub focus: usize,
    /// Whether what is written filters the rows.
    pub filtered: bool,
}

/// Every field of a thing at once.
#[derive(Clone)]
pub struct Form {
    pub title: String,
    pub text: String,
    pub fields: Vec<Field>,
    /// The verbs of its buttons: the one that gives the values, and the one that goes back.
    pub accept: String,
    pub back: String,
    /// The field where the focus starts.
    pub focus: usize,
    /// Whether Enter in the last field accepts.
    pub enter_accepts: bool,
}

/// A check of what is written in a field: its error, or none.
pub type Check = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// Whether a field applies, from the values of all of them.
pub type Applies = Arc<dyn Fn(&[Held]) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct Field {
    pub label: String,
    pub kind: Kind,
    pub help: String,
    check: Option<Check>,
    applies: Option<Applies>,
    /// Shown beside it at first, such as why it is asked again. It does not stop `fill`.
    pub reason: Option<String>,
}

/// What a field takes, and what it starts with.
#[derive(Clone)]
pub enum Kind {
    Text(String),
    Password(String),
    Number { start: String, from: i64, to: i64 },
    OneOf { rows: Vec<String>, start: usize },
    YesNo(bool),
}

/// What a field holds: the text of the first three kinds, an empty one too; the row; or whether it is
/// yes.
#[derive(Clone, PartialEq, Eq)]
pub enum Held {
    Text(String),
    Row(usize),
    Is(bool),
}

impl Held {
    /// Its text; empty for a row, and for a yes or a no.
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            Self::Row(_) | Self::Is(_) => "",
        }
    }
}

impl Field {
    pub fn new(label: impl Into<String>, kind: Kind) -> Self {
        Self {
            label: label.into(),
            kind,
            help: String::new(),
            check: None,
            applies: None,
            reason: None,
        }
    }

    #[must_use]
    pub fn with_help(self, help: impl Into<String>) -> Self {
        let help = help.into();
        Self { help, ..self }
    }

    #[must_use]
    pub fn with_check(
        self,
        check: impl Fn(&str) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        let check: Option<Check> = Some(Arc::new(check));
        Self { check, ..self }
    }

    /// It applies, and is shown and checked, only while `applies` says so of the values.
    #[must_use]
    pub fn only_if(self, applies: impl Fn(&[Held]) -> bool + Send + Sync + 'static) -> Self {
        let applies: Option<Applies> = Some(Arc::new(applies));
        Self { applies, ..self }
    }

    #[must_use]
    pub fn with_reason(self, reason: Option<String>) -> Self {
        Self { reason, ..self }
    }

    /// Whether it applies with those values.
    pub fn applies(&self, values: &[Held]) -> bool {
        self.applies.as_ref().is_none_or(|applies| applies(values))
    }

    /// What is wrong with what it holds, by itself: a number's range first, and then its check. The
    /// interface asks it at each key.
    pub fn problem(&self, held: &Held) -> Option<String> {
        let Held::Text(text) = held else {
            return None;
        };
        let range = match self.kind {
            Kind::Number { from, to, .. } => fields::number(text, from, to).err(),
            _ => None,
        };
        range.or_else(|| self.check.as_ref().and_then(|check| check(text)))
    }
}

/// How bad a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The values are not taken.
    Error,
    /// They are, if the user says yes to "Use this value anyway?".
    Warning,
}

/// What a check of a form's values finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub level: Level,
    pub text: String,
    /// The fields that it names, in order: it goes beside the first one.
    pub fields: Vec<usize>,
}

/// Two or three buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct Decision {
    pub title: String,
    pub text: String,
    /// Whether it is itself a warning, with its text as it is.
    pub warns: bool,
    /// What it warns of, after its text: it is a warning then too.
    pub warnings: Vec<String>,
    /// Their verbs.
    pub buttons: Vec<String>,
    /// The button where the focus starts.
    pub focus: usize,
    /// How many seconds it stays open, if it is not for ever.
    pub limit: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decided {
    Button(usize),
    Cancelled,
    TimedOut,
}

/// Something to be seen, with "Got it" alone. That of the repeated keys can have a Wi-Fi key, so it has
/// no `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub text: String,
}

/// What is under way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// What it does now.
    pub doing: String,
    /// How much is done, of how much, if known.
    pub done: Option<(u64, u64)>,
    /// Whether the user can stop it.
    pub stoppable: bool,
}
