//! A panic leaves its report in the Data folder (E02-REQ-31; AD-18, AD-44), and so does an error that
//! is a slip of the program (E03-REQ-44.4).

mod common;

use std::fs;

use airos_tui_io::error::Error;
use airos_tui_io::panic;
use airos_tui_testing::Scratch;
use common::{data_dir, in_child, mode, run_child, set_mode};

#[test]
#[ignore = "run in a process of its own by the test below: it panics"]
fn child_panics() {
    let Some(dir) = in_child().unwrap() else {
        return;
    };
    panic::install(dir);
    assert!(!panic::written());
    let worker = std::thread::spawn(|| panic!("made-up trouble of a worker, the first one"));
    worker.join().unwrap_err();
    assert!(panic::written());
    panic!("made-up trouble, at line {}", line!());
}

#[test]
fn a_panic_writes_what_happened_and_where() {
    let scratch = Scratch::new("panic").unwrap();
    let home = scratch.path("");
    let path = data_dir(&home).path().join("last-error.txt");
    data_dir(&home).create().unwrap();
    fs::write(&path, "what was there\n".repeat(100)).unwrap();
    set_mode(&path, 0o644).unwrap();

    let child = run_child("child_panics", "022", &home).unwrap();
    let output = [child.stdout, child.stderr].concat();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("1 failed"), "{output}");
    // (the hook writes the report and nothing else: the screen is another's)
    assert!(!output.contains("made-up trouble"), "{output}");

    assert_eq!(mode(&path).unwrap(), 0o600);
    let report = fs::read_to_string(&path).unwrap();
    let (place, message) = report.split_once('\n').unwrap();
    let line = message.strip_prefix("made-up trouble, at line ").unwrap();
    let place = place.split_once(": thread 'child_panics' panicked at ");
    let (_, place) = place.unwrap();
    let here = format!("tests/panic.rs:{}:", line.strip_suffix('\n').unwrap());
    assert!(place.contains(&here), "{report}");
}

#[test]
fn a_bug_is_written_as_a_panic_is() {
    let scratch = Scratch::new("panic-bug").unwrap();
    let dir = data_dir(&scratch.path(""));
    let path = dir.path().join(panic::ERROR_FILE);
    let bug = |message: &str| Error::from_unit(&format!("airos_tui.x.Trouble: {message}"));
    // (it creates the folder; and the second one takes the place of the first)
    assert!(panic::report_bug(&dir, &bug("the first, a longer one")));
    set_mode(&path, 0o644).unwrap();
    assert!(panic::report_bug(&dir, &bug("ñ")));
    assert_eq!(mode(&path).unwrap(), 0o600);
    let report = fs::read_to_string(&path).unwrap();
    let (_, what) = report.split_once(": thread '").unwrap();
    let expected = "a_bug_is_written_as_a_panic_is' had an unexpected error:\nTrouble: ñ\n";
    assert_eq!(what, expected);

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(!panic::report_bug(&dir, &bug("not written")));
}

#[test]
#[ignore = "run in a process of its own by the test below: it panics"]
fn child_panics_with_no_folder() {
    let Some(dir) = in_child().unwrap() else {
        return;
    };
    let path = dir.path().join(panic::ERROR_FILE);
    fs::create_dir_all(&path).unwrap();
    panic::install(dir.clone());
    let panics = || std::thread::spawn(|| panic!("made-up trouble")).join();
    panics().unwrap_err();
    assert!(!panic::written());
    // (each report has its own answer: the next one can be written)
    fs::remove_dir(&path).unwrap();
    panics().unwrap_err();
    assert!(panic::written());
    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let bug = Error::from_unit("KeyError: 'n'");
    assert!(!panic::report_bug(&dir, &bug));
    assert!(!panic::written());
}

#[test]
fn it_says_whether_the_last_report_could_be_written() {
    let scratch = Scratch::new("panic-not-written").unwrap();
    let home = scratch.path("");
    let child = run_child("child_panics_with_no_folder", "022", &home).unwrap();
    let output = [child.stdout, child.stderr].concat();
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("1 passed"), "{output}");
}
