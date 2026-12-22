---
title: 'device-templates, device-firmware and device-system pass gate'
type: feature
ticket: '3'
created: '2026-12-22'
status: done
baseline_revision: 'b80c1248a22d074a615d22757fadb8d173dfba3d'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-templates-device-firmware-and-device-system-pass-gate.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/templates.py, airos_tui/device/firmware.py, airos_tui/device/system.py, airos_tui/device/netmode.py, airos_tui/device/advnet.py]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-21, E03-REQ-26, E03-REQ-27, INV-2, INV-3, INV-4, INV-7

**Problem:** Stories 4 and 5 need the network modes' templates, the firmware's version rules and the System page's model in Rust, and they are only in Python. `templates.py` is only data, which `bridge` refuses.

**Approach:** Give `templates.py` two functions, `mode_sections(web)` and `mode_template(web, mode)`, which `netmode.py` and `advnet.py` use. Then bridge, record from seeded domains, port and gate the three units, with the firmware's I/O left in Python: first in a scratch clone, then in the tree.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate. INV-3 — no traffic: no unit opens a socket, file or process (E03-REQ-26). INV-4 — every value of a domain or test is made up. INV-7 — no `unsafe`, clippy clean. What any Python function answers stays, and so do the templates' texts and the recordings of the units already gated.

**Never:** a check of gate loosened, or `// recorded-literal:`; a port over 1,136 (`templates`), 899 (`firmware`) or 1,433 (`system`) lines without asking the maintainer (E03-REQ-16, E03-REQ-08); a change in `core-config` or another gated unit; a new known difference without the maintainer's yes; the eight I/O functions of `firmware.py` or its nine public constants (E08); `netmode.py`'s unit (story 4); the System screens (E07); a call to these units from `airos-tui`; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-15.1 | a web or mode that does not exist | `mode_sections("v9")`, `mode_template("v8", "x")` | `KeyError` with that text, in both languages | recording |
| E03-REQ-15.2 | the Python on the two functions | mode changes on both webs | the same requests and configurations | `tests/test_netmode.py`, `tests/test_advnet.py`, unchanged; the battery |
| E03-REQ-15.3 | every template | `device-templates/cases.jsonl` | two section lists, eight different templates | `templates.rs` (offline) |
| E03-REQ-15.4 | rejected firmware | each code of `fw_error`, `None`, an unknown one | the Python's texts | recording |
| E03-REQ-15.4 | 30/60 MHz support | versions on both sides, unreadable ones | the Python's answer and warning | recording |
| E03-REQ-15.4 | passwords | emoji, a character three times in a row, U+2028 | the Python's verdicts | recording |
| E03-REQ-15.4, E03-REQ-09 | dates | `02/29/2023`, `1/2/2026`, `2026-01-02`, ` 2` as a day, digits of other scripts, year 0000 | the Python's dates, or none | recording; `system.rs` |
| E03-REQ-15.4 | backups | the web's, one with `-` as a password, neither | `web`, `airos-tui`, none | recording |
| E03-REQ-17, E03-REQ-17.1 | recorded configurations | the ten exports that take a `Config` | no `$object`; an answer other than the default in each | `firmware.rs`, `system.rs` (offline) |
| E03-REQ-19.1 | the 25 public constants of `system.py` | values in order; `PART_RE` and `USERNAME_RE` on texts that match and that do not | the Python's | `system.rs` |
| E03-REQ-09 | feet and meters | whole, negative, 30 digits, 400 digits | the Python's text, or its `OverflowError` | `system.rs` |
| E03-REQ-27 | no `python3` | each live test binary with an empty `PATH` | no live test passes | a test in each of `firmware.rs` and `system.rs` |
| E03-REQ-26 | no I/O | `src/port.rs`, `src/port/` | nothing opens anything | review and the `grep` below: no test can show an absence |

</frozen-after-approval>

## Code Map

Tried on 2026-12-22 in a clone of `b80c124`, `/var/tmp/airos-tui-e03s3/trial/` (a help, not code to copy blindly). **[run]**: run there. **[read]**: read.

