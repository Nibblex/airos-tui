---
title: 'The tests fail when they prove nothing'
type: chore
ticket: '18'
created: '2026-12-16'
status: done
baseline_revision: '30ee0294f25a1443d8f9cf4c3ad38766cf0c5c90'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-the-tests-fail-when-they-prove-nothing.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, tests/compare_sims.py, tests/run.py, tests/test_harness.py, airos_simulator/web8.py, airos_simulator/web6.py, .github/workflows/tests.yml, docs/design.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-71, E01-REQ-72, E01-REQ-73, E01-REQ-74, E01-REQ-75, E01-REQ-76, E01-REQ-77, E01-REQ-78, E01-REQ-79, INV-1, INV-3, INV-4, INV-7

**Problem:** The random comparison and the battery can reach nothing, check nothing or run an old binary, and stay green. A panic of the Rust simulator passes for a request without an answer.

**Approach:** `compare_sims.py` requires its pages and an applied configuration, reads the Rust one's standard error after each request, and names its binary. `run.py` fails on a `FAIL`, an old binary, and a suite or a group that checks nothing. A new suite tests the comparison itself. `http.rs` keeps one line splitter, and `T/journal.rs` gets F35's cheap tests.

## Boundaries & Constraints

**Always:**
- INV-1: no answer, journal line or recorded case of `airos-tui-simulator` changes, and neither do the requests that the comparison sends (13,009 in seeds 0 to 199, digest `27f38a54…ae73d`) nor what each existing suite asserts.
- INV-3, INV-4: only 127.0.0.0/8 and namespaces; made-up passwords.
- INV-7: the Lints convention. The Python runs on 3.10, with the standard library only.
- Each new net is seen to fail with a fault planted in a copy outside the repository.
- IF a net finds a real fault, THEN the builder reports it and asks before correcting it.

**Never:** change `airos_simulator/`, the units, the recording or the control API; the uptime's sum (F31), F34, F37; the late run in CI; E02's helpers; push without the maintainer's yes right before it.

**Approved by the maintainer at the checkpoint (2026-12-16):**
1. **C4's new text** (Design Notes, "The contract").
2. **Two new files:** the suite `tests/test_compare_sims.py`, in both batteries, and `tests/_binary.py`, the one place that knows the Rust binary, when it was built and its sources.
3. **A source that the binary was built from and is gone** counts as a newer one.
4. **A check for each e2e scenario** (decided after the first batteries, the same day): that it waited for its screens, and they came. Seven scenarios only wait for screens, and printed no `OK` of their own.

## I/O & Edge-Case Matrix

`TC` is `tests/test_compare_sims.py`, `TH` `tests/test_harness.py`, `TJ` the crate's `tests/journal.rs`.

