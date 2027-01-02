---
title: "Alignment and airView complete UJ-1"
type: feature
ticket: '14'
created: '2026-12-31'
status: done
baseline_revision: '003c71ef68509ad85e25a190f68862208b4ec1cb'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-alignment-and-airview-complete-uj-1.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-stations-and-graphs-show-the-link-s-other-ends.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, airos_tui/screens/tools.py, airos_tui/screens/airview.py, airos_tui/device/tools.py, airos_tui/device/airview.py, airos_tui/device/system.py, tests/compare_journals.py, tests/tls_front.py, docs/design.md, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/graphs.rs, rust/airos-tui/src/sections/live.rs, rust/airos-tui/src/sections/status/mod.rs, rust/airos-tui/src/ui/meter.rs, rust/airos-tui/src/ui/sheet.rs, rust/airos-tui/src/ui/tabs.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/live.rs, rust/crates/airos-tui-flows/src/sections.rs]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-78, E03-REQ-121, E03-REQ-125, E03-REQ-126, E03-REQ-127, E03-REQ-128, E03-REQ-129, E03-REQ-137, E03-REQ-138, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-149, E03-REQ-150, E03-REQ-151; INV-1, INV-3, INV-7, INV-9; OKR-3

**Problem:** The Rust `airos-tui` reads the alignment and airView in its session's thread, but no section shows them, and neither does its first status, its question or what it says when airView does not run. So UJ-1 stops at Status, and nothing compares it whole with the Python, nor airOS 6 over HTTPS.

**Approach:** Two sections more in the panel, Alignment (big figures, their meters and how far each is below its best) and airView (four tabs over one reading), on flows that start as the Python's do. Then three journeys: UJ-1 whole, and airOS 6 over HTTP and over HTTPS up to Alignment.

## Boundaries & Constraints

**Always:** INV-1 — each section sends the Python's requests, in its order and at its rate. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-9 — every text through `tr()`, the Python's msgid where it has one; the three new entries of E03-REQ-142.4 and no other. The ticket's clauses are the rules, and each input of its Verification table is a case.

**Never:** a change in `airos_tui/`, `airos_simulator/`, `rust/units/` or `rust/crates/airos-tui-sim/`; what Status, the stations' section and Graphs read and show, but for Status' help on airOS 6; the other eight journeys of today; Tools (story 15); what the documents promise of airOS 6 over HTTPS, `emu6`, README.md, the release's notes and the grade of OKR-3 (story 16); a package from outside the repository; a difference with the Python beyond the ticket's eight; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Drawn": `TestBackend` at three sizes, in both languages and both sets of colors. "Script": the real sections, on commands that the test answers and a clock of the test. "Web": the session's own thread, on a web of written answers. "Python": beside the Python's functions or screens.

