//! The Data folder and what is in it are only for their user (E02-REQ-28, 28.1; INV-4).

mod common;

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use airos_tui_io::data::DataDir;
use airos_tui_io::debug::DebugLog;
use airos_tui_io::panic;
use airos_tui_io::recent::{recent_devices, remember_device};
use airos_tui_testing::Scratch;
use common::{R, data_dir, in_child, mode, run_child, set_mode};

/// The private files that this crate writes.
const FILES: [&str; 3] = ["recent.json", "debug.log", "last-error.txt"];

/// Writes everything that the crate keeps in a Data folder.
fn write_all(dir: &DataDir) -> R<()> {
    let error = |e: std::io::Error| e.to_string();
    remember_device(dir, "10.0.0.1", "ubnt");
    DebugLog::new().start(dir).map_err(error)?;
    dir.backups().map_err(error)?;
    Ok(())
}

/// What is not 0700 (the folders) or 0600 (the files) in a Data folder.
fn wrong_modes(dir: &Path) -> R<Vec<String>> {
    let folders = [dir.to_owned(), dir.join("backups")].map(|path| (path, 0o700));
    let files = FILES.map(|name| (dir.join(name), 0o600));
    let mut wrong = Vec::new();
    for (path, expected) in folders.into_iter().chain(files) {
        let found = mode(&path)?;
        if found != expected {
            wrong.push(format!("{}: {found:o}", path.display()));
        }
    }
    Ok(wrong)
}

#[test]
#[ignore = "run in a process of its own by the tests of the umask"]
fn child_writes_everything() {
    let Some(dir) = in_child().unwrap() else {
        return;
    };
    write_all(&dir).unwrap();
    panic::install(dir);
    let worker = std::thread::spawn(|| panic!("made up"));
    worker.join().unwrap_err();
}

#[test]
fn a_new_folder_is_only_for_its_user_with_no_umask() {
    let scratch = Scratch::new("no-umask").unwrap();
    let home = scratch.path("made/on/the/way");
    let child = run_child("child_writes_everything", "0", &home).unwrap();
    assert!(child.status.success(), "{child:?}");
    assert_eq!(
        wrong_modes(data_dir(&home).path()).unwrap(),
        [""; 0],
        "umask 0"
    );
    // (as os.makedirs: a parent made on the way gets the default mode)
    for parent in ["made", "made/on", "made/on/the", "made/on/the/way"] {
        assert_eq!(mode(&scratch.path(parent)).unwrap(), 0o777, "{parent}");
    }
}

#[test]
fn a_new_folder_is_open_to_its_user_with_a_strict_umask() {
    let scratch = Scratch::new("strict-umask").unwrap();
    let home = scratch.path("");
    let child = run_child("child_writes_everything", "0377", &home).unwrap();
    assert!(child.status.success(), "{child:?}");
    assert_eq!(
        wrong_modes(data_dir(&home).path()).unwrap(),
        [""; 0],
        "umask 0377"
    );
}

#[test]
fn what_was_there_with_another_mode_is_made_private() {
    let scratch = Scratch::new("already-there").unwrap();
    let dir = DataDir::at(scratch.path("data"));
    let backups = dir.path().join("backups");
    fs::create_dir_all(&backups).unwrap();
    for folder in [dir.path(), &backups] {
        set_mode(folder, 0o755).unwrap();
    }
    // (recent.json.new: what a write that failed may have left)
    for name in ["recent.json", "recent.json.new", "debug.log"] {
        let path = dir.path().join(name);
        fs::write(&path, "what was there").unwrap();
        set_mode(&path, 0o644).unwrap();
    }
    write_all(&dir).unwrap();
    for name in ["recent.json", "debug.log"] {
        let path = dir.path().join(name);
        assert_eq!(mode(&path).unwrap(), 0o600, "{name}");
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("what was there"), "{name}: {text}");
    }
    assert!(!dir.path().join("recent.json.new").exists());
    assert_eq!(mode(&backups).unwrap(), 0o700);
    // (as the Python: a Data folder already there is left as it is)
    assert_eq!(mode(dir.path()).unwrap(), 0o755);
}

#[test]
fn a_folder_that_cannot_be_created_is_an_error_but_for_the_recent_devices() {
    let scratch = Scratch::new("no-folder").unwrap();
    fs::write(scratch.path("file"), "").unwrap();
    // (the errors of the Python's `os.makedirs`, which `--debug` tells)
    for (name, kind) in [
        ("file", ErrorKind::AlreadyExists),
        ("file/data", ErrorKind::NotADirectory),
        ("file/made/data", ErrorKind::NotADirectory),
    ] {
        let dir = DataDir::at(scratch.path(name));
        assert_eq!(dir.create().unwrap_err().kind(), kind, "{name}");
        dir.backups().unwrap_err();
        let log = DebugLog::new();
        log.start(&dir).unwrap_err();
        assert!(!log.debugging());
        remember_device(&dir, "10.0.0.1", "ubnt");
        assert_eq!(recent_devices(&dir), []);
    }
}
