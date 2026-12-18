//! What the tests share: a scratch folder, the mode of a file, the repository's Python, and this
//! test binary run again as a process of its own. No test opens the user's Data folder: each gives
//! its path, and a child process gets an `XDG_DATA_HOME` of its own.
//!
//! The helpers return errors rather than panic: clippy.toml lets only the tests themselves unwrap.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use airos_tui_io::data::DataDir;
use serde_json::Value;

pub type R<T> = Result<T, String>;

/// `what` beside an error's text.
fn told<E: std::fmt::Display>(what: impl std::fmt::Display) -> impl FnOnce(E) -> String {
    move |error| format!("{what}: {error}")
}

/// An empty folder, removed at the end.
pub struct Scratch(PathBuf);

impl Scratch {
    /// `name` is the test's: each has a folder of its own.
    pub fn new(name: &str) -> R<Self> {
        let folder = format!("airos-tui-io-{}-{name}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(folder);
        fs::create_dir_all(&path).map_err(told(path.display()))?;
        Ok(Self(path))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The Data folder of a process whose `XDG_DATA_HOME` is `home`.
pub fn data_dir(home: &Path) -> DataDir {
    DataDir::at(home.join("airos-tui"))
}

/// The permissions of a file or a folder.
pub fn mode(path: &Path) -> R<u32> {
    let found = fs::metadata(path).map_err(told(path.display()))?;
    Ok(found.permissions().mode() & 0o7777)
}

pub fn set_mode(path: &Path, mode: u32) -> R<()> {
    let mode = fs::Permissions::from_mode(mode);
    fs::set_permissions(path, mode).map_err(told(path.display()))
}

/// Puts the repository first on `sys.path` (`-I` leaves out both the current folder and
/// `PYTHONPATH`), and gives every script what it reads and writes its lines with.
const PRELUDE: &str = "
import json, sys
sys.path.insert(0, sys.argv[1])
def lines():
    return map(json.loads, sys.stdin)
def say(x):
    print(json.dumps(x))
";

/// What `script` answers on the repository's modules, a JSON value a line, to `inputs`, the same
/// way. Its Data folder is in `home`. No stored file stands in for it: without `python3`, a test
/// fails.
pub fn python(script: &str, home: &Path, inputs: &[Value]) -> R<Vec<Value>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut child = Command::new("python3")
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(root)
        .env("XDG_DATA_HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(told("python3 does not start"))?;
    let input: String = inputs.iter().map(|v| format!("{v}\n")).collect();
    let mut stdin = child.stdin.take().ok_or("no standard input")?;
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output().map_err(told("python3"))?;
    let sent = writer.join().map_err(|_| "the writer panicked")?;
    if !output.status.success() {
        return Err(format!("python3 ended with {}", output.status));
    }
    sent.map_err(told("python3 did not read it all"))?;
    let output = String::from_utf8(output.stdout).map_err(told("python3"))?;
    let answers = output
        .lines()
        .map(|line| serde_json::from_str(line).map_err(told(line)));
    answers.collect()
}

/// Names the folder of a child process, so that a child's test does nothing when it is run by
/// itself (`cargo test -- --ignored`).
const CHILD: &str = "AIROS_TUI_IO_TEST_HOME";

/// Runs the ignored test `test` of this binary in a process of its own, with that umask and its
/// `XDG_DATA_HOME` at `home`.
pub fn run_child(test: &str, umask: &str, home: &Path) -> R<Output> {
    let binary = std::env::current_exe().map_err(told("this binary"))?;
    Command::new("sh")
        .args(["-c", r#"umask "$1" && shift && exec "$@""#, "sh", umask])
        .arg(binary)
        .args(["--ignored", "--exact", test])
        .env("XDG_DATA_HOME", home)
        .env(CHILD, home)
        .output()
        .map_err(told("sh"))
}

/// The child's Data folder, as the program finds it; `None` in a process that `run_child` did not
/// start.
pub fn in_child() -> R<Option<DataDir>> {
    let Some(home) = std::env::var_os(CHILD) else {
        return Ok(None);
    };
    let dir = DataDir::from_env();
    if dir.path() == data_dir(Path::new(&home)).path() {
        Ok(Some(dir))
    } else {
        Err(format!("{} is not the test's", dir.path().display()))
    }
}
