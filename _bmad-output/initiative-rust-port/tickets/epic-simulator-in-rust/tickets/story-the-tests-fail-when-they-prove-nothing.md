---
id: 18
type: story
title: "The tests fail when they prove nothing"
parent: epic-simulator-in-rust
covers: [E01-REQ-71, E01-REQ-72, E01-REQ-73, E01-REQ-74, E01-REQ-75, E01-REQ-76, E01-REQ-77, E01-REQ-78, E01-REQ-79]
okrs: []
invariants: [INV-1, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, tests/compare_sims.py, tests/run.py, tests/test_harness.py, airos_simulator/web8.py, airos_simulator/web6.py, .github/workflows/tests.yml, docs/design.md]
after: [14, 15, 17]
refined: true
hitl: false
risk: medium
---

# The tests fail when they prove nothing

## Description

The random comparison and the battery say what they reached, and turn red when that is nothing. Today they hide no fault (200 seeds with no panic), but they could, and E02 and every later epic lean on them.

## Requirements

The random comparison:

- **E01-REQ-71 — Pages reached:** IF a run as long as CI's gets no 200 for a page of either airOS version, THEN `tests/compare_sims.py` shall exit with code 2.
- **E01-REQ-71.1 — Pages named:** WHEN it fails for pages not reached, `tests/compare_sims.py` shall print each one with its airOS version.
- **E01-REQ-71.2 — Every page:** IF the Python simulator serves a page that the comparison does not require, THEN the battery shall fail.
- **E01-REQ-71.3 — Configurations applied:** IF in such a run no device of an airOS version gives back a configuration it was sent, THEN `tests/compare_sims.py` shall exit with code 2.
- **E01-REQ-71.4 — Short runs:** WHEN a run is shorter than CI's, `tests/compare_sims.py` shall print that it did not require the pages.
- **E01-REQ-72 — Panics seen:** IF `airos-tui-simulator` panics, THEN `tests/compare_sims.py` shall count a difference, also when neither simulator answered.
- **E01-REQ-72.1 — A panic to act on:** WHEN it fails for a panic, `tests/compare_sims.py` shall print the panic's message, the seed, the flags and the request after which it appeared.
- **E01-REQ-73 — The binary compared:** `tests/compare_sims.py` shall print the path and the build time of the Rust binary before its first request.
- **E01-REQ-73.1 — An old default:** IF `AIROS_SIM_BIN` is unset and the debug build is older than its sources, THEN `tests/compare_sims.py` shall exit with code 2.
- **E01-REQ-74 — Clock:** The battery shall test that each value the clock writes passes within the 5 minutes' margin and fails past it.
- **E01-REQ-74.1 — Constants:** The battery shall test that a constant under a clock value's key is compared exactly.
- **E01-REQ-74.2 — Lengths:** The battery shall test that a `Content-Length` other than its own body's fails, also when both answers carry it.
- **E01-REQ-74.3 — Everything else:** The battery shall test that one changed byte outside the tolerances fails, in a head, a body, a backup and a support file.
- **E01-REQ-74.4 — What may differ:** The battery shall test that another `Date` or `Server` passes, and so does a support file compressed or dated otherwise.

The battery:

- **E01-REQ-75 — A FAIL is a failure:** IF a suite or an e2e group prints a `FAIL`, THEN `tests/run.py` shall fail, whatever that suite's exit code.
- **E01-REQ-76 — An old binary:** IF `AIROS_SIM=rust` and the binary is older than a source it is built from, THEN `tests/run.py` shall exit with an error before the first suite.
- **E01-REQ-76.1 — What to do:** The old binary's error shall name that source and the command that builds the binary.
- **E01-REQ-76.2 — No sources:** IF `AIROS_SIM=rust` and `tests/run.py` finds no source to compare the binary with, THEN it shall exit with an error before the first suite.
- **E01-REQ-77 — Nothing checked:** IF a suite prints no `OK`, THEN `tests/run.py` shall fail, unless it is a QEMU suite that skips itself.
- **E01-REQ-77.1 — Empty groups:** IF an e2e group prints no `OK` but that of its closing check, THEN `tests/run.py` shall fail.
- **E01-REQ-77.2 — No groups:** IF `--e2e` finds no group of scenarios, THEN `tests/run.py` shall fail.
- **E01-REQ-77.3 — Forgotten suites:** IF a `tests/test_*.py` is not in the list of suites that `tests/run.py` runs, THEN the battery shall fail.

`airos-tui-sim`:

