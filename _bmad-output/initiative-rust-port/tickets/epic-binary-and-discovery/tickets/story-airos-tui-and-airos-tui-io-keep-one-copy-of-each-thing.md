---
id: 12
type: story
title: "airos-tui and airos-tui-io keep one copy of each thing"
parent: epic-binary-and-discovery
covers: [E02-REQ-76, E02-REQ-77, E02-REQ-78, E02-REQ-79, E02-REQ-80, E02-REQ-81]
invariants: [INV-1, INV-2, INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, rust/RULES.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml]
after: [11]
refined: true
hitl: false
risk: medium
---

# airos-tui and airos-tui-io keep one copy of each thing

## Description

E03 adds screens and the client's first pages to code where each thing has one place. This story puts both crates and the units' test helpers in order, and changes nothing that the program does.

## Requirements

- **E02-REQ-76 — Same behavior:** Story 12's builder shall change no output, exit code, request, file or message of `airos-tui`.
- **E02-REQ-76.1 — Same tests:** Story 12's builder shall change no expected value in a test.
- **E02-REQ-77 — Short functions:** Except for the help's text, no function in the `src/` of `airos-tui` or `airos-tui-io` shall exceed 100 lines.
- **E02-REQ-78 — Apart from the search:** `airos-tui` shall keep its User-Agent, its stop at Ctrl+C and its error text outside the module of `--discover`.
- **E02-REQ-78.1 — Common base:** `airos-tui-io` shall keep this computer's interfaces, the resolver and the list of findings outside the module of Ubiquiti discovery.
- **E02-REQ-79 — No cycles:** IF the modules of a crate in `rust/`'s workspace import each other in a cycle, its root included, THEN CI shall fail.
- **E02-REQ-80 — One exchange:** `airos-tui-io` shall send a request and write its `debug.log` entry in one place.
- **E02-REQ-80.1 — One address:** `airos-tui-io` shall build the address of a web in one place, with each caller's rule on the default port and the zone.
- **E02-REQ-80.2 — The unit's filter:** `airos-tui` shall choose the airOS antennas with `device-discovery`'s own function.
- **E02-REQ-81 — One test helper:** Each test helper that findings F11 and F15 name shall have one copy.
- **E02-REQ-81.1 — Out of the product:** IF two crates use a test helper, THEN it shall be in a crate that no program links.
- **E02-REQ-81.2 — Gated again:** WHEN this story changes a unit's files, `rust-anything gate` shall pass on that unit and on each one that depends on it (INV-2).

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-2` (the units at the gate), `INV-3` (only 127.0.0.0/8, in namespaces), `INV-7` (what the compiler checks).
- Must not change: the port and the recorded cases of any unit; the contract's public names (C8 to C15); the Python program.
- Out: the 38-line helper of `sim-data` and `sim-frames`, which are E01's and would be gated again for it; the cycle inside `device-discovery`, which the retrospective accepts (F5); a limit of lines for each file, and where the client's pages go (the retrospective's action 1, Winston's); the `Clock` in the other two searches and a second search in one process (F7 and F8, E03's).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-76 | The builds of before and after in story 11's comparison: 200 searches and 200 command lines | No difference, exit 0 | CLI |
| E02-REQ-76 | `tests/compare_programs.py`, `tests/compare_journals.py`, the namespace suite | Exit 0 | CLI, CI |
| E02-REQ-76.1 | `git diff` of the tests | Moves only | Review |
| E02-REQ-77 | Clippy's `too_many_lines` on both crates' library and binaries | Passes, with one exception, the help | `cargo clippy`, CI |
| E02-REQ-78, E02-REQ-78.1 | What `airos-tui`'s `discover` and `airos-tui-io`'s `discovery` export | Their search, with its constants | Review |
| E02-REQ-79 | The workspace; a copy with a cycle between two modules, and one with the crate's root | Passes; fails and names the cycle | Battery or CI |
| E02-REQ-80 to E02-REQ-80.2 | The copies that findings F12, F13 and F14 name | One of each | Review, `grep` |
| E02-REQ-81, E02-REQ-81.1 | The copies that findings F11 and F15 name; `cargo tree -e normal` of both programs | One of each; without that crate | `grep`, CLI |
| E02-REQ-81.2 | `rust/audit.jsonl` | A passing gate of this story for each unit that changed and its dependents | CLI |

Verify: story 11's comparison finds no difference between the build of before and the one of after, and CI fails when a cycle is added.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-76 to E02-REQ-81), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, sections Code: size and order (F3 to F6), Code: the same thing written again (F11 to F15)
- port rules — rust/RULES.md, Gated again
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml (C8 to C11, C14)

## Notes

- Keep the build of before at the start, outside `rust/target`: the comparison needs it after the code has moved.
- Six program units have a copy of the helper, four of them identical; the other two differ in what one test needs.
- The four places that build a web's address differ on purpose: the list leaves out the default port, `debug.log` always shows it, and the client takes out the zone of an IPv6 address.
- Four test functions of `airos-tui-io` have more than 100 lines: they are tables of cases, and E02-REQ-77 leaves them.
- The gates are long runs: one at a time, with the charger on.
