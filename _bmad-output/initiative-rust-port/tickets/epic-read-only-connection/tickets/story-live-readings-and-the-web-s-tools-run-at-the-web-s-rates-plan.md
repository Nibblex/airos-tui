---
title: "Live readings and the web's tools run at the web's rates"
type: feature
ticket: '9'
created: '2026-12-26'
status: done
baseline_revision: '7651a72c71498b5a48a178e14d1439f19f3cf069'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/RULES.md, airos_tui/screens/ui.py, airos_tui/screens/tools.py, airos_tui/screens/nettools.py, airos_tui/screens/airview.py, airos_tui/screens/stations.py, airos_tui/device/airview.py, airos_tui/device/graphs.py, airos_tui/device/tools.py, rust/crates/airos-tui-flows/src/live.rs, rust/crates/airos-tui-flows/src/asking.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/session.rs, rust/crates/airos-tui-flows/src/settings.rs, rust/crates/airos-tui-flows/tests/face/mod.rs, rust/crates/airos-tui-flows/tests/connect.rs, rust/crates/airos-tui-io/src/airos/tools.rs, rust/crates/airos-tui-io/src/clock.rs, rust/crates/airos-tui-io/tests/common/mod.rs, docs/design.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-57, E03-REQ-58, E03-REQ-59, E03-REQ-60, E03-REQ-61, E03-REQ-62, E03-REQ-64, E03-REQ-65, E03-REQ-66, E03-REQ-67, E03-REQ-150; INV-1, INV-3, INV-4, INV-7, INV-9; OKR-3

**Problem:** A `Session` connects, but nothing reads the antenna again nor runs the web's tools: stories 11, 13, 14 and 15 have no flow to open their sections on.

**Approach:** One loop in `live` runs a step at AD-52's rates and gives C18's events. Status, Graphs, Alignment, airView, the site survey, ping, traceroute and the speed test are its steps; Device Discovery and connecting to another antenna are flows of their own. Each is a method of `Session`, compared with the Python's own screen.

## Boundaries & Constraints

**Always:** INV-1 — the Python's requests, in its order and at its times. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-4 — made-up secrets only; the other antenna's password in no event, `Debug` or file. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-9 — every text through `tr()`, compared in both languages. The story's clauses are the rules; its Verification table has the exact inputs of each row below, and each one is a case.

