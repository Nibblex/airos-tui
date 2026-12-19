---
id: 9
type: story
title: "A request that differs from the Python's fails CI"
parent: epic-binary-and-discovery
covers: [E02-REQ-50, E02-REQ-51, E02-REQ-52, E02-REQ-53, E02-REQ-54]
invariants: [INV-1, INV-3]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, tests/compare_sims.py, tests/run.py, .github/workflows/tests.yml, AGENTS.md]
after: [8]
refined: true
hitl: false
risk: medium
---

# A request that differs from the Python's fails CI

## Description

One script runs the Python and the Rust program against the same simulated antenna and compares what each one sent, so a request, a header or a datagram that differs turns CI red. Every later epic adds its journeys to it.

## Requirements

- **E02-REQ-50 — Same traffic:** The Python and the Rust `airos-tui` shall leave matching journals in every case that AD-43 lists (INV-1).
- **E02-REQ-50.1 — Each one apart:** `tests/compare_journals.py` shall run each program in a network namespace of its own, with a fresh simulator and the same `--seed`.
- **E02-REQ-50.2 — What may differ:** `tests/compare_journals.py` shall ignore and normalize only what C12 lists.
- **E02-REQ-50.3 — What the simulator is not:** WHERE a case needs an HTTP that only sends to HTTPS, or another web, the script shall start a stub that writes C2's entries.
- **E02-REQ-51 — A difference:** IF two journals differ, THEN `tests/compare_journals.py` shall exit with 1 and show the case, the entry and both lines.
- **E02-REQ-52 — Nothing compared:** IF a case lacks its named entry, its exit code or its simulator, THEN `tests/compare_journals.py` shall exit with 2.
- **E02-REQ-52.1 — An old program:** IF the debug build is older than a source it was built from, THEN `tests/compare_journals.py` shall exit with 2.
- **E02-REQ-52.2 — The program compared:** `tests/compare_journals.py` shall print the Rust program that it runs and when it was built.
- **E02-REQ-53 — The script tested:** The battery shall test that the script passes two equal journals and fails a header that was changed, moved or removed.
- **E02-REQ-54 — Comparison in CI:** CI's `rust` job shall run `tests/compare_journals.py` on both architectures.
- **E02-REQ-54.1 — For whoever builds:** AGENTS.md shall name `tests/compare_journals.py` among the checks that CI's `rust` job runs.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (only 127.0.0.0/8, in namespaces).
- Must not change: C2's journal format; the requests of the Python program.
- Never: a tolerance that C12 does not list, added to make a case pass.
- Out: comparing what the simulators answer (`tests/compare_sims.py`); journeys with a login (from E03).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-50, E02-REQ-50.1 | airOS 8 and airOS 6, over HTTP and behind `tests/tls_front.py` | Equal journals, exit 0 | `tests/compare_journals.py` |
| E02-REQ-50, E02-REQ-50.3 | An HTTP that only sends to HTTPS; a web that is no antenna; a closed port asked before the antenna's | Equal journals, exit 0 | `tests/compare_journals.py` |
| E02-REQ-50 | Ubiquiti discovery of one address, and of a range where two addresses answer, the second one opened through the control API (C3) | Equal datagrams in order, from both addresses, exit 0 | `tests/compare_journals.py` |
| E02-REQ-50.2 | Two journals that differ in each thing that C12 lists, and in one that it does not | Equal; different | Battery |
| E02-REQ-51, E02-REQ-53 | A journal written by hand, with a header changed, moved and removed | Exit 1 each time, with the entry and both lines | Battery |
| E02-REQ-52 | A case whose named entry never comes; a program that ends with another code; a simulator that dies | Exit 2, with the reason | Battery |
| E02-REQ-52.1, E02-REQ-52.2 | A source newer than the debug build; any other run | Exit 2, with the file; the program's path and date, first | Battery |
| E02-REQ-53 | Two equal journals written by hand | Exit 0 | Battery |
| E02-REQ-50.2, E02-REQ-54 | Two runs of the Python program | Equal, exit 0 | `tests/compare_journals.py`, CI |
| E02-REQ-54, E02-REQ-54.1 | A push; AGENTS.md | The `rust` job green on both architectures; the script named | CI, review |

Verify: `python3 -u tests/compare_journals.py` passes every case locally and in CI, and fails when a copy of one program sends a header in another place.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-50 to E02-REQ-54), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections AD-42, AD-43
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, section journal_comparison (C12)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections journal (C2), control_api (C3), deterministic_mode (C5)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, section AD-12
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, section Findings (F29, F30, F32)

## Notes

- Where a case waits for an answer, it gives `--timeout 10`, and the range cases `--timeout 15` (story 7's note).
- The battery's tests use journals written by hand, as `tests/test_compare_sims.py` does with answers: CI's `suites` job has no Rust simulator, the only one that writes a journal.
- REQ-52 and REQ-52.1 come from E01: its random comparison stayed green while it reached no page of airOS 6 (F29), and a battery passed with an old binary (F30).
- IF a case shows a real difference, THEN the fix goes in the story that owns that code, not in the script.
- From 2.7: tests/compare_programs.py already runs both programs, each in a namespace with a simulator and a journal of its own (inside(), result_of(), asked()), and _binary.py refuses an old airos-tui (PROGRAM, AIROS_TUI_BIN) or simulator: reuse them. A script that starts a program and sends it Ctrl+C sets SIGINT to default_int_handler first, or a run in the background leaves it ignored.
- From 2.8: the order of the http entries of an active search of several addresses depends on the threads, in both programs: compare them by address, or ask one address a case (C12 compares them in their order). An address with a TLS that rustls does not support is asked less by the Rust (AD-39), so it is no case. tests/compare_programs.py has the small webs of such cases (serve(), NO_WEBS) and compares debug.log with entries().
