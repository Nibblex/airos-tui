//! `detect_language` of the catalog API (C6; E01-REQ-22.6, 22.7, 22.10, 22.11): `--lang`, then
//! `AIROS_LANG`, then the system locale. `detect_language_from` gets a stand-in environment that
//! records the names read; the real-environment wrapper runs in a child process, since
//! `std::env::set_var` is `unsafe` in edition 2024.

use std::process::Command;

use airos_tui_core_i18n::port::catalog::{detect_language, detect_language_from};

const VARIABLES: [&str; 4] = ["AIROS_LANG", "LC_ALL", "LC_MESSAGES", "LANG"];

/// The language detected from `explicit` and `vars`, and the names read, in order.
fn detect(explicit: Option<&str>, vars: &[(&str, &str)]) -> (&'static str, Vec<String>) {
    let mut read = Vec::new();
    let lang = detect_language_from(explicit, |name| {
        read.push(name.to_owned());
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    });
    (lang, read)
}

#[test]
fn the_first_non_empty_value_decides() {
    let (lang, read) = detect(None, &[("LC_ALL", ""), ("LANG", "ES_AR.UTF-8")]);
    assert_eq!(lang, "es");
    assert_eq!(read, VARIABLES);

    let (lang, read) = detect(Some("es"), &[("AIROS_LANG", "en")]);
    assert_eq!((lang, read.len()), ("es", 0));
    let (lang, read) = detect(Some(""), &[("AIROS_LANG", "es")]);
    assert_eq!((lang, read), ("es", vec!["AIROS_LANG".to_owned()]));
    let (lang, read) = detect(None, &[("LC_MESSAGES", "es"), ("LANG", "en_US.UTF-8")]);
    assert_eq!((lang, read.len()), ("es", 3));

    let (lang, read) = detect(None, &[]);
    assert_eq!(lang, "en");
    assert_eq!(read, VARIABLES);
}

#[test]
fn the_code_is_cut_at_the_first_separator_and_lower_cased() {
    for (value, lang) in [
        ("es", "es"),
        ("ES", "es"),
        ("es-AR", "es"),
        ("es.UTF-8", "es"),
        ("es_AR.UTF-8@euro", "es"),
        ("Es-x_y.z", "es"),
        ("EN_us", "en"),
        ("C", "en"),
        ("C.UTF-8", "en"),
        ("POSIX", "en"),
        ("esp", "en"),
        ("e_s", "en"),
    ] {
        assert_eq!(
            detect(Some(value), &[]).0,
            lang,
            "detect_language({value:?})"
        );
    }
}

#[test]
fn an_unknown_language_is_english_and_ends_the_search() {
    let (lang, read) = detect(None, &[("AIROS_LANG", "pt"), ("LANG", "es")]);
    assert_eq!((lang, read), ("en", vec!["AIROS_LANG".to_owned()]));
    // A value whose code is empty still decides.
    let (lang, read) = detect(None, &[("LC_ALL", ".UTF-8"), ("LANG", "es")]);
    assert_eq!((lang, read.len()), ("en", 2));
}

/// Set in the child process that this test starts.
const CHILD: &str = "AIROS_TUI_CORE_I18N_DETECT_CHILD";

#[test]
fn detect_language_reads_the_process_environment() {
    if std::env::var_os(CHILD).is_some() {
        println!("<detected {}>", detect_language(None));
        return;
    }
    let cases: [(&[(&str, &str)], &str); 3] = [
        (&[("LC_ALL", ""), ("LANG", "ES_AR.UTF-8")], "es"),
        (&[("AIROS_LANG", "pt"), ("LANG", "es")], "en"),
        (&[], "en"),
    ];
    for (vars, expected) in cases {
        let mut child = Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "detect_language_reads_the_process_environment"])
            .args(["--nocapture", "--test-threads=1"])
            .env(CHILD, "1");
        for name in VARIABLES {
            child.env_remove(name);
        }
        child.envs(vars.iter().copied());
        let output = child.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{vars:?}: {stdout}");
        assert!(
            stdout.contains(&format!("<detected {expected}>")),
            "{vars:?}: {stdout}"
        );
    }
}