| ID | Scenario and input | Expected | Kept by |
|----|--------------------|----------|---------|
| E01-REQ-71, 71.1 | a run as long as CI's: every page with a 200; one without | exit 0; exit 2, the page and its version named | `TC` on hand-made results; CI on the real ones. Script for the client that never logs in to airOS 6: 200 devices take 5 minutes |
| E01-REQ-71.2 | the pages required against those that `web8.py`'s tables and `web6.py`'s code serve | the same 43 and 14; one more or one less fails | `TC`; script with a page added to copies of both |
| E01-REQ-71.3 | no device of a version gives back a configuration it was sent | exit 2, the version named | `TC` on hand-made results; script with `cfgupload` left out, and with no `radio.status` |
| E01-REQ-71.4 | fewer devices or steps than CI's | it says that no page was required; exit 0 | `TC` |
| E01-REQ-72, 72.1 | a panic where the Python raises too; after an answer; that ends the process; before the first request | exit 1 with the panic, the seed, the flags and the request (or that there was none) | `TC`, with a stand-in binary. Script for a `panic!` in a copy of the crate, which the battery cannot build |
| E01-REQ-73, 73.1 | any run; the debug build older than a source, with `AIROS_SIM_BIN` unset; the same binary named by it | path and build time in the first line; exit 2 before any simulator; it compares | `TC` |
| E01-REQ-74, 74.1 | each value of `CLOCK` and the backup's time: 300 s apart, and more; `timestamp` starting again; a constant under the same key | equal; different; equal; different | `TC`, which fails if a tolerance has no case |
| E01-REQ-74.2 | a `Content-Length` that is not its body's, in one answer and in both; a `HEAD`'s | different; different; compared as written | `TC` |
| E01-REQ-74.3, 74.4 | one byte changed in a head, a body, a backup, a support file's content, mode or owner; another `Date`, `Server`, compression or file time | different; equal | `TC` |
| E01-REQ-75 | a suite, and an e2e group, with a `FAIL` and exit code 0 | exit 1, named in the total | `TH` |
| E01-REQ-76, 76.1 | `AIROS_SIM=rust`, a source newer than the binary or gone, with `AIROS_SIM_BIN` and without | exit 1, that source and the build's command, and no suite starts | `TH` |
| E01-REQ-76.2 | no list of sources; the Python simulator with an old binary | exit 1 the same way; it runs | `TH` |
| E01-REQ-77 | a suite with no `OK`; a QEMU suite with its `skipped:` line, and with neither | exit 1, "checked nothing"; exit 0; exit 1 | `TH` |
| E01-REQ-77.1, 77.2 | an e2e group with only its closing check; `--e2e` with no groups | exit 1 each | `TH` |
| E01-REQ-77.3 | a `tests/test_*.py` out of `SUITES`, in a whole run | exit 1, named | `TH` |
| E01-REQ-78, 78.1 | the splitters of `http.rs` | one algorithm, the same lines | `T/multipart.rs` and `http.rs`'s own tests; the binary of before, by script |
| E01-REQ-79 | 3,000 pairs with every core busy: a request that fails, then one answered | each line before its close, in order | `TJ` |
| E01-REQ-79.1, 79.2 | `--announce` refused; a journal that refuses `chmod` | the file as it was, exit 2; exit 2 and its name | `TJ` |

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-16 at `30ee029`. **[read]**: read there. `S/` is `rust/crates/airos-tui-sim/src/`, `T/` its `tests/`. Scratch: `/var/tmp/airos-tui-e01-s18/` (`$D`).

