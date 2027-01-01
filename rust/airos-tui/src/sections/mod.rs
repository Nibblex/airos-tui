//! The real sections of the interface (stories 11 to 15), over `app` and `ui`: only `lib.rs` names them.
//!
//! - `antennas` gives them (`app`'s `Owner`), with `known`, what a run knows for connecting, and `found`,
//!   what its searches found.
//! - `connect`, the list with no session: the recent devices, the found ones and the other ways, with the
//!   address box, the searches and the forgetting. `searching`, a search under way, on its thread, and
//!   what asks where. `program`, the colors, the panel, the help and the version.
//! - `status`, `graphs`, `alignment` and `airview`, live, with `live`, the state of a section that is; and
//!   `stations`, the stations or the access point, which reads when it is asked to.
//!
//! What asks an antenna is a `Command`; nothing here has its client. A search is none: it logs in
//! nowhere, and runs with no session.

pub mod airview;
pub mod alignment;
pub mod antennas;
pub mod connect;
pub mod found;
pub mod graphs;
pub mod known;
pub mod live;
pub mod program;
pub mod searching;
pub mod stations;
pub mod status;

use airos_tui_core_i18n::port::catalog::tr;

use crate::ui::widget::{Hint, TAB};

/// What `?` shows of a screen: its texts, and then its keys, with those of the window: Tab where there is
/// a panel (E03-REQ-141.2).
fn help(texts: &[String], keys: Vec<Hint>, panel: bool) -> String {
    let mut keys = keys;
    if panel {
        keys.push(Hint::new(TAB, tr("panel", &[])));
    }
    keys.push(Hint::new("c", tr("colors", &[])));
    let keys = keys
        .iter()
        .map(|hint| format!("{}  {}", hint.key, hint.does));
    let mut parts = texts.to_vec();
    parts.push(keys.collect::<Vec<_>>().join("\n"));
    parts.join("\n\n")
}