| ID | Scenario | Expected Output / Behavior | Kept by (`rust/airos-tui/tests/` unless said) |
|----|----------|---------------------------|---------|
| E03-REQ-121 to 121.6, 121.9, 121.10 | The boards of `airview_offered`'s cases, given by the login or read later; airOS 6 | the ticket's panels, at the first progress and as Status opens; no request more than today | Web, `connecting.rs`; Python, `airos-tui-flows/tests/connecting.rs` |
| E03-REQ-121.7, 121.8 | `?` in Status on each airOS; ↑↓ over every section for 5 s | three sentences on airOS 6 alone; each one's entry of the Python's menu; no request | Script, `status.rs`; Web, `connecting.rs` |
| E03-REQ-126 to 126.3, INV-1 | Webs of 0, 0.3 and 1.5 s; a read of 12 s that fails; left with a request under way; airOS 6 | a status, one at once, then one 1 s after each ends; no second one at once on airOS 6; the first one counts for no best | Python, `airos-tui-flows/tests/watched.rs`; Web, `live.rs` |
| E03-REQ-126.4, 129.4 | A first status that fails, slowly and at once, with a 500 too | `…` or "Waiting for its first data…" under the line; one more each second, and the next request at once after the first answer | Script, `alignment.rs`, `airview.rs`; Python and Web, `watched.rs`, `live.rs` |
| E03-REQ-126.5, 126.22, 121.8 | The panel as each one is entered; Tab twice, Esc, ← in Alignment | hidden, shown, hidden, shown with the focus, with its sentence and nothing of its readings | Drawn, `alignment.rs`, `airview.rs` |
| E03-REQ-126.6 to 126.8, 126.12, 126.15 to 126.17 | The statuses of `device-tools`' tests, and 200 random ones | every text of `align_text`, once, on its side, with the warnings before the last line | Python, `alignment.rs` |
| E03-REQ-126.9 to 126.12, 126.23 to 126.25 | The ticket's windows and signals; no signal; nobody answering; the ten digits | big figures where the ticket says, else a row each; no size that changes with the line of no answer | Drawn, `alignment.rs`, `sheet.rs` |
| E03-REQ-126.13, 126.14, 126.18, 126.19 | The ticket's ten readings; entered again | each best and its distance; the bests that come back with the link; new ones as it is entered again | Python, `alignment.rs` |
| E03-REQ-127 to 127.3 | 0, 2, 3 and 30 dB below; no signal; both warnings | green, green, yellow, yellow, ink, each side its own; the warnings yellow, with `!` | Drawn, `alignment.rs` |
| E03-REQ-126.20, 126.21 | Names of 32 and 64 columns, and of wide characters; every warning; ↓, End and three readings | nothing cut; the same first line as it reads | Drawn, `alignment.rs` |
| E03-REQ-125, 125.6 to 125.9 | 0, 1, 2, 3 and 41 stations; some with no name, signal or MAC; one that leaves, moves and comes back; Esc; 20 s with the question open | the Python's question, or none; that station by its MAC, or the first of each status; Esc gives the focus to the panel; nothing sent meanwhile | Python, `watched.rs`; Web, `live.rs`; Script, `alignment.rs` |
| E03-REQ-128 to 128.3, INV-1 | 30 reads with ←→ and without, also under a request; entered again | the same requests at the same times; every view with all the reads; the first tab, with none of before | Web, `live.rs`; Script, `airview.rs` |
| E03-REQ-128.1, 128.4 to 128.6, 128.10 | The spectra of `device-airview`'s tests in each view and size; noise of 0, 1, 6 and 60 rows, in two time zones | `airview_text`'s lines, the title and the legend whole, 4 rows of chart or more; the tabs in a row, or one with "(1 of 4)" | Python and Drawn, `airview.rs` |
| E03-REQ-128.7 | Readings of three frames and of two; a new size, `c`, `?`, → and ← between them | the frames 1, 2, 3, 1, 2 and 2; the same marks after the rest | Python, `airview.rs` |
| E03-REQ-128.8, 78 | Each view in both sets of colors, and on Linux's text console | ink; `#` for `▓` | Drawn, `airview.rs` |
| E03-REQ-128.9 (OKR-3) | 60 s of each view and of Alignment, optimized, on the uConsole, on battery | the CPU time of each in Implementation Notes, with no threshold | By hand, once |
| E03-REQ-129 to 129.3, 129.6 | Each `services.airview` as it is entered, with the radio on and off; 60 s; ←→; entered again | the views for 2 and "2"; else one request and the Python's text, in ink, with no age, under the tabs | Python and Script, `airview.rs`; Web, `live.rs` |
| E03-REQ-129.1, 129.5, INV-1 | airView entered while it runs; left during each status; turned off, and its radio on, while it is open | a status, then a status and a spectrum at once; no request after it is left; the message over each tab until a reading has none, and the reads of before | Python, `watched.rs`; Web, `live.rs` |
| E03-REQ-137.13, 137.14, 138.11 | A web of 1.5 s, on each airOS, for 10 readings | `…` or "Waiting for its first data…" until the first reading; never a line of no answer | Web, `live.rs`; Drawn, `alignment.rs`, `airview.rs` |
| E03-REQ-137.15, 137.16 | The bar in each state of both sections | what Status says of that link; nothing before the first reading, nor after a status of airView that failed | Script, `alignment.rs`, `airview.rs` |
| E03-REQ-137.17, 137.18 | What a unit refuses, at first and after 10 readings; what only Status or the bar refuses | "Unexpected error" once, and no request after it; the readings go on | Web, `live.rs`; `airos-tui-flows/tests/sections.rs` |
| E03-REQ-138, 138.8 to 138.10 | Story 11's cases of no answer, an error and a refused password, in both | what they say of Status, with no green nor yellow; the age in Alignment's heading, and in the view's title or message; the same station, bests, tab and reads after the password | Script, `alignment.rs`, `airview.rs`; Web, `live.rs` |
| E03-REQ-78, 137, 141 to 143, INV-9 | Every state, the question and `?`; the console; the catalog | whole, or scrolled; three new entries | Drawn, `alignment.rs`, `airview.rs`; `catalog.rs` |
| E03-REQ-144 to 151.1 | The eleven journeys; the Python in the Rust's place | equal but for the named differences; no box of an unencrypted connection over HTTPS | `tests/compare_journals.py` |
| E03-REQ-146.2, 151.1 | Journals by hand of a step cut after a status, and with no spectrum more; clients of other TLS | the cut after the next spectrum; "no more requests came"; both refused | `tests/test_compare_journals.py` |
| E03-REQ-146, 146.3 | A Python with no first status in Alignment, and one that asks for the status with each spectrum | a difference in each one's step | By hand, once, in Implementation Notes |
| E03-REQ-150, 150.5 | What is written | the ticket's eight differences, and no sentence that says the opposite | Review: no test reads prose |

