//! Another antenna (`_switch_to` of `airos_tui/screens/tools.py`), which a search found: leaving this
//! one for it.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_device_client::port::url::urlsplit;
use airos_tui_io::airos::{WEB_PORTS, reachable};

use crate::asking::Asking;
use crate::channel::End;
use crate::prompt::{Notice, Prompt};
use crate::session::Session;

impl Session {
    /// `address`, or the URL of a web on another port, if this computer reaches its web; if not, it
    /// says so, and this session goes on. It sends no request to either antenna. If the user left the
    /// command meanwhile, it says nothing.
    pub fn switch_to(&self, address: &str, asking: &Asking<'_>) -> End {
        let web = web_of(address);
        let reached = web.is_some_and(|(host, port)| match port {
            Some(port) => reachable(&host, &[port]),
            None => reachable(&host, &WEB_PORTS),
        });
        if asking.stopped() {
            return End::Stay;
        }
        if reached {
            return End::Switch(address.to_owned());
        }
        asking.tell(Notice {
            title: tr("Connect", &[]),
            text: tr(
                "This computer does not reach {ip} (its web answers neither HTTPS nor HTTP): it may \
                 be behind a router. You are still connected to {current}.",
                &[
                    ("ip", Arg::Str(address)),
                    ("current", Arg::Str(&self.device.host)),
                ],
            ),
        });
        End::Stay
    }
}

/// The host of an address, and its port if it has one. None if it is no address.
fn web_of(address: &str) -> Option<(String, Option<u16>)> {
    let url = if address.contains("://") {
        urlsplit(address)
    } else {
        urlsplit(&format!("//{address}"))
    };
    let url = url.ok()?;
    let port = url.port().ok()?.and_then(|port| u16::try_from(port).ok());
    let host = url.hostname().filter(|host| !host.is_empty())?;
    // (0 is no port: as with none)
    Some((host, port.filter(|&port| port != 0)))
}
