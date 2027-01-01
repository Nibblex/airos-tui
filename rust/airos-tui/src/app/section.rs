//! What stands in the interface: a section, which draws what its commands read, and who gives the
//! sections. Both are `sections`' (stories 11 to 15), or a test's.
//!
//! A section is open while the focus is in it: from its `enter` to its `leaves`. Beside the panel's
//! focus it is only seen, and asks nothing.

use airos_tui_flows::channel::{Command, Connect, Connected, End, Snapshot};
use airos_tui_flows::live::{Data, Failure, Reading};
use airos_tui_flows::prompt::Notice;
use airos_tui_io::settings::Colors;
use ratatui::crossterm::event::{KeyCode, KeyEvent};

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
    /// Does what the window does with that key: `c`, Tab or `?`.
    Presses(KeyCode),
    /// Says something, over everything else.
    Tells(Notice),
}

/// What a section is given: what its command gives, but for the first one.
pub enum Gives {
    /// What the interface holds of the session: as the section comes, and each time that it changes, also
    /// from a command that was left. It draws nothing by itself: the section's `tick` says if it must.
    Snapshot(Snapshot),
    Reading(Reading),
    Failure(Failure),
    /// The readings are done.
    Over,
    Data(Data),
    /// Its command asks something, over it.
    Asked,
    /// That was answered.
    Answered,
    /// The command ended: nothing more comes from it. The interface says what went wrong.
    Ended(End),
}

/// Something that came to a section by itself, as the end of a search: what to say of it, over
/// everything else and one after another, if there is something.
#[derive(Default)]
pub struct Came(pub Vec<Notice>);

/// What a section sees of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sees {
    pub colors: Colors,
    /// Whether the panel is in sight.
    pub panel: bool,
}

/// A section, in the content's place.
pub trait Section: Draw {
    /// As it is entered: the command that it sends, if it needs one.
    fn enter(&mut self) -> Option<Command>;

    /// Whether it wants the panel's columns: then the panel hides as it is entered, until Tab shows it or
    /// the focus goes back to it (E03-REQ-124.3).
    fn hides_panel(&self) -> bool {
        false
    }

    /// Asked as its command ends, right after its `Ended`: whether it is left with nothing to show, and
    /// the focus goes back to the panel.
    fn is_over(&self) -> bool {
        false
    }

    /// As the focus goes back to the panel, or as the session is left from it: its command was left.
    fn leaves(&mut self) {}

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

    /// The time, as `Clock::monotonic` gives it: whether what it shows changed with it, or with a
    /// `Snapshot`.
    fn tick(&mut self, _now: f64) -> bool {
        false
    }

    /// After each `tick`, what came by itself since the last one. The keys pressed before it is in
    /// sight are not for it, and go (E03-REQ-103.3).
    fn came(&mut self) -> Option<Came> {
        None
    }

    /// As each turn ends, what it sees of the window: whether what it shows changed.
    fn sees(&mut self, _sees: Sees) -> bool {
        false
    }

    /// A box of its own, over it: its keys are still the section's.
    fn boxed(&self) -> Option<&dyn Draw> {
        None
    }

    /// What the bar says of the antenna's signal, while it reads it.
    fn signal(&self) -> Option<String> {
        None
    }
}

/// Who gives what stands in the interface.
pub trait Owner {
    /// What there is with no session, which is entered at once: as the program opens, and each time that
    /// a session, or a connection with none, is over.
    fn start(&mut self) -> Box<dyn Section>;

    /// The names of the sections of a session with that antenna, in their groups, whose places `section`
    /// takes. None is one whose `Connected` was lost in a panic.
    fn panel(&mut self, of: Option<&Connected>) -> Vec<Vec<String>>;

    /// A `Snapshot` of that session came: the sections in their groups, if there are others now.
    fn panel_of(&mut self, _of: &Snapshot) -> Option<Vec<Vec<String>>> {
        None
    }

    /// The section at that place of the panel.
    fn section(&mut self, at: usize) -> Box<dyn Section>;

    /// What connecting to another antenna takes, from the address that a command gave (E03-REQ-90.2).
    fn connect_to(&mut self, address: &str) -> Connect;

    /// There is a session with that antenna.
    fn connected(&mut self, _to: &Connected) {}

    /// The antenna refused the password that the last `Connect` came with.
    fn refused(&mut self) {}
}
