//! `--discover` and `--active-scan` (`cli_discover` in `airos_tui/cli.py`): the list of antennas in
//! the terminal, or as JSON, without logging into any.

use std::io;
use std::os::fd::OwnedFd;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use airos_tui_core_config::port::py::py_strip;
use airos_tui_core_i18n::port::catalog::{Arg, n_, tr};
use airos_tui_device_discovery::port::airos_only;
use airos_tui_device_discovery::port::device::{Device, merge_active, merge_neighbors};
use airos_tui_device_discovery::port::plans::{
    BROADCAST, Interface, discovery_host, on_loopback, scan_addresses, scan_ranges, target_problem,
};
use airos_tui_device_discovery::port::texts::{discovery_json, discovery_table};
use airos_tui_device_limits::port::limits::fmt_g;
use airos_tui_io::active::{self, OldTls};
use airos_tui_io::clock::{Stop, SystemClock};
use airos_tui_io::error::{Error, strerror};
use airos_tui_io::found::Found;
use airos_tui_io::interfaces::read_ipv4;
use airos_tui_io::neighbors::{NEIGHBOR_LISTEN, listen_neighbors, neighbor_sockets};
use airos_tui_io::resolver::resolve;
use serde_json::Value;

use crate::cli::Options;
use crate::interrupt::stop_at_ctrl_c;
use crate::output::{failed, say, write};
use crate::version::USER_AGENT;

/// `NOBODY_HINT`.
const NOBODY_HINT: &str = n_(concat!(
    "No answer may be because:\n",
    "  · the antenna has discovery turned off (in its web: Services → ",
    "Discovery);\n",
    "  · it is on another network behind a router: search for it by its IP or ",
    "by that network's range (for example 10.3.0.0/24);\n",
    "  · a firewall on your PC blocks UDP 10001."
));
/// `ACTIVE_HINT`: said with no active search, when nobody answered.
const ACTIVE_HINT: &str = n_(concat!(
    "The active search ({active}) also finds antennas with discovery off: it asks ",
    "each address for its web, without a user or password."
));
/// `NO_IPV4`: said instead of both when this computer has no IPv4 address, before it searches.
const NO_IPV4: &str = n_(concat!(
    "This computer has no IPv4 address, so it cannot search a network: connect it to one ",
    "and give it an address (by DHCP or by hand)."
));
/// How long the searches have to end by themselves once they are stopped. With `STEP`, it is under
/// the half second in which the list is shown (C11).
const GRACE: Duration = Duration::from_millis(300);
/// How often the main thread looks at the stop flag.
const STEP: Duration = Duration::from_millis(50);

/// A search, as its thread runs it.
type Search = Box<dyn FnOnce() -> Result<(), Error> + Send>;

/// What the active search asks.
struct Plan {
    addresses: Vec<String>,
    /// On the networks left out.
    notes: Vec<String>,
}

/// What hears CDP and LLDP.
struct Ears {
    sockets: Vec<OwnedFd>,
    /// The interfaces where they do.
    names: Vec<String>,
    /// For how long.
    seconds: f64,
}

/// How it searched, which says what goes with its list.
struct How<'a> {
    place: &'a str,
    json: bool,
    /// Actively too.
    active: bool,
    /// It listened for CDP and LLDP.
    listens: bool,
    /// With no IPv4 address, which it said before searching.
    alone: bool,
}

/// What each search has found, as it finds it.
#[derive(Default)]
struct Results {
    found: Found,
    heard: Found,
    webs: Found,
    old_tls: OldTls,
}

