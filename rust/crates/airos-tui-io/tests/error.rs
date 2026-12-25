//! Each error of a unit is the variant that C10 gives its class (E02-REQ-26, 26.1).

use airos_tui_core_config::port::py::int_str;
use airos_tui_io::error::{Error, Refusal, Transport};

#[test]
fn a_units_error_is_the_variant_of_its_class() {
    let message = || "Could not log in: what it said\nin two lines".to_owned();
    let bug = |class: &str, message: &str| Error::Bug {
        class: class.to_owned(),
        message: message.to_owned(),
    };
    let cases = [
        (
            "airos_tui.core.errors.AirOSError",
            Error::AirOS(message()),
            message(),
        ),
        (
            "airos_tui.core.errors.AuthError",
            Error::Auth {
                message: message(),
                detail: String::new(),
                which: Refusal::Refused,
            },
            message(),
        ),
        (
            "airos_tui.core.errors.SetupRefused",
            Error::SetupRefused(message()),
            message(),
        ),
        ("ValueError", Error::AirOS(message()), message()),
        // What C10 does not name is a bug, also a class that looks like one that it does.
        (
            "KeyError",
            bug("KeyError", &message()),
            format!("KeyError: {}", message()),
        ),
        (
            "AirOSError",
            bug("AirOSError", &message()),
            format!("AirOSError: {}", message()),
        ),
        (
            "airos_tui.core.errors.SessionEnded",
            bug("airos_tui.core.errors.SessionEnded", &message()),
            format!("SessionEnded: {}", message()),
        ),
    ];
    for (class, expected, shown) in cases {
        let error = Error::from_unit(&format!("{class}: {}", message()));
        assert_eq!(error, expected, "{class}");
        assert_eq!(error.to_string(), shown, "{class}");
    }
    // A text with no message, and one that a unit gives.
    assert_eq!(Error::from_unit("KeyError: "), bug("KeyError", ""));
    assert_eq!(Error::from_unit("KeyError"), bug("KeyError", ""));
    assert_eq!(
        Error::from_unit(&int_str("x").unwrap_err()),
        Error::AirOS("invalid literal for int() with base 10: 'x'".to_owned())
    );
}

#[test]
fn an_error_of_the_network_shows_its_message() {
    let error = Error::Io {
        message: "Could not connect to 10.0.0.1:443 (no route).".to_owned(),
        error: Transport::Unreachable,
    };
    assert_eq!(
        error.to_string(),
        "Could not connect to 10.0.0.1:443 (no route)."
    );
}

/// What the client gives to a unit that asks through it (C16): the way back of the text of each class,
/// and the network's error as the Python has it.
#[test]
fn an_error_goes_back_to_a_unit() {
    for text in [
        "airos_tui.core.errors.AirOSError: one: two\nthree",
        "airos_tui.core.errors.AuthError: Wrong user or password.",
        "airos_tui.core.errors.SetupRefused: no",
        "RecursionError: too deep",
        "KeyError: ",
    ] {
        assert_eq!(Error::from_unit(text).to_unit(), text);
    }
    let error = Error::Io {
        message: "10.0.0.1 did not answer in time.".to_owned(),
        error: Transport::Timeout,
    };
    let text = "airos_tui.core.errors.AirOSError: 10.0.0.1 did not answer in time.";
    assert_eq!(error.to_unit(), text);
    let error = Error::Auth {
        message: "no".to_owned(),
        detail: "what it said".to_owned(),
        which: Refusal::Rejected,
    };
    assert_eq!(error.to_unit(), "airos_tui.core.errors.AuthError: no");
}
