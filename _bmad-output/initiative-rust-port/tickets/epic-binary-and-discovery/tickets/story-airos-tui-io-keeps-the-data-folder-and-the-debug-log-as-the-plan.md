---
title: 'airos-tui-io keeps the Data folder and the debug log as the Python does'
type: feature
ticket: '5'
created: '2026-12-18'
status: done
baseline_revision: '8b040360eb3a8bb469fe486b33f698c12a05ef84'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-airos-tui-io-keeps-the-data-folder-and-the-debug-log-as-the.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/core/debuglog.py, airos_tui/core/errors.py, airos_tui/cli.py, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-26, E02-REQ-27, E02-REQ-28, E02-REQ-29, E02-REQ-30, E02-REQ-31, INV-3, INV-4, INV-5, INV-7

**Problem:** The Rust program has no crate that owns the Data folder: nothing writes `recent.json`, `debug.log` or `last-error.txt` as the Python does, and stories 6 to 8 need the error type, the clock and the stop flag.

**Approach:** Start `rust/crates/airos-tui-io` with the Data folder and its private files, `recent.json`, the debug log, the panic hook, C10's error type and C11's clock and stop flag. Compare with live tests against `python3 -I` what the Python writes and reads; the rest has `cargo test`.

## Boundaries & Constraints

**Always:** INV-3 — no traffic: nothing here sends. INV-4 — the Data folder and `backups/` 0700, the private files 0600, `debug.log` through `core-debuglog`'s redaction, made-up secrets in the tests. INV-5 — `recent.json` and `debug.log` in the Python's formats. INV-7 — `#![forbid(unsafe_code)]`, workspace clippy clean. No unit changes, so no gate.

**Never:** a test that opens the real Data folder: every path is given, and a child process gets `XDG_DATA_HOME` of its own; `std::env::set_var`; a unit's name that C15 does not list; sending anything, HTTP, TLS or `AirOS` (2.6); sockets or signals (2.7, 2.8); the recent devices' screen (E03); writing a backup (E04); a push without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-18):**

- The Data folder is 0700 also when a backup is what creates it, where the Python leaves the default mode (E02-REQ-28). It goes in `docs/design.md`.
- `last-error.txt` also says when the panic was and in which thread.
- A `recent.json` nested past 1,000 levels gives `[]`, as a file that cannot be read. `device-client`'s decoder refuses it, while Python 3.15.3 decodes it as far as its stack allows and then `recent_devices` crashes. The entry of `docs/design.md` on deep JSON names it.
- `last-error.txt` holds the panic's message and where it was (AD-18), not a Python traceback, and an existing one is set to 0600, which the Python does not do. Both go in `docs/design.md`.
- C10's bug of an unknown class is a fifth variant, `Bug { class, message }`, for E03 to report as the Python reports an unexpected error. `contract.yaml`'s C10 names it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-28 | modes | a new Data folder, with `umask 0`: the folder, `backups/`, `recent.json`, `debug.log`, `last-error.txt` | 0700 both folders, 0600 the three files; a parent created on the way keeps the default mode, as `os.makedirs` | `tests/data.rs` (a child process sets its umask) |
| E02-REQ-28.1 | a file already there | `debug.log` and `recent.json` with 0644 | 0600 once written | `tests/data.rs` |
| E02-REQ-29, 29.3 | same file | twelve devices remembered, two of them one address with another user, by each program; each file read by the other | the same bytes, the same ten devices, the newest first, no password | `tests/recent.rs` (live) |
| E02-REQ-29.1, 29.2 | bad files | missing, cut, not UTF-8, a BOM, a JSON object; a list with a number, an entry with no or a blank `target`, a `user` that is a number or `null`, odd keys | `[]`; `[]`; the good ones, as the Python's `recent_devices` | `tests/recent.rs` (live) |
| E02-REQ-30 | the log's text | a login form with a made-up password, an answer with a cookie, an exchange that failed, a body past 600 chars, a binary one | the Python's `debug.log` but for its times, `***` for each secret | `tests/debug.rs` (live) |
| E02-REQ-30.1, 30.2 | limit, full disk | an entry past 20 MB (counted in chars, as the Python); a writer that fails | the closing line, then nothing; no error, and `debugging()` false | `tests/debug.rs` |
| E02-REQ-30.4 | threads | eight threads writing at once | every entry whole | `tests/debug.rs` |
| E02-REQ-31 | panic | a child process of the tests that installs the hook and panics | `last-error.txt`, 0600, with the message and where it was | `tests/panic.rs` |
| E02-REQ-26, 26.1 | errors | an `Err` text of each class of C10, `ValueError`, and `KeyError` | its variant (`AuthError` with an empty detail, `ValueError` as `AirOS`); a bug that names `KeyError` | `tests/error.rs` |
| E02-REQ-27 | stop | a sleep of 600 s, and the flag set from another thread | the sleep ends, well before 600 s; `now` and `monotonic` move | `tests/clock.rs` |

