//! The session's thread, as the interface has it (AD-50, C19): the commands that it sent and that have
//! not ended, each live, stopped or left, and so what each event means now. It waits for nothing.

use std::collections::VecDeque;
use std::io;
use std::sync::mpsc::TryRecvError;

use airos_tui_flows::channel::{Command, End, Event, Given, Order, What};
use airos_tui_flows::runner::Running;

/// What starts a session's thread.
pub type Starts = Box<dyn FnMut() -> io::Result<Running>>;

/// How a command stands for the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// What it gives is shown.
    Live,
    /// The user stopped it: it ends as soon as it can, and what it gives until then is shown
    /// (E03-REQ-88.4).
    Stopped,
    /// The user left it: of what it gives, only its `Snapshot` and how it ended count (E03-REQ-88).
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Connect,
    Disconnect,
    /// One of a session that goes on.
    Other,
}

/// What the interface waits for, and says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    Stopping,
    Disconnecting,
}

/// What came from the thread.
pub enum Got {
    /// From a command that was not left, or a `Snapshot` of any.
    What(What),
    Ended(Kind, Standing, End),
    /// The thread is over, after the end that says it.
    Over,
    /// It is over with no such end: it panicked out of a command.
    Gone,
}

struct Sent {
    given: Given,
    kind: Kind,
    standing: Standing,
}

pub struct Link {
    starts: Starts,
    running: Option<Running>,
    /// The commands that have not ended, in their order: the thread runs the first one.
    sent: VecDeque<Sent>,
    /// The number of the last one.
    last: u64,
    /// The one whose end is the thread's too, once it came.
    ended: Option<Kind>,
}

impl Link {
    pub fn new(starts: Starts) -> Self {
        Self {
            starts,
            running: None,
            sent: VecDeque::new(),
            last: 0,
            ended: None,
        }
    }

    /// Whether there is a session's thread.
    pub fn is_there(&self) -> bool {
        self.running.is_some()
    }

    /// Sends a command. A `Connect` starts the thread: the last one is over by then.
    pub fn send(&mut self, command: Command) -> io::Result<()> {
        let kind = match command {
            Command::Connect(_) => Kind::Connect,
            Command::Disconnect => Kind::Disconnect,
            Command::Enter(_) | Command::Run(_) | Command::SwitchTo(_) => Kind::Other,
        };
        if kind == Kind::Connect {
            self.running = Some((self.starts)()?);
            self.ended = None;
        }
        let Some(running) = &self.running else {
            return Ok(());
        };
        self.last += 1;
        let (order, given) = Order::new(self.last, command);
        // (if the thread is gone, its events say it)
        let _ = running.orders.send(order);
        self.sent.push_back(Sent {
            given,
            kind,
            standing: Standing::Live,
        });
        Ok(())
    }

    /// The user leaves every command but the one that disconnects.
    pub fn leave(&mut self) {
        for sent in &mut self.sent {
            if sent.kind != Kind::Disconnect {
                sent.standing = Standing::Left;
                sent.given.stop();
            }
        }
    }

    /// The user stops what is live.
    pub fn stop(&mut self) {
        for sent in &mut self.sent {
            if sent.standing == Standing::Live && sent.kind != Kind::Disconnect {
                sent.standing = Standing::Stopped;
                sent.given.stop();
            }
        }
    }

    /// What it waits for, if it does: the end of a session, or of a command that was stopped, as a
    /// `Connect` that was left is.
    pub fn waiting(&self) -> Option<Waiting> {
        let disconnects = |sent: &Sent| sent.kind == Kind::Disconnect;
        if self.ended == Some(Kind::Disconnect) || self.sent.iter().any(disconnects) {
            return Some(Waiting::Disconnecting);
        }
        let stopping = |sent: &Sent| match sent.standing {
            Standing::Live => false,
            Standing::Stopped => true,
            Standing::Left => sent.kind == Kind::Connect,
        };
        self.sent.iter().any(stopping).then_some(Waiting::Stopping)
    }

    /// The next thing that came and counts, if something did.
    pub fn came(&mut self) -> Option<Got> {
        loop {
            let event = self.running.as_ref()?.events.try_recv();
            let Event { command, what } = match event {
                Ok(event) => event,
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    self.running = None;
                    self.sent.clear();
                    let ended = self.ended.take();
                    return Some(if ended.is_some() {
                        Got::Over
                    } else {
                        Got::Gone
                    });
                }
            };
            let number = |sent: &Sent| sent.given.number == command;
            let Some(at) = self.sent.iter().position(number) else {
                continue;
            };
            let standing = self.sent[at].standing;
            match what {
                What::Ended(end) => {
                    let kind = self.sent.remove(at).map_or(Kind::Other, |sent| sent.kind);
                    let last = match kind {
                        Kind::Connect => end != End::Stay,
                        Kind::Disconnect => true,
                        Kind::Other => false,
                    };
                    if last {
                        self.ended = Some(kind);
                    }
                    return Some(Got::Ended(kind, standing, end));
                }
                What::Snapshot(_) => return Some(Got::What(what)),
                // (dropped, its flow gets it cancelled: E03-REQ-88.2)
                What::Question(_) if standing != Standing::Live => {}
                _ if standing == Standing::Left => {}
                _ => return Some(Got::What(what)),
            }
        }
    }
}
