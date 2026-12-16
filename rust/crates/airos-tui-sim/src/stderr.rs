//! What the simulator tells whoever runs it, on standard error: its log and its failures.

use std::io::{self, Write};

use airos_tui_core_i18n::port::catalog::{Arg, tr};

/// A line on standard error (`[sim] …` and the failures), ignoring a closed one.
pub(crate) fn say(line: &str) {
    let _ = writeln!(io::stderr(), "{line}");
}

/// The line on standard error of a request, or a datagram, that could not be handled.
pub(crate) fn request_failed(peer: &str, error: &str) {
    say(&tr(
        "The request from {peer} failed: {error}",
        &[("peer", Arg::Str(peer)), ("error", Arg::Str(error))],
    ));
}
