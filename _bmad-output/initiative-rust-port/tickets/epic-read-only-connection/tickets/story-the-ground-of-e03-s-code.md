---
id: 1
type: story
title: "The ground of E03's code"
parent: epic-read-only-connection
covers: [E03-REQ-01, E03-REQ-02, E03-REQ-03, E03-REQ-04, E03-REQ-05, E03-REQ-06, E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-10, E03-REQ-11, E03-REQ-12, E03-REQ-13, E03-REQ-14]
invariants: [INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/airos-tui/tests/modules.rs, tests/test_layers.py, rust/RULES.md, rust/clippy.toml, rust/crates/airos-tui-io/src/active.rs, rust/crates/airos-tui-io/src/discovery.rs, rust/crates/airos-tui-io/src/neighbors.rs, rust/crates/airos-tui-io/src/clock.rs, rust/airos-tui/src/interrupt.rs]
after: ['2.14']
refined: true
hitl: false
risk: medium
---

# The ground of E03's code

## Description

E03's later stories add a crate, subfolders and screens, and port eleven modules. This story puts the rules of order and the eleven `__all__` in place, and readies the three searches for the interface, with no change to what `airos-tui --discover` does.

## Requirements

The rules of order (AD-47):

- **E03-REQ-01 — Circles:** IF the modules of a workspace crate import each other in a circle, its root included, THEN `modules.rs` shall fail and name the circle.
- **E03-REQ-01.1 — 600 lines:** IF a file of `src/` in `airos-tui`, `airos-tui-io` or `airos-tui-flows` has more than 600 lines, THEN `modules.rs` shall fail and name it.
- **E03-REQ-01.2 — A crate still to come:** WHILE `rust/crates/airos-tui-flows/` does not exist, `modules.rs` shall check the other two crates and pass.
- **E03-REQ-02 — Modules in subfolders:** `modules.rs` shall name each module of `src/` by its file's path, with `mod.rs` as its folder's module.
- **E03-REQ-02.1 — The parent:** `modules.rs` shall read `super::` in a module as that module's parent.
- **E03-REQ-02.2 — Binaries apart:** `modules.rs` shall keep refusing a binary that declares modules.
- **E03-REQ-03 — Long functions:** Clippy shall deny `too_many_lines` in the roots of `airos-tui` and `airos-tui-io`.
- **E03-REQ-04 — The simulator apart:** `modules.rs` shall check `airos-tui-sim` for circles only, as E01-REQ-64 asks.
- **E03-REQ-05 — A file at the limit:** IF this story brings a file of `src/` past 600 lines, THEN its builder shall divide that file by what it does.
- **E03-REQ-05.1 — The rules written:** `rust/RULES.md` shall state AD-47's rules for the three crates and for the simulator.
- **E03-REQ-06 — No client in `ui/`:** IF a module under `airos-tui/src/ui/` uses `airos_tui_io::airos`, `airos_tui_io::http` or `DeviceLimits`, THEN `modules.rs` shall fail and name it.

Where a helper of Python goes (AD-48):

- **E03-REQ-07 — The order:** `rust/RULES.md` shall give AD-48's four places for a helper of Python, in AD-48's order, and `fmt_g`'s place.
- **E03-REQ-08 — No place left:** `rust/RULES.md` shall tell the builder to stop and ask for a signed `[[size]]` decision when none of the four serves.
- **E03-REQ-09 — Helpers compared:** `rust/RULES.md` shall ask for a test that compares each ported helper with CPython, in its unit's tests.

The public names of the eleven modules (C15):

- **E03-REQ-10 — Public names:** Each of the eleven modules shall have one `__all__`, with its public names and the `_names` that C15 gives it.
- **E03-REQ-11 — Seam checked:** `tests/test_layers.py` shall check the eleven `unit_seam` lines of E03's `contract.yaml`.
- **E03-REQ-11.1 — One commit:** The builder shall take the `#` off the eleven lines in the commit that adds the eleven `__all__`.

The searches (AD-56, C11):