**Never:** a change in `airos_tui/`, `rust/units/` or `airos-tui-testing`; what `airos-tui` prints or sends; what `AirOS`'s methods send or give; story 8's `connect`, `Prompt` and password asked again; a third-party crate that `rust/Cargo.lock` does not have; a difference with the Python beyond the story's six; the session's thread, `Ended`, `catch_unwind` and the dispatch (3.10); Stations, and the station of Graphs (3.13); the station of Alignment, and an airView that is off as it is entered (3.14); the tools' forms, `ipscan.cgi`, the search from this computer (3.15); drawing; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Both" is `tests/watched.rs`: the Python's screen with its own `UI.watch` and the flow get the same written answers, which take the same time on each one's clock; their logs (method, path, body and start of each request) and what they show are compared, in both languages.

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-57, 57.1, 57.4, 57.12 | Graphs | the story's five reads, one lost; random statuses with two stations, one that goes and comes back | the same log; a `Failure` that goes on; after each reading, the Python's lines | Both, `graphs` |
| E03-REQ-57.1, 57.3 | From its start; when it was asked | Status on airOS 8 and 6; a reading and a failure of each section and tool, reads of 0.3 s | the story's times; each has when its read started | `sections.rs`, `each_section_keeps_its_rate`; `tools.rs`, `each_result_has_its_time` |
| E03-REQ-57.2, 57.4, 57.13, 57.14 | Alignment | the story's two rows, airOS 8 and 6 | the same log; the Python's `align_text`, its bests kept | Both, `alignment` |
| E03-REQ-57.6 | A slip | JSON past 1,000 levels in each; a `host` that is a list in Graphs | that `Error::Bug` at once: no `Failure`, no other request | `sections.rs`, `tools.rs`, `speed.rs`, `a_slip_ends_it` |
| E03-REQ-57.8, 57.9, 57.25, 61.5 | Stopped | during the pause, a read that answers and one that fails, in each; the story's places in the survey and Device Discovery | no other read, no wait; what the one under way got; the list of what answered | the same three, `a_stop_ends_it` |
| E03-REQ-57.10, 57.11 | The last status | the story's ten commands | the `Session` has the last one that answered, with its time; one `Snapshot`, or none | `sections.rs`, `the_session_keeps_the_last_status` |
| E03-REQ-58 to 58.2 | Status's first reading | 0.4 s and 3 s after the last status; after Alignment | that status first, with its time and no request; then at 1 s of it, or at once | `sections.rs`, `status_starts_with_the_last_one` |
| E03-REQ-57.15 to 57.18, 57.38 | airView | the story's five rows | the same log; the Python's four views, its "No answer" text and its messages; the status beside, with its time, only where the step read it | Both, `airview` |
| E03-REQ-59 to 59.2 | The password over a reading | refused at the third read, given 30 s later; airView at its status and at its spectrum | nothing in those 30 s; the login and that request alone; the rate from the one sent again | `sections.rs`, `the_password_over_a_reading` |
| E03-REQ-60 to 60.2 | None, or a wrong one | in each section; entered again | a `Failure` with `Refused` that ends; nothing in 60 s; asked again | `sections.rs`, `no_password_ends_it` |
| E03-REQ-60.3 | Any other error there | a login with no answer; a read then rejected; in each section and tool | as any failed request there; no question | `sections.rs`, `tools.rs`, `speed.rs`, `another_error_after_the_password` |
| E03-REQ-60.4, 64.5 | A tool refused | at each of its requests: a cancel, a wrong one, the `Stop` meanwhile | it ends with `Refused`; nothing more is asked for, no stop, no ping | `tools.rs`, `speed.rs`, `no_password_ends_it` |
| E03-REQ-57.2, 57.7, 57.20 to 57.24 | The survey | the story's four rows | the same log; the Python's list in its order, or its error and no list | Both, `the_survey` |
| E03-REQ-57.26, 57.39 | What the scans say | the survey with a lost read; Device Discovery | the Python's text, stoppable, before any request; then only the list | `tools.rs`, `the_scans_say_one_thing` |
| E03-REQ-61 to 61.4 | Device Discovery | the story's three rows | the same log; the Python's list and marks; the first one's error after an empty list | Both, `device_discovery` |
| E03-REQ-57.5, 57.7, 57.27, 57.28, 57.32 | Ping | the story's three rows | the same log; the Python's `ping_text` after each; `Over` with no pause, or a `Failure` that ends | Both, `ping` |
| E03-REQ-57.5, 57.29 to 57.32 | Traceroute | the story's three rows | the same log, each with its target and hop; the Python's `trace_text`; `Over`, or its `error` | Both, `traceroute` |
| E03-REQ-57.4, 57.33 to 57.37, 57.40, 64, 64.1 | The speed test | the story's seven live rows | the same log but for the ticket and the id; the Python's text after each reading, its error, its last box; its stop, once and last | Both, `the_speed_test` |
| E03-REQ-64.2 to 64.4 | Stopped as it starts; a stop that fails | during `remote`, and each `start`; no answer, a 500, a login refused | the story's requests; no question, no error | `speed.rs`, `stopped_as_it_starts`, `a_stop_that_fails` |
| E03-REQ-65 to 65.3 | The pings' thread | each connection in its own thread, a ping of 0.5 s; `remote` refused; stopped in the first ping; over in the second | three pings of 56 bytes, never two requests at once; none after the stop; the command ends after its thread | `speed.rs`, `the_pings_go_beside_it`, `it_ends_with_its_pings` |
| E03-REQ-66 to 66.2 | A helper that fails | the second ping lost; its login refused; one that panics | no other ping, no question, the test ends well; the panic goes up once the work is done | `speed.rs`, `a_ping_that_fails`, `a_helper_that_panics` |
| E03-REQ-67 to 67.2, 67.5 | Another antenna | the story's four addresses, in a namespace; the `Stop` meanwhile | `Switch` with the address as given; the Python's ports in order; nothing if left | `switch.rs`, `another_antenna`, `left_meanwhile` |
| E03-REQ-67.3, 67.4 | Not reached | the story's five addresses | the Python's notice; `Stay`; no request to either | Both, `not_reached` |
| INV-4 | The other antenna's password | a test that ends well, one refused, one that fails | in no event, no `Debug` text, no file | `speed.rs`, `no_event_has_the_password` |
| INV-9 | The texts | all that these flows show | the Python's, in Spanish too | Both; `airos-tui`'s `catalog.rs` |
| E03-REQ-150 | Differences | `docs/design.md` | the story's six, and no other | review: no test reads a list of prose |
| Must not change | `airos-tui` | the binary of before and of after | no difference in the comparisons and both namespace suites | the scripts of Verification, in CI |

