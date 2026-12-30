//! The rows of the list before connecting: what each one does, and how it is shown.

use airos_tui_core_i18n::port::catalog::{Arg, tr};
use airos_tui_io::recent::Recent;

use crate::sections::found::Searches;
use crate::sections::known::{Known, Way};
use crate::sections::program::sentence;
use crate::ui::list::Row;

/// What a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Does {
    Connects(Recent),
    /// Shows a found device, by its place among them.
    Shows(usize),
    Another,
    /// Searches: the first time, and again.
    Searches,
    /// Asks where, and searches there.
    SearchesAt,
    SearchesActively,
    Forgets,
    Program,
}

impl Does {
    /// Whether it is where `way` started.
    pub(super) fn is(&self, way: &Way) -> bool {
        match (self, way) {
            (Self::Connects(device), Way::Recent(address)) => device.target == *address,
            (Self::Shows(device), Way::Found(at)) => device == at,
            (Self::Another, Way::Another) | (Self::Program, Way::Program) => true,
            _ => false,
        }
    }
}

/// The row of what it does.
pub(super) fn row(does: &Does, known: &Known, searches: &Searches) -> Row {
    let text = match does {
        Does::Connects(device) => return device_row(device, known),
        Does::Program => {
            return Row::new([tr("Program: colors and help", &[])]).help(sentence());
        }
        Does::Shows(_) => String::new(), // (its group's)
        Does::Another => tr("Another address…", &[]),
        Does::Searches if searches.is_after() => tr("Search again", &[]),
        Does::Searches => tr(
            "Search for antennas on your network (no user or password)",
            &[],
        ),
        Does::SearchesAt => tr(
            "Search at an address: an IP, a range (10.3.0.0/24) or a broadcast",
            &[],
        ),
        Does::SearchesActively => tr(
            "Active search: each address's web (even with discovery off)",
            &[],
        ),
        Does::Forgets => tr("Forget these devices", &[]),
    };
    Row::new([text])
}

/// A recent device: its address and its user, and what Enter does with them (E03-REQ-99.4 to 99.6).
fn device_row(device: &Recent, known: &Known) -> Row {
    let remembered = tr(
        "The address and the user are remembered, never the password.",
        &[],
    );
    let user = known.user_for(Some(&device.user));
    let help = match user.filter(|_| !known.has_password()) {
        Some(user) => {
            let values = [
                ("user", Arg::Str(&user)),
                ("address", Arg::Str(&device.target)),
            ];
            let asks = tr(
                "Enter asks for the password of {user} at {address}.",
                &values,
            );
            format!("{asks}\n{remembered}")
        }
        None => remembered,
    };
    Row::new([&device.target, &device.user])
        .help(help)
        .enter(tr("Connect", &[]).to_lowercase())
}
