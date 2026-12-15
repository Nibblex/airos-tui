---
title: 'airos-tui-simulator serves airOS 8 maintenance'
type: feature
ticket: '7'
created: '2026-12-14'
status: done
baseline_revision: '839361ba7fe9079291355607a61e415af151631e'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/server.py, airos_simulator/cli.py, airos_simulator/data.py, airos_simulator/cfgfile.py, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-airos-tui-simulator-serves-airos-8-login-configuration-and-t-plan.md, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-32, INV-3, INV-7

**Problem:** The Rust simulator answers airOS 8's maintenance paths as unknown (404 with a session), and the flags `--fw-update`, `--first-setup`, `--factory-password`, `--no-setup-wizard` and `--emergency` have no effect, so the backup, firmware, first-setup, reset and emergency scenarios cannot run against it.

**Approach:** Extend `rust/crates/airos-tui-sim` (story 1.6's server, dispatcher tables and journal) with the maintenance paths and `Device`'s maintenance methods as the Python's, the flags' effects, a support file built natively (ustar written by hand, gzip with `flate2`), and an indented JSON writer in `sim-data`'s `py.rs` (AD-25), whose gate then runs again.

## Boundaries & Constraints

**Always:** INV-3 — nothing beyond 127.0.0.0/8: the update check, download and release notes are simulated locally, the code opens no outbound connection. INV-7 — `cargo clippy --workspace --all-targets -- -D warnings` passes; no `unsafe`. Story 1.6's paths, order of checks and journal keep their behavior. Backups go through `sim-cfgfile`'s `cfg_text`, `cfg::parse` and `sim_hash`, so `SIM_PASSWORDS` (`passwords::password_of`) knows each backup's password. Python semantics through `sim-data`'s `py` helpers (`py_int`, `py_isspace`, `dumps`). `sim-data` gains only the indented writer and passes its gate again (`size` within ~1,211 lines). Debug builds; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story7/`, deleted at the end.

**Never:** the live and network pages (story 1.8) beyond `/api/warnings` and `/api/warnings/dismiss`, which emergency mode needs; airOS 6 (1.9); discovery and announcements (1.10); `--seed` (1.11); the control API (1.12) — `flash_delay` and `fw_download_seconds` keep their default 0 and are set only in tests; change the Python simulator or the e2e scenarios' steps; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

**Decided at planning:** `/api/warnings` and `/api/warnings/dismiss` (E01-REQ-32.11, story 1.8's list) are served here, because this story's emergency scenario cannot pass without them; story 1.8 finds them done. The `tar` crate (Stack) is not in the offline cache: the support file's ustar headers are written by hand, as Python's `tarfile` writes them.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-32.1, 32.4 | backup round trip | `/cfg.cgi` from one simulator, `/cfgupl.cgi` + `/apply.cgi` on a second one in the same process | the Python's answers; the second logs in with the first's password | a file whose last part lacks `radio.status=enabled`: `{"code": 1, "message": "Invalid configuration file"}` |
| E01-REQ-32.2, 28 | update check | `--fw-update v8.7.20`; `offline`; none | `{"date": "20261001", "version": "WA.v8.7.20", "update": true, "security": "", "changelog": "http://<listener>/changelog.md"}`; the connection-failed answer; `{"update": false}` | — |
| E01-REQ-32.6 | flash | upload `UBNT…WA.v8.7.20…`, `/fwflash.cgi do_update=1` | unanswered for `restart × 3` s, then `fwversion` `v8.7.20` in `/status.cgi`, sessions cleared | not `UBNT`: err 101; another architecture: err 68; no firmware: `{"code": 1, "message": "No firmware to update"}` |
| E01-REQ-32.3 | first setup | `--first-setup`; the setup form (`first`, then `cfg` with a backup) | the Python's `/api/info/public` and `/api/auth` answers; the device set up | each of `first_setup`'s errors in its order |
| E01-REQ-32.5 | support file | `GET /support.cgi` | gzip; inside, the tar with `support-WA-68d79a98fbff/` and its three members, names, modes and contents as the Python's (times aside) | — |
| E01-REQ-28.1 | `--fw-update` checks | `--airos 6 --fw-update v8.7.20`; `--fw-update nonsense` | exit 2 with the Python's messages | — |
| E01-REQ-28 | flags | `--factory-password`; `--no-setup-wizard`; `--emergency 0` | the Python's `/api/info/public`, login, setup and `/api/warnings` answers | — |
| E01-REQ-32.13 | no Ubiquiti | the check, download and release notes inside `unshare -rn` with only `lo` up | the Python's answers | — |

</frozen-after-approval>

## Code Map

- **The Rust crate (story 1.6):** `rust/crates/airos-tui-sim/src/web8.rs` — dispatcher tables (`V8_OPEN` `:56`, `V8_ANY` `:63`, `V8_POST` `:69`, `V8_ONLY_IF` `:81`): add the paths to their tables (`/changelog.md` open; `/api/warnings`, `/cfg.cgi`, `/support.cgi` any; the rest POST; `/reset.cgi` only with `reset=yes`, `/api/provmode` only with `action` `start`/`stop`). `device.rs`: `Device` already holds every field with the Python's defaults (`fw_download_seconds` `:236`, `flash_delay` `:238`), `soft_restart` `:387`, `reboot` `:399`, `apply_backup` `:413` and `first_setup` `:432` (its first checks only), `status()` `:834`; `cfg_text` `:42`, `is_password_key` `:52`. `cli.rs` already parses the five flags and `fw_update_arg`'s checks; `make_server`'s effects (`wizard`, `setup_pending`, `factory_password`, `emerg_reason`, `fw_available`/`fw_check_error`) are this story's. `tests/server.rs` runs the server in-process on 127.0.0.160–199.
- **Python reference:** `web8.py:97-104` (`/changelog.md`, `/api/warnings`), `:119-123` (`/cfg.cgi`), `:191-195` (`/support.cgi`), `:240-334` (dismiss, `fwupl`, `fwflash`, `api/fw/*`, `cfgupl`, `reset`, `pwd`, `provmode`), `:76-95` (`/api/auth`'s setup); `device.py:138-157` (`factory_reset`), `:159-169` (`backup_file`), `:172-191` (`backup_config`, `setup_backup_problem`), `:193-221` (`upload_backup`, `apply_backup`), `:223-248` (`check_firmware`, `flash_firmware`), `:353-380` (`warnings`, `support_file`), `:386-481` (`set_password`, `set_ro_password`, `management_radio`, `first_setup`, `change_country`); `server.py:190-199` (`make_server`'s flags); `data.py:15` (`BACKUP_PART_RE`).
- **Crates:** `flate2 1.1.11` in the offline cache; `tar 0.4.46` is not (hand-written ustar instead, per the frozen decision).
- **e2e:** `maintenance`, `firmware`, `fwcheck`, `firstsetup`, `emergency`; and story 1.6's v8, power, network, access, system, advnet, wireless, date, vlan, signals, graphs, which now take airos-tui's main `_safety_backup` branch (`/cfg.cgi`), as story 1.7's note asks.

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/sim-data/src/port/py.rs`, `tests/` -- `dumps` with `json.dumps`' `indent` (an int: `","` between items, a newline and the indent per level, `": "` after keys, `[]`/`{}` when empty), tested against `python3 -I`; then `gate` on `sim-data` -- E01-REQ-32.5
- [x] `rust/crates/airos-tui-sim/src/device.rs` -- `factory_reset`, `backup_file`, `backup_config`, `setup_backup_problem`, `upload_backup`, `apply_backup` (whole), `check_firmware`, `flash_firmware`, `warnings`, `support_file`, `set_password`, `set_ro_password`, `management_radio`, `first_setup` (whole), `change_country`; `make_server`'s flag effects -- E01-REQ-32.1–32.6, 28
- [x] `src/support.rs` (or within `device.rs`) -- the ustar members as Python's `tarfile` writes them, gzipped with `flate2` (header: no name, mtime `int(now)`) -- E01-REQ-32.5
- [x] `src/web8.rs` -- the paths in their tables and their answers -- E01-REQ-32.1, 32.2, 32.3
- [x] `src/server.rs` (if needed) -- a handler that releases the device's mutex while `/api/fw/download` waits, and the flash timer's thread, each taking the mutex as the Python's lock -- E01-REQ-32.6
- [x] `rust/crates/airos-tui-sim/tests/` -- the matrix's rows; the backup round trip between two in-process simulators; the support file decompressed and its tar compared with the Python's (`python3 -I` builds one from the same device state, or the test checks names, modes, sizes and contents against what `support_file` must hold) -- matrix
- [x] local checks below; git, the full battery and CI are the orchestrator's -- E01-REQ-32.14

**Acceptance Criteria:**
- E01-REQ-32.1: WHEN `AIROS_SIM=rust` runs the e2e scenarios maintenance, firmware, fwcheck, firstsetup and emergency, each shall pass.
- E01-REQ-32.1: WHEN `AIROS_SIM=rust` runs story 1.6's scenarios (v8, power, network, access, system, advnet, wireless, date, vlan, signals, graphs), each shall pass, now through the main `_safety_backup` branch.
- E01-REQ-32.13: `grep -rn "connect(\|UdpSocket\|TcpStream::connect" rust/crates/airos-tui-sim/src` shall find no outbound connection.
- E01-REQ-20 (sim-data): WHEN the indented writer lands, `rust-anything gate` shall pass on `sim-data` again.

## Implementation Notes

Implemented 2026-12-14 by a subagent, on top of `839361b`. What deviates from the plan, or decides what it left open:

- **The indented writer** is a new `py::dumps_indented(v, indent)` beside `dumps` (whose signature and callers stay): one writer for both, `Style` holding the separators and the indent, as `_iterencode_list`/`_iterencode_dict` write them. `tests/py.rs` compares it with `json.dumps(x, indent=n)` for n = 0, 1, 2, 4 over the helpers' cases and five nested ones (markers, empty lists and dicts, big ints, a set's `TypeError`).
- **Dependencies:** `flate2 1.1.11` (rust backend: `miniz_oxide 0.9.1`, `simd-adler32`, `crc32fast`, `adler2`, all from the offline cache; `zlib-rs 0.6.9` is in `Cargo.lock` only as flate2's optional, never built). `md-5 0.11.0` is a direct dependency now, for `backup_file`'s md5 line; it was already in the graph through `sim-cfgfile` (the plan did not name it).
- **The download's unlock** is `web8::Step`: a handler answers `Step::Answer`, or `Step::Unlocked(seconds, then)`, on which the server drops the device's guard, sleeps (Python's `time.sleep` errors for NaN, negative and out-of-range times), takes the lock again and lets `then` answer. Handlers return `Result<Step, String>` (`From<Answer>`).
- **The flash timer** is `Device::timer` (`threading.Timer(delay, task).start()`), set by `make_server` like `on_address`: a thread that sleeps, takes the device's lock and runs `Device::flash_firmware`; with no firmware pending it writes `Exception in thread Timer:` and the Python's `AttributeError` to stderr, untranslated as Python's `excepthook` output is (so no catalog entry), and changes nothing.
- **Hand-written matchers** (`device.rs`): `last_backup_part` (`BACKUP_PART_RE.split(text)[-1]`), `py_lines` (`str.splitlines()`), `firmware_line` (`#+\s*([^.]+\.v[^.]+\..*)` with its backtracking into the whitespace or the last `#`), `firmware_name` (the `check_firmware` bytes regex, leftmost, ASCII `\b`). A differential test runs about 2,000 generated backups and 2,000 generated firmware heads (plus crafted ones: CR line ends, `\x1c`, `\x85`, U+2028, NBSP, a version across byte 512) through the Python simulator's `Device.setup_backup_problem`, `backup_config` and `check_firmware` and through the Rust ones: all equal. A mutation of the `\b` check fails it; one of the backtracked group's start does not, because that group starts with `#` or whitespace and is "not compatible" either way.
- **The support file's tar** is Python 3.15's byte for byte (tested: `python3 -I` builds a tar of the same members with `tarfile` and the hex is equal). The gzip header has no name, `int(now)`, XFL 0 (level 6, `gzopen`'s default since 3.15; 3.12 used 9), OS 255. A number past its ustar field (a clock before 1970 or after 2242) is an `Err` (no answer), where Python would write a pax header.
- **`tests/common/mod.rs`** holds the helpers that `tests/server.rs` had (and multipart uploads and `python3 -I`); `tests/server.rs`'s 404 rows replace `/api/warnings` and `/api/fw/update-check`, which answer now, with `POST /reset.cgi reset=no`, `POST /api/provmode action=on` and `GET /fwflash.cgi`. `tests/maintenance.rs` uses 127.0.0.170–186.
- **Read once:** the download reads `fw_download_seconds` once under the lock; the Python reads it again after releasing it (only the control API, story 1.12, could change it between).

**Verification (2026-12-14):**

- `sim-data`: fmt, clippy `--all-targets -D warnings`, `cargo test --locked` (the indented test included), `rust-anything build` and `diff` (594/594), then `XDG_DATA_HOME=/var/tmp/airos-tui-story7/xdg rust-anything gate rust/units/sim-data`: `Gate passed.` 19/19, `size` 1,127 lines (2.9x), held-out 63/63; result in `rust/audit.jsonl`.
- In `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`: pass (16 unit tests, the CLI's goldens, 12 maintenance tests, 7 server tests, the catalog test). The maintenance tests passed five runs in a row and once with the four cores busy.
- `grep -rn "connect(\|UdpSocket\|TcpStream::connect" rust/crates/airos-tui-sim/src`: nothing. `unshare -rn sh -c 'ip link set lo up && <maintenance test binary> update_check_download_and_notes_are_answered_locally --exact'`: passes.
- Comparison script (`/var/tmp/airos-tui-story7/compare.py`, deleted at the end): 124 requests to both simulators (warnings and dismiss, update check forced and not, notes, eula, download and progress, `cfg.cgi`, `support.cgi` with its tar members, uploads of good and bad firmware, discard, flash and the reboot, a backup with an unknown password then a login with only the user name, `pwd.cgi` without `oldPwd`, provmode, reset, the first setup's errors, a first setup from a backup, its discard, a first setup with a new administrator, and each flag: `--factory-password`, `--no-setup-wizard`, `--emergency 2`, `--fw-update 8.7.20`, `--fw-update offline`, `--first-setup --factory-password`): status, `Content-Type`, `Content-Disposition`, cookies and bodies equal once the clock's values and tokens are normalized.
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py maintenance firmware fwcheck firstsetup emergency` and `… v8 power network access system advnet wireless date vlan signals graphs`: `FAILURES: none` each. With `-v` through an `AIROS_SIM_BIN` wrapper, network and system now request `GET /cfg.cgi` with 200: the main `_safety_backup` branch.

- Orchestrator (2026-12-14, after the review's patches): `core-i18n`'s gate passed again (247/247); workspace fmt, clippy and tests pass (maintenance 14, unit 17, server 7, CLI goldens, catalog); `AIROS_SIM=rust python3 tests/e2e/e2e.py maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals graphs`: no failure; `python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 404 s, emu suites ran. CI waits for the push.
- Commit `522fafb`, pushed to `rust-port` with the maintainer's yes (with `839361b`). CI run 49439661167: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm` (the maintenance tests on the runners' `python3`); `suites` green on Python 3.10 and 3.x.

## Plan Change Log

- 2026-12-14 (review Q1): the Design Note "No regex crate: hand-written matchers" contradicted `rust/RULES.md`'s Regexes rule and the spine (`regex 1.13.2`, in the offline cache). Amended in code: `BACKUP_PART_RE`, the firmware line, `check_firmware`'s bytes pattern and story 1.6's `PASSWORD_RE` go through `regex` (`LazyLock`, `\A`, `[\s\x1c-\x1f]`, `regex::bytes` with `(?-u)`); `str.splitlines()` stays hand-written. Known-bad state avoided: a port that ignores the rules every porting prompt reads. KEEP: everything else as built; the differential tests against `python3 -I` still pass.

## Review Triage Log

Quick review (one context-free reviewer), 6 findings: 0 high, 3 medium, 3 low, 0 false, 0 maybe-false; all 6 patched.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | Hand-written matchers for the backup, firmware and password regexes, against `RULES.md`'s Regexes rule | medium | the spine names `regex 1.13.2`, cached; the plan's Design Note had it wrong | patch: `regex` (Plan Change Log) |
| Q2 | No test of `first_setup`'s `cfg` + backup branch (airos-tui's `--factory-password` path) | medium | the only `cfg` case lacks `new_config`; the e2e takes the new-user path | patch: `a_factory_password_device_takes_a_backup_as_its_setup` |
| Q3 | `--factory-password`, `--no-setup-wizard`, `--emergency` tested only through `Make`'s fields | medium | `cli.rs`'s mapping had no durable check | patch: `the_setup_and_emergency_flags_through_the_command_line` |
| Q4 | A GET row in `tests/server.rs` carries a body the server never reads | low | `send` adds no length on GET; bytes left unread | patch: body dropped |
| Q5 | The flash timer's failure line skips `tr()` | low | RULES.md, Messages; the handler's line is translated | patch: `tr("The timer failed: {error}")`, Spanish in `core-i18n`, its gate passed again |
| Q6 | No handoff notes for stories 1.8 (warnings served) and 1.12 (`flash_delay`, `fw_download_seconds`) | low | story 1.8 still lists them; story 1.6 left such a note | patch: notes on both tickets |

## Design Notes

- **Answers** (all 200 unless said): `/changelog.md` `text/markdown` `# airOS <offered> (simulated)\n\n- Fixes.\n` with `offered = (fw_available or "WA.v8.7.20").split(".", 1)[-1]`; `/api/warnings` keys `isDefaultPasswd` (`password == "ubnt"`, false when none), `customScripts`, `isWatchdogReset` 0, `label` 0, `chAvailable`, `emergReasonCode`, `firmware` {`isThirdParty`, `requirePasswd`, `version` (`fw_pending or ""`), `uploaded`}; dismiss sets `emerg_reason = -1`, event `warnings-dismissed`, `{"ok": true}`; `/cfg.cgi` `text/plain; charset=utf-8`, `Content-Disposition: attachment; filename="WA-68D79A98FBFF.cfg"`, body unmasked; `/support.cgi` `application/force-download`, `Content-Disposition: attachment; filename="WA-68d79a98fbff.sup"`. The update check's `changelog` names the listener that took the request (its local address). `fwflash`: `discard=1` first, then `do_update=1` with a firmware pending (a timer when `flash_delay` is non-zero), else the error. `/pwd.cgi`'s three branches in order (read-only password without a check; `oldPwd != password` fails; an empty new password is accepted).
- **Python semantics.** `BACKUP_PART_RE` (`^### PART.*###$`, multiline; `$` only before `\n`) splits on whole lines; `setup_backup_problem`'s firmware line is the first of `str.splitlines()` (which also breaks on `\v \f \x1c \x1d \x1e \x85    `) matching `#+\s*([^.]+\.v[^.]+\..*)` with Python's `\s` (`py_isspace`, U+001C–U+001F included) and `.` not matching `\n`; `check_firmware`'s pattern is on bytes (`\b`, `\d` ASCII), leftmost: `UBNTWA.v8…` captures `UBNTWA` → err 68. No regex crate: hand-written matchers, each documented with its pattern. `_cc` through `py::py_int_of`; `str(_cc(x))` writes the canonical digits. `decode("utf-8", "replace")` is `from_utf8_lossy`. A field missing from the form is `None`, which equals a `None` password (an unknown backup password), as in the Python's login, `first_setup` and `/pwd.cgi`.
- **Time.** `backup_file` stamps `int(now)`; the support file reads the clock for `uptime` (no `+3 days`), inside `status()`, for the gzip mtime and for each member's mtime, in that order; `provmode_until = now + 900`; download progress `min(99, int((now − since) × 100 / fw_download_seconds))`.
- **Locking.** `/api/fw/download` with `fw_download_seconds` releases the device's mutex while it sleeps (other requests and ticks run meanwhile), then takes it again. The flash timer runs in its own thread and takes the mutex; if no firmware is pending when it fires, it writes a line to stderr and changes nothing (the Python's `AttributeError` in its thread).
- **Support file.** Members in order: `support-WA-68d79a98fbff/` (type 5, mode 0755, size 0), then `uptime`, `status.cgi.txt` (`dumps(status(), indent=1)`), `system.cfg` (`cfg_text(running)` with password keys masked as `-`), type 0, mode 0644; ustar headers as Python 3.15's `tarfile` (PAX format, plain ustar headers: magic `ustar\0` `00`, uid/gid `0000000\0`, empty uname/gname, devmajor/devminor 8 NULs, `%0*o\0` numbers, checksum `%06o\0 `), data padded to 512, two zero blocks, the whole padded to 10,240. Python 3.15 links zlib-ng, so the gzip bytes cannot match: tests compare the decompressed tar (times aside).
- **Flags.** `wizard = setup_wizard or first_setup or factory_password` (airOS 8; `setup_wizard = not --no-setup-wizard`), `setup_pending = wizard and first_setup`, `factory_password = wizard and factory_password and not first_setup`, `emerg_reason` from `--emergency` (else −1, kept across reboot, reset and flash), `fw_check_error` for `offline`, else `fw_available`.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- for `sim-data`: fmt, clippy `--all-targets -D warnings`, `cargo test --locked`, `build`, `diff`, then `XDG_DATA_HOME=/var/tmp/airos-tui-story7/xdg rust-anything gate rust/units/sim-data` -- `Gate passed.`, `size` within its budget
- `unshare -rn sh -c 'ip link set lo up && <the update-check test binary>'` -- passes
- `cargo build -p airos-tui --locked`; then `AIROS_SIM=rust python3 tests/e2e/e2e.py maintenance firmware fwcheck firstsetup emergency v8 power network access system advnet wireless date vlan signals graphs` -- no failure
- `python3 -u tests/run.py --e2e` once at the end, tree untouched while it runs -- 0 FAIL
- CI after the push -- `rust` and `suites` green on both architectures
