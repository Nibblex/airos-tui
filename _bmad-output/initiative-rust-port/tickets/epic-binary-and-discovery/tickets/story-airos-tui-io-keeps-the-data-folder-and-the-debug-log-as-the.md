---
id: 5
type: story
title: "airos-tui-io keeps the Data folder and the debug log as the Python does"
parent: epic-binary-and-discovery
covers: [E02-REQ-26, E02-REQ-27, E02-REQ-28, E02-REQ-29, E02-REQ-30, E02-REQ-31]
invariants: [INV-3, INV-4, INV-5, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, airos_tui/core/debuglog.py, airos_tui/core/errors.py, airos_tui/cli.py, airos_tui/screens/app.py, docs/design.md]
after: [2]
refined: true
hitl: false
risk: medium
---

# airos-tui-io keeps the Data folder and the debug log as the Python does

## Description

The Rust version keeps its files where the Python keeps them, with the same formats and only for their user, so whoever changes version finds the same recent devices. `airos-tui-io` starts here, with what stories 6 to 8 and every later epic use: the Data folder, the debug log, the panic report, the error type, the clock and the stop flag.

## Requirements

- **E02-REQ-28 — Private files:** `airos-tui-io` shall create the Data folder and the backups folder with mode 0700, and its private files with mode 0600 (INV-4).
- **E02-REQ-28.1 — A file already there:** WHEN it opens a private file to write and it has another mode, `airos-tui-io` shall set it to 0600.
- **E02-REQ-29 — Same files:** `airos-tui-io` shall read and write `recent.json` in the Python's format (INV-5).
- **E02-REQ-29.1 — Not readable:** IF `recent.json` cannot be read or holds no list, THEN `airos-tui-io` shall give an empty list.
- **E02-REQ-29.2 — A bad entry:** IF an entry of `recent.json` is not valid, THEN `airos-tui-io` shall leave out only that entry.
- **E02-REQ-29.3 — What it keeps:** `airos-tui-io` shall write to `recent.json` ten devices at most, each address once, the newest first and none with a password.
- **E02-REQ-30 — Debug log:** WHILE debugging is on, `airos-tui-io` shall write each exchange that it is given to `debug.log` through `core-debuglog`'s redaction (INV-4).
- **E02-REQ-30.1 — Its limit:** WHEN `debug.log` reaches 20 MB, `airos-tui-io` shall write that the rest is not saved, and stop writing.
- **E02-REQ-30.2 — A full disk:** IF `debug.log` cannot be written, THEN `airos-tui-io` shall go on as without `--debug`.
- **E02-REQ-30.4 — One at a time:** WHILE several threads write to `debug.log`, `airos-tui-io` shall keep each entry whole.
- **E02-REQ-31 — Panic report:** IF the program panics, THEN its panic hook shall write `last-error.txt` in the Data folder.
- **E02-REQ-26 — One error type:** `airos-tui-io` shall turn each `Err` text of a unit into the variant that C10 gives its class.
- **E02-REQ-26.1 — An unknown class:** IF C10 does not name the class, THEN `airos-tui-io` shall return a bug that names it.
- **E02-REQ-27 — Clock and stop flag:** `airos-tui-io` shall give discovery and the later epics the `Clock` and the stop flag of C11.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-5` (same data folder), `INV-7` (no `unsafe`, clippy).
- Must not change: what the units answer; the files' formats.
- Never: a test that opens the real Data folder: each one sets `XDG_DATA_HOME` to a folder of its own.
- Never: a unit's name that C15 does not list, used without adding it to C15 and `__all__` and gating that unit and its dependents again.
- Out: sending anything (stories 6 to 8); the screen of the recent devices (E03); writing a backup (E04).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-28 | A new Data folder with `umask 0`: the folder, `backups/`, `recent.json`, `debug.log` and `last-error.txt` | 0700 both folders, 0600 the three files | `cargo test` |
| E02-REQ-28.1 | A `debug.log` with mode 0644 | 0600 once opened | `cargo test` |
| E02-REQ-29, E02-REQ-29.3 | Twelve devices remembered, two of them the same address with another user, by each program; each file read by the other | The same bytes and the same ten devices; no password | Live test |
| E02-REQ-29.1, E02-REQ-29.2 | A cut file; a JSON object; a list with a number and an entry with no address among good ones | Empty; empty; the good ones, as the Python | Live test |
| E02-REQ-30 | A login form with a made-up password, an answer with a cookie, and an exchange that failed | The Python's text for the same exchanges but for the times, with `***` for both | Live test |
| E02-REQ-30.1, E02-REQ-30.2 | An exchange past 20 MB; a file that cannot take more | The closing line, then nothing; no error | `cargo test` |
| E02-REQ-30.4 | Eight threads that write at once | Every entry whole | `cargo test` |
| E02-REQ-31 | A process of the tests that panics | `last-error.txt` with the message and where it was | `cargo test` |
| E02-REQ-26, E02-REQ-26.1 | An `Err` text of each class of C10, and one of `KeyError` | Its variant; a bug that names `KeyError` | `cargo test` |
| E02-REQ-27 | A sleep of 600 s, and the flag set from another thread | The sleep ends | `cargo test` |

Verify: the Python program shows the recent devices that the Rust wrote, and the Rust reads the Python's; every file that the Rust creates in the Data folder is only for its user.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-26 to E02-REQ-31), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections AD-34, AD-44
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections errors (C10), clock_and_stop (C11)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-18, Consistency conventions
- design — docs/design.md, section The connection screen, first setup and the interface

## Notes

- C10's `Io` variant carries one of C8's errors: this story defines those names, and story 6 is the one that returns them.
- Decision: 2026-12-17 — `airos-tui-io` is two stories, this one and story 6. They fail for different reasons, and a single high-risk story of this size got a thin review in E01 (finding F26 of its retrospective).
