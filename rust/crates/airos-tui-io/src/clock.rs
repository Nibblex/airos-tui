//! The clock and the stop flag of what takes time (C11): the searches, and later each wait of the
//! program. A test gives a clock of its own, and waits for nothing.

use std::os::fd::AsFd;
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use nix::poll::{PollFd, PollFlags, PollTimeout, poll};

/// The most milliseconds that a worker waits before it looks at the stop flag (C11).
pub(crate) const LONGEST: u8 = 200;

/// What tells the time and lets it go by.
pub trait Clock: Send + Sync {
    /// `time.time()`: UNIX seconds.
    fn now(&self) -> f64;

    /// `time.monotonic()`: seconds that never go back, from no moment in particular.
    fn monotonic(&self) -> f64;

    /// Waits `seconds`, or until `stop` is set. It gives whether it is, as `Event.wait` does.
    fn sleep(&self, seconds: f64, stop: &Stop) -> bool;
}

/// The computer's clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

/// What `monotonic` counts from: its first call.
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

impl Clock for SystemClock {
    fn now(&self) -> f64 {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(since) => since.as_secs_f64(),
            Err(before) => -before.duration().as_secs_f64(),
        }
    }

    fn monotonic(&self) -> f64 {
        START.elapsed().as_secs_f64()
    }

    fn sleep(&self, seconds: f64, stop: &Stop) -> bool {
        stop.wait(seconds)
    }
}

/// `time.localtime`: the hour and the minute of a UNIX second, in the computer's time zone.
pub fn local_time(second: i64) -> Result<(u8, u8), String> {
    let of_unit = |_| "ValueError: year is out of range".to_owned();
    let local = Timestamp::from_second(second).map_err(of_unit)?;
    let local = local.to_zoned_datetime(TimeZone::system());
    // (0 to 23, and 0 to 59)
    Ok((local.hour().unsigned_abs(), local.minute().unsigned_abs()))
}

/// One flag that its clones share: the first Ctrl+C or a caller sets it, once and for all, and
/// every loop and every sleep looks at it. `set` takes a lock, so a signal handler cannot call it:
/// the thread that hears the signals does (signal-hook's `Signals`).
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<Shared>);

#[derive(Debug, Default)]
struct Shared {
    flag: Mutex<Flag>,
    changed: Condvar,
}

#[derive(Debug, Default)]
struct Flag {
    set: bool,
    /// Those that are set with it.
    children: Vec<Weak<Shared>>,
}

impl Stop {
    pub fn new() -> Self {
        Self::default()
    }

    /// Another one, which is set with this one, or alone: a sleep on it ends for either.
    pub fn child(&self) -> Self {
        let child = Self::new();
        let mut flag = self.0.flag();
        if flag.set {
            child.0.flag().set = true;
        } else {
            flag.children.retain(|child| child.strong_count() > 0);
            flag.children.push(Arc::downgrade(&child.0));
        }
        child
    }

    /// Sets it, and its children, and ends every sleep at once.
    pub fn set(&self) {
        let children = {
            let mut flag = self.0.flag();
            flag.set = true;
            std::mem::take(&mut flag.children)
        };
        self.0.changed.notify_all();
        for child in children.iter().filter_map(Weak::upgrade) {
            Self(child).set();
        }
    }

    pub fn is_set(&self) -> bool {
        self.0.flag().set
    }

    /// Waits until it is set, `seconds` at most: none if they are negative, with no end if they are
    /// more than a `Duration` holds. It gives whether it is set.
    fn wait(&self, seconds: f64) -> bool {
        let longest = if seconds > 0.0 {
            Duration::MAX
        } else {
            Duration::ZERO
        };
        let longest = Duration::try_from_secs_f64(seconds).unwrap_or(longest);
        let flag = self.0.flag();
        let waited = (self.0.changed).wait_timeout_while(flag, longest, |flag| !flag.set);
        waited.unwrap_or_else(PoisonError::into_inner).0.set
    }
}

impl Shared {
    fn flag(&self) -> MutexGuard<'_, Flag> {
        self.flag.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Which of `sockets` have something to read, once one has or `seconds` have passed: 0.2 at most
/// (C11). None, at once, when a signal comes.
pub(crate) fn ready(sockets: &[impl AsFd], seconds: f64) -> nix::Result<Vec<bool>> {
    // (rounded up, as Python does; `as` takes what is past its ends to them)
    let wait = ((seconds * 1000.0).ceil() as u8).min(LONGEST);
    let mut polled: Vec<PollFd<'_>> = (sockets.iter())
        .map(|socket| PollFd::new(socket.as_fd(), PollFlags::POLLIN))
        .collect();
    match poll(&mut polled, PollTimeout::from(wait)) {
        Ok(_) | Err(nix::Error::EINTR) => {}
        Err(error) => return Err(error),
    }
    Ok(polled.iter().map(|p| p.any().unwrap_or(false)).collect())
}
