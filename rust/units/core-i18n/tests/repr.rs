//! Python's `repr()` of a text (E01-REQ-22.8). Each expected text is what CPython 3.15.3 wrote
//! for the case; `repr.rs` was also checked against it over every code point once.

use airos_tui_core_i18n::port::repr::repr;

fn check(cases: &[(&str, &str)]) {
    for (text, expected) in cases {
        assert_eq!(repr(text), *expected, "repr of {text:?}");
    }
}

#[test]
fn the_quote_is_double_only_for_a_single_quote_without_a_double_one() {
    check(&[
        ("", "''"),
        ("it's", "\"it's\""),
        ("a\"b", "'a\"b'"),
        ("'\"", "'\\'\"'"),
        ("ñ'\"\n", "'ñ\\'\"\\n'"),
        ("\\", "'\\\\'"),
        ("C:\\path\\it's", "\"C:\\\\path\\\\it's\""),
    ]);
}

#[test]
fn controls_are_escaped_as_python_does() {
    check(&[
        ("\u{0}\u{1b}\u{7f}\t\r", "'\\x00\\x1b\\x7f\\t\\r'"),
        ("\u{80}\u{a0}\u{ad}", "'\\x80\\xa0\\xad'"),
        (
            "\u{85}\u{2029}\u{e0001}\u{f0000}\u{1ffff}",
            "'\\x85\\u2029\\U000e0001\\U000f0000\\U0001ffff'",
        ),
        (
            "\u{200b}\u{2028}\u{3000}\u{e000}\u{378}\u{feff}",
            "'\\u200b\\u2028\\u3000\\ue000\\u0378\\ufeff'",
        ),
        ("😀\u{10ffff}", "'😀\\U0010ffff'"),
        ("👍🏽👨\u{200d}👩", "'👍🏽👨\\u200d👩'"),
        ("天线 تم\u{200f}", "'天线 تم\\u200f'"),
    ]);
}

#[test]
fn what_python_prints_stays_as_is() {
    check(&[
        ("¿Configuración? «Sí»", "'¿Configuración? «Sí»'"),
        // A combining mark first, which Rust's escape_debug escapes in that place only.
        ("\u{301}e\u{301}", "'\u{301}e\u{301}'"),
        // The nine ranges that Rust escapes and CPython prints.
        (
            "\u{34f}\u{115f}\u{1160}\u{17b4}\u{17b5}\u{180b}\u{180d}\u{180f}\u{3164}\u{fe00}\
             \u{fe0f}\u{ffa0}\u{e0100}\u{e01ef}",
            "'\u{34f}\u{115f}\u{1160}\u{17b4}\u{17b5}\u{180b}\u{180d}\u{180f}\u{3164}\u{fe00}\
             \u{fe0f}\u{ffa0}\u{e0100}\u{e01ef}'",
        ),
    ]);
}