- **The references** **[run]**: `$D/airos-tui-simulator.before`, the debug build of today (`cmp` after a `cargo build --locked` with nothing to do), and `$D/journals-before/`, its journals for seeds 0 to 199 (200 files, 11,735 lines): no difference with the Python, the digest above, 323 s.
- **The pages, with today's requests** **[run: `$D/draft/cmp.py`, 200 seeds, the same digest]**: all 43 of airOS 8 and 14 of airOS 6 get a 200, the fewest 38 (`/` of airOS 8) and 41 (`/login.cgi`). `/` of airOS 8 is only asked for among the malformed ones, so a page is counted by the path of its request line, not by the label.
- **A configuration given back** **[run: the same]**: the dictionary of a `/getcfg.cgi` or `/cfg.cgi` equal to the last one that `Client.changed()` sent, passwords aside, when that one was not what the device had. 73 of 149 airOS 8 devices and 21 of 51 airOS 6 ones.
- **Planted in the draft** **[run: 60 seeds each]**: airOS 6 with no cookie, 12 pages of 14 not reached; `cfgupload` left out, every page reached and 0 devices; no `radio.status` on airOS 8, every page reached and 0 devices. `$D/mkdraft.py` makes the three: a help, not code to keep.
- **The pages that the Python serves** **[run: `$D/sets.py`]**: `Web8.V8_OPEN`, `V8_ANY` and `V8_POST` (5 + 15 + 23); on airOS 6, the constants that `web6.py` compares with the name `path` (by `ast`: 14).
- **A panic** **[run: 2,000 requests to a small server with rustc 1.99.1]**: `\nthread '<unnamed>' (96412) panicked at p.rs:3:171:\nmessage`, always in the file before the client sees the close. One after an answer, or of a timer, may come later **[read: `S/server.rs`, `timer`]**.
- **The hole, seen** **[run]**: `$D/standin`, the Python simulator whose `ThreadingHTTPServer.handle_error` writes a panic's text; `compare_sims.py --seed 0 --devices 1` with it says "no difference", with 1 panic. 3 s; the same with Python 3.10, and the same digest.
- `tests/compare_sims.py` **[read]**: `serve_requests` reads standard error only in `ended()`; `--inside` runs with `-I`, where a sibling module cannot be imported; `main` gives 2 before 1 when a device failed.
- **The sources** **[run: `$D/sets.py`]**: `rust/target/debug/airos-tui-simulator.d` lists 61, the files of `src/` of the two crates, and `src/`, `locales/` and `build.rs` of the four units; none newer than the binary. Cargo does not rebuild for a newer `Cargo.toml` with the same meaning, so no manifest counts **[run: a scratch crate]**. `rust-anything build`, which CI runs before the comparison, touches no source **[run: `core-i18n`, `sim-cfgfile`, `sim-data`]**.
- `tests/run.py` **[read]**: `failed` takes only a nonzero exit code; `E2E` is `HERE/e2e/e2e.py`; with no groups it prints nothing of e2e. `tests/e2e/e2e.py` ends with the check "e2e: no screen left its dialog file behind", whatever ran, and imports `check` from `_common.py`.
- **`TH`'s batteries** **[read]**: some toy suites only print a `SKIP`, the fake binary is of 2026-01-02, and its box has no `rust/`: they need an `OK`, a list of sources and older sources. What they assert stays. `dead_simulator` runs `run.py` with the real binary.
- `S/http.rs` **[read]**: `split_lines` (text) and `byte_lines` (bytes) cut at `\r\n`, `\r` and `\n`, each line with its ending. `S/pytext.rs`'s `py_lines` follows `str.splitlines()`: another thing.
- `T/journal.rs` **[read]**: `in_order(path, at, first, told)` makes the pairs; `Content-Length: x` fails before the body is read and `Cookie: a,b=1` after, both `cause: failed`, and the device goes on. 127.0.0.169 and 127.0.0.170 are free at `JOURNAL_PORT` **[run: `grep`]**. `a_start_that_fails_…` has a table of starts.
- **Refused for anybody** **[run]**: `--journal /proc/self/comm`, exit 2, also as a namespace's root; never `/dev/null`, which root would change. `--announce airos-none`, an interface that does not exist: exit 2 with `[Errno 1]` as a user and `[Errno 19]` as a namespace's root.

## Tasks & Acceptance

**Execution:**
- [x] `tests/_binary.py` (new), `tests/_common.py` -- the binary's path, its build time and the first source newer than it; the text of the closing e2e check -- E01-REQ-73, 76, 77.1
- [x] `tests/run.py`, `tests/e2e/e2e.py` (that text) -- E01-REQ-75 to 77.3; its docstring
- [x] `tests/test_harness.py` -- its rows; its batteries adapted, with the same asserts
- [x] `tests/compare_sims.py` -- E01-REQ-71 to 73.1; its docstring, with what each exit code means now
- [x] `tests/test_compare_sims.py` (new), in `SUITES` -- its rows
- [x] `S/http.rs` -- one function gives the lines' ranges, for text and for bytes -- E01-REQ-78
- [x] `T/journal.rs` -- E01-REQ-79 to 79.2
- [x] `docs/design.md` (both sections), `contract.yaml` (C4), the header comment of `tests.yml`
- [x] the planted faults and the local checks below; what was decided on the way, in Implementation Notes

**Acceptance Criteria:**
- E01-REQ-74: WHEN one tolerance of `compare_sims.py` is widened, narrowed or taken away in a copy, `test_compare_sims` shall fail (seen once for each).
- E01-REQ-75 to 77.3: WHEN one new guard of `run.py` is taken away in a copy, `test_harness` shall fail (seen once for each).
- E01-REQ-78.1: `diff -r` of the journals of the binary of before and the new one shall be empty, with the same requests and digest.

## Implementation Notes

**Built on 2026-12-16, on `30ee029`.** Left to the orchestrator, as Verification says: the 200-device runs, the two batteries, git and CI.

