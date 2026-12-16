//! The CDP and LLDP announcements (`server.py`'s `serve_announcements`): every so many seconds, the
//! frames the device would send (`Device::announcements`), through a `pnet_datalink` channel
//! (AD-30) on the interface it is given. It needs root or `CAP_NET_RAW`, and the tests use it only
//! inside a network namespace (INV-3).
//!
//! The channel is not promiscuous, and nothing reads what its socket receives: what does not fit
//! in the socket's buffer is dropped by the kernel.
//!
//! One thing differs from the Python: where the frames cannot be made (an address such as
//! `999.1.1.1` in the configuration), its thread dies; here the failure is a line on standard
//! error, and the next round comes in its time.

use std::io;
use std::sync::Arc;
use std::thread;

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use pnet_datalink::{Channel, Config, DataLinkSender, NetworkInterface};

use crate::clock::{self, sleep};
use crate::shared::Shared;
use crate::stderr::say;

/// `errno.ENODEV`, what Python's `bind` gives for an interface that does not exist.
const ENODEV: i32 = 19;

/// The announcements' channel, open and with nothing sent through it yet. Its errors are `str()`
/// of the Python's `OSError`.
pub(crate) struct Announcer(Box<dyn DataLinkSender>);

impl Announcer {
    pub(crate) fn open(interface: &str) -> Result<Announcer, String> {
        open(interface).map(Announcer).map_err(|e| os_error(&e))
    }

    /// Sends the device's announcements, the first at once and then every `every` seconds, on a
    /// thread of its own, until the process ends.
    pub(crate) fn start(self, shared: &Arc<Shared>, every: f64) -> Result<(), String> {
        let Announcer(mut channel) = self;
        let shared = Arc::clone(shared);
        thread::Builder::new()
            .spawn(move || {
                loop {
                    let round = frames(&shared).unwrap_or_else(|e| {
                        failed(&e);
                        Vec::new()
                    });
                    for frame in round {
                        send(channel.as_mut(), &frame);
                    }
                    if let Err(e) = sleep(every) {
                        return failed(&e); // a period Python cannot sleep: its thread ends too
                    }
                }
            })
            .map(|_| ())
            .map_err(|e| os_error(&e))
    }
}

/// The frames of a round: none while the device restarts.
fn frames(shared: &Shared) -> Result<Vec<Vec<u8>>, String> {
    let dev = shared.device();
    if clock::now() < dev.down_until {
        return Ok(Vec::new());
    }
    dev.announcements()
}

fn failed(error: &str) {
    say(&tr(
        "An announcement failed: {error}",
        &[("error", Arg::Str(error))],
    ));
}

/// Sends a frame; a failure is ignored, as the Python's. Once the interface has been down, the
/// channel's socket (unlike the Python's, bound to no protocol) fails the first send after it
/// comes up with the error it kept, so that send is made again.
fn send(channel: &mut dyn DataLinkSender, frame: &[u8]) {
    if let Some(Err(e)) = channel.send_to(frame, None)
        && e.kind() == io::ErrorKind::NetworkDown
    {
        let _ = channel.send_to(frame, None);
    }
}

/// A channel on the interface `name`. Where there is none, a channel on `lo` tells first whether
/// the privilege is missing: the Python opens its socket before it looks for the interface.
///
/// Two names that the Python's `bind` takes are `No such device` here, where only an interface's
/// own name counts: an alternative name (`ip link property add … altname`), which the kernel
/// resolves and `pnet_datalink::interfaces()` does not list; and a longer name whose first 15
/// bytes are an interface's, as CPython cuts it there.
fn open(name: &str) -> io::Result<Box<dyn DataLinkSender>> {
    let interfaces = pnet_datalink::interfaces();
    // (a channel on index 0 would be bound to every interface)
    let find = |name: &str| interfaces.iter().find(|i| i.name == name && i.index != 0);
    if let Some(interface) = find(name) {
        return channel(interface);
    }
    if let Some(lo) = find("lo") {
        channel(lo)?;
    }
    Err(io::Error::from_raw_os_error(ENODEV))
}

fn channel(interface: &NetworkInterface) -> io::Result<Box<dyn DataLinkSender>> {
    let config = Config {
        promiscuous: false,
        ..Config::default()
    };
    match pnet_datalink::channel(interface, config)? {
        Channel::Ethernet(sender, _) => Ok(sender),
        _ => Err(io::ErrorKind::Unsupported.into()),
    }
}

/// `str(OSError)`: `[Errno 1] Operation not permitted`.
fn os_error(error: &io::Error) -> String {
    let text = error.to_string();
    match error.raw_os_error() {
        Some(code) => {
            let suffix = format!(" (os error {code})");
            let text = text.strip_suffix(&suffix).unwrap_or(&text);
            format!("[Errno {code}] {text}")
        }
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::os_error;
    use std::io;

    #[test]
    fn os_errors_as_python_writes_them() {
        for (code, text) in [
            (1, "[Errno 1] Operation not permitted"),
            (19, "[Errno 19] No such device"),
        ] {
            assert_eq!(os_error(&io::Error::from_raw_os_error(code)), text);
        }
    }
}
