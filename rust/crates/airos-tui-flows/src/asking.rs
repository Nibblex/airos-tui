//! The `Prompt` that sends each question as an event, and waits on the session's thread for its answer
//! (AD-51, E03-REQ-47.1). It waits through the `Clock` alone, once for each answer: what answers, what
//! stops the command and the next reading end the same sleep.

use std::sync::Arc;

use airos_tui_io::clock::{Clock, Stop};
use airos_tui_io::error::Error;

use crate::channel::{Awaited, Event, Filled, Question, Reply, What, reply};
use crate::live::{self, Ending, Failure, Gives, Reading, Step};
use crate::prompt::{
    CheckAll, Choice, Decided, Decision, Form, Held, Level, Notice, Problem, Progress, Prompt, Read,
};

/// The seconds from the start of a decision's reading to the next one's.
const EVERY: f64 = 1.0;

/// What a flow has to ask and to tell, for as long as its command runs. An event that nobody takes is
/// an interface that went, and sets the command's `Stop`: a flow looks at that alone.
pub struct Asking<'a> {
    command: u64,
    stop: Stop,
    clock: Arc<dyn Clock>,
    /// Takes each event, on the session's thread; false if nobody listens.
    events: &'a dyn Fn(Event) -> bool,
}

/// Why a flow ends before its end.
pub(crate) enum Left {
    /// The user cancelled, stopped it or was told why, or nobody is there: C16's `NotConnected`.
    NotConnected,
    Failed(Error),
}

impl From<Error> for Left {
    fn from(error: Error) -> Self {
        Self::Failed(error)
    }
}

impl<'a> Asking<'a> {
    /// For the command `command`, which `stop` stops.
    pub fn new(
        command: u64,
        stop: Stop,
        clock: Arc<dyn Clock>,
        events: &'a dyn Fn(Event) -> bool,
    ) -> Self {
        Self {
            command,
            stop,
            clock,
            events,
        }
    }

    pub fn clock(&self) -> &dyn Clock {
        &*self.clock
    }

    /// What stops the command: a sleep of its flow ends with it.
    pub(crate) fn stop(&self) -> &Stop {
        &self.stop
    }

    /// Whether the command was left, or nobody is there.
    pub fn stopped(&self) -> bool {
        self.stop.is_set()
    }

    /// Sends an event.
    pub fn send(&self, what: What) {
        let command = self.command;
        if !(self.events)(Event { command, what }) {
            self.stop.set();
        }
    }

    /// `live`'s loop, whose readings are this command's events.
    pub(crate) fn repeat(
        &self,
        step: &mut dyn FnMut() -> Result<Option<Step>, Error>,
    ) -> Result<Ending, Error> {
        let mut sends = |given| {
            self.send(match given {
                Gives::Reading(reading) => What::Reading(reading),
                Gives::Failure(failure) => What::Failure(failure),
                Gives::Over => What::Over,
            });
        };
        live::repeat(&*self.clock, &self.stop, &mut sends, step)
    }

    /// Goes on, unless the command was stopped: asked after each call of the client and each notice.
    pub(crate) fn going(&self) -> Result<(), Left> {
        if self.stopped() {
            Err(Left::NotConnected)
        } else {
            Ok(())
        }
    }

    /// Sends a question, unless the command was stopped: a cancelled one is not even seen.
    fn ask<T>(&self, question: impl FnOnce(Reply<T>) -> Question) -> Option<Awaited<T>> {
        if self.stopped() {
            return None;
        }
        let (reply, awaited) = reply(&self.stop, &self.clock);
        self.send(What::Question(question(reply)));
        Some(awaited)
    }

    /// The answer, if there was one before the command was stopped.
    fn answer<T>(&self, awaited: &Awaited<T>) -> Option<T> {
        self.clock.sleep(f64::INFINITY, &awaited.given);
        let (_, answer) = awaited.take().filter(|_| !self.stopped())?;
        answer
    }

