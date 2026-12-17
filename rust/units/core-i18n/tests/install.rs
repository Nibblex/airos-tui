//! `install` of the catalog API (C13; E02-REQ-05, 05.1, 06). A catalog stays for the whole process,
//! so this is the only test of its binary.

use airos_tui_core_i18n::port::catalog::{Arg, current_language, install, set_language, tr};

#[test]
fn spanish_needs_a_catalog_and_the_first_one_stays() {
    let repeated = || tr("Invalid address: {target!r}", &[("target", Arg::Str("x"))]);

    // None yet: every text is its msgid, its placeholders filled in.
    assert_eq!((set_language("es"), current_language()), ("en", "en"));
    assert_eq!(tr("options", &[]), "options");
    assert_eq!(repeated(), "Invalid address: 'x'");

    // One that does not parse (or is not an object of texts) is as none.
    for bad in ["{", "", "[]", r#"{"options": 1}"#] {
        assert!(!install(bad), "{bad:?}");
        assert_eq!(set_language("es"), "en", "{bad:?}");
        assert_eq!(tr("options", &[]), "options", "{bad:?}");
    }

    assert!(install(
        r#"{"options": "opciones", "Invalid address: {target!r}": "Mala: {target!r}"}"#
    ));
    // Installing it chooses no language.
    assert_eq!(
        (current_language(), tr("options", &[])),
        ("en", "options".to_owned())
    );
    assert_eq!((set_language("es"), current_language()), ("es", "es"));
    assert_eq!(tr("options", &[]), "opciones");
    assert_eq!(repeated(), "Mala: 'x'");

    for later in ["{", r#"{"options": "otras"}"#] {
        assert!(install(later), "{later:?}");
        assert_eq!(set_language("es"), "es", "{later:?}");
        assert_eq!(tr("options", &[]), "opciones", "{later:?}");
    }
}