</frozen-after-approval>

## Code Map

Read on 2026-12-18 **[read]**, or run **[run]**.

- **`debug.log`** **[read: `core/debuglog.py:93-169`]**:
  - `start_debug` runs `os.makedirs(folder, 0o700)`, then opens the file `O_WRONLY|O_CREAT|O_TRUNC` with 0600 and `fchmod` 0600.
  - Its first line is `airos-tui --debug, %Y-%m-%d %H:%M:%S: passwords, keys, hashes and session cookies shown as ***` and a blank line, in local time.
  - `_write`, under one lock:
    - stops and drops the text where `written + len(text) > 20 MiB`, writing `(the file reached 20 MB: the rest is not saved)\n` first; `len` counts chars, not bytes, and the header counts too;
    - stops silently on `OSError`.
  - `debug_request` writes:
    - `HH:MM:SS.mmm METHOD hide_secrets(url)`, then ` → {status} ({seconds:.2f} s, {got} bytes)` or ` → {error} ({seconds:.2f} s)`;
    - then `  > ` request headers and body lines, and, without an error, `  < ` answer headers and body lines; then a blank line.
    - The request's `Content-Type` comes from a `dict`, so it is matched in case. The answer's comes from an `HTTPMessage`: case-blind, the first one. `got` is `size` when it is given.
- **`recent.json`** **[read: `cli.py:346-392`]**:
  - `recent_devices`:
    - `json.load` of the file as strict UTF-8; `OSError` or `ValueError` gives `[]`, and so does data that is not a list;
    - it keeps the entries that are dicts with a `target` text that is not blank once stripped, as `{"target": strip(target), "user": str(user or "")}`, the first ten.
  - `device_address`: `[host]` for an IPv6 host, and `:port` unless it is its scheme's.
  - `remember_device`:
    - drops each entry whose `target` is that address (an exact match) and puts the new one first;
    - writes `recent.json.new` 0600 with `fchmod`, as `json.dump(items[:10], ensure_ascii=False, indent=1)` with no final newline, and replaces the file;
    - ignores `OSError`, which may leave the `.new` file behind.
- **`last-error.txt`** **[read: `screens/app.py:245-255`]**: `traceback.format_exc()`, opened `O_CREAT|O_TRUNC` 0600 with no `fchmod`.
- **Folders** **[read]**:
  - `DATA_DIR` is `core-config`'s `data_dir()` (`port/config.rs:109`).
  - It is created by `os.makedirs(DATA_DIR, mode=0o700)`; parents created on the way get the default mode, and an existing folder is left as it is.
  - `backups/` gets `os.chmod(…, 0o700)` each time (`screens/system.py:730-731`).
- **Errors** **[read: `core/errors.py`, C10]**:
  - `AuthError(message, detail="")`; `str()` of each is its message.
  - A unit's `Err` is `"<python.dotted.Class>: <message>"`, and its classes are `airos_tui.core.errors.{AirOSError, AuthError, SetupRefused}`, `ValueError` and others.
