---
id: 14
type: story
title: "The Rust program searches as the Python 2.1.3 does"
parent: epic-binary-and-discovery
covers: [E02-REQ-82, E02-REQ-83, E02-REQ-84, E02-REQ-86, E02-REQ-87]
invariants: [INV-1, INV-2, INV-3, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/discovery.py, airos_tui/cli.py, docs/design.md]
after: [12, 13]
refined: true
hitl: false
risk: medium
---

# The Rust program searches as the Python 2.1.3 does

## Description

`rust-port` takes the Python 2.1.3, and the Rust `airos-tui` does the same in the three situations: a second network, no IPv4 address and a web that never ends its answer. The comparisons cover them from then on.

## Requirements

- **E02-REQ-82 — Every network:** The Rust `airos-tui` shall search every IPv4 network of each of this computer's interfaces, as E02-REQ-82.1 to E02-REQ-82.5 say.
- **E02-REQ-83 — No IPv4:** IF this computer has no IPv4 address outside 127.0.0.0/8, THEN the Rust `airos-tui` shall answer as story 13 says, its screen aside.
- **E02-REQ-84 — One slow web:** IF a request of the Rust active search is not answered whole 15 s after its connection opened, THEN it shall give that request up.
- **E02-REQ-84.2 — Only the search:** The `AirOS` client's requests shall keep their own time limits.
- **E02-REQ-86 — Both at once:** The push that brings 2.1.3 to `rust-port` shall bring the Rust's same behavior.
- **E02-REQ-86.1 — Gated again:** WHEN a unit's Python module or port changes, the builder shall record and gate again that unit and those that depend on it (INV-2).
- **E02-REQ-86.2 — Design amended:** The same change shall amend AD-41's rule on this computer's interfaces, and C8 with a limit for a whole exchange.
- **E02-REQ-87 — Compared:** `tests/compare_programs.py` shall compare both programs with no IPv4 address, and beside a web that never ends its answer.
- **E02-REQ-87.1 — Both checked:** The namespace suite shall check a second network with the Python and with the Rust program.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-2` (the units at the gate), `INV-3` (only namespaces and 127.0.0.0/8), `INV-7` (what the compiler checks), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (both languages).
- Must not change: what either program does with one address for each interface; the Python of 2.1.3.
- Out: a new 0.x release, which waits for the licenses (the retrospective's action 5); the screens' side of E02-REQ-83.2, which E03 ports with its discovery screen.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-82, E02-REQ-87.1 | Story 13's cases of networks, with each program | The same checks pass | `tests/test_neighbors_netns.py`, CI |
| E02-REQ-83, E02-REQ-87 | No address: the table and `--json`, in English and Spanish, `localhost`, and a target that is not valid | Equal outputs and exit codes | `tests/compare_programs.py`, CI |
| E02-REQ-83 | No address, with a CDP announcement | The message, and the antenna that announced itself | `tests/test_neighbors_netns.py`, CI |
| E02-REQ-83 | Interfaces that cannot be read | It searches, with no message | `cargo test` |
| E02-REQ-84, E02-REQ-87 | A web that sends one byte every 2 s beside an antenna | Equal lists; both end by themselves | `tests/compare_programs.py`, CI |
| E02-REQ-84.2 | An `AirOS` request whose answer takes 16 s, with no read over 8 s | Answered whole | `cargo test` |
| E02-REQ-86 | The Python's version on `rust-port`; the files of the push | 2.1.3; both programs and the recorded cases | Review |
| E02-REQ-86.1 | `rust/audit.jsonl`; CI's `diff` | A passing gate of this story for each of those units, in dependency order; green | CLI, CI |
| E02-REQ-86.2 | AD-41 in the epic's architecture; C8 in its contract | Every IPv4 address of each interface; a limit for the whole exchange, which only the active search gives | Review |
| E02-REQ-87 | The published 0.1.0, after a `touch`, in the Rust program's place | `compare_programs.py` exits with 1 in both situations, and the namespace suite fails in the second network | CLI, once |

Verify: in a namespace with two networks on one interface, both programs list the antenna of the second one, and the namespace suite and both comparisons are green in CI.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-82 to E02-REQ-84, E02-REQ-86, E02-REQ-87), Notes
- what both programs do — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-the-python-2-1-3-searches-every-network-of-this-computer.md, section Requirements
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, section AD-41
- port rules — rust/RULES.md, Gated again and Catalog

## Notes

- A new version of the Python changes the User-Agent too, so `device-client` is recorded again beside `device-discovery` (finding F37).
- On `main` the version is in `airos_tui/__init__.py`; here it goes in `core/version.py`, as the comment of that `__init__.py` says.
- The namespaces of `compare_programs.py` have only 127.0.0.0/8, so every general search there now gives the message.
- Today the Rust gives the same empty list for no address and for interfaces that it could not read: E02-REQ-83.5 needs them told apart.
- The `touch` is because `tests/_binary.py` refuses, with 2, a program older than its sources.
- With musl, the list of addresses may come in another way than with glibc: story 11's static build runs the tests of the interfaces.
- The gates are long runs: one at a time, with the charger on.
- From story 13 (2.1.3, d18346a): besides the three situations, 2.1.3 changes query_plan (overlapping networks on one interface), _plain's set of characters and the lines that debug_request writes, so the units device-discovery and core-debuglog, with those that depend on them, are recorded and gated again. docs/design.md's sentence on _plain still lacks its new characters. The suite of the situations is tests/test_networks_netns.py.
