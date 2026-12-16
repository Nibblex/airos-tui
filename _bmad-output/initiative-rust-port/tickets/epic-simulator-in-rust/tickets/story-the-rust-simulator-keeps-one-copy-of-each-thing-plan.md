---
title: 'The Rust simulator keeps one copy of each thing'
type: refactor
ticket: '15'
created: '2026-12-16'
status: done
baseline_revision: '8669cd9f525ff766d24dbb0b18a19354448eb261'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-the-rust-simulator-keeps-one-copy-of-each-thing.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, rust/RULES.md, docs/decisions/adr-simulator-argparse-clone.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-62, E01-REQ-63, E01-REQ-64, E01-REQ-65, E01-REQ-66, E01-REQ-70, INV-1, INV-2, INV-7, INV-9

**Problem:** `airos-tui-sim` grew in eight stories (6 to 13) by separate sessions: `device.rs` is seven things in 1,686 lines, ten modules import each other in one circle, the same helper is written up to four times, and two messages name the wrong failure.

**Approach:** Move the code to modules that import only downwards, keep one definition of each helper, and correct the two messages and the stale comments. The binary of before, kept outside the repository, is the reference: same answers, same journals.

## Boundaries & Constraints

**Always:** INV-1 — no answer, journal line or recorded case changes; a difference found on the way is reported, not corrected. INV-2 — `core-i18n` passes `gate` again. INV-7 — the spine's Lints; no `unsafe`. INV-9 — each new message in both languages. Code that moves keeps its text, but for its imports, its visibility and the comments this story corrects. Debug builds; temporaries outside the repository, deleted at the end.

**Never:** change a unit, except `core-i18n`'s `es.json`, its recording files and `audit.jsonl` as `gate` writes them; `airos_simulator/`; the contract; an expected value of a test, but the two messages; a golden. No re-export of a moved name: the tests import it from its new place. No less Python fidelity (E09). Not here: the units' comments (story 16), helpers for E02's units, push without the maintainer's yes right before it.

**Approved by the maintainer at the checkpoint (2026-12-16):**
1. **The messages:** `An announcement failed: {error}` / `Falló un anuncio: {error}`, and `Could not open {path}: {error}` / `No se pudo abrir {path}: {error}` after `--sim-passwords: `.
2. **`tests/compare_sims.py` gains `--journals DIR`**, which keeps each seed's Rust journal without C2's ignored fields. Two binaries' folders are then compared with `diff -r`; story 16 can use it too.
3. **A test that stays, `T/modules.rs`:** no cycle, nothing from the command line in the device or the webs, no Python line number. It does not check the 900 lines, which the ticket calls this story's limit.
4. **Copies beyond F10's** are joined only where a helper already exists: `str.split()`, ASCII white space, the three configurations. Code that repeats because the Python does stays.
5. **The tests' own repeated helpers** (`ms`, `dumps`, `unhex`…) stay, so that their diff shows only the move.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-62, INV-1 | same journals | seeds 0 to 199, the binary of before and the new one | `diff -r` of the two folders: nothing | a difference stops the work |
| E01-REQ-63 | an int past `i64` | `--seed`, `--port` and `--discovery` with `±99999999999999999999` | as the old binary: both signs count as `i64::MAX` | — |
| E01-REQ-64, 64.1 | imports | every `crate::` and `super::` path, grouped ones too | no cycle; no `cli` or `argparse` in the device or the webs | the test names the circle |
| E01-REQ-66, INV-9 | a failed announcement | `netconf.3.ip=999.1.1.1` with `--announce`, `--lang en` and `es` | its own message on standard error; the next round comes | — |
| E01-REQ-66 | a period that cannot be slept | `--announce-every nan` | the same message; its thread ends, as today | — |
| E01-REQ-66 | the flash's timer fails | — | still `The timer failed: {error}` | — |
| E01-REQ-66.1 | no password file | `--sim-passwords missing`, `en` and `es` | usage, then its own message; exit 2; the file is not made | — |
| E01-REQ-62 | the defaults | no flags | each of `cli.json`'s `defaults`, `announce_every` included | a key left out fails |

</frozen-after-approval>

## Code Map

Run or read on 2026-12-16 at `8669cd9`. `S/` is `rust/crates/airos-tui-sim/src/`, `T/` its `tests/`.

