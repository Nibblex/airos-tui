//! What stands in the interface: a section, which draws what its commands read, and who gives the
//! sections. Both are the stories' that show something (11 to 15), or a test's.

use airos_tui_flows::channel::{Command, Connect, End};
use airos_tui_flows::live::{Data, Failure, Reading};
use ratatui::crossterm::event::KeyEvent;

use crate::ui::widget::{Draw, Hint};

/// What a key of a section does.
pub enum Act {
    /// It is not its key.
    Ignored,
    /// What it shows changed.
    Going,
    /// Leaves it for the panel: its command is left.
    Back,
    /// Sends a command, and leaves the one that it had. A `Connect` goes once the last session ended.
    Runs(Command),
    /// Stops its command, and goes on taking what it gives.
    Stops,
    /// Does what sends nothing to an antenna that is connected, once the last session ended: a search.
    Searches(Box<dyn FnOnce()>),
    /// Leaves the program.
    Leaves,
}

/// What the command of a section gives it.
pub enum Gives {
    Reading(Reading),
    Failure(Failure),
    /// The readings are done.
    Over,
    Data(Data),
    /// The command ended: nothing more comes from it. The interface says what went wrong.
    Ended(End),
}

/// A section, in the content's place.
pub trait Section: Draw {
    /// As it is entered: the command that it sends, if it needs one.
    fn enter(&mut self) -> Option<Command>;

    fn key(&mut self, event: &KeyEvent) -> Act;

    fn takes(&mut self, gives: Gives);

    /// The keys that do something now.
    fn hints(&self) -> Vec<Hint>;

    /// What `?` shows.
    fn help(&self) -> String;

    /// Whether the focus is in a text, where `c` and `?` are letters.
    fn typing(&self) -> bool {
        false
    }

    /// The time, as `Clock::monotonic` gives it: whether the seconds that it shows changed.
    fn tick(&mut self, _now: f64) -> bool {
        false
    }
}

/// Who gives what stands in the interface.
pub trait Owner {
    /// What there is with no session.
    fn start(&mut self) -> Box<dyn Section>;

    /// The names of the sections of a session, in their groups.
    fn panel(&self) -> Vec<Vec<String>>;

    /// The section at that place of the panel.
    fn section(&mut self, at: usize) -> Box<dyn Section>;

    /// What connecting to another antenna takes, from the address that a command gave (E03-REQ-90.2).
    fn connect_to(&mut self, address: &str) -> Connect;
}
