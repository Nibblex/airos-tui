---
id: 3
type: story
title: "device-templates, device-firmware and device-system pass gate"
parent: epic-read-only-connection
covers: [E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-21, E03-REQ-26, E03-REQ-27]
invariants: [INV-2, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/templates.py, airos_tui/device/firmware.py, airos_tui/device/system.py, airos_tui/device/netmode.py, airos_tui/device/advnet.py]
after: [1]
refined: true
hitl: false
risk: medium
---

# device-templates, device-firmware and device-system pass gate

## Description

The templates of the network modes, the firmware's version rules and the System page's model pass gate, with the firmware's I/O left in Python. Stories 4 and 5 build on these units. `templates.py` is only data, which `bridge` refuses, so the Python first gives that data through two functions.

## Requirements

The three units:

- **E03-REQ-15 — Gated units:** Each of `device-templates`, `device-firmware` and `device-system` shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E03-REQ-15.1 — Templates by function:** `templates.py` shall give a web's sections, and the template of one of its modes, through two public functions.
- **E03-REQ-15.2 — Functions used:** `netmode.py` and `advnet.py` shall read the sections and the templates only through those two functions.
- **E03-REQ-15.3 — Every template:** The recording of `device-templates` shall hold the sections of both webs and their eight templates.
- **E03-REQ-15.4 — Every line:** The recordings of `device-firmware` and `device-system` shall run every line of the exports that cross, but those that the plan explains.
- **E03-REQ-16 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E03-REQ-26 — No I/O in a unit:** The Rust port of each of the three units shall open no socket, file or process.

The recordings:

- **E03-REQ-17 — Configurations recorded:** The recordings of `device-firmware` and `device-system` shall hold their configurations from a `domain`, never from `--from-tests`.
- **E03-REQ-17.1 — Right answers:** Those recordings shall hold, for each export that takes a `Config`, an answer that only a key of that configuration gives.
- **E03-REQ-17.2 — Something left to try:** The `domain` of each unit shall leave out some values of its parameters, for gate's held-out step.
- **E03-REQ-17.3 — Made up:** The recordings shall hold only made-up names, MAC addresses, passwords and configurations (INV-4).
- **E03-REQ-17.4 — Texts compared:** The builder shall record the three units with `--messages` (AD-5).
- **E03-REQ-26.1 — A scratch Data folder:** The builder shall record the three units with `XDG_DATA_HOME` in a scratch folder (AD-8).
- **E03-REQ-26.2 — Recorded apart:** The builder shall record `device-firmware` with `--sandbox` (AD-8).

What gate does not see:

- **E03-REQ-19 — What the bridge drops:** The plan shall list every name of the three modules that `bridge` left out.
- **E03-REQ-19.1 — Constants compared:** A live test shall compare each of the 25 public constants of `system.py` with the port's.
- **E03-REQ-21 — Firmware's I/O:** The eight functions that C15's `stays_in_python` gives `device-firmware` shall stay in Python.
- **E03-REQ-27 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.

The helpers of Python (AD-48):

