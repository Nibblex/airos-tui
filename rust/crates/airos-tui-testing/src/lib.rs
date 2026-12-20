//! airos-tui-testing: what the tests of the units and of the product crates share (E02-REQ-81): the
//! repository's Python, a test binary run again without it, a seeded generator and a scratch
//! folder. A crate takes it as a dev-dependency and no program links it: `airos-tui`'s
//! `tests/modules.rs` checks it.
//!
//! It has only what a unit needs, or two crates: a change in any file of it has the units that take
//! it gated again (rust/RULES.md, Gated again).
//!
//! The Python is `python3 -I -c SCRIPT <repository root>`, given the test's text on its standard
//! input. No stored file stands in for it: a test fails when `python3` cannot start or fails, and
//! `without_python` shows it. It has to be 3.11 or newer: 3.10 words the error of `int()`'s limit of
//! digits in another way.

#![forbid(unsafe_code)]
#![expect(
    clippy::expect_used,
    reason = "these are parts of tests, where clippy.toml allows it: a failed one fails its test"
)]

use std::fs::{self, Permissions};
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// `what` beside an error's text.
fn told<E: std::fmt::Display>(what: impl std::fmt::Display) -> impl FnOnce(E) -> String {
    move |error| format!("{what}: {error}")
}

/// Puts the repository first on `sys.path` (`-I` leaves out both the current folder and
/// `PYTHONPATH`), and gives every script what it reads and writes its lines with.
const PRELUDE: &str = r#"
import json, sys
sys.path.insert(0, sys.argv[1])
def attempt(f):
    try:
        return ["ok", f()]
    except Exception as e:
        return ["error", f"{type(e).__name__}: {e}"]
def lines():
    return map(json.loads, sys.stdin)
def say(x):
    print(json.dumps(x))
"#;

/// The process that runs `script`.
pub fn command(script: &str) -> Command {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut command = Command::new("python3");
    command
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(root);
    command
}

/// What `command` answers to `inputs`: a JSON value a line, both ways.
pub fn run(mut command: Command, inputs: &[Value]) -> Result<Vec<Value>, String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(told("python3 does not start"))?;
    let mut stdin = child.stdin.take().ok_or("no standard input")?;
    let input: String = inputs.iter().map(|v| format!("{v}\n")).collect();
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

/// What `script` answers to each of `inputs`, one line each.
pub fn python(script: &str, inputs: &[Value]) -> Vec<Value> {
    let answers = run(command(script), inputs).expect("what python3 answers");
    assert_eq!(answers.len(), inputs.len(), "an answer for each input");
    answers
}

/// An `attempt` of the Python as the port gives it.
pub fn attempted(answer: &Value) -> Result<Value, String> {
    match answer[0].as_str() {
        Some("ok") => Ok(answer[1].clone()),
        _ => Err(answer[1].as_str().expect("an error's text").to_owned()),
    }
}

/// What the Python's `attempt` writes of a result: `attempted`'s inverse.
pub fn attempt(result: Result<Value, String>) -> Value {
    result.map_or_else(|e| json!(["error", e]), |v| json!(["ok", v]))
}

/// Says that a test leaves out that part because of the Python that it found. Where the whole proof is
/// asked for, as in CI (`AIROS_WHOLE_PROOF`), the test fails (E02-REQ-67).
pub fn left_out(part: &str) {
    let said = format!("left out, for what this python3 is: {part}");
    assert!(std::env::var_os("AIROS_WHOLE_PROOF").is_none(), "{said}");
    // (not with `eprintln!`, which cargo hides in a test that passes)
    let _ = writeln!(std::io::stderr(), "{said}");
}

/// Runs this test binary again with an empty `PATH`: only the tests of `offline`, which compare
/// nothing with the Python, may pass (E02-REQ-16). `itself` is the test that calls it.
pub fn without_python(itself: &str, offline: &[&str]) {
    let binary = std::env::current_exe().expect("this binary's path");
    let output = Command::new(binary)
        .args(["--skip", itself])
        .env("PATH", "")
        .output()
        .expect("this binary starts");
    let output = String::from_utf8_lossy(&output.stdout);
    let ended = |how: &str| -> Vec<&str> {
        let mut names: Vec<&str> = (output.lines())
            .filter_map(|line| line.strip_prefix("test ")?.strip_suffix(how))
            .collect();
        names.sort_unstable();
        names
    };
    assert_eq!(ended(" ... ok"), offline, "{output}");
    assert!(!ended(" ... FAILED").is_empty(), "{output}");
}

/// A seeded generator of test inputs (xorshift64).
pub struct Rng(pub u64);

impl Rng {
    #[expect(
        clippy::should_implement_trait,
        reason = "it never ends, and an iterator's `next` would give an `Option`"
    )]
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() >> 8) as usize % end
    }

    pub fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
}

/// An empty folder under the system's temporary one, deleted when dropped. Not under the target's: a
/// target folder inside `rust/` with another name than `target` would put it where the tests that
/// read the sources of `rust/` look.
pub struct Scratch(pub PathBuf);

impl Scratch {
    /// `name` is the test's: each has a folder of its own.
    pub fn new(name: &str) -> Result<Self, String> {
        let folder = format!("airos-tui-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(folder);
        // (what a process of the same number left)
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(told(path.display()))?;
        Ok(Self(path))
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Writes a file there, with its folders.
    pub fn write(&self, file: &str, text: &str) -> Result<(), String> {
        let path = self.path(file);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(told(folder.display()))?;
        }
        fs::write(&path, text).map_err(told(path.display()))
    }
}

impl Drop for Scratch {
    /// Also one that its test closed to everybody.
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, Permissions::from_mode(0o700));
        let _ = fs::remove_dir_all(&self.0);
    }
}