/// Searches, shows the list, and gives the exit code (C14). `ask` is Ubiquiti discovery's search,
/// `airos_tui_io::discovery::discover` on the computer's clock, but in a test.
pub fn run<A>(options: &Options, ask: A) -> u8
where
    A: FnOnce(f64, &str, &Found, &Stop) -> Result<(), Error> + Send + 'static,
{
    let given = options.target.as_deref().unwrap_or(BROADCAST);
    // (`IP:port` or a URL: its host)
    let target = discovery_host(given).unwrap_or_else(|| py_strip(given).to_owned());
    let read = read_ipv4();
    let ifaces = read.clone().unwrap_or_default();
    let plan = match checked(&target, &ifaces, options.active_scan) {
        Ok(plan) => plan,
        Err(status) => return status,
    };
    // (before anything offers Ctrl+C)
    let stop = Stop::new();
    if let Err(error) = stop_at_ctrl_c(&stop) {
        return failed(&Error::from_io(&error));
    }
    let alone = no_address_for(&target, read.as_deref());
    if alone {
        say(&tr(NO_IPV4, &[]));
    }
    let everywhere = target == BROADCAST;
    let ears = open_ears(options.listen, everywhere);
    let place = if everywhere {
        tr("your networks", &[])
    } else {
        target.clone()
    };
    if !options.json {
        let asks = |plan: &&Plan| !alone || !plan.addresses.is_empty();
        announce(options, &place, plan.as_ref().filter(asks), ears.as_ref());
    }

    let how = How {
        place: &place,
        json: options.json,
        active: plan.is_some(),
        listens: ears.is_some(),
        alone,
    };
    let results = Results::default();
    let (seconds, into, flag) = (options.timeout, results.found.clone(), stop.clone());
    let asking = move || ask(seconds, &target, &into, &flag);
    let mut searches: Vec<(&str, Search)> = vec![("discovery", Box::new(asking))];
    let mut notes = Vec::new();
    if let Some(plan) = plan {
        notes = plan.notes;
        let scanning = scanning(options, plan.addresses, ifaces, &results, &stop);
        searches.push(("active", scanning));
    }
    if let Some(ears) = ears {
        searches.push(("neighbors", listening(ears, &results.heard, &stop)));
    }
    if let Err(error) = wait_for(searches, &stop) {
        return failed(&error);
    }
    if stop.is_set() {
        say(&tr("Interrupted: showing what was found so far.", &[]));
    }
    for note in notes {
        say(&note);
    }
    listed(&results, &how)
}

/// `no_address_for`: whether this computer cannot search `target` because it has no IPv4 address
/// other than loopback's, with which it does search loopback. `read` is what `read_ipv4` gave: one
/// whose addresses cannot be read may have some.
fn no_address_for(target: &str, read: Option<&[Interface]>) -> bool {
    read.is_some_and(<[_]>::is_empty) && !on_loopback(target, resolve)
}

/// What the active search asks, if there is one, once the target is one that can be searched.
/// Otherwise, it says why not and gives the exit code.
fn checked(target: &str, ifaces: &[Interface], active: bool) -> Result<Option<Plan>, u8> {
    let refused = |problem: &str| {
        say(problem);
        2
    };
    // (first what the active search says: it asks more)
    let plan = active.then(|| active_plan(target, ifaces)).transpose();
    let plan = plan.map_err(|error| match error {
        Error::AirOS(problem) => refused(&problem),
        error => failed(&error),
    })?;
    match target_problem(target, ifaces, resolve) {
        Ok(None) => Ok(plan),
        Ok(Some(problem)) => Err(refused(&problem)),
        Err(error) => Err(failed(&Error::from_unit(&error))),
    }
}

/// What the active search asks. A target that it cannot ask is an `Error::AirOS`, with what to say.
fn active_plan(target: &str, ifaces: &[Interface]) -> Result<Plan, Error> {
    let ranges = scan_ranges(target, ifaces, resolve);
    let (ranges, notes) = ranges.map_err(|error| Error::from_unit(&error))?;
    Ok(Plan {
        addresses: scan_addresses(&ranges, ifaces),
        notes,
    })
}

/// What hears CDP and LLDP for the seconds of `--listen`, or a whole period when it searches
/// `everywhere`. None if that is no time, nor if the sockets cannot be opened, and it says why.
fn open_ears(listen: Option<f64>, everywhere: bool) -> Option<Ears> {
    let usual = if everywhere { NEIGHBOR_LISTEN } else { 0.0 };
    let seconds = 0.0_f64.max(listen.unwrap_or(usual));
    if seconds <= 0.0 {
        return None;
    }
    let opened = neighbor_sockets().map_err(|error| not_listened(&error));
    let (sockets, names) = opened.ok()?;
    Some(Ears {
        sockets,
        names,
        seconds,
    })
}

/// Says what it is going to do.
fn announce(options: &Options, place: &str, plan: Option<&Plan>, ears: Option<&Ears>) {
    let values = [
        ("where", Arg::Str(place)),
        ("seconds", Arg::Num(fmt_g(options.timeout))),
    ];
    say(&tr(
        "Looking for Ubiquiti antennas on {where} ({seconds} s)…",
        &values,
    ));
    if let Some(plan) = plan {
        let ports: Vec<String> = options.ports.iter().map(u16::to_string).collect();
        let values = [
            ("count", Arg::Num(plan.addresses.len().to_string())),
            ("ports", Arg::Str(&ports.join(", "))),
        ];
        let message = concat!(
            "Active search: asking {count} addresses for their web (ports {ports}); ",
            "Ctrl+C to stop earlier…"
        );
        say(&tr(message, &values));
    }
    if let Some(ears) = ears {
        let names = if ears.names.is_empty() {
            "-".to_owned()
        } else {
            ears.names.join(", ")
        };
        let values = [
            ("ifaces", Arg::Str(&names)),
            ("seconds", Arg::Num(fmt_g(ears.seconds))),
        ];
        let message = concat!(
            "Listening for CDP and LLDP announcements on {ifaces} for {seconds} s ",
            "(they are sent about once a minute; Ctrl+C to stop earlier)…"
        );
        say(&tr(message, &values));
    }
}