</frozen-after-approval>

## Code Map

Read on 2026-12-31 at `003c71e`, each at the file and line given. `flows/` is `rust/crates/airos-tui-flows/`, and any other path is of `rust/airos-tui/src/`, unless said. What was not checked says `unverified`.

**The flows**
- `flows/src/sections.rs:62,143,162` -- `read_graphs`, `ends` and `which`: the model of a first status with its question. `:96`, `read_alignment` takes the MAC from its caller; `:132,177`, `read_airview` and `airview_step`, which reads a status and a spectrum in one step and already moves the frame once a reading.
- `flows/src/runner.rs:122`, `enter` -- the only caller in `src/`: with no MAC, and with the session's last status. In tests: `flows/tests/{sections,runner,watched}.rs`.
- `flows/src/live.rs:23,187` -- `Data` and `repeat`. `Then::FromStart(0.0)` is "at once"; `Then::Over` gives `Over`; a refused login ends it by itself.
- `flows/src/session.rs:115,171,183` -- `made` drops the status that a unit refused, and makes its error the end.
- `flows/src/look.rs:85,139,166,208` -- `link`, `is_ap`, `others` (the stations with a MAC) and `charts`, whose `parted` cuts a unit's line: the model for `align_text`.
- `flows/src/connect.rs:43,47,236` -- `Connected` goes before the board is read, and the first `Snapshot`, with it, before the command ends. `rust/crates/airos-tui-io/src/airos/read.rs:89`, `board_info`, asks only where the login's `boardinfo` is no object and no text with `=`; nothing says so without asking. Other `Connected`s: `rust/airos-tui/tests/stage/mod.rs:258`, `tests/real/mod.rs:289`, `tests/app.rs:515`.

**The units, which stay as they are**
- `rust/units/device-system/src/port/device.rs:102`, `airview_offered`. `flows/Cargo.toml` has `device-system` and `device-airview` already.
- `rust/units/device-tools/src/port/align.rs:68,149` -- `align_link` takes the MAC as a text. `align_text` gives the title, a blank line, each side's line and its chains (two spaces before them), and then, each after a blank line, the noise with the CINR and the warnings (`⚠ `). The name of the title is its only free text.
- `rust/units/device-airview/src/port/session.rs:48,83,184` -- `airview_running`, `airview_off_text`, and `airview_text`, which changes the session that it draws and moves its frame. It leaves the chart `width - 10` columns and `height` less its head less 2 rows, 4 at least; the waveform alone gives its legend two lines where it is narrow. It wants the UNIX time and a `LocalTime` (`views.rs:32`).
- `views.rs:36,273` -- `d3_ticks` and `noise_lines` can refuse what `give_read` took, so the thread has to try the four views.

**The interface**
- `app/section.rs:75,81,139` -- `hides_panel`, `is_over`, and `Owner::panel`, called only from `app/state/came.rs:187`, `arrives`; a `Snapshot` (`:35`) goes only to the section.
- `sections/graphs.rs` -- the model of both sections. `sections/live.rs:113,162`: `says` writes on a `Sheet`, and `state` is `Old` once the command ended.
- `ui/sheet.rs:44,188,205,269` -- values, `lines` (which gets no height), `draw_said`, `headed`. Its rows leave 2 columns for the scroll mark, and `METER` stops a meter at 40. 435 lines.
- `ui/meter.rs` takes any color. `ui/tabs.rs` does all of E03-REQ-128.1. `ui/text.rs:64,96`, `width` and `wrap`.
- `ui/frame.rs:252,263` -- with the panel hidden, the content is the window less 2 columns and 4 rows: 96×26 at 98×30, 84×25 at 86×29. So 25 rows are a window of 29, and two sides of 40 columns, 4 apart, one of 86. In a small window, 59×16 at 60×18.
- `rust/crates/airos-tui-io/` has `jiff`, and no function that gives the local hour of a UNIX second (`grep jiff`).
- `rust/crates/airos-tui-catalog/locales/es.json` has every msgid of both sections but the three new ones (`grep`).

