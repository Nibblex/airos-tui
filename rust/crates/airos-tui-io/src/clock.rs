//! The clock and the stop flag of what takes time (C11): the searches, and later each wait of the
//! program. A test gives a clock of its own, and waits for nothing.

use std::os::fd::AsFd;
use std::sync::{Arc, Condvar, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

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

/// One flag that its clones share: the first Ctrl+C or a caller sets it, once and for all, and
/// every loop and every sleep looks at it. `set` takes a lock, so a signal handler cannot call it:
/// the thread that hears the signals does (signal-hook's `Signals`).
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<(Mutex<bool>, Condvar)>);

impl Stop {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets it, and ends every sleep at once.
    pub fn set(&self) {
        let (flag, changed) = &*self.0;
        *flag.lock().unwrap_or_else(PoisonError::into_inner) = true;
        changed.notify_all();
    }

    pub fn is_set(&self) -> bool {
        *self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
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
        let (flag, changed) = &*self.0;
        let flag = flag.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = changed.wait_timeout_while(flag, longest, |set| !*set);
        *waited.unwrap_or_else(PoisonError::into_inner).0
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