- **E03-REQ-07 — Where a helper goes:** The builder shall put each helper of Python in the first place of AD-48's order that serves.
- **E03-REQ-08 — No place left:** IF none of AD-48's four places serves, THEN the builder shall stop and ask the maintainer to sign a `[[size]]` decision.
- **E03-REQ-09 — Helpers compared:** Each helper of Python that this story ports shall have a test in its unit that compares it with CPython.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-7` (what the compiler checks).
- Must not change: what any Python function answers; what the Python program sends, saves and shows; the text of the templates; the recordings of the units already gated.
- Out: `netmode.py`'s own unit (story 4); the eight functions of `firmware.py` that stay in Python, and the constants that only they and the firmware screens use (E08); the System page's screens (E07); a call to these units from `airos-tui`.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-15 | `rust/audit.jsonl` | The three gates passed | Review |
| E03-REQ-15.1 | Both functions with a web or a mode that does not exist | `KeyError` with that text, in both languages | Gate |
| E03-REQ-15.2 | `NETMODE_SECTIONS` and `NETMODE_TEMPLATES` searched in `airos_tui/` | Used only in `templates.py`; a docstring of `netmode.py` names the first | Review |
| E03-REQ-15.2, Must not change | `tests/test_netmode.py`, `tests/test_advnet.py`, `tests/test_layers.py`, `tests/run.py --e2e` | Pass, the first two with no change in them | CLI, CI |
| E03-REQ-15.3 | The recorded cases of `device-templates` | Two section lists and eight different templates | `cargo test` |
| E03-REQ-15.4 | The lines that `record` says it ran; for `device-firmware`, `record` again in a scratch copy, in `unshare -rn` and without `--sandbox`, which hides them | All those of the exports that cross, or the rest explained one by one in the plan | Review |
| E03-REQ-15.4 | Each error code of a rejected firmware, `None` and an unknown one; versions on both sides of the 30/60 MHz support | The Python's texts and answers | Gate |
| E03-REQ-15.4 | Passwords with an emoji, a character three times in a row, a line separator (U+2028); `02/29/2023`, `1/2/2026`, `2026-01-02` | The Python's verdicts and dates | Gate |
| E03-REQ-15.4 | A backup of the web, one of airos-tui with `-` as a password, and a text that is neither | `web`; `airos-tui`; none | Gate |
| E03-REQ-16 | The `size` lines | At most 3 times the module's lines plus 50 | Gate |
| E03-REQ-17, E03-REQ-17.1 | The recorded cases of the ten exports that take a `Config`: among them an administrator other than `ubnt`, a time zone other than UTC, `update.check.status=disabled` | No `$object`; each of the ten has an answer other than its default | `cargo test` |
| E03-REQ-17.2 | gate's held-out step | It tries inputs that the recording does not have, and passes | Gate |
| E03-REQ-17.3 | The three `domain` scripts | Every value is made up | Review |
| E03-REQ-17.4 | `rust-anything.json` or the recording of each unit | It compares the texts of the errors | Review |
| E03-REQ-26.1, E03-REQ-26.2 | The real Data folder before and after recording; the commands in the plan | Untouched; `--sandbox` in `device-firmware`'s | CLI, Review |
| E03-REQ-19, E03-REQ-21 | The modules' names beside each `rust-anything.json` | Exports plus the plan's list make each whole module; the eight are not exports | Review |
| E03-REQ-19.1 | The 25 constants, `TIME_ZONES`, `DEVICE_SWITCHES` and `LOCATION_FIELDS` among them; `PART_RE` and `USERNAME_RE` on texts that match and that do not | Equal to the Python's, in its order; both patterns match the same texts | Live test |
| E03-REQ-26 | `src/port.rs` and `src/port/` of the three units | Nothing opens a socket, a file or a process | Review |
| E03-REQ-27 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E03-REQ-07 to E03-REQ-09 | The plan's list of new helpers | Each has its place in AD-48's order and its test against CPython | Review |

Verify: `sh rust/unit.sh <unit> build diff gate` passes on the three units; the eight functions of C15's `stays_in_python` are still only the Python's; and `python3 -u tests/run.py --e2e` finds no change in the Python program.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-21, E03-REQ-26, E03-REQ-27), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Codebase grounding (The eleven units), AD-48
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, section unit_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- port rules — rust/RULES.md, Helpers of Python, Configurations in recordings, What gate does not see

## Notes

- Decision: 2026-12-22 (the maintainer) — `templates.py` gets two functions, which `netmode.py` and `advnet.py` use. In a trial on a throwaway copy, the unit passed gate with them: 415 lines of Rust.
- Decision: 2026-12-22 (the maintainer) — No unit of this story records with `--pin-clock`: `plan_date` reads only the date that it is given (the epic's Notes).
- Decision: 2026-12-22 (the maintainer) — The 25 public constants of `system.py` are ported now. The nine of `firmware.py` (`FW_DIR`, `FW_MAX`, `UPGRADE_TIME`…) wait for E08, with what uses them, and the plan lists them as left out.
- `bridge --keep` takes only exports: `_http`, `_fetch`, `_logged` and `_reason` stay in Python by themselves, and naming one is an error.
- A date crosses the bridge as `{"$date": "2024-02-29"}` and a tuple as `{"$tuple": […]}`.
- No unit gated before this story was recorded from the five Python modules in `context`, so changing them gates none of them again.