**Tests**
- `flows/tests/watched.rs:683,786,840` -- the Python's `align_antenna` and `airview_tool` beside the flows, both with their first status given by hand; `flows/tests/stage/mod.rs:436` names the data.
- `tests/connecting.rs:660` and `tests/list.rs:586` hold today's panel; `tests/graphs.rs`, `tests/live.rs`, `tests/real/mod.rs`, the models.
- `tests/compare_journals.py:157,168,254,534,614,648` -- `Step`, `Journey`, the airOS 6 journey, `inside` (journeys leave it before the TLS front), `goes_through`, and `cut`, which ends a live step after any request. The Data folder of a case is its `data`, as `$XDG_DATA_HOME` (`_apart.py:224`), so `recent.json` goes in `data/airos-tui/`. With one, the Python opens on its menu, whose `n` is "Another address…" (`airos_tui/cli.py:404`), and the Rust with the focus on that device.
- `tests/tls_front.py:47`, `context(folder, key, low, high, ciphers)`, has all that E03-REQ-151.1 needs. Tried on 2026-12-31 in `unshare -rn`: through it, with TLS 1.2 and `ECDHE-RSA-AES256-GCM-SHA384` alone, today's Rust binary finds the simulator of airOS 6 with `--active-scan`. Its login that way is `unverified`.
- `rust/crates/airos-tui-sim/src/control.rs:397,495` -- `POST /__sim/state` takes `{"set": {"airview_period": 3600}}`.
- `tests/test_compare_journals.py:523,526,774` -- "there are nine", the one live step, and `SIX`, the first journey of airOS 6, in whose step `'connecting, and Status'` it plants its faults.

## Tasks & Acceptance

**Execution:** each step ends with its tests passing.
- [x] (orchestrator) a copy of the baseline's debug binary, out of the repository, once `tests/_binary.py` says that it is today's code -- "Must not change"
- [x] `rust/crates/airos-tui-io/src/{clock,airos/read}.rs` and their tests -- the local hour and minute of a UNIX second, beside Python's `time.localtime`; the board that the login gave, with no request, which `board_info` uses too -- E03-REQ-121.9, 128.4
- [x] `flows/src/{channel,connect,live,look,runner,sections}.rs`, `flows/tests/{connecting,sections,runner,watched}.rs`, `flows/tests/stage/mod.rs` -- what `Connected` says of airView; Alignment with its first status, its question and its station; airView with its first status, its message and an event for each answer; the parts of `align_text`; `align_antenna` and `airview_tool` whole beside the flows -- E03-REQ-121.6, 125, 126.1 to 126.4, 129 to 129.5, 137.17, 137.18, 138.11, INV-1
- [x] `app/section.rs`, `app/state/came.rs`, `sections/{antennas,mod,status/mod}.rs`, `rust/airos-tui/tests/{app,connecting,list,status,stage/mod,real/mod}.rs` -- the panel's five sections, the row that comes with the first `Snapshot`, and the help of airOS 6 -- E03-REQ-121 to 121.10
- [x] new `ui/figure.rs`, new `ui/said.rs`, `ui/{mod,sheet}.rs`, `sections/live.rs`, `tests/{sheet,look}.rs` -- the big digits; a row of figures in a sheet, big or small; the line over old data, for a sheet and for airView -- E03-REQ-126.9 to 126.12, 126.23 to 126.25, 138.8
- [x] new `sections/alignment.rs`, `rust/crates/airos-tui-catalog/locales/es.json`, new `tests/alignment.rs`, `tests/{live,catalog}.rs` -- Alignment -- E03-REQ-125 to 127.3, 137.13, 137.15, 138.8 to 138.10, 141.6, 142.4
- [x] new `sections/airview.rs`, new `tests/airview.rs`, `tests/live.rs` -- airView -- E03-REQ-128 to 129.6, 137.14 to 137.18, 138.8 to 138.11, 141.7
- [x] `tests/compare_journals.py`, `tests/test_compare_journals.py` -- `recent.json`, the front and its TLS, the cut after a spectrum, the still spectrum, and the three journeys -- E03-REQ-144 to 149, 151, 151.1
- [x] `docs/design.md`, the doc comments of `rust/airos-tui` and of `airos-tui-flows` -- the eight differences, the map, the eleven journeys -- E03-REQ-150, 150.5
- [x] (orchestrator) the CPU time of E03-REQ-128.9; the two changed copies of the Python of E03-REQ-146; in a scratch clone, one planted fault at a time in each new rule: each one alone fails a test