- **Bridge** **[run]**: `rust-anything bridge . airos_tui/device/X.py --out rust/units/device-X --name airos-tui-device-X --end-state scaffold`; `firmware` with a `--keep "NAME: I/O"` for each of the eight. Then `"messages": true` and `"domain": {"generator": "python3 rust/units/device-X/domain.py"}` in `rust-anything.json`.
- **Exports, and what `bridge` left out** (E03-REQ-19) **[run: the modules' names less `rust-anything.json`'s]**:
  - `templates`, 2 exports. Left: `NETMODE_SECTIONS`, `NETMODE_TEMPLATES`.
  - `firmware`, 12 exports. Left, in Python until E08: `update_answer`, `check_update_here`, `fetch_text`, `fetch_license`, `firmware_file`, `file_md5`, `firmware_size`, `download_firmware`; `AUTO_CHECK_EVERY`, `DOWNLOADS_URL`, `FW_CHECK_URL`, `FW_DIR`, `FW_EULA_URL`, `FW_MAX`, `UPGRADE_MARGIN`, `UPGRADE_POLL_DELAY`, `UPGRADE_TIME`; `_UPDATE_KEYS`, `_HEADERS`, `_NET_ERRORS`, `_http`, `_reason`, `_logged`, `_fetch`. Left, but ported inside: `_FW_RE`, `_STAGES`, `_OLD`, `_fw_parts`, `_CORRUPTED`, `_WEB_FW_RE`.
  - `system`, 44 exports. Left, ported and compared: its 25 public constants (`__all__`'s names in capitals). Left, ported inside: `_GEN3_ZONES`, `_TIMESTAMP_RE`, `_device_file`, `_MASKED_KEY`, `_PWD_MIN`, `_PWD_GREAT`, `_PWD_KNOWN`, `_js`, `_js_len`, `_owasp_strong`, `_board_flag`, `_JS_DOT`, `_PSTRENGTH_SYMBOL`, `_repetition`, `_username_problem`, `_LOCATION_MSG`, `_NUMBER_RE`.
- **Domains** **[run]**: the clone's three `domain.py`.
  - `templates`: 400 cases, 89 threw, 20 of 20 lines.
  - `firmware`: 2,418 cases, none threw, 120 of 236 lines. The rest (181-363 but `has_update`) are the eight functions and their private helpers.
  - `system`: 350 of 357 lines in the trial (349 in the end: Implementation Notes, 309). Never run: 277-280, 282-283 and 306. No export reaches them: `password_problem` calls `_owasp_strong` only from 12 characters on, where only the repetition test can fail, and that one returns at 303 **[read: `system.py:296-307`]**. The port leaves them out, with a comment.
- **Python of the five modules** **[read]**: `NETMODE_*` are used at `netmode.py:11, 73, 218, 242, 267` and `advnet.py:15, 353`; the docstring of `netmode.py:259` stays. Both names stay in `__all__`: `tests/test_layers.py`'s `misnamed` asks for every public name.
- **The bindings** **[run]**: `Err("StopIteration: ")` (`switch_on`, `location_problem` with an unknown key) and `{"$date": …}` come out as the Python's. `Err("KeyError: 'zone'")` too.
- **To reuse** **[read]**: `core-config`'s `Config::{new, from_value}`, `dict`, `gen3`, `int`, `model_bool`, `looks_like_cfg`, `js::js_parse_int`, and `py::{Pattern, truthy, py_str, py_repr, py_strip, splitlines, py_int, py_float, finite}`; `core-validation`'s `v_hostname`; `core-i18n`'s `tr`, `n_`; `airos-tui-testing`; `device-limits` as the model of a unit's layout and tests.
- **CI** **[read: `tests.yml`]** takes every `rust/units/*`. Its unit tests run on Python 3.15.3 (corrected: the plan said 3.12). Before 3.14, `strftime("%Y")` does not pad a year under 1000 **[run on 3.10, 3.12, 3.14, 3.15]**. With such a Python the live test says so and leaves those years out of `plan_date` (`left_out`); `strptime`'s patterns are the same in the four.

**Helpers of Python (AD-48):**

| Helper | Place | Compared by |
|---|---|---|
| `strptime` of the two formats, with its calendar, and `strftime("%Y%m%d")` | 2: `device-system`'s `src/port/date.rs` | `system.rs`, seeded |
| UTF-16 lengths and pieces (`_js`) | 1: `encode_utf16` | recording; `system.rs` |
| `str.lower` | 1: `to_lowercase` (E02 compared every code point) | recording |
| `f"{x:.1f}"`, `str(math.floor(x))` | 1: `{:.1}`, and `{:.0}` of `floor()` after `finite` | `system.rs` |
| `d[key]`'s `KeyError` (`item`) | 2: `src/port/text.rs`; `src/port/templates.rs`, over its own tables | recordings |
| `value or None` (`or_none`), and the `AttributeError` of a method on a value that is no text (`text`) | 2: `src/port/text.rs` | recording; `system.rs` |
| `hashlib.md5` | crate `md-5` 0.11.0, in the spine's Stack and in `sim-cfgfile` | recording; `firmware.rs` |

`item` is three lines, and `device-discovery` has one of its own. Place 3 would share it, but `core-config` does not change in this story: every unit would be gated again.

## Tasks & Acceptance

**Execution:**
- [x] `airos_tui/device/templates.py`, `netmode.py`, `advnet.py` -- the two functions, and their use -- E03-REQ-15.1, 15.2
- [x] `rust/units/device-templates/` -- bridge, domain, recording, port, `tests/templates.rs` -- E03-REQ-15.3
- [x] `rust/units/device-firmware/` -- bridge with `--keep`, domain, recording apart, port, `tests/firmware.rs` -- E03-REQ-21, 26.2
- [x] `rust/units/device-system/` -- bridge, domain, recording, port (`src/port/` divided by what it does), `tests/system.rs` -- E03-REQ-09, 19.1
- [x] (orchestrator) the three gates in the clone, then in the tree; the checks below; the Data folder compared before and after each recording

**Acceptance Criteria:**
- E03-REQ-15: WHEN the story ends, `rust/audit.jsonl` shall hold a passing gate of each unit on its last code.
- E03-REQ-17.2: Gate's held-out step shall try inputs that the recordings do not have, and pass.
- E03-REQ-17.4: Each `rust-anything.json` shall have `"messages": true`.
- E03-REQ-26.1: The files, sizes and times of `~/.local/share/airos-tui` shall be the same before and after each recording.

## Implementation Notes

**Built on 2026-12-22, on battery with the maintainer's yes (the implementer's round: no gate, no battery of tests):**

