//! What the antenna finds around it: the site survey (`_survey_scan` of `airos_tui/screens/tools.py`)
//! and its Device Discovery (`_antenna_scan`). Both take a while, say one thing meanwhile, and give
//! their list at the end; the user can stop them, and what answered stays (`docs/design.md`).

use std::cmp::Reverse;

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::value::{Fields, each, text};
use airos_tui_device_tools::port::found::{
    ANTENNA_DISCOVERY_SCANS, found_addresses, found_list, merge_found,
};
use airos_tui_device_tools::port::survey::survey_aps;
use airos_tui_io::error::{Error, of_unit};
use serde_json::Value;

use crate::asking::Asking;
use crate::channel::What;
use crate::live::{self, Data, Device, Ending, Gives, Step, Then, is_final, is_refused};
use crate::prompt::{Progress, Prompt};
use crate::session::{Reads, Session};

/// `SURVEY_MAX`: the seconds after which a scan is over. One takes about 20.
const SURVEY_MAX: f64 = 60.0;
/// The seconds between the end of a read of the scan and the next one.
const EVERY: f64 = 0.5;
/// The reads lost in a row that end a survey.
const LOST: usize = 3;

/// A scan that goes on.
struct Scan {
    /// When it started.
    since: f64,
    scanning: bool,
    /// What its last good read gave.
    found: Vec<Value>,
    /// The reads lost since then.
    lost: usize,
}

impl Session {
    /// The site survey: the status, the read that starts the scan, and then the results so far, until
    /// it ends. It gives the access points of the last good read, also if the user stops it; or the
    /// `Failure` that ends it, and nothing.
    pub fn survey(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        progress(
            tr(
                "Scanning for access points (it takes about half a minute)…",
                &[],
            ),
            asking,
        );
        self.reading(asking, |reads| {
            let mut scan = None;
            // (no event for each read)
            let mut gives = |given| match given {
                Gives::Failure(failure) if failure.ends => asking.send(What::Failure(failure)),
                Gives::Reading(_) | Gives::Failure(_) | Gives::Over => {}
            };
            let mut step = || survey_step(&mut scan, reads);
            let ending = live::repeat(asking.clock(), asking.stop(), &mut gives, &mut step)?;
            if ending != Ending::Failed {
                let found = scan.map(|scan| scan.found).unwrap_or_default();
                asking.send(What::Data(Data::AccessPoints(strongest_first(found))));
            }
            Ok(())
        })
    }

    /// Device Discovery, as the antenna's web makes it when it opens: its three scans, each after its
    /// pause, and one row for each device. It gives its list however it ends, but for a slip; with
    /// none that worked, it ends then with the first one's error.
    pub fn discover(&self, asking: &Asking<'_>) -> Result<(), Error> {
        let own = self.own_names()?; // (before anything is said or sent)
        progress(tr("Scanning, please wait...", &[]), asking);
        let (mut found, mut failed) = (Fields::new(), Vec::new());
        for (pause, duration_ms) in ANTENNA_DISCOVERY_SCANS {
            if asking.clock().sleep(pause as f64, asking.stop()) {
                break;
            }
            match self.request(asking, |device| device.device_discovery(duration_ms as u32)) {
                Ok(devices) => {
                    let devices: Vec<Value> = devices.into_iter().map(Value::Object).collect();
                    of_unit(merge_found(&mut found, &devices))?;
                }
                Err(slip @ Error::Bug { .. }) => return Err(slip),
                Err(refused) if is_refused(&refused) => {
                    asking.send(What::Data(devices(&found, &own)?));
                    return Err(refused);
                }
                Err(error) => failed.push(error),
            }
        }
        asking.send(What::Data(devices(&found, &own)?));
        if failed.len() == ANTENNA_DISCOVERY_SCANS.len() {
            return Err(failed.swap_remove(0));
        }
        Ok(())
    }

    /// What tells that a device is this antenna: its address, or the MAC of one of its interfaces.
    fn own_names(&self) -> Result<Vec<String>, Error> {
        let mut own = vec![self.device.host.clone()];
        for interface in of_unit(each(&self.status, "interfaces"))?.iter() {
            let mac = interface.as_object().map(|fields| text(fields, "hwaddr"));
            own.extend(mac.map(|mac| mac.to_uppercase()));
        }
        own.retain(|own| !own.is_empty());
        Ok(own)
    }
}

/// The devices by their addresses, and whether each one is this antenna.
fn devices(found: &Fields, own: &[String]) -> Result<Data, Error> {
    let is_own = |name: &str| own.iter().any(|own| own == name);
    let list = of_unit(found_list(found))?.into_iter();
    let list = list.filter_map(Value::as_object).map(|fields| Device {
        this: found_addresses(fields).into_iter().any(is_own)
            || is_own(&text(fields, "hwaddr").to_uppercase()),
        fields: fields.clone(),
    });
    Ok(Data::Devices(list.collect()))
}

/// Says what is under way, which the user can stop. Whoever calls it looks at the `Stop` by itself.
fn progress(doing: String, asking: &Asking<'_>) {
    asking.progress(Progress {
        doing,
        done: None,
        stoppable: true,
    });
}

/// One read of the survey; the first one starts it, after the status.
fn survey_step(scan: &mut Option<Scan>, reads: &mut Reads<'_>) -> Result<Option<Step>, Error> {
    let clock = reads.asking.clock();
    let again = scan.is_some();
    let scan = match scan {
        Some(scan) => scan,
        None => {
            let (when, status) = reads.status();
            if let Err(error) = status {
                let (got, then) = (Err(error), Then::Over);
                return Ok(Some(Step { when, got, then }));
            }
            if reads.asking.stopped() {
                return Ok(None);
            }
            scan.insert(Scan {
                since: clock.monotonic(),
                scanning: true,
                found: Vec::new(),
                lost: 0,
            })
        }
    };
    let (when, got) = reads.ask(|device| device.site_survey(again));
    let got = match got {
        Ok(read) => {
            let (scanning, found) = of_unit(survey_aps(&Value::Object(read)))?;
            (scan.scanning, scan.found, scan.lost) = (scanning, found, 0);
            Ok(Data::AccessPoints(Vec::new())) // (they go with the end)
        }
        Err(error) => {
            scan.lost += 1;
            Err(error)
        }
    };
    let over = !scan.scanning || clock.monotonic() - scan.since >= SURVEY_MAX;
    // (the first read has to answer; another one is lost now and then, while its radio scans)
    let lost = !again || scan.lost == LOST;
    let (got, then) = match got {
        Err(error) if lost || is_final(&error) => (Err(error), Then::Over),
        _ if over => (Ok(Data::AccessPoints(Vec::new())), Then::Over),
        got => (got, Then::FromEnd(EVERY)),
    };
    Ok(Some(Step { when, got, then }))
}

/// By their signal; those with none, at the end.
fn strongest_first(mut found: Vec<Value>) -> Vec<Fields> {
    found.sort_by_key(|ap| Reverse(ap["signal"].as_i64().unwrap_or(-999)));
    let fields = found.into_iter().filter_map(|ap| match ap {
        Value::Object(fields) => Some(fields),
        _ => None,
    });
    fields.collect()
}
