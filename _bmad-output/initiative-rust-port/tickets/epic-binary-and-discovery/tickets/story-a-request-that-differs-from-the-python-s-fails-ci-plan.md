---
title: "A request that differs from the Python's fails CI"
type: feature
ticket: '9'
created: '2026-12-19'
status: done
baseline_revision: 'fe9aa2345676c67710331080d225fd54ec7e72bd'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-a-request-that-differs-from-the-python-s-fails-ci.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, tests/compare_programs.py, tests/compare_sims.py, tests/test_compare_sims.py, tests/test_harness.py, tests/run.py, .github/workflows/tests.yml, docs/design.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-50, E02-REQ-51, E02-REQ-52, E02-REQ-53, E02-REQ-54, INV-1, INV-3

**Problem:** CI compares what both programs print, but not what they send. A header moved, or a request more or less, would reach an antenna and stay green.

**Approach:** Add `tests/compare_journals.py`, which runs the Python and the Rust `airos-tui` against the same simulated antenna, each apart, and compares the journals that the simulator keeps of them, as C12 says. A suite of the battery proves that it sees each difference, and CI's `rust` job runs it on both architectures.

## Boundaries & Constraints

**Always:** INV-1 — what is compared is what goes on the wire: each request with its headers in order, and each datagram. INV-3 — each program in a network namespace of its own, with only 127.0.0.0/8. C12's ignored and normalized fields, and no other. Python 3.10 or newer, and its standard library alone.

**Never:** a tolerance that C12 does not list, added to make a case pass; a change in C2's journal, in either program or in the simulator; a fix of a real difference in this story (it goes to the one that owns that code); journeys with a login (E03); what the simulators answer (`compare_sims.py`); a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-50, 50.1 | the antenna's web | airOS 8 and 6, at the usual ports over HTTP (443 closed, then 80) and behind `tls_front.py`; a closed port of `--ports` before the antenna's | equal journals, status 0 | `compare_journals.py` |
| E02-REQ-50, 50.3 | other webs | an HTTP that only sends to its HTTPS; a web that is no antenna (asked twice, status 1) | equal journals, the stub's and the simulator's | `compare_journals.py` |
| E02-REQ-50 | discovery | one address; a range where .1 and .2 answer, the second opened by the control API (C3); discovery and the active search together | equal datagrams in order, from both addresses; `http` and `udp` each in its order | `compare_journals.py` |
| E02-REQ-50.2 | what may differ | two journals by hand that differ in each thing that C12 lists | equal, exit 0 | `test_compare_journals.py` |
| E02-REQ-50.2 | and nothing else | in one more thing each time: `at`, the method, the path, a query, a form, a file's hash, the body's size and hash, the status, the cause, a datagram, the order of two entries; cookies with `--seed` | different, exit 1 | `test_compare_journals.py` |
| E02-REQ-51, 53 | a header | changed, moved, removed, added | exit 1, with the case, the number of the entry and both lines | `test_compare_journals.py` |
| E02-REQ-51 | one entry more, in either journal | a request, a datagram to another address | exit 1, with that entry, and that the other has none | `test_compare_journals.py` |
| E02-REQ-52 | nothing compared | the named entry is not there; another exit code; a simulator that ends by itself, or never listens; a journal that cannot be read; `unshare` missing | exit 2, with the case and the reason | `test_compare_journals.py` |
| E02-REQ-52 | both at once | a case that differs, and another that could not be compared | exit 2, and both told | `test_compare_journals.py` |
| E02-REQ-52.1, 52.2 | the binaries | the program or the simulator older than a source, with one gone, with no list of them; any other run | exit 2, with the file, and nothing starts; the path and the date of each, first | `test_harness.py` |
| E02-REQ-50.2, 53 | the real script | with the Python in the Rust's place; with a copy of it that sends `Accept` before `User-Agent` | exit 0; exit 1 in each case with a request | `test_compare_journals.py`, with `AIROS_SIM=rust` |
| E02-REQ-54 | CI | a push | the `rust` job runs it, green on both architectures | CI |

</frozen-after-approval>

## Code Map

Tried on 2026-12-19 in network namespaces, with `/var/tmp/airos-tui-story2-9/trial.py` (a help, not code to copy blindly). **[run]**: run there; **[read]**: read.