| Unit | Cases | Threw | Port's lines | Lines run |
|---|---|---|---|---|
| `device-templates` | 400 | 89 | 453 of 1,136 | 20 of 20 |
| `device-firmware` (`--sandbox`) | 2,418 | 0 | 252 of 899 | not said with `--sandbox` |
| `device-system` | 8,800 (8,809 in the last recording) | 84 (98) | 919 of 1,433 | 349 of 357 |

- **Layout.** `src/port.rs` has only the exports. `templates` and `firmware` have one module each; `system` has `device`, `time`, `date`, `maintenance`, `passwords`, `accounts`, `location` and `text`. Dependencies: `core-i18n`; and `core-config` for the last two; `md-5` 0.11.0 for `firmware`; `core-validation` for `system`.
- **Deviation: a message is out of `device-system`'s recording.** Gate's `literals` joins the pieces of a `concat!`, and counts the text if the original has it in no single line. It passes with two (`device-network` has two) and fails with three. `system.py` writes three such messages without a placeholder: the three characters in a row, the known words ('ubnt', 'password') and airOS 6's "Weak". The trial could not show it: its ports were stubs. As with `device-limits`' ports, the value left the domain: `password_problem` is recorded without those words, so `system.py:309` joins the lines that never run. `tests/system.rs` compares that message with the Python's, more than 100 times. **To have it recorded instead:** `system.py:303`'s message on one line (97 columns), which changes the original. **Decided by the maintainer (2026-12-22):** it stays out of the recording, and `system.py` as it is.
- **By a script that repeats `literals`' rules** (from rust-anything's source; it gives `device-network` its known two): `templates` 0, `firmware` 1 ("Invalid or corrupted firmware file…"), `system` 2. (Gate said so later.)
- **Added to the trial's domain:** a height `\x1c12`, which `strip()` cleans and `float()` refuses (8 of the 84 that threw).
- **The Code Map's CI note was wrong**, and is corrected: `tests.yml`'s `rust` job installs Python 3.15.3, not 3.12. The live test left years before 1000 out of `plan_date` on every Python; the review changed that.
- **Left out of the port, with a comment:** `_owasp_strong`'s groups of characters, and `v6_password_problem`'s `new == "ubnt"`, which is always too short first.

**Run, all passing:** `build` and `diff` of the three (exact); `cargo fmt --check`; clippy with and without `python-module`; each unit's `cargo test --locked`, and the live tests also with Python 3.12.16; the three Python suites; both `grep`s; `cargo test --workspace --locked`; `rust-anything map --check` (the 11 other units still "gate passed"). `rust-anything fuzz` in a scratch copy, new seeds: 1,376, 26,839 and 31,025 fresh cases, no difference. The Data folder kept its names, sizes and times after every recording.

**Orchestrator, the gates rehearsed in the clone (2026-12-22, on battery with the maintainer's yes):**

- **`device-system` failed on `literals` with three values:** the two that the implementer counted, and "Between 1 and 64 printable ASCII characters.", which only `core-validation` writes (`_v_hostname`, airOS 6's rule for the device's name) and the script did not read. The domain now gives airOS 6 only names that its web takes (`named`), and a new live test, `the_devices_name_is_checked_as_pythons`, compares the rest on both webs. Recorded again: 8,800 cases, 98 threw, the same 349 lines. Its gate then passed every check there but `size`.
- **`size` fails in the clone alone:** a dependency's gate state is not valid in another folder, so it counts `core-config` and `core-validation` (as in E02's stories). It says 919 lines for the port.

