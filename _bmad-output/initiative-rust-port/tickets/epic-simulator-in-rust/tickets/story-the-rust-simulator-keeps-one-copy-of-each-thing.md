---
id: 15
type: story
title: "The Rust simulator keeps one copy of each thing"
parent: epic-simulator-in-rust
covers: [E01-REQ-62, E01-REQ-63, E01-REQ-64, E01-REQ-65, E01-REQ-66, E01-REQ-70]
okrs: []
invariants: [INV-1, INV-2, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, rust/RULES.md, docs/decisions/adr-simulator-argparse-clone.md]
after: [14]
refined: true
hitl: false
risk: medium
---

# The Rust simulator keeps one copy of each thing

## Description

Whoever changes the simulator next finds each thing in one place. `airos-tui-sim` grew in seven stories by separate sessions, and this one puts it in order without changing what it does.

## Requirements

- **E01-REQ-62 — Same behavior:** Story 15's builder shall change no answer, journal line or recorded case of `airos-tui-simulator`.
- **E01-REQ-62.1 — Same tests:** Story 15's builder shall change no expected value in `airos-tui-sim`'s tests, except the messages of E01-REQ-66.
- **E01-REQ-63 — One integer:** `airos-tui-sim` shall have one type for a Python integer of any size.
- **E01-REQ-63.1 — One copy:** `airos-tui-sim` shall define each helper once.
- **E01-REQ-64 — No cycles:** The modules of `airos-tui-sim` shall import each other without a cycle.
- **E01-REQ-64.1 — Device and command line:** The device and the two webs shall import nothing from the command line's modules.
- **E01-REQ-65 — File size:** Except for `http.rs` and `argparse.rs`, no file under `airos-tui-sim`'s `src/` shall exceed 900 lines.
- **E01-REQ-66 — Announcements:** IF an announcement fails, THEN the message shall say that an announcement failed, in both languages.
- **E01-REQ-66.1 — Password file:** IF the shared password file cannot be opened, THEN the message shall say that it could not be opened, in both languages.
- **E01-REQ-66.2 — Gate again:** WHEN `core-i18n`'s `es.json` changes, `rust-anything gate` shall pass on `core-i18n` again.
- **E01-REQ-66.3 (INV-7) — Lints:** The code this story changes shall pass the spine's Lints convention.
- **E01-REQ-70 — Names, not lines:** The comments of `airos-tui-sim` shall name the Python function they mirror, not its line.
- **E01-REQ-70.1 — Stale comments:** The comments of `airos-tui-sim` and `rust/Cargo.toml` that finding F13 names shall describe the code as it is.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the simulator stays faithful), `INV-2` (`core-i18n` at the gate), `INV-7` (what the compiler checks), `INV-9` (both languages).
- Must not change: the units' code, except `core-i18n`'s `es.json`; the Python simulator; the contract; the public names that the tests use, unless the tests only follow the move.
- Out: less Python-fidelity code (the argparse clone, the HTTP readers), which C1 and INV-1 require until E09; helpers for E02's units (its architecture decides).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-62 | Story 14's comparison; the journals of the same seeds before and after, without C2's ignored fields; the recording; both batteries | No difference; equal journals; 402 of 402; 0 FAIL | Script, CLI, battery |
| E01-REQ-62.1 | `git diff` of `airos-tui-sim`'s tests and goldens | No expected value changed but the two messages | Review |
| E01-REQ-63, E01-REQ-63.1 | The duplicates that finding F10 names, hex in the device's own code included | One definition of each | Review, `grep` |
| E01-REQ-64, E01-REQ-64.1 | Every `crate::` and `super::` path of each module | No cycle; none from the command line in the device or the webs | Script |
| E01-REQ-65 | `find rust/crates/airos-tui-sim/src -name '*.rs' \| xargs wc -l` | At most 900 but for the two | CLI |
| E01-REQ-66 to E01-REQ-66.2 | A failed announcement; a missing password file, with `--lang en` and `es`; `core-i18n`'s gate | Its own message in each language; `Gate passed.` | `cargo test`, gate |
| E01-REQ-66.3 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |
| E01-REQ-70, E01-REQ-70.1 | `grep` for `.py:` and a number in the crate; the comments of `rust/Cargo.toml` and `tests/maintenance.rs` | Nothing; each true | CLI, review |

Verify: the comparison, the recording, the goldens and both batteries pass with no expected value changed; no file but `http.rs` and `argparse.rs` is over 900 lines.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-62 to E01-REQ-66, E01-REQ-70), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, section Findings (F9 to F14)
- port rules — rust/RULES.md
- decision — docs/decisions/adr-simulator-argparse-clone.md

## Notes

- The seams are measured in the retrospective (F9): Python's integers, life cycle, backups and firmware, first setup, addresses, the status page, discovery. How to cut them is the builder's.
- Decision: 2026-12-15 — 900 lines is this story's limit and not a rule for later crates; the next largest file today is `web8.rs`, with 807.
- The six `.ok()` regexes that F13 names stay: `unwrap` is denied, and a unit test checks that each one compiles.
- From story 14's review (2026-12-16): nothing compares the Rust's default of --announce-every with the Python's, because no device state shows it. When this story opens src/cli.rs, a unit test there can compare every parsed default with tests/golden/cli.json's "defaults".