- **E03-REQ-12 — Clock in discovery:** `discovery::discover` shall take a `Clock`, and measure its time with that `Clock`.
- **E03-REQ-12.1 — Clock in listening:** `neighbors::listen_neighbors` shall take a `Clock`, and measure its time with that `Clock`.
- **E03-REQ-12.2 — The real clock:** `airos-tui --discover` shall give both searches `SystemClock`.
- **E03-REQ-13 — Progress:** `active::scan` shall call a given function with the addresses asked, of how many, and whether it is the second round.
- **E03-REQ-13.1 — When:** `active::scan` shall call that function at the start of each round with zero asked, and after each address, as the Python's `progress`.
- **E03-REQ-14 — One stop per search:** Each search of `airos-tui-io` shall end on the `Stop` that its caller gives it.
- **E03-REQ-14.1 — Ctrl+C for the command line only:** Only `airos-tui --discover` and `--active-scan` shall call `stop_at_ctrl_c`.

## Invariants & Boundaries

- Binding invariants: `INV-3` (only 127.0.0.0/8, in namespaces), `INV-7` (what the compiler checks).
- Must not change: what `airos-tui --discover` and `--active-scan` print, send and exit with; what the Python program does; the units of E02 and their recordings (none imports the eleven modules); the simulator.
- Out: `airos-tui-flows` and its clippy root (story 8); the interface's searches, their progress on screen and `NO_IPV4` there (story 12); porting any of the eleven modules (stories 3 to 6).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-01, E03-REQ-02 to E03-REQ-02.1 | A copy of `airos-tui-io` with `airos/mod.rs` and `airos/login.rs`, one importing the other through `super::` and back | Fails and names `airos/login` and `airos` in the circle | `cargo test` (planted copy) |
| E03-REQ-01.1 | A copy with a file of 601 lines in `airos-tui-io`'s `src/`; one with 600 | Fails and names that file; passes | `cargo test` (planted copy) |
| E03-REQ-01.2, E03-REQ-04 | Today's workspace, with no `airos-tui-flows` and the simulator's files over 600 lines | Passes | `cargo test` |
| E03-REQ-02.2 | A copy with a binary that declares a module | Fails, as today | `cargo test` |
| E03-REQ-03 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes; `too_many_lines` is denied in both roots | CLI, CI |
| E03-REQ-06 | Copies of `airos-tui` with a `ui/` module using each of the three names | Each fails and names the module | `cargo test` (planted copy) |
| E03-REQ-05.1, E03-REQ-07 to E03-REQ-09 | `rust/RULES.md` | AD-47's and AD-48's rules are there | Review |
| E03-REQ-10, E03-REQ-11, E03-REQ-11.1 | `python3 tests/test_layers.py`; a copy of a module with a name left out of its `__all__` | Passes, with eleven more modules checked; fails and names it | CLI |
| E03-REQ-12, E03-REQ-12.1 | Both searches given 5 s and a test `Clock` | Each ends in less than 1 s of real time | `cargo test` |
| E03-REQ-13, E03-REQ-13.1 | The active search on four addresses of 127.0.0.0/8, two that never answer | `(0, 4, false)`, four calls up to `(4, 4, false)`, then `(0, 2, true)` up to `(2, 2, true)` | `cargo test` |
| E03-REQ-14 | Two searches in one process, one after the other, each with its own `Stop` | Each ends when its own `Stop` is set; the second still runs after the first stopped | `cargo test` |
| E03-REQ-14.1 | `grep stop_at_ctrl_c` in `rust/` | Only the command line's search and its test | Review |
| Must not change | `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/test_neighbors_netns.py`, `tests/test_networks_netns.py` with the Rust program | Exit 0 | CLI, CI |

Verify: `modules.rs` fails on a planted circle through a subfolder, a file of 601 lines and a `ui/` module that uses the client; `test_layers.py` checks the eleven new `__all__`; `compare_programs.py` finds no change in `--discover`.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-01 to E03-REQ-14), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, AD-47, AD-48, AD-56, Codebase grounding (What waits in the Rust code)
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, searches (C11), unit_seam (C15)
- port rules — rust/RULES.md, Product crates, What gate does not see

## Notes

- Decision: 2026-12-20 (the maintainer) — `modules.rs` names AD-47's three crates now, so that `airos-tui-flows` falls under its rules when story 8 creates it, with no change to the test.
- None of E02's units imports the eleven modules, and no module of the program imports with `*`: an `__all__` changes no recording and no import.
- The Python's `progress`, in `active_scan`, takes `(done, total, again)` and is called from the calling thread.
