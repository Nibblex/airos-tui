---
id: 11
type: story
title: "CI runs the whole proof of the Rust program"
parent: epic-binary-and-discovery
covers: [E02-REQ-66, E02-REQ-67, E02-REQ-68, E02-REQ-69, E02-REQ-70, E02-REQ-71, E02-REQ-72, E02-REQ-73, E02-REQ-74, E02-REQ-75]
invariants: [INV-1, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, _bmad-output/initiative-rust-port/research/random-searches.py, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, .github/workflows/tests.yml, .github/workflows/release-rust.yml, rust/RULES.md, docs/design.md, AGENTS.md]
after: [10]
refined: true
hitl: false
risk: medium
---

# CI runs the whole proof of the Rust program

## Description

CI runs the tests with the Python that the Rust program follows, compares both programs on random searches, and builds the static binaries before the day of a release. Stories 12 and 14 lean on it.

## Requirements

- **E02-REQ-66 — The followed Python:** CI's `rust` job shall run every `cargo test` and every unit's `diff` with Python 3.15.3.
- **E02-REQ-67 — No silent skip:** IF a Rust test leaves out a part because of the Python it finds, THEN CI's `rust` job shall fail.
- **E02-REQ-68 — Random searches:** IF the two programs differ in a random search or command line, THEN CI's `rust` job shall fail.
- **E02-REQ-68.1 — What it compares:** The random comparison shall compare the exit code, both outputs, the entries of `debug.log` and every request sent.
- **E02-REQ-68.2 — Same seeds:** CI shall use the same seeds at every push.
- **E02-REQ-68.3 — Told by seed:** IF a seed differs, THEN the random comparison shall exit with 1 and show the seed, its command line and both values.
- **E02-REQ-68.4 — Two Rust builds:** WHEN given two builds of the Rust program, the random comparison shall let pass none of the differences between the Python and the Rust.
- **E02-REQ-68.5 (INV-3) — Each one apart:** The random comparison shall run each seed in a network namespace of its own, with only 127.0.0.0/8.
- **E02-REQ-69 — Nothing proved:** IF the searches over HTTP, over HTTPS, by datagrams or by both together list no antenna, THEN the random comparison shall exit with 2.
- **E02-REQ-69.1 — Seen to fail:** The battery or CI shall see the random comparison fail with a program that differs.
- **E02-REQ-70 — HTTPS listed:** The random comparison shall compare what both programs list for antennas that answer over HTTPS.
- **E02-REQ-71 — Static build:** WHEN a push to `rust-port` changes anything in `rust/` but its documents, the release workflow shall build and check the static binaries.
- **E02-REQ-71.1 — No draft:** IF no `rust-v` tag started it, THEN the release workflow shall leave no draft.
- **E02-REQ-72 — A cut write:** `airos-tui-io`'s tests shall check the error of a request whose sending times out.
- **E02-REQ-72.1 — A cut body:** `airos-tui-io`'s tests shall check the error of a connection that is reset in the middle of a body.
- **E02-REQ-73 — Same limits:** `airos-tui-io`'s tests shall compare the active search's times, workers and pace with the Python module's constants.
- **E02-REQ-74 — Panic hook:** IF `airos-tui` starts without its panic hook, THEN a test shall fail.
- **E02-REQ-75 — Differences listed:** `docs/design.md` shall list every difference of the command line that the random comparison lets pass.
- **E02-REQ-75.1 — Nothing else passes:** Beyond times, uptimes, the Data folder's path and the version, the random comparison shall let pass only what `docs/design.md` lists.
- **E02-REQ-75.2 — For whoever builds:** AGENTS.md shall name the random comparison among the checks that CI's `rust` job runs.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (only 127.0.0.0/8, in namespaces), `INV-4` (the test certificate is made at each run), `INV-7` (what the compiler checks).
- Must not change: what either program prints, sends or writes; the port of any unit.
- Never: a new tolerance to make a seed pass. A real difference goes to the maintainer.
- Out: the three situations of stories 13 and 14, where both programs agree today and are wrong; licenses, advisories and the release's other points (the retrospective's action 5).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-66 | The `rust` job's log | Python 3.15.3 before the first `cargo test`, on both architectures | CI |
| E02-REQ-67 | The job's tests with another Python first in `PATH` | They fail, and name what they left out | CLI, once |
| E02-REQ-68, E02-REQ-68.1, E02-REQ-68.2, E02-REQ-70 | CI's seeds: webs over HTTP and HTTPS, datagrams, both together, command lines | No difference, exit 0; antennas listed over HTTPS | CI, CLI |
| E02-REQ-68.3, E02-REQ-69.1 | A program that differs in one seed | Exit 1, with the seed, its command line and both values | Battery, with a changed copy of the Python program in the Rust one's place |
| E02-REQ-68.4 | The published 0.1.0 and the debug build; a build with one error's text changed | Exit 0, with the version set aside; exit 1 | CLI |
| E02-REQ-68.5 | `ip -br addr` inside a seed's namespace | Only `lo` | Battery |
| E02-REQ-69 | The datagram searches with `--timeout 0`, and the Python program in both places | Exit 2, with the kind that listed nothing | Battery |
| E02-REQ-71, E02-REQ-71.1 | A push that changes `rust/Cargo.lock`; one that changes only a `.md` of `rust/` | The workflow builds and checks, with no draft; it does not run | CI |
| E02-REQ-72 | A request with a body of several MB, to a peer that stops reading | The error of no answer in time | `cargo test` |
| E02-REQ-72.1 | A web that resets in the middle of a body, beside an antenna | Its reason in `debug.log`, as `docs/design.md` says, and the antenna listed | `cargo test` |
| E02-REQ-73 | Python's `CONNECT_SECONDS`, `READ_SECONDS`, `ACTIVE_WORKERS` and `ACTIVE_RATE` | Equal | `cargo test` |
| E02-REQ-74 | The program with the call that installs its hook taken out | The test fails | CLI, once |
| E02-REQ-75, E02-REQ-75.1, E02-REQ-75.2 | The script's tolerances beside `docs/design.md`'s list; AGENTS.md | One for one; the script named | Review |

