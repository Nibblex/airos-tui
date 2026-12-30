//! What ends each search of `airos-tui-io` (E03-REQ-12 to 14; AD-56, C11): Ubiquiti discovery's,
//! the one of CDP and LLDP, and the active one. Each takes its time from the clock that it is given,
//! here the test's, so none waits for its seconds; and each ends on the stop that it is given, not
//! on another search's. What each finds is in `discovery.rs`, `active.rs` and
//! `tests/test_neighbors_netns.py`.
//!
//! Every test runs in a network namespace (INV-3).

mod common;

use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use airos_tui_io::active::{self, OldTls};
use airos_tui_io::clock::{Clock, Stop, SystemClock};
use airos_tui_io::discovery::discover;
use airos_tui_io::found::Found;
use airos_tui_io::neighbors::{listen_neighbors, neighbor_sockets};
use airos_tui_io::resolver::resolve;
use common::{R, outside};

/// How long a search has to end, in real time, once its clock or its stop says so: far more than
/// its longest wait, 0.2 s (C11).
const DEADLINE: Duration = Duration::from_secs(60);
/// How long a search that only its own stop ends is watched going on, after another's was set.
const WATCHED: Duration = Duration::from_millis(300);

/// What the test's clock says, and how it was used.
#[derive(Clone, Copy, Debug, Default)]
struct Hands {
    time: f64,
    /// The times that it was read.
    reads: usize,
    /// The sleeps that began.
    sleeps: usize,
}

/// A clock that stands where the test puts it. A sleep on it lasts until its stop is set: no time
/// goes by but what the test moves.
#[derive(Default)]
struct Held(Mutex<Hands>);

impl Held {
    fn hands(&self) -> Hands {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn to(&self, time: f64) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).time = time;
    }
}

impl Clock for Held {
    fn now(&self) -> f64 {
        self.monotonic()
    }

    fn monotonic(&self) -> f64 {
        let mut hands = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        hands.reads += 1;
        hands.time
    }

    fn sleep(&self, _: f64, stop: &Stop) -> bool {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).sleeps += 1;
        SystemClock.sleep(f64::INFINITY, stop)
    }
}

/// A search of 600 s, on that clock and with that stop.
type Search = fn(Arc<Held>, &Stop) -> R<()>;

/// Ubiquiti discovery's, of an address where nobody answers.
fn discovery(clock: Arc<Held>, stop: &Stop) -> R<()> {
    let found = Found::new();
    let searched = discover(600.0, "127.0.0.1", &found, stop, &*clock, resolve);
    searched.map_err(|error| error.to_string())
}

/// The one of CDP and LLDP, on a link where nobody announces itself.
fn neighbors(clock: Arc<Held>, stop: &Stop) -> R<()> {
    let (sockets, _) = neighbor_sockets().map_err(|error| error.to_string())?;
    let listened = listen_neighbors(600.0, &sockets, &Found::new(), stop, &*clock);
    listened.map_err(|error| error.to_string())
}

/// The active one, of two addresses where nobody listens. The second one's turn never comes on that
/// clock: only the stop ends it.
fn active(clock: Arc<Held>, stop: &Stop) -> R<()> {
    let search = active::Search {
        ports: vec![8080],
        ifaces: Vec::new(),
        user_agent: "airos-tui/1.2.3".to_owned(),
        clock,
        found: Found::new(),
        old_tls: OldTls::new(),
        stop: stop.clone(),
    };
    let addresses = ["127.0.0.2", "127.0.0.3"].map(str::to_owned).to_vec();
    let scanned = active::scan(search, addresses, |_, _, _| {});
    scanned.map_err(|error| error.to_string())
}

/// A search under way in a thread of its own, with its clock and its stop.
struct Running {
    clock: Arc<Held>,
    stop: Stop,
    thread: JoinHandle<R<()>>,
}

impl Running {
    fn start(search: Search) -> Self {
        let (clock, stop) = (Arc::new(Held::default()), Stop::new());
        let (held, flag) = (Arc::clone(&clock), stop.clone());
        let thread = thread::spawn(move || search(held, &flag));
        Self {
            clock,
            stop,
            thread,
        }
    }

    /// Waits until its clock has been used as `there` says. An error if it ended before; or if that
    /// does not come within `DEADLINE`, as with a clock of its own, and then its stop is set.
    fn until(&self, there: impl Fn(Hands) -> bool) -> R<()> {
        let since = Instant::now();
        while !there(self.clock.hands()) {
            let hands = self.clock.hands();
            if self.thread.is_finished() {
                return Err(format!("it ended, with its clock at {hands:?}"));
            }
            if since.elapsed() > DEADLINE {
                self.stop.set();
                return Err(format!("its clock is at {hands:?} after {DEADLINE:?}"));
            }
            thread::sleep(Duration::from_millis(1));
        }
        Ok(())
    }

    /// What it ended with, once it ends within `DEADLINE`. If it does not, its stop is set, and that
    /// is the error.
    fn ended(self) -> R<()> {
        let since = Instant::now();
        while !self.thread.is_finished() {
            if since.elapsed() > DEADLINE {
                self.stop.set();
                let _ = self.thread.join();
                return Err(format!("it did not end within {DEADLINE:?}"));
            }
            thread::sleep(Duration::from_millis(10));
        }
        self.thread.join().map_err(|_| "it panicked")?
    }
}

/// Whether a search is under way: it has read when it started and gone round, or it waits for a
/// turn.
fn under_way(hands: Hands) -> bool {
    hands.reads >= 3 || hands.sleeps > 0
}

/// E03-REQ-12 and 12.1: given 600 s, each ends once its clock says that they passed, and not before.
/// With the computer's clock in their place, the test would wait for those 600 s, and fail.
#[test]
fn each_search_ends_by_its_clock() {
    if outside("each_search_ends_by_its_clock").unwrap() {
        return;
    }
    for (name, search) in [("discovery", discovery as Search), ("neighbors", neighbors)] {
        let running = Running::start(search);
        running.until(under_way).unwrap();
        running.clock.to(599.0);
        let reads = running.clock.hands().reads;
        let going_on = running.until(|hands| hands.reads >= reads + 3);
        assert_eq!(going_on, Ok(()), "{name}, at 599 s");
        running.clock.to(600.0);
        assert_eq!(running.ended(), Ok(()), "{name}");
    }
}

/// E03-REQ-14: two searches of each kind, one after the other, each with a stop of its own. The
/// first ends on its stop, and the second goes on after it, until its own is set. Their clocks stand
/// still, so that nothing else ends them.
#[test]
fn each_search_ends_on_its_own_stop() {
    if outside("each_search_ends_on_its_own_stop").unwrap() {
        return;
    }
    for (name, search) in [
        ("discovery", discovery as Search),
        ("neighbors", neighbors),
        ("active", active),
    ] {
        let first = Running::start(search);
        first.until(under_way).unwrap();
        first.stop.set();
        assert_eq!(first.ended(), Ok(()), "{name}: the first one");

        let second = Running::start(search);
        second.until(under_way).unwrap();
        thread::sleep(WATCHED);
        let ended = second.thread.is_finished();
        assert!(
            !ended,
            "{name}: the second one ended with the first one's stop"
        );
        if name != "active" {
            let reads = second.clock.hands().reads;
            second.until(|hands| hands.reads > reads).unwrap();
        }
        second.stop.set();
        assert_eq!(second.ended(), Ok(()), "{name}: the second one");
    }
}
