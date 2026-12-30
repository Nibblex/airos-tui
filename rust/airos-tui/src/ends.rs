//! What ends the program from outside while the screen is on (AD-56, C14): SIGHUP, SIGTERM and a SIGINT
//! that is no key, each with its code, and a terminal that goes away. Each end leaves the terminal as it
//! was, says then where the debug log is, and waits for nothing: the session's thread may be in a
//! request, and `recent.json` stays as it is (E03-REQ-94 to 94.4, 94.6).
//!
//! The searches with no screen have their own Ctrl+C (`interrupt`), and the other signals as the system
//! has them.

use std::fs::File;
use std::io::{self, IsTerminal as _};
use std::os::fd::AsFd;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, poll};
use rustix::io::Errno;
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::flag;
use signal_hook::iterator::Signals;

use crate::interrupt::is_ignored;
use crate::log;
use crate::ui::terminal::leave_for_good;

/// Each signal, with the exit code of its end.
const CODES: [(i32, i32); 3] = [(SIGHUP, 129), (SIGTERM, 143), (SIGINT, 0)];
/// How long a terminal that went away waits for its SIGHUP, which has a code of its own.
const ON_ITS_WAY: Duration = Duration::from_secs(1);

/// Where the keys come from, as crossterm takes them: standard input if it is a terminal, or else this
/// process' own. An error if it has none.
pub fn keys() -> io::Result<Box<dyn AsFd + Send>> {
    if io::stdin().is_terminal() {
        return Ok(Box::new(io::stdin()));
    }
    let own = File::options().read(true).write(true).open("/dev/tty")?;
    Ok(Box::new(own))
}

/// From now on, each of those signals ends the program, but one that was ignored as it started
/// (E03-REQ-94.3); and so does `keys` once it goes away.
pub fn hear(keys: Box<dyn AsFd + Send>) -> io::Result<()> {
    let heard = CODES.iter().filter(|(signal, _)| !is_ignored(*signal));
    let heard: Vec<(i32, i32)> = heard.copied().collect();
    // A signal does these three things, in the order in which they are registered here. It is
    // heard, which ends the program. If another one came before, it does what the system does with
    // it, also while that end waits for its terminal (E03-REQ-94.4). And it says that one came: in a
    // flag of their own, as the end that it starts may be under way before this one looks at it.
    let mut signals = Signals::new(heard.iter().map(|(signal, _)| *signal))?;
    let came = Arc::<AtomicBool>::default();
    for (signal, _) in &heard {
        if *signal != SIGINT {
            flag::register_conditional_default(*signal, Arc::clone(&came))?;
        }
        flag::register(*signal, Arc::clone(&came))?;
    }
    let hear = move || {
        if let Some(came) = signals.forever().next() {
            let code = heard.iter().find(|(signal, _)| *signal == came);
            end(code.map_or(1, |(_, code)| *code));
        }
    };
    thread::Builder::new()
        .name("signals".to_owned())
        .spawn(hear)?;
    // crossterm never returns from a terminal that went away: with SIGHUP ignored, only this ends the
    // program (E03-REQ-94.6).
    let watch = move || {
        if gone(&*keys) {
            thread::sleep(ON_ITS_WAY);
            end(1);
        }
    };
    thread::Builder::new()
        .name("terminal".to_owned())
        .spawn(watch)?;
    Ok(())
}

/// Waits until that terminal goes away: with no events asked for, only that ends the wait. False if it
/// cannot be waited for.
fn gone(terminal: &dyn AsFd) -> bool {
    loop {
        let mut waits = [PollFd::from_borrowed_fd(
            terminal.as_fd(),
            PollFlags::empty(),
        )];
        match poll(&mut waits, None) {
            Ok(_) if !waits[0].revents().is_empty() => return true,
            Ok(_) | Err(Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}

/// Ends the program now. One end alone: another one waits for the screen's turn, which this one keeps.
fn end(code: i32) -> ! {
    leave_for_good();
    log::close(); // (it writes on standard error: out of the screen, E03-REQ-94.2)
    std::process::exit(code)
}