Verify: CI's `rust` job runs the random comparison green on both architectures with Python 3.15.3 from its first test, and the comparison fails with a program that differs.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-66 to E02-REQ-75), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, sections Proof (F25 to F29), Behavior (F22), Behavior verification
- the comparison as the retrospective ran it — _bmad-output/initiative-rust-port/research/random-searches.py
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections AD-42, AD-43, AD-45
- port rules — rust/RULES.md, Tests and What gate does not see

## Notes

- F22's list of differences comes here from the retrospective's action 4: the comparison of command lines needs it. The maintainer accepted those differences on 2026-12-19.
- This story makes some documents false, and the same change corrects them: `rust/RULES.md` (the live tests on 3.12.3), AGENTS.md and `docs/design.md` (which pushes run the release workflow), and the header comments of both workflows.
- The script takes a program for each place, as `tests/compare_journals.py` has `--rust`. The check that refuses an old binary is for the debug build: not for a program that is named.
- The battery's jobs have no Rust `airos-tui`, so its cases put the Python program in the Rust one's place, as `tests/test_compare_journals.py` does.
- The generator can put `--` before `--discover`, which then is a plain argument and asks for the screens, which the Rust lacks until E03. It leaves those lines out.
- The search's times, workers and pace are private to their module, so their test goes inside it, or the module exports them.
- Nothing from outside makes the program panic. For E02-REQ-74, one function can install the hook and guard the work, which `main` calls and a test gives a panic to.
- A search's own request is too small to be cut while it is sent: with a peer that never reads, a write timed out after 1.9 MB (run on 2026-12-19).
- The retrospective ran 219 searches and 284 command lines. CI needs fewer: 5 minutes of the job at most. The job takes 18 of its 90 minutes today, and the release workflow 4.
- In a run from a script's background, Ctrl+C reaches a program already ignored: restore SIGINT before starting it (story 9's note).
