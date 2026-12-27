//! The web's Speed Test (`_run_speedtest` of `airos_tui/screens/nettools.py`): the throughput between
//! the antenna and another one, which the antenna measures. Three pings to the other one go beside it.
//!
//! The settings have the other antenna's password. Nothing that this gives has it, nor does an error:
//! the client names the page alone (INV-4).

use std::fs::File;
use std::io::{self, Read as _};
use std::sync::{Arc, Mutex, PoisonError};

use airos_tui_core_config::port::config::int;
use airos_tui_core_config::port::js::js_parse_float;
use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::value::{Fields, get, some};
use airos_tui_device_tools::port::network::PING_SIZE;
use airos_tui_device_tools::port::speedtest::{speedtest_done, speedtest_values};
use airos_tui_io::airos::{AirOS, unless_failed};
use airos_tui_io::clock::Stop;
use airos_tui_io::error::{Error, of_unit};

use crate::asking::Asking;
use crate::channel::What;
use crate::helper::beside;
use crate::live::{Data, Ending, Failure, Figures, Step, Then, is_refused};
use crate::session::Session;
use crate::settings::SpeedTest;

/// The seconds between the end of a request for the figures and the next one.
const EVERY: f64 = 0.5;
/// How many pings go to the other antenna.
const PINGS: usize = 3;

impl Session {
    /// The speed test, with its settings, until the antenna says that it is over. If the user stops it
    /// once it started, it sends its stop. One that started gives its last figures at its end.
    pub fn speed_test(&self, asking: &Asking<'_>) -> Result<(), Error> {
        let settings = &self.tools.speed_test;
        let (ticket, id) = numbers().map_err(|error| Error::from_io(&error))?;
        let pings = Pings {
            stop: asking.stop().child(),
            shortest: Mutex::default(),
        };
        let test = Test {
            session: self,
            settings,
            asking,
            pings: &pings,
            ticket,
        };
        let (device, pings) = (Arc::clone(&self.device), &pings);
        let helper = move || pings.send(&device, &settings.ip);
        beside(helper, || {
            let ended = test.run(&id);
            if ended.is_err() {
                pings.stop.set();
            }
            ended
        })
    }
}

/// `random.randrange(1000)` and `uuid.uuid4().hex`: a test's ticket, and its id.
fn numbers() -> io::Result<(String, String)> {
    let mut random = File::open("/dev/urandom")?;
    let (mut ticket, mut id) = ([0; 8], [0; 16]);
    random.read_exact(&mut ticket)?;
    random.read_exact(&mut id)?;
    // (its version, 4, and its variant)
    id[6] = id[6] & 0x0f | 0x40;
    id[8] = id[8] & 0x3f | 0x80;
    let ticket = u64::from_ne_bytes(ticket) % 1000;
    Ok((
        ticket.to_string(),
        format!("{:032x}", u128::from_be_bytes(id)),
    ))
}

struct Test<'a> {
    session: &'a Session,
    settings: &'a SpeedTest,
    asking: &'a Asking<'a>,
    pings: &'a Pings,
    ticket: String,
}