- **To reuse** **[read]**:
  - `core-debuglog`'s `hide_secrets`, `headers(pairs)`, `body(bytes, content_type)` and `HIDDEN`;
  - `core-config`'s `data_dir()` and `py::{py_str, py_strip, kind}`;
  - `device-client`'s `json::decode`, CPython's `json.loads`, for reading `recent.json`;
  - `airos-tui-sim`'s `Cargo.toml` for how a product crate takes units (`path`, `default-features = false`) and `jiff` (1.1.1 with `std`, `tz-system`, `tz-fat`, `tzdb-zoneinfo`: no new version in the lock);
  - a unit's `tests/common/mod.rs` for the `python3 -I` runner.
- **Workspace** **[read: `rust/Cargo.toml`]**: members `airos-tui` and `crates/*`; workspace lints deny `unwrap_used`, `expect_used`, `panic`, `todo` and `unimplemented`; `serde_json` 1.0.157 with `preserve_order`. CI's workspace tests run the live tests on Python 3.12.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-io/` (new: `Cargo.toml`, `src/{lib,data,recent,debug,panic,error,clock}.rs`) -- the Data folder and its private files, `recent.json`, the debug log, the panic hook, C10 and C11 -- E02-REQ-26 to 31
- [x] `rust/crates/airos-tui-io/tests/{data,recent,debug,panic,error,clock}.rs`, `tests/common/` -- the matrix's rows; the live ones against `python3 -I`, each child with its own `XDG_DATA_HOME`
- [x] `rust/Cargo.lock`; `docs/design.md` (the maintainer's three decisions); `contract.yaml`'s C10 (the `Bug` variant) -- INV-5
- [x] (orchestrator) the local checks below

**Acceptance Criteria:**
- E02-REQ-28: WHEN `airos-tui-io` creates the Data folder, `backups/` or a private file, the folders shall be 0700 and the files 0600, whatever the umask.
- E02-REQ-29: The Python program shall read the `recent.json` that the Rust wrote, and the Rust the Python's, as the same devices.
- INV-7: `cargo clippy --workspace --all-targets --locked -- -D warnings` shall pass with the new crate.

## Implementation Notes

- **Implementer (2026-12-18):** the crate (six modules), its tests and `contract.yaml`'s C10. No new version of a third party's crate in `rust/Cargo.lock`.
  - `recent.json` is read with `device-client`'s `json::loads`, not the `decode` that this plan names: `decode` takes a BOM and bytes that are no UTF-8, which the matrix wants as `[]`.
  - An exchange's bodies are bytes only: the Python encodes a text before it logs it.
  - 22 faults were planted in a copy. One passed (an address kept twice); its test was corrected, and then each failed a test.
  - The live tests passed on Python 3.15.3, 3.12 and 3.10.
  - `forget_devices` is not ported: nothing here asks for it, and E03's connection screen will.
- **Orchestrator (2026-12-18, with the charger):** fmt; clippy of the workspace; `cargo test --workspace --locked`, 162 tests in 28 binaries (it was 144 in 20); `capture.py --check`, 103 cases and 24 defaults; `compare_sims.py`, 13,009 requests to 200 devices, no difference, the digest of always; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2419 OK, 0 FAIL, 6 skipped; the `grep` (nothing); the real Data folder with the same files, modes, sizes and times. After the review's patches (a comment in `clock.rs` and documents), again fmt, clippy of the workspace, the crate's 18 tests and `test_layers.py`. The simulator's binary is the same one, so the goldens, `compare_sims.py` and the battery were not run again.
- Commit `5534e84`, pushed to `rust-port` with the maintainer's yes (with `8b04036`). CI run 50368296931, green in its five jobs: in `rust`, on both architectures, the crate's tests, the live ones too; `suites-rust-sim` 2350 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

One lens (quick), 4 findings in 6 rows: 0 high, 0 medium, 5 low, 1 false, 0 maybe-false.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | signal-hook cannot set `Stop` directly: `flag::register` wants an `Arc<AtomicBool>`, and `set` takes a lock | low | read: `signal-hook` 0.3.18's `flag.rs:153`. Its safe `iterator::Signals` gives the signals to a thread, which can call `set`: no type has to change | patch: the comment of `Stop`; a note in 2.7 |
| Q2a | `backups()` creates a missing Data folder 0700, the Python with the default mode | low | read: `screens/system.py:730`; the maintainer's own folder is 0775 | intent_gap, settled: accepted; `docs/design.md` |
| Q2b | `create()` is 0700 whatever the umask, the Python's `os.makedirs` is not | low | true, and this plan's first acceptance criterion asks it | patch: the same entry of `docs/design.md` |
| Q3a | The plan names `json::decode`, and bodies "as bytes or text" | false | the code is right; the notes above now say so | rejected: the plan's text alone |
| Q3b | No implementation notes, and every task unticked | low | true | patch |
| Q4 | `rust/RULES.md` and the spine's convention "Errors" do not name `Bug` | low | read: `RULES.md:15`, `arch-spine-rust-port.md:333` | deferred: the fix edits a rules file |

## Design Notes

- **Paths are given, never read from the environment inside a test.** `DataDir` wraps a folder: `DataDir::from_env()` takes `core-config`'s `data_dir()`, and tests use `DataDir::at(tmp)`. The leaf folder is created with `DirBuilder::mode(0o700)` after its parents with the default mode.
- **A private file is opened with mode 0600 and then gets `set_permissions(0o600)`** (RULES, "Data folder"), `last-error.txt` too, where the Python leaves an existing one's mode (the maintainer's decision).
- **The debug log is a `DebugLog` value** with a lock inside: one process-wide instance behind `start`, `stop`, `debugging` and `request`, and instances of their own in the tests, so parallel tests do not share it. It writes to any `Write`, so a test can give one that fails. An exchange is a struct:
  - method, URL, request headers in order, body as bytes or text, seconds;
  - then either the status, answer headers, data and an optional size, or an error's text.