- **The journals are equal already** **[run]**: in every case of the matrix's first three rows, the Python's, another run of the Python's and the Rust's are the same after C12's normalization. With a header moved in a copy of the Python, each case with a request differs.
- **What each case leaves** **[run]**:
  - A search of an antenna leaves one entry, `GET /api/info/public`, also on airOS 6. Another web gets that and `/`. A redirect leaves one entry in each web. A closed port leaves none.
  - Behind the front, `Host` has the front's port (`127.0.0.20:8443`), and `at` the simulator's. At the usual ports, `Host` has none, and `127.0.0.20:443` over HTTPS.
  - 10 s of discovery leave some ten datagrams that count as one. A range leaves one at `127.0.0.1:10001` and one at `127.0.0.2:10001`.
- **The simulator** **[run, read: `server.rs:142`]**: with `--mgmt-ip`, it listens there and not at 127.0.0.1, so C3's calls go to that address. `POST /__sim/call {"name": "serve_discovery", "args": ["127.0.0.2", 10001]}` opens the second one; control requests are not in the journal. With `--control`, it ends when its standard input does. Port 80 can be opened in the namespace.
- **The stub** **[run]**: a socket that reads a request's head and writes C2's `http` entry, with the names of the headers as they came; `http.server` would not keep them. It writes the line before it answers, as C2 asks. Only `GET` reaches it.
- **To reuse** **[read]**: `compare_programs.py`'s `inside`, `result_of`, `run`, `serve`, `listens`, `simulator_said` and `main`; `tls_front.listen` and `context`, imported; `_binary.py`; `test_compare_sims.py`'s way of proving a script with journals made by hand and stand-ins; `test_harness.py`'s `old_program()` and the files that it copies to its box.
- **The battery** **[read: `run.py:69`, `tests.yml`]**: `SUITES` must name the new suite. CI's `suites` job has no Rust simulator, and `suites-rust-sim` has no Rust program.

## Tasks & Acceptance

**Execution:**
- [x] `tests/_apart.py` (new), `tests/compare_programs.py` -- what both scripts do around a program goes to one place: the namespace, `lo`, the simulator until it listens and what it said, the environment, the small webs. No case of `compare_programs.py` changes, nor what it prints
- [x] `tests/compare_journals.py` (new) -- the cases, the comparison of C12, its exit codes; `--rust COMMAND` runs that in the Rust program's place -- E02-REQ-50 to 52
- [x] `tests/test_compare_journals.py` (new), `tests/run.py` -- its rows, in the battery -- E02-REQ-53
- [x] `tests/test_harness.py` -- `compare_journals.py` among what refuses an old binary; `_apart.py` in its box -- E02-REQ-52.1
- [x] `.github/workflows/tests.yml`, `AGENTS.md`, `docs/design.md` -- the `rust` job runs it after `compare_programs.py`; AGENTS.md names it; how to run it -- E02-REQ-54, 54.1
- [x] (orchestrator) the local checks below

**Acceptance Criteria:**
- E02-REQ-50.2: Each field and value that the script ignores or normalizes shall have its line of C12 beside it, and C12 no line with nothing, but for the files that a program dates (E04).
- E02-REQ-52: No run shall end with 0 with a case that compared no entry.
- INV-3: No socket of the script or of its suite shall be outside a namespace.

## Implementation Notes

- **Implementer (2026-12-19):** as the Design Notes have it. No case showed a real difference between the programs. The line of C12 for the files that a program dates waits for E04.
  - The small web of the script writes what C2 asks also for a head that is cut, as the simulator does.
  - `test_harness.py` now refuses an old simulator too, in both comparisons, and not only an old program.
- **Orchestrator (2026-12-19, with the charger), on the final code:** `compare_journals.py`, 12 cases equal, on 3.15.3 and on CPython v3.12.3's library, CI's; `compare_programs.py`, 53 cases equal, and 24 different with `--timeout 0`; `test_compare_journals.py` and `test_harness.py` on 3.10; `ruff` on the files touched; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2601 OK, 0 FAIL. Nothing changed under `rust/`, `airos_tui/` or `airos_simulator/`.
- **Seen, and left:** C12 compares an upload by its parts, so the order between a file and a field of the form, and the headers of a part, are not seen unless the size of the body changes. No request of this epic is an upload; E04 has the first.
- Commit `dcd1ee9`, pushed with the maintainer's yes. CI run 50448940826, green in its five jobs: in `rust`, on both architectures, `compare_journals.py` with its 12 cases equal (16 and 17 s), and `compare_programs.py` with its 53; `test_compare_journals.py`, 96 OK in each `suites` and 99 in `suites-rust-sim`, whose battery gave 2532 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