impl Test<'_> {
    fn run(&self, id: &str) -> Result<(), Error> {
        let (asking, settings) = (self.asking, self.settings);
        let duration = settings.duration.to_string();
        let remote = [("action", "remote"), ("airosid", id)];
        let start = [
            ("action", "start"),
            ("duration", &duration),
            ("direction", &settings.direction),
        ];
        for fields in [&remote[..], &start[..]] {
            if asking.stopped() {
                return Ok(());
            }
            let (when, taken) = self.begins(fields);
            match taken {
                Ok(()) => {}
                Err(slip @ Error::Bug { .. }) => return Err(slip),
                Err(error) => {
                    let ends = true;
                    asking.send(What::Failure(Failure { error, when, ends }));
                    return Ok(());
                }
            }
        }
        let since = asking.clock().monotonic();
        let mut values = of_unit(speedtest_values(&Fields::new(), &settings.direction))?;
        let ending = asking.repeat(&mut || self.step(&mut values, since))?;
        if ending == Ending::Stopped {
            // (straight to the client: nothing is asked, whatever it gives)
            let stop = [("ticket", self.ticket.as_str()), ("action", "stop")];
            unless_failed(self.session.device.speed_test(&stop))?;
        }
        asking.send(What::Data(self.figures(&values, since)));
        Ok(())
    }

    /// One request, and when it was sent. At a refusal the pings end, before the password is asked.
    fn ask(&self, fields: &[(&str, &str)]) -> (f64, Result<Fields, Error>) {
        self.session.timed(self.asking, |device| {
            let got = device.speed_test(fields);
            if got.as_ref().is_err_and(is_refused) {
                self.pings.stop.set();
            }
            got
        })
    }

    /// A request that starts it, which the antenna takes with a `status` of 0.
    fn begins(&self, fields: &[(&str, &str)]) -> (f64, Result<(), Error>) {
        let settings = self.settings;
        let base = [
            ("ticket", self.ticket.as_str()),
            ("target", &settings.ip),
            ("port", &settings.port),
            ("login", &settings.user),
            ("passwd", &settings.password),
        ];
        let (when, got) = self.ask(&[&base[..], fields].concat());
        let taken = got.and_then(|answer| {
            if of_unit(int(get(&answer, "status")))? == Some(0) {
                return Ok(());
            }
            let message = some(&answer, "message").map(py::py_str);
            let message = message.unwrap_or_else(|| tr("invalid response received", &[]));
            Err(Error::AirOS(message))
        });
        (when, taken)
    }

    /// A read of the figures. Those of another test change nothing, and one that fails neither.
    fn step(&self, values: &mut Fields, since: f64) -> Result<Option<Step>, Error> {
        let status = [("ticket", self.ticket.as_str()), ("action", "status")];
        let (when, got) = self.ask(&status);
        let mut then = Then::FromEnd(EVERY);
        if let Ok(answer) = &got
            && py::py_str(get(answer, "ticket")) == self.ticket
        {
            *values = of_unit(speedtest_values(answer, &self.settings.direction))?;
            if of_unit(speedtest_done(answer, self.settings.duration))? {
                then = Then::Over;
            }
        }
        let got = got.map(|_| self.figures(values, since));
        Ok(Some(Step { when, got, then }))
    }

    fn figures(&self, values: &Fields, since: f64) -> Data {
        let elapsed = self.asking.clock().monotonic() - since;
        Data::SpeedTest(Figures {
            values: values.clone(),
            direction: self.settings.direction.clone(),
            ping: self.pings.shortest(),
            elapsed_ms: elapsed.min(self.settings.duration as f64) * 1000.0,
        })
    }
}

/// The pings to the other antenna, from the helper thread.
struct Pings {
    /// Set with the command's, and when the antenna refuses the session.
    stop: Stop,
    /// The shortest time so far, in ms.
    shortest: Mutex<Option<f64>>,
}

impl Pings {
    /// `_speedtest_ping`. Any error ends them, and asks nothing (AD-49).
    fn send(&self, device: &AirOS, ip: &str) {
        for _ in 0..PINGS {
            if self.stop.is_set() {
                return;
            }
            let Ok(reply) = device.ping_once(ip, PING_SIZE) else {
                return;
            };
            let time = some(&reply, "time").filter(|_| some(&reply, "timeout").is_none());
            let time = time.and_then(|time| js_parse_float(&py::py_str(time)));
            if let Some(time) = time {
                let mut shortest = self.shortest.lock().unwrap_or_else(PoisonError::into_inner);
                *shortest = Some(shortest.map_or(time, |shortest| time.min(shortest)));
            }
        }
    }

    fn shortest(&self) -> Option<f64> {
        *self.shortest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
