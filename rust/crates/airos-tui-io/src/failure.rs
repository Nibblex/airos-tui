//! Why a request got no answer (C8): what `http` and `tls` both give, each error of the system and
//! of rustls as C8 names it. Who asks finds it in `http`.

use std::io::{self, ErrorKind};

use crate::error::{Transport, strerror};

/// "Host is down", which `ErrorKind` does not name.
const EHOSTDOWN: i32 = 112;

/// Why a request got no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub error: Transport,
    /// What the Python's exception says, or rustls.
    pub reason: String,
    pub source: Source,
}

/// What failed, where `Failure::error` does not tell it: the Python's class of exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The connection, or what came through it.
    Wire,
    /// `ssl.SSLError`.
    Tls,
    /// `ValueError`: a header that cannot be sent, which is a slip of the caller.
    Caller,
}

impl Failure {
    /// Any failure that C8 does not name.
    pub fn other(reason: String, source: Source) -> Self {
        Self {
            error: Transport::Other(reason.clone()),
            reason,
            source,
        }
    }

    /// `http.client`'s exception, as its `repr()`.
    pub(crate) fn bad_answer(reason: String) -> Self {
        Self {
            error: Transport::BadAnswer(reason.clone()),
            reason,
            source: Source::Wire,
        }
    }

    /// `UnicodeError`, or an `InvalidURL` of the host.
    pub(crate) fn invalid_address(host: &str) -> Self {
        Self {
            error: Transport::InvalidAddress(host.to_owned()),
            reason: host.to_owned(),
            source: Source::Wire,
        }
    }

    /// `OSError`.
    pub fn from_io(error: &io::Error) -> Self {
        if let Some(error) = rustls_error(error) {
            return Self::from_tls(error, false);
        }
        let reason = strerror(error);
        let error = match error.kind() {
            ErrorKind::ConnectionRefused => Transport::Refused,
            ErrorKind::TimedOut | ErrorKind::WouldBlock => Transport::Timeout,
            ErrorKind::HostUnreachable | ErrorKind::NetworkUnreachable => Transport::Unreachable,
            _ if error.raw_os_error() == Some(EHOSTDOWN) => Transport::Unreachable,
            _ => return Self::other(reason, Source::Wire),
        };
        Self {
            error,
            reason,
            source: Source::Wire,
        }
    }

    /// What rustls's error is, by its type and never by its text: the table of AD-39, which is about
    /// the handshake.
    pub(crate) fn from_tls(error: &rustls::Error, handshake: bool) -> Self {
        let reason = error.to_string();
        let error = match error {
            rustls::Error::AlertReceived(_) | rustls::Error::PeerIncompatible(_) if handshake => {
                Transport::UnsupportedTls
            }
            rustls::Error::InvalidMessage(_) if handshake => Transport::NotTls,
            _ => return Self::other(reason, Source::Tls),
        };
        Self {
            error,
            reason,
            source: Source::Tls,
        }
    }
}

/// rustls's error inside one of a connection, if it is what went wrong.
pub(crate) fn rustls_error(error: &io::Error) -> Option<&rustls::Error> {
    error.get_ref()?.downcast_ref()
}