</frozen-after-approval>

## Code Map

Read on 2026-12-26 at `7651a72`.

- `src/live.rs` -- C18's `Data`, `Reading`, `Failure`; `prompt`, `channel` and `asking` import it, so its loop knows none of them. `src/asking.rs` -- `Asking::{clock, send, stopped, progress, tell}`; its `stop` is private: it needs an accessor. `src/channel.rs` -- `What::{Reading, Failure, Over, Data, Snapshot}`, `End::{Stay, Switch}`, `Command` (with no `SwitchTo` yet). `src/session.rs` -- `Session::request` asks the password, and gives `Refused` for a cancel, a second refusal and a stop; every field of `Session` is public, so a test builds one with no connection. `src/settings.rs` -- `Tools`.
- `airos-tui-io` -- `airos/tools.rs`: `airview_data`, `site_survey(again)`, `device_discovery(ms)`, `ping_once`, `traceroute_hop`, `speed_test(&[(&str, &str)])`; `airos/mod.rs`: `reachable`, `WEB_PORTS`, `unless_failed`; `status()` on both airOS. `Error::from_unit` for a unit's `Err`. `Stop::child`.
- Units to reuse -- `device-graphs`: `LinkGraphs::feed` (`Clone`), `chart_lines`. `device-airview`: `AirviewSession::{new, wants_status, give_status, give_read}`, its public `blocked`, `error`, `interval`, `model`; `AirviewData::instant_frame`; `airview_text`. `device-tools`: `align_link`, `align_text` (it updates `best`), `survey_aps`, `ANTENNA_DISCOVERY_SCANS`, `merge_found`, `found_list`, `found_addresses`, `ping_text`, `trace_row`, `trace_text`, `TRACE_MAX_HOPS`, `PING_SIZE`, `speedtest_values`, `speedtest_done`, `speedtest_text`. `device-client`: `url::urlsplit`. `core-config`: `int`, `js_parse_float`, `py::{py_str, truthy}`.
- `airos_tui/screens/` -- `ui.py`: `UI.watch`, `_live`, `LiveScreen` (`rows`, `draw`, `key`). `stations.py`: `graphs_screen`. `tools.py`: `align_antenna`, `antenna_discovery` (`mine`), `_antenna_scan`, `_survey_scan`, `_switch_to`. `nettools.py`: `_run_ping`, `_run_traceroute`, `_run_speedtest`, `_speedtest_ping`. `airview.py`: `airview_tool`.
- `tests/face/mod.rs` -- `Hands` (a clock that does on its way what the user does), `Log`, `Site`; `tests/connect.rs` -- how the Python's screens run beside a flow. `common/mod.rs` -- `Web::of_requests`, `Crowd` (a thread for each connection), `outside`, `python`.
- The simulator reads `/dev/urandom` for its tokens (`airos-tui-sim`'s `device.rs`): the ticket and the id do the same, with no crate.
- The simulator's spectrum has 648 frequencies and 64 powers: 190 KB of JSON, and about 0.7 MB in an `AirviewSession`.

## Tasks & Acceptance

**Execution:**
- [x] (orchestrator) `/var/tmp/e03s9-build/airos-tui-before` -- the debug binary of the baseline -- "Must not change"
- [x] `rust/crates/airos-tui-flows/Cargo.toml`, `rust/Cargo.lock` -- `device-graphs` and `device-airview`, with no default features -- the lock gains no package
- [x] `src/live.rs`, `src/asking.rs`, `src/channel.rs` -- the loop, each section's `Data`, `Asking::stop`, `Command::SwitchTo` -- E03-REQ-57 to 57.9, 67.1
- [x] `src/session.rs` -- a request with the time when it was last sent; what a command reads through, which keeps the last status and gives its `Snapshot` at the end -- E03-REQ-57.3, 57.10, 57.11, 59.2
- [x] `src/sections.rs`, `tests/stage/mod.rs`, `tests/{sections,watched}.rs` -- first Graphs alone, beside the Python; then Status, Alignment and airView -- E03-REQ-57.12 to 57.18, 58 to 60
- [x] `src/scans.rs`, `tests/tools.rs`, `tests/watched.rs` -- the survey and Device Discovery -- E03-REQ-57.20 to 57.26, 61
- [x] `src/probes.rs`, the same tests -- ping and traceroute -- E03-REQ-57.27 to 57.32
- [x] `src/{speed,helper}.rs`, `tests/{speed,watched}.rs` -- the speed test and its pings' thread -- E03-REQ-57.33 to 57.40, 64 to 66
- [x] `src/switch.rs`, `tests/{switch,watched}.rs` -- another antenna -- E03-REQ-67
- [x] `src/lib.rs`, `docs/design.md` -- the crate's map; the six differences -- E03-REQ-150
- [x] (orchestrator) in a scratch clone, one fault at a time: each rate, end, request, stop and time. Each one alone fails a test
- [x] (orchestrator) this plan's Implementation Notes -- the CPU time of 60 s of airView's loop in both programs -- E03-REQ-57.19

**Acceptance Criteria:**
- E03-REQ-57: IF a flow of this story repeats a read, THEN it shall repeat it through `live`'s loop alone.
- E03-REQ-62: IF a flow waits, THEN it shall wait through the `Clock` alone, and no test shall wait for a real second, but for a helper thread or `reachable`.
- E03-REQ-57.19 (OKR-3): WHEN the story ends, this plan shall hold both CPU times, measured on the uConsole, with an optimized build.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `rust/units/` or `rust/crates/airos-tui-testing/`.

## Implementation Notes

**The CPU of 60 s of airView's loop (E03-REQ-57.19, OKR-3).** Measured on the uConsole on 2026-12-26 and 27, on the charger, against the Rust simulator in its own process on 127.0.0.160, which has a new spectrum each second (135 KB, 56,661 numbers). The Rust is the release profile, and draws one view at each reading; the Python is its `airview_tool` with `UI.watch`, in a terminal of 100 by 32. Each figure is the process's CPU time in those 60 s:

| Window | Before `device-client`'s fix: Python, Rust | After it: Python, Rust |
|---|---|---|
| Waveform | 8.35 s, 6.29 s: 75 % of the Python's, 10.5 % of one core | 8.01 s, 2.00 s: 25 %, 3.3 % of one core |
| Waterfall | 8.07 s, 6.12 s: 76 %, 10.2 % | 7.95 s, 2.01 s: 25 %, 3.4 % |

- **What it found:** nearly all of each reading was `device-client`'s JSON decoder (E02), which made `Value`s for NaN and the infinities, three maps, for each number that it read. The maintainer had it fixed at once, in a commit of its own (2026-12-27): `airview_data` goes from 118 to 18 ms. `rust/units/` changes in that commit alone.
- **What the copy costs:** 0.4 ms for each reading's `AirviewSession`, of about 22 ms in all: the model takes 3.5 and the drawing 0.2.
- **How often each one reads:** the Python 54 times in those 60 s, and the Rust 56 and then 85. At the web's rates a faster reading ends sooner, so more of them have nothing new, and wait 0.4 s in place of 0.8.
- No interface draws yet: story 16 grades OKR-3 with `bench.py`.

## Plan Change Log

- 2026-12-26, in review, by the maintainer: a sixth difference with the Python, in the frozen block too (Never, and the row of E03-REQ-150). An airView that is left while its status is read asks for no spectrum, as E03-REQ-57.8 says; the Python looks at its keys after both requests. The code already did it: only the documents and a comment change.

## Review Triage Log

Review of 2026-12-26: one lens, 5 findings, one of the orchestrator's own reading and one of the planted faults. Entries: P1 to P5, patches; I1, for the maintainer, who accepted a sixth difference; the rest is this plan's own pending work, or rejected. After the patches, all of Verification passed on 2026-12-27: 394 Rust tests, no difference in any comparison, and the battery with 2,806 OK and none failed.

| # | Lens | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|
| 1 | quick | An airView left while its status is read asks for no spectrum, and no difference says it | medium | true: `airview_step` gives none, and `AirviewSession.step` makes both requests before `UI.watch` looks at its key | I1 |
| 2 | quick | The test of airView's next status passes also if it counts from the refused one | medium | true: that step starts 1.05 s after the one sent again, late by both times. The code is right | P1 |
| 3 | quick | This plan has no CPU measure and no planted faults | false | they are the orchestrator's tasks, done after the review; no defect in the code | reject |
| 4 | quick | `of_unit` has two copies, and `notices.rs` writes it three times more | low | true: the same body in `airos-tui-io`'s `airos/read.rs` (AD-47) | P2 |
| 5 | quick | `progress` has two copies | low | they build the same `Progress`, but one ends the connection if it was stopped and the other goes on: two functions, and one for both would take a parameter | reject |
| 6 | quick | No test has an address with the port 0 | medium | true: without the filter of `web_of` every test passes. The code is right | P3 |
| 7 | orchestrator | Device Discovery looks at the status's `interfaces` after its requests | low | true: the Python makes `own` first, so with one that is no list it fails with nothing sent (INV-1) | P4 |
| 8 | planted faults | Five faults of the 124 failed no test: airView refused at its status, or while its message is shown; its reading with no status beside; a survey refused past its 60 s; a device whose MAC is written as the status has it; the figures of another speed test, whose answer in the test was two bytes shorter than it said, so both programs took it as lost | medium | true: each one passed every suite. The code is right in all five | P5 |

**The planted faults** (2026-12-27, one at a time in a scratch clone, `/var/tmp/e03s9-build/faults.py`): 124, of each rate, end, request, stop and time. 122 fail a test, the five of row 8 after its patch. Two change nothing that can be seen: the speed test's stop sent through `Session::request`, which asks nothing once the command is stopped; and a ping's `time` read whether or not it has a `timeout`, as `ping_once` never gives both.

Pushed to `rust-port` on 2026-12-27, with the maintainer's yes: `b313902` (the decoder) and `932d8e6`. CI's run 52162164326 is green in its five jobs, x86-64 and ARM, and the release's run 52162164251 builds and proves both targets, with no draft, as there was no tag.

## Design Notes

- **The loop and its step.** The step says what it read, when it was asked and what comes then; the loop has the clock, the `Stop` and where its events go:

  ```rust
  pub(crate) struct Step { pub when: f64, pub got: Result<Data, Error>, pub then: Then }
  /// `Over` after an error is a failure that ends.
  pub(crate) enum Then { FromStart(f64), FromEnd(f64), Over }
  ```

  A step gives none when its command was stopped between two requests. The loop itself ends at a `Refused`, whatever `then` says, and gives a `Bug` back as its command's error. An error of a unit outside a request (`feed`, `give_read`, `survey_aps`) is the command's too: the Python does not catch it there.
- **The survey's events** go to a function that lets through only a `Failure` that ends. A read lost past its 60 s, with fewer than three in a row, is a step that is over, not a failure.
- **The `Session` changes at the end** (AD-53): a command keeps its last status apart, and writes it, with its time, as it ends, also with an error.
- **airView's reading has a copy of the `AirviewSession`,** about 0.7 MB each 0.8 s, so the interface draws its own and shares nothing with the loop. The Python draws once a step, and each waveform shows the next frame: the loop moves its frame once after each step with no message, so each copy starts where the Python would be. After a `Failure`, the interface puts its text in its copy's `error`. The measure says what the copy costs.
- **`align_text` keeps the bests:** the loop calls it for that alone, and does not write that rule twice.
- **Ping and traceroute** give their results as `Vec<Arc<Fields>>`: a ping has no most count, and each reading has them all.
- **Device Discovery gives its list however it ends** (C19), also before its `Refused`, but for a slip.
- **The speed test's helper** gets a child of the command's `Stop`, which the flow also sets at the first refusal, before the question, and as it ends with an error: it asks for no other ping, also if the password is then right (E03-REQ-65.3). `helper::beside(helper, work)` runs both, waits for the thread and gives its panic on; a test gives it a helper that panics. The stop goes straight to the client, so that nothing is asked; a slip in its answer goes up, as in the Python.
- **`Both`:** each side uses its real client on a written web. Each answer says how long it takes: the web moves the flow's clock, and a wrapper of the Python's `_raw` moves the Python's. Its fake `LiveScreen` gives the key at the story's time; its clock adds a nanosecond to each wait, or a sum of decimals may never reach the second. `AirviewSession` gets its clock by itself, as it takes it when its module is read. The web writes the request's ticket in its answer. A flow's thread has ended when nobody else holds its client.

## Verification

Never two `cargo` at once; debug builds only, but for the measure; each test run under `timeout`; temporary files in `/var/tmp/e03s9-build/`, deleted at the end. The implementer runs the first four; the orchestrator the rest, one at a time, on the charger, with the free space looked at before, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-flows --locked` -- passes
- `cargo test -p airos-tui --test modules --test catalog --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust /var/tmp/e03s9-build/airos-tui-before --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end

**Manual checks:**
- The measure: the Rust simulator in its own process on 127.0.0.160; airView's loop for 60 s in an optimized build of a scratch clone, drawing one view at each reading, and the Python's `airview_tool` with `UI.watch` in a terminal of `tmux`; the CPU time of each process, of `/proc/<pid>/stat`, with the charger on and nothing else running.
