---
id: 13
type: story
title: "The journal tells what happened, in order"
parent: epic-simulator-in-rust
covers: [E01-REQ-37, E01-REQ-50, E01-REQ-51, E01-REQ-52, E01-REQ-53, E01-REQ-54, E01-REQ-55]
okrs: []
invariants: [INV-1, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, airos_simulator/server.py, airos_simulator/cfgfile.py, airos_simulator/device.py]
after: [12]
refined: true
hitl: false
risk: medium
---

# The journal tells what happened, in order

## Description

The journal becomes something the next epics can compare: what one client did is listed in the order it did it, a failed start never damages it, and each request with no answer says why. The same story corrects what the simulator reads and shares differently from the Python: multipart bodies, the shared passwords, and values that the control API should refuse or take.

## Requirements

- **E01-REQ-50 — Requests in order:** WHEN a client sends a request after it has read the previous answer, `airos-tui-simulator` shall journal both in that order.
- **E01-REQ-50.1 — Refused heads in order:** WHEN a client sends a request after a refused head's answer, `airos-tui-simulator` shall journal the refused head first.
- **E01-REQ-50.2 — Datagrams in order:** WHEN a client sends a request after the reply to its datagram, `airos-tui-simulator` shall journal the datagram first.
- **E01-REQ-51 — Failed start:** IF `airos-tui-simulator` cannot start, THEN it shall leave an existing journal file unchanged.
- **E01-REQ-51.1 — Emptied meanwhile:** WHEN another process empties the journal file, `airos-tui-simulator` shall write its next line at the file's start.
- **E01-REQ-52 — Causes:** `airos-tui-simulator` shall write in each unanswered HTTP entry one cause: restarting, moved or failed.
- **E01-REQ-52.1 — In the contract:** C2 shall define the journal's order, when its file is emptied, each cause, a refused head's entry and a failed datagram's.
- **E01-REQ-52.2 — Head cut short:** IF a connection breaks inside a request head, THEN `airos-tui-simulator` shall write the message of a failed request on standard error.
- **E01-REQ-53 — Multipart names:** `airos-tui-simulator` shall read a part's name and file name as UTF-8, as the Python simulator does.
- **E01-REQ-53.1 — Multipart boundary:** `airos-tui-simulator` shall read an unquoted boundary, and one whose quote never closes, as the Python simulator does.
- **E01-REQ-54 — Last password:** WHEN the shared password file gives a hash two passwords, `airos-tui-simulator` shall use the last one.
- **E01-REQ-54.1 — No file:** IF the shared password file cannot be read, THEN `/apply.cgi` shall apply the whole backup, with a password that nobody knows.
- **E01-REQ-55 — Other version's session:** IF a control request writes a session of the other airOS version, THEN `airos-tui-simulator` shall answer 400.
- **E01-REQ-55.1 — Floats both ways:** The control API shall accept every float that its state answers, `Infinity` and `NaN` included.
- **E01-REQ-55.2 — Any boot time:** WHEN NTP is off, `airos-tui-simulator` shall answer `/status.cgi` for every `boot` at which the Python simulator answers.
- **E01-REQ-55.3 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the next epics compare journals), `INV-4` (a journal and the password file keep mode 0600), `INV-7` (what the compiler checks).
- Must not change: any answer to a request that the recording or the suites send; the meaning of C2's existing fields.
- Must not change: the Python simulator.
- Out: the script that compares journals (E02); the order of requests that two clients send at once.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-37, E01-REQ-50, E01-REQ-50.1 | A head refused with 400 or 505, or a `PUT`, then a request, 3,000 times, with the four cores busy | One line each, every pair in order | `cargo test` |
| E01-REQ-50.2 | A v1 query, then a request after its reply, 3,000 times, with the four cores busy | The datagram first in every pair | `cargo test` |
| E01-REQ-51 | A second start with the same `--journal` on the same port, and one whose `--discovery` port is taken | Exit 1; the first one's lines whole, and its next line valid JSON; the file's mode 0600 | `cargo test` |
| E01-REQ-51.1 | The file emptied between two requests | One line, valid JSON from its first byte | `cargo test` |
| E01-REQ-52, E01-REQ-52.1 | A request while restarting, one at an address it left, one whose handler fails, a refused head | The cause C2 gives each; the refused head's entry as C2 says | `cargo test`, review of C2 |
| E01-REQ-52.2 | A connection reset inside the head | "The request from {peer} failed: {error}" on standard error | `cargo test` |
| E01-REQ-53, E01-REQ-53.1 | `copia-ñ.cfg`; boundaries `a(b)c`, `a:b`, `"XX`, and a body cut at `a`, which is how Python reads the first two | The Python's names and files in each | Comparison with `python3 -I` |
| E01-REQ-54, E01-REQ-54.1 | A hash written twice; the file deleted before `/apply.cgi` | The last password logs in, also for a hash that this simulator made itself; the backup applied and nobody logs in | `cargo test` |
| E01-REQ-55 to E01-REQ-55.2 | An airOS 6 session on an airOS 8; `--restart inf` and `nan`, read and written back; `boot` at −1e300 on both versions | 400; accepted; an answer | `cargo test` |
| E01-REQ-55.3 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |

Verify: with the four cores busy, 3,000 pairs of a refused head and the request that follows it are journaled in order; a second start on the same port leaves the first one's journal whole; an upload named `copia-ñ.cfg` is journaled with that name.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-37, E01-REQ-50 to E01-REQ-55), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, section Findings (F1 to F5, F8)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections journal (C2), control_api (C3)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, section AD-12

## Notes

- Measured in the retrospective (2026-12-15): 6 of 1,500 pairs swapped with the cores busy, 0 of 3,000 idle. airos-tui tries HTTPS first at each connection without a scheme, so every such connection leaves a refused head.
- Decision: 2026-12-15 — C2 gains the cause as a new field and keeps `v` at 1, since nobody reads the journal yet; the builder amends it in this story, with the maintainer's yes at the plan's checkpoint, as C3 and C4 were in story 12.
