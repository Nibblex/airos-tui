//! The interface (AD-50, C19): what the main thread runs while the screen is on. It draws, answers the
//! questions of the flows and sends commands, and never waits for the antenna: the session's thread
//! (`airos-tui-flows`' `runner`) is the only one that asks it something (E03-REQ-85).
//!
//! Each module imports only from those before it in this list:
//!
//! - `section`: what stands in the interface, and who gives it.
//! - `link`: the commands sent and not ended, and what each event of theirs means now.
//! - `state`: `App`, all that it holds, which a key and an event change; and its drawing.
//! - `run`: its turns, on a `Window`.
//! - `open`: the terminal's window, and how the program ends.

pub mod link;
pub mod open;
pub mod run;
pub mod section;
pub mod state;
