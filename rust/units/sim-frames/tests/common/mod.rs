//! The repository's Python, for the tests that compare the port with it: `python3 -I -c SCRIPT
//! <repository root>`, given the test's text on its standard input, as `sim-data`'s tests run it.
//! No stored file stands in for it, and a test fails when `python3` cannot start or fails.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Puts the repository first on `sys.path`: `-I` leaves out both the current folder and
/// `PYTHONPATH`.
const PRELUDE: &str = "import sys\nsys.path.insert(0, sys.argv[1])\n";

/// What `script` writes on its standard output, given `input`.
pub fn python(script: &str, input: &str) -> Result<String, String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut child = Command::new("python3")
        .args(["-I", "-c", &format!("{PRELUDE}{script}")])
        .arg(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("python3 could not start: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("python3 has no standard input")?;
    let input = input.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let output = child
        .wait_with_output()
        .map_err(|e| format!("python3: {e}"))?;
    let written = writer
        .join()
        .map_err(|_| "the thread that writes to python3 panicked")?;
    written.map_err(|e| format!("python3's standard input: {e}"))?;
    if !output.status.success() {
        return Err(format!("python3 ended with {}", output.status));
    }
    String::from_utf8(output.stdout).map_err(|e| format!("python3's output: {e}"))
}
