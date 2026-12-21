//! `settings.json` (C20; E03-REQ-80 to E03-REQ-83): the colors read and written, the names that the
//! program does not know kept, and dark whenever it cannot be read. The interface's `c`, which writes
//! it, is `airos-tui`'s `tests/frame.rs`.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use airos_tui_io::data::DataDir;
use airos_tui_io::settings::{Colors, SETTINGS_FILE, colors, remember_colors};
use airos_tui_testing::Scratch;

type R<T> = Result<T, String>;

/// A Data folder in `scratch`, which holds `settings` if given.
fn folder(scratch: &Scratch, settings: Option<&str>) -> R<DataDir> {
    let dir = DataDir::at(scratch.path("airos-tui"));
    if let Some(text) = settings {
        scratch.write(&format!("airos-tui/{SETTINGS_FILE}"), text)?;
    }
    Ok(dir)
}

fn file(dir: &DataDir) -> R<String> {
    let path = dir.path().join(SETTINGS_FILE);
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// E03-REQ-80, E03-REQ-80.2, E03-REQ-82: written as `json.dump(…, ensure_ascii=False, indent=1)`,
/// with the names it does not know where they were, 0600; and read back.
#[test]
fn the_colors_are_written_keeping_the_other_names() {
    let scratch = Scratch::new("kept").unwrap();
    let settings = r#"{"before": [1, {"a": null}], "colors": "dark", "other": "kept ñ"}"#;
    let dir = folder(&scratch, Some(settings)).unwrap();
    assert_eq!(colors(&dir), Colors::Dark);
    remember_colors(&dir, Colors::Light).unwrap();
    let written = "{\n \"before\": [\n  1,\n  {\n   \"a\": null\n  }\n ],\n \"colors\": \"light\",\n \
                   \"other\": \"kept ñ\"\n}";
    assert_eq!(file(&dir).unwrap(), written);
    let mode = fs::metadata(dir.path().join(SETTINGS_FILE)).unwrap();
    assert_eq!(mode.permissions().mode() & 0o7777, 0o600);
    assert_eq!(colors(&dir), Colors::Light);
    assert!(!dir.path().join("settings.json.new").exists());

    remember_colors(&dir, Colors::Dark).unwrap();
    assert_eq!(colors(&dir), Colors::Dark);
    assert!(
        file(&dir)
            .unwrap()
            .contains("\"colors\": \"dark\",\n \"other\": \"kept ñ\"")
    );
}

/// With no file, and with one that is no object, it is made anew; a Data folder that was not there
/// too, 0700.
#[test]
fn a_file_that_is_missing_or_no_object_is_made_anew() {
    for (name, settings) in [("none", None), ("list", Some("[1]")), ("text", Some("ab"))] {
        let scratch = Scratch::new(&format!("anew-{name}")).unwrap();
        let dir = folder(&scratch, settings).unwrap();
        remember_colors(&dir, Colors::Light).unwrap();
        assert_eq!(
            file(&dir).unwrap(),
            "{\n \"colors\": \"light\"\n}",
            "{name}"
        );
        let mode = fs::metadata(dir.path()).unwrap().permissions().mode();
        assert!(
            settings.is_some() || mode & 0o7777 == 0o700,
            "{name}: {mode:o}"
        );
    }
}

/// E03-REQ-81: dark, with no message, whatever keeps it from saying light.
#[test]
fn what_cannot_be_read_is_dark() {
    let scratch = Scratch::new("dark").unwrap();
    for settings in [
        None,
        Some(r#"{"colors": "blue"}"#),
        Some(r#"{"colors": "Light"}"#),
        Some(r#"{"colors": ["light"]}"#),
        Some(r#"["light"]"#),
        Some("[1]"),
        Some("not JSON"),
        Some("\u{feff}{\"colors\": \"light\"}"),
        Some(""),
    ] {
        let _ = fs::remove_dir_all(scratch.path("airos-tui"));
        let dir = folder(&scratch, settings).unwrap();
        assert_eq!(colors(&dir), Colors::Dark, "{settings:?}");
    }
    let dir = folder(&scratch, Some(r#"{"colors": "light"}"#)).unwrap();
    assert_eq!(colors(&dir), Colors::Light);
    // (a folder in its place)
    let _ = fs::remove_dir_all(dir.path());
    fs::create_dir_all(dir.path().join(SETTINGS_FILE)).unwrap();
    assert_eq!(colors(&dir), Colors::Dark);
    assert!(remember_colors(&dir, Colors::Light).is_err());
    assert!(dir.path().join(SETTINGS_FILE).is_dir());
    // (and nothing else: not the new file, which could not be put in its place)
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// E03-REQ-83: a Data folder that cannot be written, or that cannot be made, gives an error, which
/// the interface keeps to itself; nothing is left behind.
#[test]
fn a_folder_that_cannot_be_written_keeps_nothing() {
    let scratch = Scratch::new("closed").unwrap();
    let dir = folder(&scratch, Some(r#"{"colors": "dark"}"#)).unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let refused = remember_colors(&dir, Colors::Light);
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(refused.is_err());
    assert_eq!(file(&dir).unwrap(), r#"{"colors": "dark"}"#);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);

    // (its parent is a file)
    scratch.write("blocked", "").unwrap();
    let dir = DataDir::at(scratch.path("blocked/airos-tui"));
    assert!(remember_colors(&dir, Colors::Light).is_err());
    assert_eq!(colors(&dir), Colors::Dark);
}

#[test]
fn each_set_has_the_other() {
    assert_eq!(Colors::default(), Colors::Dark);
    assert_eq!(Colors::Dark.other(), Colors::Light);
    assert_eq!(Colors::Light.other(), Colors::Dark);
}
