//! The web's Network Ping and Traceroute (`_run_ping` and `_run_traceroute` of
//! `airos_tui/screens/nettools.py`), which the antenna runs: a request for each ping and for each hop.
//! Each reading has every result so far.

use std::sync::Arc;

use airos_tui_core_config::port::py;
use airos_tui_device_status::port::value::{Fields, some};
use airos_tui_device_tools::port::network::{TRACE_MAX_HOPS, trace_row};
use airos_tui_io::error::{Error, of_unit};
use serde_json::Value;

use crate::asking::Asking;
use crate::live::{Data, Step, Then};
use crate::session::Session;

/// The seconds between the end of a request and the next one.
const EVERY: f64 = 0.2;

impl Session {
    /// Ping: as many pings as its settings say. One with no reply counts, and it goes on; one that
    /// fails ends it.
    pub fn ping(&self, asking: &Asking<'_>) -> Result<(), Error> {
        let settings = &self.tools.ping;
        let mut replies: Vec<Arc<Fields>> = Vec::new();
        asking.repeat(&mut || {
            let ping = self.timed(asking, |device| {
                device.ping_once(&settings.ip, settings.size)
            });
            let (when, got) = ping;
            let got = got.map(|reply| {
                replies.push(Arc::new(reply));
                Data::Ping(replies.clone())
            });
            let sent = i64::try_from(replies.len()).unwrap_or(i64::MAX);
            let then = next(got.is_err() || sent >= settings.count);
            Ok(Some(Step { when, got, then }))
        })?;
        Ok(())
    }

    /// Traceroute: hop by hop, until the last one of the way or the 30th. From a hop that replies, the
    /// target is the address that it says.
    pub fn traceroute(&self, asking: &Asking<'_>) -> Result<(), Error> {
        let settings = &self.tools.traceroute;
        let (mut target, mut hop) = (settings.host.clone(), 0);
        let mut rows: Vec<Arc<Fields>> = Vec::new();
        asking.repeat(&mut || {
            hop += 1;
            let hopped = self.timed(asking, |device| {
                device.traceroute_hop(&target, hop, settings.resolve)
            });
            let (when, got) = hopped;
            let answer = got.and_then(|answer| match some(&answer, "error") {
                Some(error) => Err(Error::AirOS(py::py_str(error))),
                None => Ok(answer),
            });
            let answer = match answer {
                Ok(answer) => answer,
                Err(error) => {
                    let (got, then) = (Err(error), Then::Over);
                    return Ok(Some(Step { when, got, then }));
                }
            };
            if some(&answer, "timeout").is_none()
                && let Some(address) = some(&answer, "target_ip")
            {
                target = py::py_str(address);
            }
            if let Value::Object(row) = of_unit(trace_row(&answer))? {
                rows.push(Arc::new(row));
            }
            let last = some(&answer, "last_hop").is_some() || hop >= TRACE_MAX_HOPS;
            Ok(Some(Step {
                when,
                got: Ok(Data::Traceroute(rows.clone())),
                then: next(last),
            }))
        })?;
        Ok(())
    }
}

fn next(over: bool) -> Then {
    if over {
        Then::Over
    } else {
        Then::FromEnd(EVERY)
    }
}
