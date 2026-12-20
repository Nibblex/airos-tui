//! The repository's Python, for the tests that compare the port with it: `python3 -I -c SCRIPT
//! <repository root>`, given the test's text on its standard input. No stored file stands in for
//! it: a test fails when `python3` cannot start or fails, and `without_python` shows it.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;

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
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut command = Command::new("python3");
    command
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(&root);
    command
}

/// What `command` answers to `inputs`: a JSON value a line, both ways.
pub fn run(mut command: Command, inputs: &[Value]) -> Vec<Value> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 starts");
    let mut stdin = child.stdin.take().expect("its standard input");
    let input: String = inputs.iter().map(|v| format!("{v}\n")).collect();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output().expect("python3 ends");
    assert!(
        output.status.success(),
        "python3 ended with {}",
        output.status
    );
    writer
        .join()
        .expect("the writer ends")
        .expect("python3 reads it all");
    let output = String::from_utf8(output.stdout).expect("python3 writes UTF-8");
    let answers = output
        .lines()
        .map(|line| serde_json::from_str(line).expect(line));
    answers.collect()
}

/// What `script` answers to each of `inputs`, one line each.
pub fn python(script: &str, inputs: &[Value]) -> Vec<Value> {
    let answers = run(command(script), inputs);
    assert_eq!(answers.len(), inputs.len(), "an answer for each input");
    answers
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