/// The active search of those addresses.
fn scanning(
    options: &Options,
    addresses: Vec<String>,
    ifaces: Vec<Interface>,
    results: &Results,
    stop: &Stop,
) -> Search {
    let search = active::Search {
        ports: options.ports.clone(),
        ifaces,
        user_agent: USER_AGENT.to_owned(),
        clock: Arc::new(SystemClock),
        found: results.webs.clone(),
        old_tls: results.old_tls.clone(),
        stop: stop.clone(),
    };
    // (the command line shows no progress)
    Box::new(move || active::scan(search, addresses, |_, _, _| {}))
}

/// The wait for CDP and LLDP. One that fails is told, and the list comes without it, as the Python's
/// does.
fn listening(ears: Ears, heard: &Found, stop: &Stop) -> Search {
    let (into, flag) = (heard.clone(), stop.clone());
    Box::new(move || {
        let (seconds, sockets) = (ears.seconds, &ears.sockets);
        if let Err(error) = listen_neighbors(seconds, sockets, &into, &flag, &SystemClock) {
            into.clear();
            not_listened(&error);
        }
        Ok(())
    })
}

/// Joins what the searches have found and shows it, with the addresses whose TLS is too old; the
/// exit code.
fn listed(results: &Results, how: &How<'_>) -> u8 {
    let heard = results.heard.devices();
    // (before the webs: an address leaves it once its antenna is among them)
    let old_tls = results.old_tls.addresses();
    let webs = how.active.then(|| results.webs.by_address());
    let found = match antennas(&results.found.by_address(), &heard, webs.as_deref()) {
        Ok(found) => found,
        Err(error) => return failed(&Error::from_unit(&error)),
    };
    let status = show(&found, how, how.listens && heard.is_empty());
    let webs = webs.unwrap_or_default();
    note_old_tls(old_tls, found.iter().chain(&webs));
    status
}

/// Names the addresses that answered with a TLS that this version does not support, but for those of
/// the antennas found (AD-39). Nobody can tell what they are.
fn note_old_tls<'a>(mut addresses: Vec<String>, found: impl Iterator<Item = &'a Device>) {
    for device in found {
        let one = ["ip", "src"].iter().filter_map(|key| device.get(*key));
        let more = device.get("addrs").and_then(Value::as_array);
        let its = one.chain(more.into_iter().flatten());
        let its: Vec<&str> = its.filter_map(Value::as_str).collect();
        addresses.retain(|ip| !its.contains(&ip.as_str()));
    }
    if addresses.is_empty() {
        return;
    }
    let message = concat!(
        "{count} address(es) answer over HTTPS with a TLS that this version does not support: ",
        "{addresses}. airos-tui 2.x (the Python version, on PyPI) can open them."
    );
    let values = [
        ("count", Arg::Num(addresses.len().to_string())),
        ("addresses", Arg::Str(&addresses.join(", "))),
    ];
    say(&tr(message, &values));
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

/// The airOS antennas among what answered, what announced itself and, with the active search, the
/// webs that it found, each device once.
fn antennas(
    found: &[Device],
    heard: &[Device],
    webs: Option<&[Device]>,
) -> Result<Vec<Device>, String> {
    let mut all = merge_neighbors(found, heard)?;
    if let Some(webs) = webs {
        all = merge_active(&all, webs)?;
    }
    let antennas = airos_only(all.into_iter().map(Value::Object).collect())?;
    let device = |found: Value| match found {
        Value::Object(device) => Some(device),
        _ => None,
    };
    Ok(antennas.into_iter().filter_map(device).collect())
}

/// The list on standard output, and what goes with it on standard error; the exit code. `silent`: it
/// listened, and nobody announced itself.
fn show(found: &[Device], how: &How<'_>, silent: bool) -> u8 {
    let list = if how.json {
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
    if how.json {
        return u8::from(found.is_empty());
    }
    if !found.is_empty() {
        let count = [("count", Arg::Num(found.len().to_string()))];
        say(&format!("\n{}", tr("{count} device(s).", &count)));
        return 0;
    }
    let place = [("where", Arg::Str(how.place))];
    say(&tr("No airOS antenna answered on {where}.", &place));
    if !how.alone {
        say(&tr(NOBODY_HINT, &[]));
        if !how.active {
            let option = [("active", Arg::Str("--active-scan"))];
            say(&tr(ACTIVE_HINT, &option));
        }
    }
    if silent {
        say(&tr("No CDP or LLDP announcement was heard either.", &[]));
    }
    1
}
