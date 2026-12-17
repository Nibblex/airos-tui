//! `tr`, `n_`, `set_language` and `current_language` of the catalog API (C6; E01-REQ-22).
//!
//! The language is process-wide, so every test here holds `LANGUAGE` while it runs. The catalog is
//! too: `language` installs one of these tests' own, with the entries that they read. A msgid with
//! no Spanish entry goes through a variable: `rust/airos-tui/tests/catalog.rs` reads every literal
//! passed to `tr(`, these tests' included.

use std::sync::{Mutex, MutexGuard, PoisonError};

use airos_tui_core_i18n::port;
use airos_tui_core_i18n::port::catalog::{Arg, current_language, install, n_, set_language, tr};

static LANGUAGE: Mutex<()> = Mutex::new(());

const CATALOG: &str = r#"{
    "Querying the device…": "Consultando el equipo…",
    "options": "opciones",
    "Could not read the configuration ({path} → HTTP {status}).":
        "No se pudo leer la configuración ({path} → HTTP {status}).",
    "Invalid address: {target!r}": "Dirección no válida: {target!r}",
    "Invalid port in {target!r}": "Puerto no válido en {target!r}",
    "The firmware version was not recognized ({fw!r}).":
        "No se reconoció la versión de firmware ({fw!r})."
}"#;

fn language(lang: &str) -> MutexGuard<'static, ()> {
    let guard = LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(install(CATALOG));
    set_language(lang);
    guard
}

#[test]
fn spanish_gives_the_entry_and_otherwise_the_msgid() {
    let _language = language("es");
    assert_eq!(tr("Querying the device…", &[]), "Consultando el equipo…");
    assert_eq!(tr("options", &[]), "opciones");
    let missing = String::from("No such msgid in the catalog ñ");
    assert_eq!(tr(&missing, &[]), missing);

    set_language("en");
    assert_eq!(tr("Querying the device…", &[]), "Querying the device…");
    assert_eq!(tr(&missing, &[]), missing);
}

#[test]
fn placeholders_take_the_text_or_its_repr() {
    let _language = language("es");
    let text = "ñ'\"\n";
    assert_eq!(
        tr(
            "Could not read the configuration ({path} → HTTP {status}).",
            &[("path", Arg::Str(text)), ("status", Arg::Num("3".into()))],
        ),
        "No se pudo leer la configuración (ñ'\"\n → HTTP 3)."
    );
    assert_eq!(
        tr("Invalid address: {target!r}", &[("target", Arg::Str(text))]),
        "Dirección no válida: 'ñ\\'\"\\n'"
    );
    assert_eq!(
        tr(
            "The firmware version was not recognized ({fw!r}).",
            &[("fw", Arg::Num("3".into()))],
        ),
        "No se reconoció la versión de firmware (3)."
    );

    set_language("en");
    assert_eq!(
        tr(
            "Invalid port in {target!r}",
            &[("target", Arg::Str("it's"))]
        ),
        "Invalid port in \"it's\""
    );
}

/// What C6 does not support (another conversion, a format spec) and what Python raises on (an
/// unknown name, a lone brace) stay as written.
#[test]
fn unsupported_fields_and_lone_braces_stay_as_written() {
    let _language = language("en");
    let text = "{{a}} {a} {a!r} {b} {a!s} {a:>3} {} } { {a{a} }}";
    let values = [("a", Arg::Str("x")), ("unused", Arg::Num("1".into()))];
    assert_eq!(tr(text, &values), "{a} x 'x' {b} {a!s} {a:>3} {} } { {ax }");
    // Without values the Python does not format: the text comes back as is, `{{` included.
    assert_eq!(tr(text, &[]), text);
}

#[test]
fn n_returns_the_msgid_unchanged() {
    let _language = language("es");
    for msgid in [
        "options",
        "Querying the device…",
        "",
        "👨\u{200d}👩 {name!r} {{",
    ] {
        assert!(std::ptr::eq(n_(msgid), msgid), "n_ of {msgid:?}");
        assert_eq!(port::n_(msgid.to_owned()), Ok(msgid.to_owned()));
    }
}

#[test]
fn any_language_but_spanish_is_english() {
    let _language = language("en");
    assert_eq!(current_language(), "en");
    for (lang, in_use) in [
        ("es", "es"),
        ("fr", "en"),
        ("es", "es"),
        ("ES", "en"),
        ("es_AR", "en"),
        ("", "en"),
        ("en", "en"),
    ] {
        assert_eq!(set_language(lang), in_use, "set_language({lang:?})");
        assert_eq!(current_language(), in_use);
        assert_eq!(port::current_language(), Ok(in_use.to_owned()));
    }
    set_language("es");
    set_language("fr");
    assert_eq!(tr("options", &[]), "options");
}
