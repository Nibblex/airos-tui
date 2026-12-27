//! The program's one error type (C10): what `airos_tui/core/errors.py` raises, what goes wrong on
//! the network, and a bug.

use std::fmt;
use std::io;

/// What went wrong. Its text is what the Python shows of the same error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `AirOSError`: an error talking to the device. The message is meant to be shown as it is.
    AirOS(String),
    /// `AuthError`: its login, or a request after it, refused.
    Auth {
        message: String,
        /// What the device said, or empty.
        detail: String,
        which: Refusal,
    },
    /// `SetupRefused`: its first setup refused, with what the device said.
    SetupRefused(String),
    /// The request did not get its answer.
    Io { message: String, error: Transport },
    /// A slip of this program: an error of a class that C10 does not name.
    Bug {
        /// The Python's class, with its module if it is not a built-in one.
        class: String,
        message: String,
    },
}

/// What the device refused, in an `AuthError` (AD-49).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The login: another password may be asked for.
    Refused,
    /// A request, after a good login: its user may only read.
    Rejected,
}

/// Why a request got no answer (C8). Those that are more than their name carry a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Transport {
    /// The connection was refused.
    Refused,
    /// No route to the host or to its network, or the host is down.
    Unreachable,
    /// No connection or byte in time; or an exchange, TLS handshake or record whose time ran out.
    Timeout,
    /// It answers with a TLS that this program does not support.
    UnsupportedTls,
    /// What answers there speaks no TLS.
    NotTls,
    /// What came is no HTTP, or it was cut.
    BadAnswer(String),
    /// The host is no valid name or address.
    InvalidAddress(String),
    /// A valid name that does not resolve, with the system's text.
    Unresolved(String),
    /// Any other failure, with the system's or rustls's text.
    Other(String),
}

impl Error {
    /// What the system refuses to the program itself, with its text.
    pub fn from_io(error: &io::Error) -> Self {
        let message = strerror(error);
        Self::Io {
            error: Transport::Other(message.clone()),
            message,
        }
    }

    /// What the `Err` text of a unit is, `<python.dotted.Class>: <message>` (AD-5). A class that
    /// C10 does not name is a bug that names it.
    pub fn from_unit(text: &str) -> Self {
        let (class, message) = text.split_once(": ").unwrap_or((text, ""));
        let message = message.to_owned();
        match class {
            "airos_tui.core.errors.AirOSError" | "ValueError" => Self::AirOS(message),
            "airos_tui.core.errors.AuthError" => Self::Auth {
                message,
                detail: String::new(),
                which: Refusal::Refused,
            },
            "airos_tui.core.errors.SetupRefused" => Self::SetupRefused(message),
            _ => Self::Bug {
                class: class.to_owned(),
                message,
            },
        }
    }

    /// The `Err` text of a unit that this error would be, for a unit that asks the antenna through a
    /// function. `from_unit` does not give all of it back: `Io` is an `AirOSError`, as in the Python,
    /// `Auth` loses its `detail` and which one it is, and a `ValueError` comes back as `AirOS`.
    pub fn to_unit(&self) -> String {
        let (class, message) = match self {
            Self::AirOS(message) | Self::Io { message, .. } => ("AirOSError", message),
            Self::Auth { message, .. } => ("AuthError", message),
            Self::SetupRefused(message) => ("SetupRefused", message),
            Self::Bug { class, message } => return format!("{class}: {message}"),
        };
        format!("airos_tui.core.errors.{class}: {message}")
    }
}

/// What a unit gives, with its `Err` text as `Error::from_unit` reads it.
pub fn of_unit<T>(result: Result<T, String>) -> Result<T, Error> {
    result.map_err(|error| Error::from_unit(&error))
}

/// `str(e)`: its message; of a bug, `KeyError: 'n'`, as the Python tells an unexpected error.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AirOS(message)
            | Self::Auth { message, .. }
            | Self::SetupRefused(message)
            | Self::Io { message, .. } => f.write_str(message),
            Self::Bug { class, message } => {
                let name = class.rsplit('.').next().unwrap_or(class);
                write!(f, "{name}: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// `strerror`: the system's text of an error, without what Rust adds to it.
pub fn strerror(error: &io::Error) -> String {
    let text = error.to_string();
    let lookup = "failed to lookup address information: ";
    let text = text.strip_prefix(lookup).unwrap_or(&text);
    let number = error.raw_os_error().map(|n| format!(" (os error {n})"));
    let bare = number.and_then(|number| text.strip_suffix(&number));
    bare.unwrap_or(text).to_owned()
}