**Orchestrator, in the tree (2026-12-22):** the three gates passed, 19 of 19 checks each (453, 252 and 919 lines; `literals` notes 0, 1 and 2). Then both clippys, fmt, `test_netmode`, `test_advnet`, `test_layers`, both `grep`s and `map --check`; `cargo test --workspace --locked`, 294 tests; `tests/run.py --e2e`, 2,798 OK, 0 FAIL; with `AIROS_SIM=rust`, 2,796 OK, 0 FAIL, 6 skipped. The Data folder stayed the same.

**After the review's patches (2026-12-22):** the domain gives the matrix's three dates always (8,809 cases, 98 threw), and the live tests compare the years before 1000 and the values that are no texts. `device-templates` (its domain's docstring) and `device-system` were gated again: 19 of 19 each. The patches touch only the units' domains, a recording and a test, so the workspace's tests and the two batteries above, which read none of them, were not run again.

Pushed to `rust-port` on 2026-12-22, with the maintainer's yes: `8963898`. CI's run 51180356513 is green in its five jobs, and the release's run 51180356525 builds and proves both targets, with no draft, as there was no tag.

## Plan Change Log

## Review Triage Log

One lens (quick), 7 findings and one of the orchestrator's audit: 0 high, 0 medium, 7 low, 1 false, 0 maybe-false.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| O1, Q2 | The three dates of the matrix are in no recorded case | low | run: a search of `cases.jsonl`; `system.rs` has the same days in other years or unpadded. Two rows, one cause | patch: fixed calls in the domain |
| Q1 | `plan_date`'s live test leaves out the years before 1000 on every Python, silently | low | read: `system.rs`, `iso >= "1000"`, with no `left_out`; `RULES.md`, "What gate does not see". The recording has them | patch |
| Q3 | Gate never sees the message of the known words (`system.py:309`) | low | read: `domain.py`, `changed`. E03-REQ-15.4 lets the plan explain a line, and `the_passwords_rules_are_pythons` compares the message more than 100 times | rejected: the way to record it changes `system.py:303`, which is the maintainer's to say; shown to them |
| Q4 | `text()`'s `AttributeError` is compared by nothing (E03-REQ-09) | low | run: no `AttributeError` in the recording; read: `system.rs` calls none of its three users | patch: a live test |
| Q5 | The plan's table of helpers lacks `item`, `or_none` and `text` | low | read: `text.rs`, `templates.rs` | the table has them now; no change of code |
| Q6 | The command to record `device-templates` again has no scratch Data folder (E03-REQ-26.1) | low | read: its `domain.py`; the module touches no folder | patch |
| Q7 | The plan does not show the battery and still says "no gate" | false | the story's state, not the code's: both ran while the review did | rejected; the notes say it below |

## Design Notes

- **`_owasp_strong`'s `(.)\1{2,}`** has no form in the `regex` crate: a loop over the UTF-16 units, where `.` is anything but `\n`. `😀😀😀` has no unit three times in a row, and passes.
- **`_FW_RE` is `re.ASCII`** and `Pattern`'s `\d` and `\w` are Unicode's: write `[0-9]` and `[A-Za-z0-9_]`. A version number past 64 bits takes the nearest end, which gives `fw_compatible` the same answer.
- **`airview_offered`** looks for a truthy `radio.N.web_exclude` with a canonical N from 1 on, instead of counting up to the largest N: the same answer. Each N still goes through `py_int`, for Python's error past 4,300 digits. `reset_wait` adds without overflow.
- **Literals:** gate reads the dependencies' too. A recorded value that only they write leaves the domain, never the port (E02's story 2.3).

## Verification

**Commands** (long ones with the charger, or with the maintainer's yes):
- recordings: `XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-X record` once `--messages` is in place; `firmware`: `XDG_DATA_HOME=$(mktemp -d) rust-anything record rust/units/device-firmware --messages --sandbox`
- in the clone, then in the tree: `sh rust/unit.sh UNIT build diff gate` -- `Gate passed.`
- each unit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` with and without `--features python-module`, `cargo test` -- pass
- `python3 tests/test_netmode.py`, `tests/test_advnet.py`, `tests/test_layers.py` -- pass, the first two unchanged
- `grep -rn "NETMODE_" airos_tui/` -- only `templates.py`, and `netmode.py`'s docstring
- `grep -rnE 'TcpStream|UdpSocket|ToSocketAddrs|std::fs|File::|Command' rust/units/device-{templates,firmware,system}/src/port*` -- nothing
- in `rust/`: `cargo test --workspace --locked` (the catalog reads the units' msgids); `rust-anything map --check` -- pass
- `python3 -u tests/run.py --e2e`, and again with `AIROS_SIM=rust` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green

**Who runs what:** the implementer does every task but the orchestrator's, in the working tree, with no gate, no battery and no commit. IF something does not behave as this plan says, THEN it stops there and reports it.
