//! The stations' section (`_read_stations` of `airos_tui/screens/stations.py`): the status read twice, a
//! second apart, as the web's own reads, so that each station has its throughput. It is not live: it
//! gives its list once, as the last thing it does.

use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_stations::port::stations::stations;
use airos_tui_io::error::Error;

use crate::asking::Asking;
use crate::channel::What;
use crate::live::Data;
use crate::look::{is_ap, listed};
use crate::prompt::{Progress, Prompt as _};
use crate::session::{Reads, Session};

/// The seconds from the first answer to the second request.
const APART: f64 = 1.0;

impl Session {
    /// The list of the stations, or of the access point that it is connected to. The user can stop it
    /// (the Python cannot be: `docs/design.md`): then it sends nothing more, and gives no list and no
    /// error.
    pub fn read_stations(&mut self, asking: &Asking<'_>) -> Result<(), Error> {
        asking.progress(Progress {
            doing: tr("Reading the stations…", &[]),
            done: None,
            stoppable: true,
        });
        self.reading(asking, |reads| {
            if let Some(list) = twice(reads)? {
                asking.send(What::Data(list));
            }
            Ok(())
        })
    }
}

/// Both status, and the list that they make; none if it was stopped.
fn twice(reads: &mut Reads<'_>) -> Result<Option<Data>, Error> {
    let asking = reads.asking;
    if asking.stopped() {
        return Ok(None);
    }
    let (_, first) = reads.status();
    if asking.stopped() {
        return Ok(None);
    }
    let first = reads.made(stations(&*first?, &Default::default(), None))?;
    let before = first
        .into_iter()
        .map(|station| (station.mac, station.bytes));
    let before = before.collect();
    let since = asking.clock().monotonic();
    if asking.clock().sleep(APART, asking.stop()) || asking.stopped() {
        return Ok(None);
    }
    let (when, second) = reads.status();
    if asking.stopped() {
        return Ok(None);
    }
    let (status, seconds) = (second?, asking.clock().monotonic() - since);
    Ok(Some(Data::Stations {
        stations: reads.made(listed(&status, &before, seconds))?,
        is_ap: reads.made(is_ap(&status))?,
        when,
    }))
}