| # | Lens | Finding | Verdict | Route | Evidence |
|---|------|---------|---------|-------|----------|
| 1 | quick | `compare_journals.py`, `difference`/`both`: two entries in another order are told as missing | medium | patch | Run: with `[/A, /B]` against `[/B, /A]` it says twice that the other one "has no such entry" of `/B`, which both have. Who reads it would look for a request that is not missing. |
| 2 | quick | `compare_journals.py`, `other_web`: no entry for a head that is cut, and the docstring says that the simulator leaves none either | low | patch | Read: `http.rs`'s `read_head` takes the end of the stream for the end of the headers, and the entry is written; C2 leaves out only a reset, nothing sent and a blank request line. No program cuts a head today; the fix is a direct correction. |
| 3 | quick | `test_harness.py`, `old_program`: "then it starts them" proves the simulator alone; no test of the battery runs the script without `--rust` | medium | patch | Read: the stand-in simulator ends with 3 before `inside()` starts a program, and `test_compare_journals.py` always gives `--rust`. Were the Python run in the Rust's place by mistake, every check would stay green. |
| 4 | quick | `compare_journals.py`: the docstring says that each entry is told, and `SHOWN` cuts at three, requests first | low | patch | Run: with four different requests and a different datagram, the datagram is not told, nor that one was left out. |
| 5 | quick | `test_compare_journals.py:255`: it asks for `in 0 s` | low | patch | Read: `verdict` writes the real time with `:.0f`; a pause of over half a second, with other suites beside it, fails it with no defect. |
| 6 | quick | `test_compare_journals.py`, `box`: the stand-in of the Python program gives way to an installed `airos_tui` | low | patch | Run: with no `__init__.py` in the box and a regular package in `PYTHONPATH`, `-m airos_tui` runs the installed one; with an empty `__init__.py`, the stand-in. |

## Design Notes

- **A case** is C12's: the arguments, the exit code, an entry that the journal must have (the fields that it must match) and what is around the program. Each web of a case has a journal of its own, the simulator's or a stub's, and each is compared apart: nothing says what comes first between two files.
- **What is wrong, in order:** a case that could not be compared wins over one that differs, as in `compare_programs.py`. The Rust program with another exit code is of the first kind (E02-REQ-52), and what its journal has is told all the same.
- **The comparison is a function of two journals**, with no process, so the suite tries each field with entries made by hand, on any Python and with no Rust binary.
- **`--rust COMMAND`** serves the two proofs of the real script: the Python twice, and a copy with a header moved. It takes out the check of the program's age, since there is none, and keeps the simulator's.
- **One place for what both scripts share**, and not a copy: E03 to E09 add their journeys here, and a fix in one copy would not reach the other. `compare_sims.py` keeps its own, which talks to two simulators at a time.
- **Multipart** (no request of this epic has one): C12's rule compares the parts, so the hash of the whole body is left out for it, and its size is not.

## Verification

**Commands:**
- `python3 -u tests/compare_journals.py` -- 0, on 3.15.3 and on CPython v3.12.3's library
- `python3 -u tests/compare_programs.py` -- 0, its 53 cases; with `--rust-flags "--timeout 0"` -- 1
- `python3 tests/test_compare_journals.py`, also on 3.10 and with `AIROS_SIM=rust`; `test_harness.py`, `test_layers.py` -- `FAILURES: none`
- `uvx ruff check` on the files touched -- pass
- `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- `git diff --stat` -- nothing under `rust/`, `airos_tui/` or `airos_simulator/`
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It may run the suites that it touches and both scripts, one at a time, while `/sys/class/power_supply/axp22x-ac/online` is 1; with 0, it goes on writing what is left, and then reports. It runs no battery. IF a case shows a real difference between the programs, or something does not behave as this plan says, THEN it stops at that point and reports it.
