//! `--discover` (`cli_discover` in `airos_tui/cli.py`): the list of antennas in the terminal, or as
//! JSON, without logging into any.

use std::io;
use std::os::fd::OwnedFd;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_discovery::port::device::{Device, is_airos, merge_neighbors};
use airos_tui_device_discovery::port::plans::{BROADCAST, discovery_host, target_problem};
use airos_tui_device_discovery::port::texts::{discovery_json, discovery_table};
use airos_tui_device_limits::port::limits::fmt_g;
use airos_tui_io::clock::Stop;
use airos_tui_io::discovery::{Found, local_ipv4, resolve};
use airos_tui_io::error::{Error, strerror};
use airos_tui_io::neighbors::{NEIGHBOR_LISTEN, listen_neighbors, neighbor_sockets};
use serde_json::Value;
use signal_hook::consts::SIGINT;
use signal_hook::iterator::Signals;

use crate::cli::Options;
use crate::{close_log, say, write};

/// `NOBODY_HINT`.
const NOBODY_HINT: &str = n_(concat!(
    "No answer may be because:\n",
    "  · the antenna has discovery turned off (in its web: Services → ",
    "Discovery);\n",
    "  · it is on another network behind a router: search for it by its IP or ",
    "by that network's range (for example 10.3.0.0/24);\n",
    "  · a firewall on your PC blocks UDP 10001."
));
/// How long the searches have to end by themselves once they are stopped. With `STEP`, it is under
/// the half second in which the list is shown (C11).
const GRACE: Duration = Duration::from_millis(300);
/// How often the main thread looks at the stop flag.
const STEP: Duration = Duration::from_millis(50);

/// A search, as its thread runs it.
type Search = Box<dyn FnOnce() -> Result<(), Error> + Send>;

/// Searches, shows the list, and gives the exit code (C14). `ask` is Ubiquiti discovery's search,
/// `airos_tui_io::discovery::discover`, but in a test.
pub fn run<A>(options: &Options, ask: A) -> u8
where
    A: FnOnce(f64, &str, &Found, &Stop) -> Result<(), Error> + Send + 'static,
{
    let given = options.target.as_deref().unwrap_or(BROADCAST);
    // (`IP:port` or a URL: its host)
    let target = discovery_host(given).unwrap_or_else(|| py_strip(given).to_owned());
    let everywhere = target == BROADCAST;
    let place = if everywhere {
        tr("your networks", &[])
    } else {
        target.clone()
    };
    match target_problem(&target, &local_ipv4(), resolve) {
        Ok(None) => {}
        Ok(Some(problem)) => {
            say(&problem);
            return 2;
        }
        Err(error) => return failed(&Error::from_unit(&error)),
    }

    // (before anything offers Ctrl+C)
    let stop = Stop::new();
    if let Err(error) = stop_at_ctrl_c(&stop) {
        return failed(&Error::from_io(&error));
    }
    let usual = if everywhere { NEIGHBOR_LISTEN } else { 0.0 };
    let listen = 0.0_f64.max(options.listen.unwrap_or(usual));
    let opened = if listen > 0.0 { open() } else { None };
    if !options.json {
        let values = [
            ("where", Arg::Str(&place)),
            ("seconds", Arg::Num(fmt_g(options.timeout))),
        ];
        say(&tr(
            "Looking for Ubiquiti antennas on {where} ({seconds} s)…",
            &values,
        ));
        if let Some((_, names)) = &opened {
            let names = if names.is_empty() {
                "-".to_owned()
            } else {
                names.join(", ")
            };
            let values = [
                ("ifaces", Arg::Str(&names)),
                ("seconds", Arg::Num(fmt_g(listen))),
            ];
            let message = concat!(
                "Listening for CDP and LLDP announcements on {ifaces} for {seconds} s ",
                "(they are sent about once a minute; Ctrl+C to stop earlier)…"
            );
            say(&tr(message, &values));
        }
    }

    let (found, heard) = (Found::new(), Found::new());
    let seconds = options.timeout;
    let mut searches: Vec<(&str, Search)> = Vec::new();
    let (into, flag) = (found.clone(), stop.clone());
    let asking = move || ask(seconds, &target, &into, &flag);
    searches.push(("discovery", Box::new(asking)));
    let listens = opened.is_some();
    if let Some((sockets, _)) = opened {
        let (into, flag) = (heard.clone(), stop.clone());
        // (one that fails is told, and the list comes without it, as the Python's does)
        let listening = move || {
            if let Err(error) = listen_neighbors(listen, &sockets, &into, &flag) {
                into.clear();
                not_listened(&error);
            }
            Ok(())
        };
        searches.push(("neighbors", Box::new(listening)));
    }
    if let Err(error) = wait_for(searches, &stop) {
        return failed(&error);
    }
    if stop.is_set() {
        say(&tr("Interrupted: showing what was found so far.", &[]));
    }
    let heard = heard.devices();
    let found = match antennas(&found.by_address(), &heard) {
        Ok(found) => found,
        Err(error) => return failed(&Error::from_unit(&error)),
    };
    show(&found, options.json, &place, listens && heard.is_empty())
}

