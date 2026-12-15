---
id: 17
type: story
title: "A battery says which simulator it proved"
parent: epic-simulator-in-rust
covers: [E01-REQ-58, E01-REQ-59, E01-REQ-60]
okrs: []
invariants: [INV-1]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, tests/_common.py, tests/run.py, tests/sim_rust.py]
after: [12]
refined: true
hitl: false
risk: medium
---

# A battery says which simulator it proved

## Description

A battery that ran on the wrong simulator stops looking like proof. `tests/run.py` says which simulator it used and what it skipped, a suite fails when it gets the wrong one or when its simulator died, and the stand-in module refuses what it cannot carry.

## Requirements

- **E01-REQ-58 — The simulator named:** `tests/run.py` shall print the simulator it runs against before the first suite.
- **E01-REQ-58.1 — Skips counted:** `tests/run.py` shall print the number of skipped cases in its total.
- **E01-REQ-58.2 — Skips expected:** IF a full battery with `AIROS_SIM=rust` does not skip exactly the six skippable cases of `PYTHON_SIM_ONLY`, THEN `tests/run.py` shall fail.
- **E01-REQ-58.3 — QEMU suites:** `tests/run.py` shall count a QEMU suite that skips itself apart from those cases.
- **E01-REQ-59 — Wrong simulator:** IF `AIROS_SIM=rust` and a suite runs the Python simulator's `make_server` or `main` outside `PYTHON_SIM_ONLY`, THEN that suite shall fail.
- **E01-REQ-59.1 — The binary named:** `tests/_common.py` shall resolve a relative `AIROS_SIM_BIN` from the current folder, never from `PATH`.
- **E01-REQ-59.2 — A simulator that died:** IF a Rust simulator ended by itself during a suite, THEN that suite shall fail.
- **E01-REQ-60 — Copies refused:** IF a suite writes inside a session, THEN `tests/sim_rust.py` shall raise an error.
- **E01-REQ-60.1 — Tables refused:** IF a suite changes a simulator table that the shim does not carry, THEN `tests/sim_rust.py` shall raise an error at the next start.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the suites keep checking the simulator's state).
- Must not change: what each suite asserts; what a battery on the Python simulator checks; the binary and its control API.
- Out: the comparison of both simulators (story 14).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-58, E01-REQ-58.1 | Batteries with and without `AIROS_SIM=rust` | The simulator and its binary named; six skipped, and none | Battery |
| E01-REQ-58.2, E01-REQ-58.3 | One more case skipped by hand; CI, where the three QEMU suites skip themselves | Failure; the job green, with those three counted apart | Script, CI |
| E01-REQ-59 | `suite()` made to return the Python simulator with `AIROS_SIM=rust` | Every suite that calls `make_server` or `main` fails | Script |
| E01-REQ-59.1 | `AIROS_SIM_BIN=airos-tui-simulator` in the binary's folder, with another one on `PATH` | The folder's one runs | Script |
| E01-REQ-59.2 | A simulator killed inside a suite, after its last request | The suite fails and `run.py` says so | Script |
| E01-REQ-60, E01-REQ-60.1 | `sessions[sid]["csrf"] = "x"`; a changed `PPPOE_SESSION`; a changed `BOARD` | An error at that line; an error at the start; the binary gets it | `tests/` |

Verify: `AIROS_SIM=rust python3 -u tests/run.py` names the Rust simulator and its six skipped cases; with `tests/_common.py` made to return the Python simulator, it fails.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-58 to E01-REQ-60), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, section Findings (F6, F7, F18)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections control_api (C3), suites_switch (C4)
- decision — docs/decisions/adr-suites-drive-the-rust-simulator.md

## Notes

- It changes only `tests/`, so it can be built beside story 14 or 15, in a worktree of its own and with one battery at a time.