- **Times are `jiff`'s local time.** The live test masks them on both sides.
- **`recent.json` is read with `device-client`'s `json::decode`**, so its NaN, duplicate keys and big ints are the Python's. It is written with serde_json's `PrettyFormatter` with an indent of one space, as AD-34 says.
- **C10 is an `Error` enum:**
  - `AirOS(message)`, `Auth { message, detail }`, `SetupRefused(message)` and `Io { message, error }`;
  - `error` is C8's `Transport`: `Refused`, `Unreachable`, `Timeout`, `UnsupportedTls`, `NotTls`, `BadAnswer`, `InvalidAddress`, `Unresolved` and `Other`. The last four carry a text; story 6 returns them;
  - and `Bug { class, message }`, the bug of an unknown class (the maintainer's decision).
  - `Error::from_unit(text)` maps a unit's `Err` as C10 says.
- **C11:**
  - `trait Clock { now, monotonic, sleep(seconds, &Stop) -> bool }` with a `SystemClock`;
  - `Stop` is an `Arc` of a `Mutex<bool>` and a `Condvar`: `set` wakes every sleep at once, and `is_set` is cheap.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check` and `python3 tests/compare_sims.py` (AGENTS.md, after a change in `rust/`) -- as the goldens; no difference
- `grep -rn 'set_var\|local/share' rust/crates/airos-tui-io/tests/` -- nothing; the real Data folder's files, sizes and times before and after the tests -- the same
- `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It runs no battery, `compare_sims.py` or `cargo test --workspace`: those are the orchestrator's. It may run the crate's fmt, clippy and tests, one command at a time, while `/sys/class/power_supply/axp22x-ac/online` is 1; with 0 it stops and reports. IF something does not behave as this plan says, THEN stop at that point and report it.