**Decided on the way:**

- **A debug build with no list of its sources** stops the comparison too (exit code 2), as it does the battery: the plan only named an old one. Cargo always writes the list.
- **A simulator that ends with no panic was not always exit code 2 "as today".** Its sockets close a moment before `poll()` sees it end, so its last request could pass for one without an answer (seen once, in the suite's first run). Now the flags of `/proc/PID/stat` say whether it is ending: 40 of 40 with every core busy.
- **The first panic ends its device**, and the simulator is killed before its text is read, so the message is whole. Standard error is read with `os.pread`: a `seek` would move where the simulator writes.
- **A panic before the first request** may leave no journal: with `--journals`, the panic counts (exit code 1) and not the missing file. After a later difference, a missing or broken journal is exit code 2, as before this story.
- **The pages that the Python serves** are, for the suite, every text of `web8.py` and `web6.py` that is whole a path (43 and 14), and not what the tables and the comparisons with `path` have, as the Code Map says: a page served in another way would pass unseen.
- **The unanswered pairs of `T/journal.rs`** run against a simulator in a process of its own (`Process`), because each one leaves a line on standard error: 3,000 in the output of `cargo test` otherwise. So the suite has `a_simulator_of_its_own`, as four others do.
- **The battery that finds a suite out of its list** says it at the end, and its total names "the list of suites"; `--e2e` with no groups is "e2e".
- `tests/bench/bench.py` keeps its own copy of the binary's path: its default is E03's decision (C4).

**New checks.** Both batteries gain 100 OK, so 2,372 are expected from 2,272; `cargo test --workspace` goes from 139 to 143.

- `test_harness`, 25: a `FAIL` with exit code 0 (3: a suite with each simulator, an e2e group); what checks nothing (7: a suite, a QEMU suite with no reason, a suite with a `skipped:` line that is no QEMU one, a QEMU suite that says why, a group with only its closing check, two good groups, no groups); a forgotten suite (2: a whole run, a run of some); the binary (13: for `AIROS_SIM_BIN`'s and for the debug build, newer, older than a source, the Python simulator with that one, a source gone, no list and an empty one; and a list of its own beside it).
- `test_compare_sims`, 75: the clock (25: the 12 values near and far, and their constants; that none lacks a case); `Content-Length` (4); every byte of a head, a body and a backup, a line missing or moved, `Date` and `Server` (4); the support file (12); the pages, which answers count for them and what a run must reach (12); a configuration given back, and the path of a page (5); the binary (3); the panics (10).
- The crate, 4: `http::tests::lines_end_with_any_newline`, and in `T/journal.rs` `a_request_with_no_answer_comes_before_the_one_that_follows_its_close`, `a_journal_that_cannot_be_emptied_is_an_error_that_names_it` and `a_simulator_of_its_own`. `--announce` is one more row of `a_start_that_fails_leaves_the_journal_as_it_was`.

**Seen to fail, each in a copy outside the repository:**

- 16 guards of `run.py` and `_binary.py`, one at a time: `test_harness` fails each time.
- 98 faults in `compare_sims.py`: each tolerance taken away, narrowed and widened, the pages, the configurations, the panics and the binary. 95 at first; the suite got a case for the other three (a countdown outside its cell, a file's type, a configuration that changes nothing), and then they failed too.
- A page added to copies of `web8.py` (in a table, in a new one) and of `web6.py` (`startswith`, `"/x" == path`, `match`): the suite fails and names it.
- After the review, 4 more faults in `compare_sims.py`: any answer counted as a page reached, or by its label; a missing journal dropped after any difference, or never. The suite fails each time.
- A `panic!` in a copy of the crate, where the Python raises and in a function that cannot unwind (it ends the process): exit code 1 with the panic and request 26 of seed 0. The comparison of before said "no difference" to the first.
- In the copy's crate: `\r` that ends no line; the journal emptied before `--announce` is refused; the line written after the close (1,169 reads of 4,500 late); the error without the file's name. With the refused `chmod` ignored, the test does not end, as the simulator starts: CI's time limit is what stops it.
- The three faulty clients with 60 devices, as if CI's run were of 60: exit code 2 and the reason (airOS 6's 12 pages and no configuration; no configuration in airOS 6; none in airOS 8). The good one reaches the 43 and the 14.

**Run in the repository:** `test_harness` and `test_compare_sims` with both simulators and with Python 3.10; `cargo fmt`, `clippy` and `cargo test --workspace` (143); the late run of `journal` (10); the two starts refused also as a namespace's root; the recording, 402 of 402; `capture.py --check`, as the goldens. Seeds 0 to 23 with the new binary: no difference, and the 24 journals are those of `$D/journals-before`, byte for byte. Seeds 0 to 11 with the script of before and the new one: the same digest.

**No real fault was found** in either simulator.

**Orchestrator (2026-12-16 and 17, on the charger, after the review's patches):**

- **Figures that the story moves:** both batteries, 2,272 to **2,401 OK**: 75 of `test_compare_sims`, 25 of `test_harness` and 29 of the e2e scenarios (point 4 of what the maintainer approved). The workspace, 139 to **143 tests**. The rest is as before: 6 cases skipped with the Rust simulator and none with the Python one, 402 of 402, 13,009 requests and their digest.
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2401 OK, 0 FAIL, 6 cases skipped, in 397 s; then without it: 2401 OK, 0 FAIL, 0 skipped, in 407 s. Compared by name, suite by suite, they differ only in the 14 checks of the skipped cases and in `test_harness`'s 14 of the Rust one. The first two batteries were red (Plan Change Log).
- Seeds 0 to 199 with `--journals`: no difference in 326 s, 43 of 43 and 14 of 14 pages, 73 and 21 devices that gave back a configuration; `diff -r` with the journals of the binary of before, empty (200 files, 11,735 lines).
- The three faulty clients, 200 devices each: exit code 2 and the reason: 12 pages and no configuration on airOS 6; no configuration on airOS 6; none on airOS 8.
- A panic planted in a copy of the crate, where a handler fails: exit code 1 at request 26 of seed 0 and 21 of seed 3; the comparison of before said "no difference" to that binary.
- fmt, clippy and the 143 tests pass, and `journal` with each request 5.5 s late; `capture.py --check`, as the goldens; `test_harness` and `test_compare_sims` on 3.15 and 3.10. The 98 and 16 planted faults again, all seen; and 10 more of the orchestrator's, which found O1 of the review. One still passes, and cannot happen: that `learn` takes a configuration from an answer that is no 200.
- Two runs of the crate's tests at once fail each other with "Address already in use": they share their ports, as two batteries do.
- **Older than this story, left as it is:** with a long `AIROS_TEST_WORK` (57 characters for its e2e folder) the `maintenance` scenario fails, also at `30ee029`: its 40 backspaces do not clear the whole path that the program proposes. With the usual folder, and CI's, it passes.
- Commit `2302edc`, pushed to `rust-port` with the maintainer's yes (with `30ee029`). CI run 49965255561, green in its five jobs. In `rust`, on both architectures: the binary named, 43 of 43 and 14 of 14 pages, 73 and 21 devices that gave back a configuration, 13,009 requests with no difference and the uConsole's digest (245 s on x86_64, 249 s on aarch64), and exit 1 with another password. `suites-rust-sim` 2332 OK, 0 FAIL, 6 cases skipped; `suites` 2216 OK each, on 3.10 and the latest.

## Plan Change Log

- **2026-12-16, after the first two batteries.** Both ended with 2,372 OK and 0 FAIL, and red: E01-REQ-77.1 took seven groups for empty (`power`, `network`, `netmode`, `date`, `vlan`, `fwcheck`, `router`). They wait for 10 to 27 screens each, and a screen that does not come is a `FAIL`, but they print no `OK` when all come. The ticket and this plan took for granted that every scenario prints one, and nobody had looked. The maintainer chose a check for each of the 29 scenarios over one for those seven, or no rule for e2e: the rule stays as approved, and an empty scenario shows also in a group with others. No check that existed changes.

## Review Triage Log

Quick review (one context-free reviewer), 3 findings, and one of the orchestrator's own checks (O1): 0 high, 1 medium, 3 low, 0 false, 0 maybe-false; 4 patched.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| O1 | Nothing keeps that only a 200 counts as a page reached: with any status counted, the suite passes, and a client that never logs in would look as if it reached its pages (E01-REQ-71) | medium | reproduced: the fault planted in a copy, and `test_compare_sims` still passed, because it checks the verdict on hand-made results and no real run. It is the fault that this story is about | patch: `compare()` driven with canned answers of 200, 403 and 302 |
| Q1 | `run_device` drops a broken journal after any difference, not only after a panic as the simulator starts | low | true: the baseline gave exit code 2 and the reason; the run was still red, with 1 | patch: only with no request sent, and a case in the suite |
| Q2 | E01-REQ-71.2's check sees only pages served as `path == …`, `path in (…)` or through the three tables | low | true, and no page escapes today. Taking every text of each file that is whole a path gives the same 43 and 14, and is simpler | patch |
| Q3 | Two steps of `tests.yml` say that only `test_neighbors_netns` runs in a user namespace | low | true: `test_compare_sims` needs one too | patch: their names |

## Design Notes

- **Exit codes of the comparison.** 1, a difference, a panic among them; 2, it could not compare, and now also an old default build, a page not reached and no configuration given back. A failed device still goes first, then a difference, then what was not reached: a device stops at its first difference, so pages may be missing because of it.
- **Where a panic is read.** The process inside the namespace adds to each answer what standard error has said of a panic since the last one, and after the last request it ends the simulator and looks once more. A panic that comes late is told with the request after which it was seen. An abort with no panic (a stack overflow) ends the process: exit 2, as today.
- **`PAGES` is a list written in `compare_sims.py`**, and `TC` compares it with the simulators both ways. Derived from them at run time, it would shrink in silence with a change of how `web6.py` is written.
- **The sources of a binary** are in the `.d` beside it or, if it has none, in that of the debug build. A copy made without its date passes for a new one: `docs/design.md` says so.
- **`--inside` runs with `-E -s`** in the place of `-I`, so that it can import `_binary.py`.
- **`TC`'s stand-in** is the Python simulator, so both sides answer alike on any Python, and the suite needs no Rust binary.

**The contract.** C4 (`suites_switch`), what changes:

```yaml
  tests/run.py: >-
    names the simulator (and the binary) before the first suite, and with AIROS_SIM=rust starts none
    when the binary is older than a source it was built from, or its sources are not known; its total
    counts the skipped cases of PYTHON_SIM_ONLY, and apart the QEMU suites that skip themselves; it
    fails when a suite prints a FAIL, whatever its exit code, when one checks nothing, when a
    tests/test_*.py is not in its list, and when the cases skipped are not those of the suites it ran
    (none, on the Python simulator)
```

## Verification

**Commands:**
- `python3 tests/test_harness.py` and `python3 tests/test_compare_sims.py`, with `AIROS_SIM=rust` and without, and with Python 3.10 -- pass
- the guards and the tolerances taken away one at a time in a copy -- its suite fails each time
- three faulty clients in copies, 200 devices each -- exit 2 and the reason
- a `panic!` in a copy of the crate, with its own target folder: where the Python raises, and one that ends the process -- exit 1 and the request
- in `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass; 139 tests and the new ones
- `AIROS_SIM_TEST_LATE=5.5 cargo test -p airos-tui-sim --test journal` -- pass
- `python3 -u tests/compare_sims.py --journals $D/journals-after`, then `diff -r $D/journals-before $D/journals-after` -- no difference; empty
- `rust-anything app replay` with the new binary (CI's command) -- 402 of 402; `capture.py --check` -- as the goldens
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then without it -- 0 FAIL, 6 skipped and none; 2,272 OK and the new checks, each named in Implementation Notes
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green

The implementer runs all but the 200-device runs, the two batteries, git and CI, which are the orchestrator's: one at a time, on the charger. Temporaries in `$D`, deleted at the end. IF the code does not behave as this plan says, THEN stop at that point and report it.
