//! A helper thread of a command (AD-50): today, the speed test's pings.

use std::panic::resume_unwind;
use std::thread;

/// Does `work` with `helper` beside it in a thread of its own, and gives what `work` gives once both
/// are over. A panic of the helper goes on here, then: it ends its command as one of its own does.
pub fn beside<T>(helper: impl FnOnce() + Send, work: impl FnOnce() -> T) -> T {
    let (done, helped) = thread::scope(|scope| {
        let helper = scope.spawn(helper);
        let done = work();
        (done, helper.join())
    });
    match helped {
        Ok(()) => done,
        Err(panic) => resume_unwind(panic),
    }
}
