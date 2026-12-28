//! Ctrl+C (AD-41): the first one stops what is under way, and the second one ends the program.

use std::io;
use std::thread;

use airos_tui_io::clock::Stop;
use signal_hook::consts::SIGINT;
use signal_hook::iterator::Signals;

use crate::log;

/// From now on, the first Ctrl+C sets `stop`, and the second one ends the program with 130, once it
/// has told where the debug log is, as the Python does as it ends. One that is ignored as the
/// program starts, as in a script's background, stays ignored, as the Python leaves it.
pub fn stop_at_ctrl_c(stop: &Stop) -> io::Result<()> {
    if is_ignored(SIGINT) {
        return Ok(());
    }
    let mut signals = Signals::new([SIGINT])?;
    let stop = stop.clone();
    let hear = move || {
        let mut signals = signals.forever();
        if signals.next().is_some() {
            stop.set();
        }
        if signals.next().is_some() {
            log::close();
            std::process::exit(130);
        }
    };
    let thread = thread::Builder::new().name("ctrl-c".to_owned());
    thread.spawn(hear).map(|_| ())
}

/// Whether this process ignores a signal, as Linux tells it.
pub(crate) fn is_ignored(signal: i32) -> bool {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mask = status.lines().find_map(|l| l.strip_prefix("SigIgn:"));
    let mask = mask.and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok());
    mask.is_some_and(|mask| mask >> (signal - 1) & 1 == 1)
}