    /// Calls `read`, and sends what it gives with the time when it was asked, which it returns.
    fn read(&self, read: &mut Read<'_>) -> f64 {
        let when = self.clock.monotonic();
        self.send(match read() {
            Ok(data) => What::Reading(Reading { data, when }),
            Err(error) => What::Failure(Failure {
                error,
                when,
                ends: false,
            }),
        });
        when
    }
}

impl Prompt for Asking<'_> {
    fn choose(&self, choice: Choice) -> Option<usize> {
        let awaited = self.ask(|reply| Question::Choose(choice, reply))?;
        self.answer(&awaited)
    }

    /// In rounds: the form, and then the form with what is wrong with the values given, until nothing
    /// is, or only warnings that the user takes.
    fn fill(&self, form: Form, check_all: &mut CheckAll<'_>) -> Option<Vec<Held>> {
        let form = Arc::new(form);
        let mut last = Vec::new();
        let mut problems: Vec<Problem> = Vec::new();
        loop {
            let shown = problems.clone();
            let awaited = self.ask(|reply| Question::Fill(Arc::clone(&form), shown, reply))?;
            match self.answer(&awaited)? {
                Filled::Values(values) => last = values,
                Filled::Anyway if only_warnings(&problems) => return Some(last),
                Filled::Anyway => continue, // (to nothing, or to an error: it is asked again)
            }
            problems = wrong_fields(&form, &last);
            if problems.is_empty() {
                problems = check_all(&last);
                if problems.iter().any(|problem| problem.level == Level::Error) {
                    problems.retain(|problem| problem.level == Level::Error);
                }
            }
            if problems.is_empty() {
                return (!self.stopped()).then_some(last);
            }
        }
    }

    fn decide(&self, decision: Decision, mut reading: Option<&mut Read<'_>>) -> Decided {
        let opened = self.clock.monotonic();
        let limit = decision.limit.map_or(f64::INFINITY, |limit| opened + limit);
        let Some(awaited) = self.ask(|reply| Question::Decide(decision, reply)) else {
            return Decided::Cancelled;
        };
        let mut next = if reading.is_some() {
            opened + EVERY
        } else {
            f64::INFINITY
        };
        loop {
            let left = limit.min(next) - self.clock.monotonic();
            let ended = self.clock.sleep(left, &awaited.given);
            // (the time first: an answer that is not there yet is given after it)
            let now = self.clock.monotonic();
            match awaited.take() {
                _ if self.stopped() => return Decided::Cancelled,
                Some((when, _)) if when >= limit => return Decided::TimedOut,
                Some((_, Some(button))) => return Decided::Button(button),
                Some((_, None)) => return Decided::Cancelled,
                None if ended => return Decided::Cancelled,
                None if now >= limit => return Decided::TimedOut,
                None => {}
            }
            if now >= next
                && let Some(read) = reading.as_deref_mut()
            {
                next = self.read(read) + EVERY;
            }
        }
    }

    fn tell(&self, notice: Notice) {
        if let Some(awaited) = self.ask(|reply| Question::Tell(notice, reply)) {
            self.answer(&awaited);
        }
    }

    fn progress(&self, progress: Progress) -> bool {
        if self.stopped() {
            return false;
        }
        let stop = progress.stoppable.then(|| self.stop.clone());
        self.send(What::Progress(progress, stop));
        !self.stopped()
    }
}

/// Whether there are warnings, and nothing worse.
fn only_warnings(problems: &[Problem]) -> bool {
    let warns = |problem: &Problem| problem.level == Level::Warning;
    !problems.is_empty() && problems.iter().all(warns)
}

/// The error of each field that applies and does not take what it holds.
fn wrong_fields(form: &Form, values: &[Held]) -> Vec<Problem> {
    let fields = form.fields.iter().zip(values).enumerate();
    let applying = fields.filter(|(_, (field, _))| field.applies(values));
    let wrong = applying.filter_map(|(i, (field, held))| {
        Some(Problem {
            level: Level::Error,
            text: field.problem(held)?,
            fields: vec![i],
        })
    });
    wrong.collect()
}