- **The reference:** `/var/tmp/airos-tui-story15/before/airos-tui-simulator`, sha256 `e740a571…`, from a `cargo build --locked` that had nothing to compile **[run]**.
- **Journals repeat** **[run: a scratch wrapper of `compare_sims.py`]**: seeds 0 to 199 twice with that binary, 11,735 lines each, the same without `seq`, `t` and `peer`; no difference with the Python, digest `27f38a54…ae73d`, 325 and 316 s. The first run's folder, `journals-before-a/`, is the reference. No UDP line is in it: `T/discovery.rs` and `T/journal.rs` check those.
- **The odd ints of before** **[run: `odd_ints.py`]**: `odd-before.json`, beside the binary's folder. `--seed` gives the same tokens for both signs of `99999999999999999999` as for `i64::MAX`, and others for `i64::MIN`.
- **One circle of ten modules** **[run: script]**: `announce control device discovery passwords server support tools web6 web8`. `passwords` joined it in story 13, for `server::say`, so the retrospective does not name it.
- **Sizes** **[run: `wc -l`]**: `device.rs` 1,686, `web8.rs` 807, `cli.rs` 702, `server.rs` 636. Only `device.rs` passes 900.
- **Copies** **[run: `grep`; read]**:
  - ints: `argparse::PyInt` and `device::Int`; `saturated` in `device.rs` (`i128`) and `tools.rs` (`i64`); `web8::api_auth` builds the `$int` marker by hand with `argparse::int_text`;
  - `hex`: `control.rs`, `journal.rs`, and twice by hand in `device.rs` (`token`, `backup_file`);
  - `strip()`: `http.rs`, `web8.rs`, and by hand in `cli::fw_update_arg` and `argparse::collapse`;
  - a missing password kept: `Device::upload_backup`, `web8::writecfg_cgi`;
  - a test mode on: `web6::testing`, and by hand in `web8`'s `test_mode_cgi`, `apply_cgi` and `discard_cgi`;
  - `str.split()`: `listings::words`, `http::read_head`; ASCII white space: `http::ascii_space`, `argparse::is_wrap_space`, and by hand in `collapse` and `py_float`; the three configurations: `Device::configs`, and by hand in `web8` (twice), `server.rs`, `cli.rs`.