/// The sockets that hear CDP and LLDP, and the interfaces where they do; none, and why, if they
/// cannot be opened.
fn open() -> Option<(Vec<OwnedFd>, Vec<String>)> {
    neighbor_sockets()
        .map_err(|error| not_listened(&error))
        .ok()
}

/// Says why CDP and LLDP were not listened for.
fn not_listened(error: &io::Error) {
    if error.kind() == io::ErrorKind::PermissionDenied {
        let message = concat!(
            "CDP and LLDP were not listened for: that needs root (sudo) or the ",
            "CAP_NET_RAW capability. Only Ubiquiti discovery was used."
        );
        say(&tr(message, &[]));
        return;
    }
    // (`str(e)` of an OSError)
    let text = match error.raw_os_error() {
        Some(number) => format!("[Errno {number}] {}", strerror(error)),
        None => strerror(error),
    };
    let message = concat!(
        "CDP and LLDP were not listened for ({error}). Only Ubiquiti discovery ",
        "was used."
    );
    say(&tr(message, &[("error", Arg::Str(&text))]));
}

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
            close_log();
            std::process::exit(130);
        }
    };
    let thread = thread::Builder::new().name("ctrl-c".to_owned());
    thread.spawn(hear).map(|_| ())
}

/// Whether this process ignores a signal, as Linux tells it.
fn is_ignored(signal: i32) -> bool {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mask = status.lines().find_map(|l| l.strip_prefix("SigIgn:"));
    let mask = mask.and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok());
    mask.is_some_and(|mask| mask >> (signal - 1) & 1 == 1)
}

/// Runs each search in a thread of its own until they all end or, once `stop` is set, `GRACE` at
/// most: one that the network holds is left behind (AD-41). The first one that fails ends the
/// wait, and a panic goes on in this thread.
fn wait_for(searches: Vec<(&str, Search)>, stop: &Stop) -> Result<(), Error> {
    let (ended, ends) = channel();
    let mut left = searches.len();
    for (name, search) in searches {
        let ended = ended.clone();
        let thread = thread::Builder::new().name(name.to_owned());
        let spawned = thread.spawn(move || {
            let _ = ended.send(catch_unwind(AssertUnwindSafe(search)));
        });
        spawned.map_err(|error| Error::from_io(&error))?;
    }
    let mut until = None;
    while left > 0 {
        if stop.is_set() {
            let until = *until.get_or_insert_with(|| Instant::now() + GRACE);
            if Instant::now() >= until {
                break;
            }
        }
        match ends.recv_timeout(STEP) {
            Ok(Ok(outcome)) => outcome?,
            Ok(Err(panic)) => resume_unwind(panic),
            Err(_) => continue,
        }
        left -= 1;
    }
    Ok(())
}

/// The airOS antennas among what answered and what announced itself, each device once.
fn antennas(found: &[Device], heard: &[Device]) -> Result<Vec<Device>, String> {
    let mut out = Vec::new();
    for device in merge_neighbors(found, heard)? {
        if is_airos(&device)? {
            out.push(device);
        }
    }
    Ok(out)
}

/// The list on standard output, and what goes with it on standard error; the exit code. `silent`:
/// it listened, and nobody announced itself.
fn show(found: &[Device], json: bool, place: &str, silent: bool) -> u8 {
    let list = if json {
        let list: Result<Vec<Value>, String> = found.iter().map(discovery_json).collect();
        list.and_then(|list| serde_json::to_string_pretty(&list).map_err(|e| e.to_string()))
            .map(Some)
    } else if found.is_empty() {
        Ok(None)
    } else {
        discovery_table(found).map(Some)
    };
    let list = match list {
        Ok(list) => list,
        Err(error) => return failed(&Error::from_unit(&error)),
    };
    if let Some(list) = list
        && let Err(error) = write(&(list + "\n"))
    {
        let values = [("error", Arg::Str(&strerror(&error)))];
        say(&tr("The list could not be written: {error}", &values));
        return 1;
    }
    if json {
        return u8::from(found.is_empty());
    }
    if !found.is_empty() {
        let count = [("count", Arg::Num(found.len().to_string()))];
        say(&format!("\n{}", tr("{count} device(s).", &count)));
        return 0;
    }
    let place = [("where", Arg::Str(place))];
    say(&tr("No airOS antenna answered on {where}.", &place));
    say(&tr(NOBODY_HINT, &[]));
    if silent {
        say(&tr("No CDP or LLDP announcement was heard either.", &[]));
    }
    1
}

/// Says what ended the search, with no list.
fn failed(error: &Error) -> u8 {
    let error = error.to_string();
    say(&tr("Error: {error}", &[("error", Arg::Str(&error))]));
    1
}