**Acceptance Criteria:**
- E03-REQ-126, E03-REQ-128: WHEN the user connects to the simulator, the program shall draw both big figures in Alignment, green and "0 dB below the best", and airView's four views with ←→ as the seconds pass.
- E03-REQ-148: WHEN `tests/compare_journals.py` runs, it shall find its eleven journeys equal, but for C21's named differences.
- OKR-3: WHEN the story ends, Implementation Notes shall hold the CPU time of 60 s of each view and of Alignment.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `airos_simulator/`, `rust/units/` or `rust/crates/airos-tui-sim/`, and the searches with no screen shall do what the baseline's binary does.
- WHEN the story ends, the maintainer shall look at Alignment from two meters on the uConsole, and at both sections on Linux's text console, on the simulator.

## Implementation Notes

- 2026-12-31. The baseline's binaries are in `/var/tmp/airos-14-base/`, built from `003c71e` (`tests/_binary.py`, `outdated`: none).
- 2026-12-31. Out of the Code Map: `rust/Cargo.toml` has `opt-level = 2` for `airos-tui-device-client` in debug builds alone. With none, that unit's JSON took 0.13 s of each spectrum on the uConsole, and airView's step had 0.588 s between two spectra against the Python's 0.497: 18 %, where E03-REQ-146 lets pass 20 %, and one run of four was a difference. With it, 0.471 against 0.493 to 0.497, four times of four. The unit, its gate and the released binary are as they were.
- 2026-12-31. `compare_journals.py` found that airView's wait started once the four views had been tried, against the ticket's eighth difference: on a test's clock, that work takes no time. It is counted now from the end of the read, and `airview_waits_from_the_end_of_its_read` (`flows/tests/watched.rs`) has a clock on which the work takes some.
- 2026-12-31. Verification, before the review: `cargo test --workspace` 710 passed, with 17 that are the children of other tests; fmt, clippy, the build, `capture.py --check`, `compare_sims.py`, both of namespaces, `compare_programs.py`, `compare_random.py`, and `compare_journals.py --rust "python3 -m airos_tui"` with no difference; the battery 2940 OK, 0 FAIL, 0 skipped. Two builds, the baseline's and this one, give no difference in `compare_random.py` ("Must not change"). Each row of the matrix has a test that ran and passed.
- 2026-12-31. The two changed copies of the Python (E03-REQ-146, 146.3), in the Rust program's place: with no first status in Alignment, a difference in its step, every 0.81 s and every 1.01 s; with a status for each spectrum, a difference in airView's, every 1.18 s and every 0.49 s.
- 2026-12-31. Seen once, its cause not known: the first run of `compare_journals.py` after the build found a difference in Alignment, in UJ-1, as the Python read every 8.27 s and the Rust every 0.81 s. It was the Python that stopped, for 37 s: systemd has its pane 61 s long in place of 24, with the same CPU time, and the Rust's as always. No clock changed. It did not come back in 17 more runs of that journey, with the disk busy or right after another long build too. What stopped is no code of this story, and the script says it as a difference, as it has to.
- 2027-01-01. The patches of the review, P1 to P16 and M1, are in, and read. The implementer ran the suites of the files that changed (`sections`, `watched`, `alignment`, `airview`, `sheet`, `live`, `catalog`), fmt and clippy of both packages. All of Verification is to be run again, as the code changed: nothing of it ran after them yet, for lack of a charger. After it: the faults of rows 28 to 37 again, on the patched tree; an optimized build; and the CPU of E03-REQ-128.9 on battery, with `/var/tmp/airos-14-runs/cpu.py`.
- 2027-01-01. The planted faults made the uConsole run out of memory once: a test that never ends outlives a `cargo` that is killed, and takes more and more. They run now each in a scope of `systemd-run --user`, whole ended after 400 s, with `prlimit --data`: this kernel has `cgroup_disable=memory`, so `MemoryMax` does nothing.
- 2027-01-01. All of Verification again, on the patched tree: fmt, clippy, build, `capture.py --check`, `compare_sims.py`, both of netns, `compare_programs.py`, `compare_random.py` (also against the program of the baseline), `test_compare_journals.py` and `compare_journals.py` (23 cases, 0 differ; the Python beside itself too) pass; the two changed copies of the Python give the difference they should; the battery with e2e: 2940 OK, 0 FAIL, 0 skipped. The workspace: 717 tests pass. In its one run, 711 did and 6 of `ends.rs` and `opens.rs` failed, as it was started with `nohup` in the background: SIGHUP, SIGINT and SIGQUIT came ignored, and the program leaves an ignored signal as it is. The same two binaries pass whole with the signals as they are by default, and fail in those 6 with the three ignored.
- 2027-01-01. The faults again, on the patched tree: those that had shown a gap, and some on the patches, 20 in all. 18 failed a test at once; the other 2 were planted wrong (the computer's clock of the tests runs backwards, so a `max` undid one; the other left the digits' room in its place), and fail one once planted well. So each new rule, alone, fails a test, but for the faults of rows 38 and 39, which change nothing that can be seen or take a panic.
- 2027-01-01. E03-REQ-128.9 (OKR-3): the CPU time of 60 s of each, on the uConsole, on battery (52 to 50 %), in the optimized build (`--release`, 4.2 MB), at the size of window of the journeys, on the debug simulator, in a namespace, with a new spectrum each second. No threshold here: story 16 grades it.

  | Section | CPU in 60 s | Of a core | Requests (spectra) | Most memory so far |
  |---|---|---|---|---|
  | Status, to compare | 0.28 s | 0.5 % | 60 | 6.4 MB |
  | Alignment | 0.29 s | 0.5 % | 59 | 6.4 MB |
  | Waveform | 2.67 s | 4.4 % | 127 (85) | 16.4 MB |
  | Waterfall | 2.77 s | 4.6 % | 127 (85) | 16.5 MB |
  | Minute Peak | 2.86 s | 4.8 % | 128 (86) | 16.5 MB |
  | Hour Average | 2.67 s | 4.4 % | 128 (86) | 16.6 MB |

  Against the epic's bands, with this tool and not with `bench.py`: the CPU of airView is about 30 % of the Python's (14.7 and 14.8 % of a core), in OKR-3's Passable. Its memory is over OKR-2's 15 MB, which this story does not own: 6.4 MB until airView, 15.6 MB with its first spectra, 16.6 MB at the end. With one arena of glibc (`MALLOC_ARENA_MAX=1`) it is 1 MB less, so most of it is the program's. In `deferred-work.md`, for story 16.