- **E01-REQ-78 — One line splitter:** `airos-tui-sim` shall split text and bytes into lines with one function.
- **E01-REQ-78.1 (INV-1) — Same behavior:** Story 18's builder shall change no answer, journal line or recorded case of `airos-tui-simulator`.
- **E01-REQ-79 — Order without answers:** `airos-tui-sim`'s tests shall check, with every core busy, that an unanswered request is journaled before the request that follows it.
- **E01-REQ-79.1 — Announcements refused:** `airos-tui-sim`'s tests shall check that a start refused for `--announce` leaves an existing journal unchanged.
- **E01-REQ-79.2 — A journal that cannot be emptied:** `airos-tui-sim`'s tests shall check that such a journal gives exit code 2 and an error that names it.
- **E01-REQ-79.3 (INV-7) — Lints:** The code this story changes shall pass the spine's Lints convention.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the simulator stays faithful), `INV-3` (127.0.0.x and namespaces only), `INV-4` (only the test credentials), `INV-7` (what the compiler checks).
- Must not change: the requests that the comparison sends; the Python simulator; the recording; the four units; what each suite asserts.
- Out: the uptime's sum, written twice as in the Python (F31, accepted); F34 and F37 (accepted); the late run in CI (F35).
- IF a new check finds a real fault, THEN the builder reports it and asks before correcting it.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-71, E01-REQ-71.1, E01-REQ-71.4 | CI's 200 seeds; a copy whose airOS 6 client never logs in; one device | Passes, with the 43 pages of airOS 8 and the 14 of airOS 6; exit code 2 and the airOS 6 pages named; it says that it required none | CI, script |
| E01-REQ-71.2 | A page taken from the required ones; one added to a copy of `web8.py`, and one to a copy of `web6.py` | The battery fails each time | Battery, script |
| E01-REQ-71.3 | A copy whose airOS 6 uploads leave out `cfgupload`; one whose airOS 8 configurations lack `radio.status` | Exit code 2 each time, though every page gives 200 | Script |
| E01-REQ-72, E01-REQ-72.1 | A `panic!` planted in a copy of the crate where the Python raises too, and one that ends the process; a kept test of what reads the panic | Exit code 1 with the message, the seed, the flags and the request | Script, battery |
| E01-REQ-73, E01-REQ-73.1 | A normal run; a source newer than the debug build; the same with `AIROS_SIM_BIN` | The binary in the first lines; exit code 2; it compares | Battery, script |
| E01-REQ-74 to E01-REQ-74.4 | Pairs of answers written by hand, one for each tolerance on each side of its limit, with `timestamp` starting again and a `HEAD` | Passes or fails as each line says, on Python 3.10 too | Battery, CI |
| E01-REQ-75 | A suite of a few lines, and an e2e group, with a `FAIL` and exit code 0 | `tests/run.py` fails and names it | Battery |
| E01-REQ-77 to E01-REQ-77.3 | A suite with no check; a QEMU suite that skips itself, and one with neither an `OK` nor its `skipped:` line; a group with only its closing check; `--e2e` with no groups; a suite out of the list | Fails; passes, then fails; fails; fails; fails | Battery |
| E01-REQ-76 to E01-REQ-76.2 | A source newer than the binary, with and without `AIROS_SIM_BIN`; no source; the Python simulator with an old binary | An error that names the source, and no suite starts; an error; it runs | Battery |
| E01-REQ-78 | `grep` for the splitters of `\r\n`, `\r` and `\n` (`py_lines` follows other rules, `str.splitlines()`'s) | One definition | Review |
| E01-REQ-78.1 | Seeds 0 to 199 with `--journals`, with the binary of before and the new one; the recording | `diff -r` empty; 13,009 requests and digest `27f38a54…ae73d`; 402 of 402 | Script, CLI |
| E01-REQ-79 to E01-REQ-79.2 | 3,000 pairs; `--announce` with no privilege; a journal that refuses `chmod` | In order; the file as it was; exit code 2 and the file's name | `cargo test` |
| INV-3, INV-4 | The addresses and the passwords of the new tests | Only 127.0.0.0/8, and made up | Review |
| E01-REQ-79.3 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |

Verify: CI's 200 devices pass with the same digest, and the comparison fails with a panic planted in a copy of the Rust simulator; `tests/run.py` fails with a suite that prints `FAIL` and exits 0, with one that checks nothing, and with a binary older than its sources.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-71 to E01-REQ-79), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, sections Findings, Second pass (F29 to F31, F35), Action items (9)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections journal (C2), suites_switch (C4)
- how to use both — docs/design.md, sections The suites on the Rust simulator, Random requests to both simulators

## Notes

- Decision: 2026-12-16 — An old binary fails a battery also when `AIROS_SIM_BIN` names it, because a battery is proof of today's code. The comparison lets a named one pass: comparing with the binary of before is what `--journals` is for.
- Decision: 2026-12-16 — E01-REQ-71.3, E01-REQ-73.1, E01-REQ-77.2 and E01-REQ-77.3, which go beyond the retrospective's action 9, are in. On airOS 6 a 200 proves little: `/system.cgi`, `/apply.cgi` and `/pppinfo.cgi` give it without doing anything when the token or `cfgupload` is missing, and the comparison of 2026-12-15 went blind that way. The others are the same holes elsewhere.
- Decision: 2026-12-16 — A dependency changed in `Cargo.toml` or `Cargo.lock` with no build after it goes unseen: a known limit. Cargo rebuilds for a newer `.rs` or `es.json`, and not for a newer `Cargo.toml` with the same meaning (tried on 2026-12-16), so a check by time that counted the manifests could stay red after a build.
- A difference goes before pages not reached: a device stops at its first difference, so a run with one exits with code 1, as today. CI's last step, with another password and one device, still gets its 1.
- Every page can be required with the requests of today (CI run 49919573093, and 60 seeds tried on 2026-12-16): the only one that the client does not ask for by name, airOS 8's `/`, gets its 200 among the malformed requests, so it has to be counted by its path.
- `rust/target/debug/airos-tui-simulator.d` lists the sources that the compiler read. A binary that `AIROS_SIM_BIN` names elsewhere has no such file beside it.
- Today's checks of `tests/test_harness.py` need a change that keeps what they assert: some of its suites of a few lines only print a `SKIP`, and its stand-in binary is dated 2026-01-02.
- The journal that cannot be emptied must not be `/dev/null`: the simulator changes the file's mode to 0600, and as root that would break the computer. `/proc/self/comm` refuses it without harm (tried on 2026-12-16, as a user and as a namespace's root: exit code 2, `--journal: cannot write /proc/self/comm`).
- Figures that this story moves: the 2,272 OK of both batteries and the 139 tests of the workspace grow with the new tests. The builder gives the new ones, and says which checks they are.
- The story's commit also brings up to date what contract C4 and `docs/design.md` say of `tests/run.py` and `tests/compare_sims.py`.