- **Not copies** **[read]**: `os_error` in `announce.rs` (`[Errno N] …`) and `discovery.rs` (`OSError: …`) write different texts; `http::lookup` and `listings::lookup` read different things.
- **Python line numbers** **[run: `grep`]**: in eight files of `S/` (`device.rs` has most), and `T/maintenance.rs:548`. `tools.rs:1` also has some with no file name (`:423-425`).
- **Stale comments** **[read]**: `rust/Cargo.toml:6-8` (`crates/.gitkeep` is gone), `T/maintenance.rs:5-6` (the matchers are the `regex` crate's). F13's `catalog.rs:4` is `core-i18n`'s: story 16 has it (E01-REQ-70.2).
- **Expected values:** `T/control.rs:1205` has the password file's message; no test has the announcement's **[run: `grep`]**. `T/announce.rs`'s `outside()` gives a namespace with a `veth` pair, and `T/common`'s `Process` a simulator with its standard error.
- **The catalog:** both new texts go only in `rust/units/core-i18n/locales/es.json`, beside `The timer failed` (`tests/test_i18n.py` fails on a text that the Python does not use). Its format is `json.dumps(indent=1, ensure_ascii=False)` and a newline **[run]**.

## Tasks & Acceptance

**Execution:** (after each, the crate builds and its tests pass)
- [x] `tests/compare_sims.py`, `docs/design.md` -- `--journals DIR`; then the journals of before, with the old binary -- E01-REQ-62
- [x] `S/pyint.rs`, `S/pytext.rs`, `S/config.rs`, `S/pyfloat.rs` -- what imports nothing from the device, moved out of `device.rs`, `argparse.rs`, `tools.rs`, `http.rs` and `web8.rs`, one copy of each -- E01-REQ-63, 63.1, 64.1
- [x] `S/stderr.rs`, `S/loopback.rs`, `S/shared.rs`, `S/clock.rs` -- what `control`, `discovery`, `announce` and `passwords` take from `server` -- E01-REQ-64
- [x] `S/device.rs` -- cut into `maintenance.rs`, `addresses.rs`, `status.rs` and `advertise.rs`; `Speedtest` comes to it -- E01-REQ-64, 65
- [x] `S/cli.rs`, `S/argparse.rs` -- `Int` for `PyInt`; the unit test of the defaults -- E01-REQ-63, ticket's note
- [x] `S/announce.rs`, `S/cli.rs`, `es.json`, `T/announce.rs`, `T/control.rs` -- the two messages, tested in both languages; `core-i18n`'s gate -- E01-REQ-66 to 66.2
- [x] the crate's comments, `S/lib.rs`'s map of modules, `rust/Cargo.toml` -- E01-REQ-70, 70.1
- [x] `T/modules.rs` (new) -- seen to fail with a cycle, an import of `argparse` in `web8.rs` and a line number, each planted in a copy -- E01-REQ-64, 64.1, 70
- [x] `deferred-work.md` -- the entry on `py_isdigit` names its new file
- [x] local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-62: the recording shall replay 402 of 402, `compare_sims.py` shall find no difference with the digest `27f38a54…ae73d`, and both batteries shall end with 0 FAIL.
- E01-REQ-62.1: the diff of `T/` shall hold only imports, moved names, comments, the password file's message and the new tests.
- E01-REQ-65: no file of `S/` but `http.rs` and `argparse.rs` shall exceed 900 lines.
- E01-REQ-70: `grep -rE '\.py:[0-9]|`:[0-9]'` on the crate shall find nothing.

## Implementation Notes

- **Names kept.** The helpers that moved to `pytext.rs` keep the names they had (`words` for `str.split()`, `py_lines`, `py_isdigit`), as the Always rule asks of code that moves.
- **Maintenance** also has `factory_reset` and `apply_backup`, which `device.rs`'s old header counted there; the life cycle keeps the restarts, the test mode and the sessions.
- **`tools.rs`'s `saturated`** is gone: `pyint::nearest_i64` clamps an `i128`, for it and for `uptime` and `effective_power`, so one name no longer has two limits.
- **`int_text` keeps its own trim:** it takes away what `int()` does, and U+001C to U+001F are not in it; `strip()` would change that.
- **`T/modules.rs`** asks for more than the device and the webs: only the command line's modules import `cli` or `argparse`. Its second test plants each fault in a copy in memory, at every run. The real test was also seen to fail with each of the three, planted in a copy of `S/` mounted over it in a private namespace **[run]**.
- **`--journals DIR`** refuses a folder that is not empty: another run's files would pass for this one's.
- **`T/control.rs`** has a test of its own for the flash's timer, which still says `The timer failed`; `T/common` gives it and the announcements' test the lines of a process's standard error (`Process::said`).
- **Not asked for, found true:** the comment in `T/control.rs` that nothing compares `--announce-every` was no longer so.

- Orchestrator (2026-12-16, after the review's patches; without the charger, as the maintainer said for this run): the bodies of the functions of `S/` compared before and after, 409 the same and the rest read one by one. fmt and clippy pass; `cargo test --workspace --locked`, 138 passed. `compare_sims.py --journals`, seeds 0 to 199: no difference with the Python, the digest of before, 317 s, and `diff -r` with `journals-before-a/` finds nothing (11,735 lines in 200 files). The folder of before came from a scratch wrapper that writes the same format; the committed script gives the same files with the old binary for seeds 0 to 5. The odd ints answer as the old binary. The recording, 402 of 402; `capture.py --check`, as the goldens; `core-i18n`'s fmt, clippy, tests and gate pass again (so `audit.jsonl` has two lines of this story). `announce` and `control` with each request 5.5 s late: 11 and 21 passed, in 23 minutes. `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2272 OK, 0 FAIL, 6 cases skipped, in 450 s; then without it: 2272 OK, 0 FAIL, 0 skipped, in 395 s: the numbers of before.
- **Added after those runs, in `T/` only:** the matrix's ints past `i64` had no test that stays, only the scratch script. `T/seed.rs` has one for `--seed` (seen to fail with the nearest `i64` in a copy), and `T/cli.rs` and `T/discovery.rs` a case of each sign for `--port` and `--discovery`. The four suites pass; the binary is the one that the long runs proved.
- Commit `cfdee84`, pushed to `rust-port` with the maintainer's yes (with `8669cd9`). CI run 49886069230, green in its five jobs. In `rust`, on both architectures: the new tests pass, 13,009 requests with no difference and the uConsole's digest (245 s on x86_64, 242 s on aarch64), the goldens as `cli.py` says, the recording at 402 of 402. `suites-rust-sim` 2203 OK, 0 FAIL, 6 cases skipped; `suites` 2116 OK each.

## Plan Change Log

## Review Triage Log

Quick review (one context-free reviewer), 5 findings: 0 high, 1 medium, 3 low, 1 false, 0 maybe-false; 4 patched.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | E01-REQ-62: nothing shows the new binary compared with the old one over the 200 seeds; two tasks are unticked | false | true of the plan's state, not of the code: the long runs wait for the charger and come after the patches; their results go in Implementation Notes before the commit | rejected |
| Q2 | `--journals`: a journal that cannot be read ends the run with a traceback, with no seed, and loses the other seeds' results | medium | reproduced: `without_ignored` raises `JSONDecodeError` and `FileNotFoundError`, outside `run_device`'s `except`. A broken journal is what the option is for; as story 14's Q1 | patch |
| Q3 | `py_lines` says that it is `str.splitlines()`, and gives an empty item after a final line break, and one for an empty text | low | true: `"a\r\n"` gives three items, Python one. Its only caller looks for a line that starts with `#`; but it is now where the next caller looks | patch: the comment says it |
| Q4 | `Process::said`'s comment says that `ended` has no lines then; it fails | low | true: `ended` gives `Err("no standard error")` | patch: the comment |
| Q5 | E01-REQ-63.1: the clamp of an `i128` to an `i64` is written three times (`tools.rs`'s `nearest`, `uptime`, `effective_power`) | low | true; `nearest` is the third copy, and this story's | patch: one function in `pyint.rs` |

## Design Notes

**Who imports whom**, each line only from those above it:

```text
clock (+ sleep)   stderr (say, request_failed)   loopback (inet_aton, loopback)
pytext (strip, split, splitlines, isdigit, hex, ASCII space, compiled)
http   pyfloat (+ float_json)   pyint (Int, int_of_float, cmp_float_int)   passwords
config (Cfg, parse_cfg, cfg_text, get, get_or, numbered, masked, keep_passwords)   journal   support
device (the state, Session, Speedtest, its life cycle)
addresses   status   advertise   maintenance (with the first setup)   tools   listings
shared (Shared, Stop)   web8
web6   discovery   announce
control
server
argparse (which needs only the Python helpers)
cli
```

- `impl Device` blocks in other files are what `tools.rs` and `listings.rs` already do. `device.rs` calls some of their methods (`soft_restart` asks `endpoints`), which needs no import: the ticket counts paths.
- **`Int` for the command line:** `Int::small()`, its value when it fits an `i64`. Where `cli.rs` and `web6.rs` take `i64::MAX` past it, whatever the sign, they go on doing so. The nearest `i64` (`tools.rs`'s `saturated`) is another thing, and is `Int::saturated()` clamped: mixing them up changes the tokens of a huge negative `--seed`, which no test sees.
- `Device::testing()` gives the end of the test mode that is on: `test_until`, but for `None` and 0.
- The six `.ok()` regexes stay, each with its unit test beside it.
- A comment names the function, as `` `Device.backup_file` `` or `` `server.py`'s `serve_discovery` ``, with nothing to renumber.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `python3 tests/compare_sims.py --journals DIR` with each binary (`AIROS_SIM_BIN`), then `diff -r` -- no difference between simulators; nothing between folders
- the old and the new binary with the odd ints of the matrix -- the same output, exit code and first session id
- `rust-anything gate rust/units/core-i18n` -- `Gate passed.`; its fmt, clippy and tests pass
- `rust-anything app replay .` against the Rust binary -- 402 of 402; `capture.py --check` -- exit 0
- `AIROS_SIM_TEST_LATE=5.5 cargo test -p airos-tui-sim --test announce --test control` -- pass
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then without `AIROS_SIM`, one after the other -- 0 FAIL; 6 and 0 cases skipped

**Manual checks:**
- The lines of `S/` before and after, compared as a multiset: what is left, once the moves are taken out, is read line by line.

Git, the batteries and CI are the orchestrator's. Long runs go one at a time and only while `/sys/class/power_supply/axp22x-ac/online` is 1. Temporaries in `/var/tmp/airos-tui-story15/`. IF the code does not behave as this plan says, THEN stop at that point and report it.