- 2027-01-01. The check beyond the criteria, by the maintainer, on the optimized build and the simulator. Asked whether Alignment reads well from two meters on the uConsole, whether airView's four tabs are clear, and whether both look well on Linux's text console, they said that all seems to look well. The figures keep their size.
- 2027-01-01. Pushed to `rust-port` with the maintainer's yes: `64f9985`. The release's run 53215366982 is green on both architectures, with the 23 cases of `compare_journals.py` equal; the tests' run 53215366798 failed in one test on x86_64, `the_password_over_these_two`. The test was wrong, not the program: it waited for the age to go away, which the status does, and asked at once for the row of the spectrum that comes after it. With 15 ms before each spectrum it failed 3 times of 3, on the same line; it waits for the row now, and passes with the 15 ms, as the other 25 of `live.rs` do. With 300 ms four others fail, as `asked` gives each answer 30 ms; they were left as they are.
- 2027-01-01. `e776e24`, pushed with the maintainer's yes: CI's run 53223406196 is green in its five jobs, and the release's run 53223406194 builds and proves both targets, with no draft, as there was no tag.

## Plan Change Log

- 2027-01-01, in review, by the maintainer: the Spanish text of "{n} dB below the best" is "a {n} dB de la mejor", not "te faltan {n} dB", which is wrong for 1 dB. In the catalog, the `ux-epic`'s table, the ticket's row of E03-REQ-142.4, and the system's pictures 10 and 11. No clause nor msgid changes.

## Review Triage Log

Review of 2026-12-31: four lenses, 27 findings, and the planted faults, 128, one at a time in a scratch clone: 105 fail a test and 23 do not: ten show a gap of the tests, one a line that is left over, one takes a panic and eleven change nothing that can be seen (rows 28 to 39; the hours of old noise are row 16). No entry goes back to the intent nor to the plan: each patch is a few lines, and adds no state.

| # | Lens | Finding | Verdict | Evidence | Entry |
|---|---|---|---|---|---|
| 1 | adversarial | A spectrum that nobody answers, under airView's message, is given as `Views`: an antenna that is gone counts as answering | medium | true: `give_read` leaves `blocked` as it was (`session.rs:144`), so `failed` is none and `shows` calls `answers`. The ticket's row of E03-REQ-138 names this input; the test of it sends no event in place of what the flow gives | P1, patch |
| 2 | adversarial | After a good status the old spectrum is not muted until its own answer | false | it is what E03-REQ-138.11 asks: the answer to a status before a spectrum counts as the last answer, for the seconds and for what is old | reject |
| 3 | adversarial | The big figures turn small as a warning comes, in 84 and 85 columns | medium | true: `laid` lays 24 lines out again in 82 columns, and each side has then 39 of its 40. E03-REQ-126.9 has them big there, and 126.23 with the line too: the 2 columns can only come from between the sides | P2, patch |
| 4 | adversarial | The four views are drawn for each spectrum | low | true, and small: story 9 measured 0.2 ms each drawing and 0.4 ms each copy, of 22 ms for a read. Its cost is in E03-REQ-128.9's figures; to draw fewer needs one more state | reject |
| 5 | adversarial | Each redraw draws its view again, twice where its title wraps | low | as the one before: less than 1 ms, a few times a second; a cache is one more state | reject |
| 6 | adversarial | A view that is refused at one size alone leaves an empty place | low | only labels of frequency 1e-322 apart do it (`d3_ticks`, whose count is the width's): no device gives them | reject |
| 7 | adversarial | `turned_off_meanwhile` never looks at the first tab | medium | true: its loop stops at 3, and `at == 9` never is. The tab that airView opens on is not proved | P3, patch |
| 8 | adversarial | `nothing_is_cut` takes a warning that is lost, word by word | low | true: both sides have the same words. (`it_says_what_the_pythons_says` sees them whole at 98 columns alone) | P4, patch |
| 9 | adversarial | Nothing listens at the recent device's address in the journey | low | true, and nobody asks for it: E03-REQ-144.5 wants the same `recent.json` alone, and a listener with its own failure is more script | reject |
| 10 | adversarial | The journeys compare a debug build with one unit optimized | low | they always compared the debug build; the released one is compared once here, in Implementation Notes | reject |
| 11 | adversarial | "te faltan 1 dB" is no good Spanish | low | true; the ticket, the `ux-epic` and pictures 10 and 11 had that text, 1 dB too. The maintainer chose "a {n} dB de la mejor" | M1, patch |
| 12 | adversarial | Two lines of `docs/design.md` were not wrapped | low | true: 840 and 881 | P5, patch |
| 13 | verification gaps | No page fits only without the line of no answer | medium | filed evidence | P2, patch |
| 14 | verification gaps | The views that are tried before a spectrum is given: every case is refused before them | medium | filed evidence | P6, patch |
| 15 | verification gaps | No test sees the axis under the line of no answer | medium | filed evidence | P7, patch |
| 16 | verification gaps | No test sees that the hours of old noise stay | medium | filed evidence | P8, patch |
| 17 | verification gaps | The loop of `turned_off_meanwhile` | medium | filed evidence | P3, patch |
| 18 | quick | airView never says "No answer" under a message | medium | as the first one | P1, patch |
| 19 | quick | The message is not seen on the first tab | medium | as P3 | P3, patch |
| 20 | quick | The big figures turn small with a warning | medium | as P2 | P2, patch |
| 21 | quick | The plan has no CPU time | false | the orchestrator's task, after the review; no defect in the code | reject |
| 22 | edge cases | The silence under a message | medium | as the first one | P1, patch |
| 23 | edge cases | A later status that only airView's unit refuses stays as the session's last one | low | true for a `services.airview` of 400 digits, which no device gives; entering asks for another status | reject |
| 24 | edge cases | `panel_of` fills the panel from the antenna of before, if `Connected` is lost in a panic | low | it takes a panic, and two antennas whose login gives no board: not shown that the program gets there | reject |
| 25 | edge cases | The big figures turn small with a warning | medium | as P2 | P2, patch |
| 26 | edge cases | The loop of `turned_off_meanwhile` | medium | as P3 | P3, patch |
| 27 | edge cases | The matrix's row of E03-REQ-129.5 says each tab, and no test sees the first one | medium | true: `live.rs` sees 1, 2, 3 and 2 | P3, patch |
| 28 | planted faults | The spectrum is given with no view tried | medium | as 14 | P6, patch |
| 29 | planted faults | airView's session starts with no status of its own | low | true: with its radio on, a second status that fails and an empty spectrum, the Python says the message and not an error | P9, patch |
| 30 | planted faults | A spectrum that is refused takes the last status with it | low | true: in the test both statuses are the same one | P10, patch |
| 31 | planted faults | Alignment's age counts from the answer | medium | true: no reading of `alignment.rs` comes later than it was asked | P11, patch |
| 32 | planted faults | Entered again, Alignment keeps the reading of before | medium | true: for 3 s the bar has a signal of before, and a silence has its age | P12, patch |
| 33 | planted faults | The link of airView's first status is not kept | low | it changes nothing: the second status has always come before the first spectrum. The line is left over | P13, patch |
| 34 | planted faults | `…` has big figures where the digits have no room | medium | true: no test sees it at 85 columns | P14, patch |
| 35 | planted faults | The column that is left is no side's | low | true: every window of the tests has an even width | P15, patch |
| 36 | planted faults | The figures take the scroll mark's columns; the line of no answer takes them | medium | as 13: what is under the remote side would be cut | P2, patch |
| 37 | planted faults | The clock is looked at between a status and its spectrum | low | `live.rs` hangs in place of failing | P16, patch |
| 38 | planted faults | The panel of a session with no `Connected` has Alignment | low | it takes a panic, as 24 | reject |
| 39 | planted faults | Eleven more: a board that is refused; Alignment looked at twice; the question's filter, which no interface reads; the other views (two), whose axis is the first one's; the waveform's third line; the row on airOS 6; what `App` draws anyway (two); `over`, which is made anew with each end; the end of the line of no answer, which is story 11's | false | nothing that can be seen changes, with what a device gives | reject |
| 40 | the implementer, on the patches | With a name of the link that leaves no room for the age, the heading takes a line more as nobody answers, and the last side may move 2 columns | low | true by reading, for names of some lengths alone; the figures stay big | reject |

## Design Notes

- **What crosses the channel:**

  ```rust
  // Connected: whether its board has airView; none where the login gave no board
  pub airview: Option<bool>,
  // Data
  Alignment { status: Arc<Fields>, aligned: Option<Aligned> },  // none for airOS 8's first status
  AirView(AirView),
  enum AirView {
      Runs(Arc<Fields>),                     // the first status: it runs, and its reads come
      Off(String),                           // it does not: why, and nothing more is read
      Status(Result<Arc<Fields>, Error>),    // the one before a spectrum
      Views(Box<AirviewSession>),            // after a spectrum: a copy
  }
  ```
- **A step of airView is one request now**, the status and then the spectrum at once, so each answer is an event, and `repeat`'s own look at the stop is what leaves out the spectrum of an airView that is left. The spectrum follows its status with no other look at the clock, as in `AirviewSession.step`.
- **An answer that is only a status** counts for the seconds, and takes away "No answer…", but not the text of an error of the last spectrum, which would blink once a read. `Runs` takes away both. A status that fails with a 500 counts as an answer; one with no answer does not.
- **The thread looks before it gives** (AD-48): `align_text`'s parts, and the four views of each new spectrum. The interface draws with the same functions, airView from a copy each time, so that no drawing moves the frame, and with the time at which the reading came.
- **The parts of `align_text`** come from its own text, cut as `parted` cuts `chart_lines`, so no rule of the unit is written twice. The distance is the best less the signal.
- **Stations to align with** are those whose MAC is a text, which is what `align_link` takes. The row says "None dBm" for one with no signal, as the Python's.
- **The late row of airView:** the interface gives the owner each `Snapshot`, and it answers with other groups for the panel, once, if `airview` was none and that board has it.
- **Alignment is a `Sheet`**, with a new row of figures, so that its scroll, its age and its line are Status'. `lines` gets the height too. A big row takes the content's whole width, as headings do, and gives the scroll mark its 2 columns where the page scrolls. Whether it scrolls is decided as if the line of no answer were there, so that nothing changes its size as that line comes. "-" and `…` count as a signal of two digits, for the same reason. The small rows start their meters after 7 columns of figure at least.
- **Big, in rows:** the heading, a blank, both names, a blank, the ten of the figure, a blank, the meters, the bests, the chains (one line or two), a blank and the last line: 21 or 22, and 2 for the line of no answer.
- **airView's room:** the head of a view (its title and its legend, by its view) is wrapped here, and `airview_text` is asked again for as many rows less as it grew. The age goes at the end of the title before it is wrapped.
- **airView off** is no old data: the section draws that text plain, whatever `Live` says of a command that ended.
- **`Step` says what its live cut waits for**, a path: `/airviewdata.cgi` in airView's.

## Verification

Never two `cargo` at once; debug builds only, but for the one of E03-REQ-128.9; each test run under `timeout`; temporary files in a folder of `/var/tmp`, deleted at the end. The implementer runs the first five; the orchestrator the rest, one at a time, on the charger or with the maintainer's yes, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-io --locked`; `cargo test -p airos-tui-flows --locked`; `cargo test -p airos-tui --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `python3 tests/compare_journals.py` (from the root) -- eleven journeys and every search equal, exit 0
- `AIROS_SIM=rust python3 tests/test_compare_journals.py` (from the root) -- passes
- `python3 tests/compare_journals.py --rust "python3 -m airos_tui"` (from the root) -- equal
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py`; with `AIROS_TUI_BIN`, `tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py` and `tests/compare_random.py` (from the root) -- as today
- `python3 -u tests/run.py --e2e` (from the root), once, at the end -- 0 FAIL
