---
title: "Stations and Graphs show the link's other ends"
type: feature
ticket: '13'
created: '2026-12-29'
status: done
baseline_revision: 'd21e7e54e9c2cfb635bb54ab39be1a48ca3602aa'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-stations-and-graphs-show-the-link-s-other-ends.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live.md, airos_tui/screens/stations.py, airos_tui/device/stations.py, airos_tui/device/graphs.py, airos_tui/device/status.py, tests/compare_journals.py, docs/design.md, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/app/state/came.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/live.rs, rust/airos-tui/src/sections/status/mod.rs, rust/airos-tui/src/ui/list/mod.rs, rust/airos-tui/src/ui/sheet.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/sections.rs]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-78, E03-REQ-121, E03-REQ-123, E03-REQ-124, E03-REQ-125, E03-REQ-137, E03-REQ-138, E03-REQ-140, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-150; INV-1, INV-3, INV-7, INV-9

**Problem:** After connecting, the Rust program has Status and Program alone. Nobody can see an access point's stations, a station's access point, or the graphs of the link, and no journey compares a live screen with the Python's.

**Approach:** On airOS 8 the panel gets the stations' section and Graphs, with the units that are ported. Their flows send what the Python's screens send. Graphs asks for a station first where there are several. A ninth journey, with the first live step, proves both against the Python.

## Boundaries & Constraints

**Always:** INV-1 — each section sends the Python's requests, in its order and at its rate. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-9 — every text through `tr()`, the Python's msgid where it has one; "Capacity ↓" is the only new entry. The ticket's clauses are the rules, and each input of its Verification table is a case.

**Never:** a change in `airos_tui/`, `airos_simulator/`, `rust/units/` or `rust/crates/airos-tui-sim/`; what Status reads and shows, but for its help on airOS 6; the eight journeys of today; a row that kicks or reconnects (E04); Alignment and airView (story 14), whose flows stay as they are; README.md and the release's notes (story 16); a package from outside the repository; a difference with the Python beyond the ticket's seven; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Drawn": `TestBackend` at three sizes, in both languages and both sets of colors. "Script": the real sections, on commands that the test answers and a clock of the test. "Web": the session's own thread, on a web of written answers. "Python": beside the Python's functions or screens.

| ID | Scenario | Expected Output / Behavior | Kept by (`rust/airos-tui/tests/` unless said) |
|----|----------|---------------------------|---------|
| E03-REQ-121 to 121.2 | Each `mode`, on airOS 8 and on airOS 6 | the ticket's panels | Script, `stations.rs` |
| E03-REQ-121.3 | `?` in Status, on each airOS | the Python's two sentences on airOS 6 alone | Script, `status.rs` |
| E03-REQ-123.14, 123.15, 124.17 | ↑↓ over the sections, before and after a list, with other stations meanwhile | the last list with its age, or the sentence with the last status' number; Graphs' sentence; no request | Script, `stations.rs`, `graphs.rs`; Web, `live.rs` |
| E03-REQ-123.1, INV-1 | Entering, "Read them again", a slow web, the password asked again in each request | two reads, the second one 1 s after the first answer, and nothing else | Web, `live.rs`; Python, `airos-tui-flows/tests/watched.rs` |
| E03-REQ-123.2 to 123.5, 137.10, 137.11 | Esc in each moment; each failure, in each request, with a list from before and without one | no request after Esc and no notice; one notice for each failure; the list as it was, or the panel with the focus | Web, `live.rs`; Script, `stations.rs` |
| E03-REQ-123.6 | Another session, with another antenna and with the same one | the sentence, and no list | Script, `stations.rs` |
| E03-REQ-123.7 to 123.10, 123.20 | Each fixture, 41 stations, 200 random statuses | the Python's values and its four sentences; the capacities end together; "Read them again" last | Python and Drawn, `stations.rs` |
| E03-REQ-123.11, 123.12 | The focus after each reading | the row that had it, by its MAC, else the first one | Script, `stations.rs` |
| E03-REQ-123.13, 123.17 | 0, 59 and 60 s after the second status was asked | the age in the list, in a station's page and beside the panel | Drawn, `stations.rs` |
| E03-REQ-123.16, 123.18, 123.19, 123.21 | A station's page and the way back; counters that grow, go back or are missing | every row of `station_text`, once, in its groups; the bytes of that reading alone; no request; the focus on that station | Python and Drawn, `stations.rs`; Python, `watched.rs` |
| E03-REQ-124.1, 124.13, 124.18, INV-1 | Entering Graphs, entering it again, leaving it with a request under way, on webs of 0, 0.3 and 1.5 s | a status, another one at once, then one a second; the first point with the fourth status | Python, `watched.rs`; Web, `live.rs` |
| E03-REQ-124.2, 124.12, 124.14 | A first status that fails; a read that fails later | this device alone, blank, under the line; a read each second; the same points | Script, `graphs.rs`; Web, `live.rs` |
| E03-REQ-124.3 | The panel as Graphs is entered, Tab, Esc, a window that grows | hidden, until Tab or the focus brings it back | Script, `graphs.rs`; `app.rs` |
| E03-REQ-124.4 to 124.8, 124.19 | 130 statuses of each mode, with stations that go, come, change their name or have none | the lines of `chart_lines` at 40 and at 30 columns; the first name or the MAC | Python, `graphs.rs` |
| E03-REQ-124.9 to 124.11, 124.16, 124.20 | Contents of 59, 68, 69 and 96 columns; scrolling while it reads | whole rows on one line, in ink; the note whole or reached with End; the same first line | Drawn, `graphs.rs`; `sheet.rs` |
| E03-REQ-124.15, 137.12 | What a unit refuses, at first and after 10 points; what only Status' refuses | "Unexpected error" once, and no request after it; the graphs and the list go on | Web, `live.rs`; `airos-tui-flows/tests/sections.rs` |
| E03-REQ-125 to 125.5 | 0, 1, 2 and 41 stations, some with no name or no MAC; Esc; 20 s with the question open | the ticket's question, or none; Esc gives the focus to the panel; nothing sent meanwhile | Web, `live.rs`; Script, `graphs.rs`; Python, `watched.rs` |
| E03-REQ-137.8, 137.9 | The bar in each state of both sections | what Status says of that link; nothing in the stations' section, nor before the first graphs | Script, `graphs.rs`, `stations.rs` |
| E03-REQ-138, 138.7 | Story 11's cases of no answer, an error and a refused password, in Graphs | what they say of Status, the sparklines muted with their values; the same points and no question after the password | Script, `graphs.rs`; Web, `live.rs` |
| E03-REQ-140 to 140.5 | Long names and IPs, at three sizes, with the panel and without | the IP goes where a name would have fewer than 16 columns, then the name is cut; the five values first in the help line | Drawn, `stations.rs`; `widgets.rs` |
| E03-REQ-78, 137, 141 to 143, INV-9 | Every state, the question, the progress and `?`; Linux's text console; the catalog | whole, scrolled or cut; one new entry; four steps in the console | Drawn, `stations.rs`, `graphs.rs`; `catalog.rs` |
| E03-REQ-144 to 148.6 | The ninth journey; the Python in the Rust's place | equal, with `daily_check` and `status_every_second` | `tests/compare_journals.py` |
| E03-REQ-146.1 | Live steps by hand, of 0, 1, 2 and 3 requests in either journal | exit 2 with the step's name for the first three; equal for the last | `tests/test_compare_journals.py` |
| E03-REQ-150, 150.4 | What is written | the seven differences, and no sentence that says the opposite | Review: no test reads prose |

</frozen-after-approval>

## Code Map

Read on 2026-12-29 at `d21e7e5`, each at the file and line given. `flows/` is `rust/crates/airos-tui-flows/`, and any other path is of `rust/airos-tui/src/`, unless said. What was not checked says `unverified`.

**The flows**
- `flows/src/channel.rs:55`, `Section` -- Status, Graphs, Alignment, AirView. Its matches: `flows/src/runner.rs:122`, `rust/airos-tui/tests/ends.rs:122`.
- `flows/src/channel.rs:141`, `Connected` -- made in `flows/src/connect.rs:233` (`shown`, from the login's status), `rust/airos-tui/tests/stage/mod.rs:248` and `tests/app.rs:515`. It comes before the first `Snapshot`, and the panel is drawn from it (`app/state/came.rs:182`).
- `flows/src/sections.rs:55`, `read_graphs` -- the loop alone. `flows/src/live.rs`, `repeat`: a step that gives none ends it with no event, and `Then::FromStart(0.0)` is "at once".
- `flows/src/session.rs:115,171,183` -- `reading` keeps the last status and gives it as a `Snapshot` as the command ends, before its `Ended`; `made` drops the one that a unit refused, and makes its `ValueError` a `Bug`.
- `flows/src/look.rs:63,84` -- `look` runs `status_groups` before the link, so it refuses what Status refuses. The link needs only the status and the airOS.
- `rust/units/device-stations/src/port/` -- `stations::stations(status, before, seconds)` gives every `Station`; `text::station_groups`, its three groups, the first with no heading. No crate of the program depends on it yet, so `rust/Cargo.lock` lacks it (`grep device-stations`). With it in `flows/Cargo.toml`, `cargo metadata --offline` in a scratch clone adds that one package to the lock and no other.
- `rust/units/device-graphs/src/port/graphs.rs` -- `chart_lines(chart, width, average)` gives `{label:<15}{sparkline:<width}  {value}`, in the order of `CHART_ROWS`; the scale is inside it. `LinkGraphs::station(&Value)` is none for a MAC that no status of the graphs had, as `mac in graphs.stations`.

**The interface**
- `app/section.rs:126`, `Owner::panel(&self)` takes nothing. `app/state/mod.rs:266,275`, `enters` and `goes_out`; `came.rs:175` gives a section its `Ended`, but for a command that was left. `ui/frame.rs:156,171`: `hide_panel` holds in a small window too, and `to_panel` shows it.
- `Top::Progress` is over the section's drawing, and its Esc stops the command: "Stopping…" until its end. A `Failed` of a stopped command is still told (`came.rs:141`), so a flow that was stopped must end well.
- `sections/antennas.rs:63` -- the fixed panel. What outlives a section lives there, as Status' `Last`, and `start` empties it.
- `sections/status/mod.rs:92,118,152` -- `says`, `age` and `takes`: what Graphs needs of `Live`. `status/groups.rs:82,96,198` -- `signal`, `titled` (a heading without its `──`) and `shown` (a unit's group as a sheet's).
- `ui/list/mod.rs:301,328,367,402` -- `widths` cuts only the last column; `is_alone` is false in a list with columns; `help_text` has the row whole where it is cut. `ui/list/drawn.rs:99`, `cells`, from the left.
- `ui/sheet.rs:41,182,261` -- `Value`, `lines`, `headed`. It keeps its line as its groups change, and leaves 2 columns for the scroll mark.
- `ui/asked.rs` -- a `Choice` is a box with a list that scrolls. `ui/glyphs.rs`, `CONSOLE_GLYPHS` has the four steps.
- The catalog has "open", "read", "scroll", "choose" and "back" for the keys (`grep`), and lacks "Capacity ↓".

**Tests**
- `flows/tests/watched.rs` -- `WATCH` gives Graphs' first status by hand (`"first"`), and its `menu` answers from `"choices"`. `flows/tests/stage/mod.rs:342` answers `Fill` and `Tell`, and no `Choose`. `flows/tests/sections.rs:52` expects of Graphs one read a second from 0 s.
- `rust/airos-tui/tests/real/mod.rs` -- `Line::scripted` and `Line::real`; `tests/live.rs` has the webs. `airos-tui-testing`: `python`, `made_status`, `made_station`.
- `tests/compare_journals.py` -- `went`, `cut`: a step that is not live ends after 0.5 s with no request, and the second status of Stations comes 1 s after the first. The simulator is an access point with one station by default. The Python's menu has the stations at `e` and the graphs at `g` (`airos_tui/screens/app.py:291`).
- `tests/test_compare_journals.py:412,505,512` -- a live step with one request in one journal is exit 1 today; "there are eight"; a step that `stays` is Status open.

## Tasks & Acceptance

**Execution:** each step ends with its tests passing.
- [x] (orchestrator) a copy of the baseline's debug binary, out of the repository, once `tests/_binary.py` says that it is today's code -- "Must not change"
- [x] `flows/Cargo.toml`, `rust/Cargo.lock`, `flows/src/{channel,live,connect,look,runner,sections}.rs`, new `flows/src/stations.rs`, `flows/src/lib.rs` -- `Section::Stations`; what `Connected` says; the link, the stations and the charts of a status; the stations' reading; Graphs with its first status, its question and its other end -- E03-REQ-121, 123.1, 123.21, 124.1 to 124.8, 124.15, 125, 137.12
- [x] `flows/tests/{watched,sections,runner}.rs`, `flows/tests/stage/mod.rs` -- `stations_menu` and `graphs_screen` whole beside the flows; Graphs' new start in the tests of the rates -- INV-1
- [x] `app/section.rs`, `app/state/{mod,came}.rs`, `rust/airos-tui/tests/{app,ends,stage/mod}.rs` -- a section that ends by itself, one that hides the panel as it is entered, and a panel made from `Connected` -- E03-REQ-121, 123.5, 124.3, 125.4
- [x] `ui/list/{mod,drawn}.rs`, new `ui/list/columns.rs`, `ui/sheet.rs`, `rust/airos-tui/tests/{widgets,sheet}.rs` -- the text over a list's rows, a column at the right, one that goes and one that is cut, a last row alone; a row with a sparkline, a group with no heading -- E03-REQ-123.8 to 123.10, 123.20, 124.9 to 124.11, 124.20, 140 to 140.5
- [x] `sections/{mod,live}.rs`, `sections/status/{mod,groups}.rs` -- `age`, the words over the data and what is done with `Live`, for Status and Graphs, with Status' tests as they are; its help on airOS 6 -- E03-REQ-121.3, 138.7
- [x] new `sections/stations.rs`, `sections/antennas.rs`, `rust/crates/airos-tui-catalog/locales/es.json`, new `tests/stations.rs`, `tests/{status,live,catalog}.rs` -- the stations' section -- E03-REQ-121 to 123.21, 137.9 to 137.11, 140 to 142.3
- [x] new `sections/graphs.rs`, `sections/antennas.rs`, new `tests/graphs.rs`, `tests/live.rs` -- Graphs -- E03-REQ-124 to 125.5, 137.8, 137.12, 138, 138.7
- [x] `tests/compare_journals.py`, `tests/test_compare_journals.py` -- the ninth journey, and the least of a live step -- E03-REQ-144 to 148.6
- [x] `docs/design.md`, the doc comments of `rust/airos-tui` and of `airos-tui-flows` -- the seven differences, the map, the live step -- E03-REQ-150, 150.4
- [x] (orchestrator) in a scratch clone, one planted fault at a time in each new rule: each one alone fails a test

**Acceptance Criteria:**
- E03-REQ-123, E03-REQ-124: WHEN the user connects to the simulator, the program shall show its station in Stations, open its data and go back, and draw both ends in Graphs as the seconds pass.
- E03-REQ-148: WHEN `tests/compare_journals.py` runs, it shall find its nine journeys equal, but for C21's named differences.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `airos_simulator/`, `rust/units/` or `rust/crates/airos-tui-sim/`, and the searches with no screen shall do what the baseline's binary does.

## Implementation Notes

- 2026-12-29. The baseline's binaries are in `/var/tmp/airos-13-base/`, built from `d21e7e5` (`tests/_binary.py`, `outdated`: none).
- 2026-12-30. The tests of story 11 that had the old panel on airOS 8 have the new one: `tests/connecting.rs` (`the_panel_asks_nothing`) and `tests/list.rs` (`program_from_the_panel`). The plan did not name them.
- 2026-12-30. `Owner::panel` gets `Option<&Connected>`: a session whose `Connected` was lost, as in a panic, has Status and Program alone.
- 2026-12-30. Verification, one at a time: the workspace's tests (654), clippy and fmt; `compare_journals.py`, 21 cases, 0 differ, and the same with the Python in the Rust's place; `test_compare_journals.py`; `capture.py --check`; `compare_sims.py`; both suites in namespaces; `compare_programs.py`, 100 cases; `compare_random.py`, 270 seeds against the Python and 270 against the baseline's binary, 0 differ. On the battery and not on the charger, with the maintainer's yes, down to 40 %.
- 2026-12-30. By hand, in a tmux inside a namespace: the first acceptance criterion in both languages, Spanish at 98×30 and 60×18, English at 60×18.
- 2026-12-30. Faults: 98 planted, one at a time. 87 failed a test at once, one of them (Esc in Graphs' question taken as the first station) by a test that then waits for ever. Nine showed a gap of the tests, which was closed, and fail now: what is no station counted, another mode since connecting, a name with 17 columns beside the IP, a row focused beside the panel, the points and the signal of before as Graphs is entered at once from the panel, which column goes first, a last column whose cells end together, and a help line that takes the rows of what stays over the list. Two change nothing that can be seen: a heading of Stations whose age could be cut, which fits at every size, and the state of Graphs left out of what makes it draw, as with data its line, its age or its ink change with it.
- 2026-12-30. After the review's patches, which are of tests alone, every check of Verification again: the same results, with 656 tests in the workspace. The battery, once: 2923 OK, 0 FAIL, 0 skipped. Three more faults were planted, one for what each patch proves: each one fails a test.

## Plan Change Log

## Review Triage Log

| # | Lens | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | quick | `tests/live.rs`, `read_twice`: the assertion on "Reading the stations…" cannot fail | low | patch | `turns` gives `Ok` whatever is on the screen, so the text during the first request was not proved on a web. Another text there fails `the_stations_are_read_twice` now. |
| 2 | quick | `tests/stations.rs`, `the_focus_after_each_reading`: the case with no MAC never looks one up | low | patch | `asks_again` presses End, so what is kept is "Read them again". The last row with that MAC taken, and not the first, fails it now. |
| 3 | quick | `tests/graphs.rs`, `the_signal_in_the_bar`: no status whose link cannot be read | low | patch | `feed` does not read `remote` and `align_link` refuses one that is no object: the case exists and had no test. The signal of before kept there fails it now. |
| 4 | quick | `sections.rs`, `read_status`: after Graphs or Stations read a status that only Status refuses, Status says "Unexpected error" with no request | low | rejected | It happens, and it is what E03-REQ-58.1 (the session's last status, whichever section read it), 122.14 and 122.16 ask for, as with the one read on connecting. It takes an antenna whose memory is no number, the next time that it is entered it asks, and to ask at once is one more branch against 58.1. |

Pushed to `rust-port` on 2026-12-30, with the maintainer's yes: `fdf3a0c`. CI's run 52826076280 is green in its five jobs, and the release's run 52826076446 builds and proves both targets, with no draft, as there was no tag. In both, and on both architectures, the nine journeys are equal.

## Design Notes

- **What crosses the channel:**

  ```rust
  // Connected: two more fields
  pub flavor: Flavor,
  pub is_ap: bool,          // `_is_ap`, of the login's status
  // Data
  Stations { stations: Vec<Listed>, is_ap: bool, when: f64 },   // Listed: a `Station` and its groups
  Graphs { status: Arc<Fields>, of: Arc<Ends>, graphs: Option<Arc<LinkGraphs>> },
  // Ends: the station chosen (its MAC and its name), if there is one, and whether the average is shown
  ```
- **The first status of Graphs is a step of the same loop.** It reads, asks which station if there are several, and gives a `Reading` with no graphs, so the interface knows that the antenna answered. The next step is `FromStart(0.0)`; after a failure, `FromStart(1.0)`. Esc in the question gives no step, and the command ends with `Stay`.
- **The thread looks before it gives, and the interface draws with the same function** (AD-48): `look.rs` gets the stations with their groups, and the charts at both widths. So a chart that `chart_lines` refuses ends the readings as a slip of that status. A link that cannot be read is no slip there: the bar shows nothing.
- **`chart_lines` is cut, not written again:** the sparkline is what follows the label's 15 characters, and the value what follows it and two spaces. The scale stays in the unit alone.
- **The stations' reading** looks at its stop after each request and after its second, and then ends with no error and no list. The bytes of the first status are taken before the second starts to count, and the time between both ends as the second one answers, as `_read_stations`.
- **A section that ends by itself** says so (`is_over`), and the interface asks it right after its `Ended`: then the focus goes to the panel, under the notice if there is one. Stations is over with no list; Graphs, when its question was cancelled, and not after an error or a refused password.
- **The panel hides** where the interface enters a section that wants it (`hides_panel`), after the focus goes to the content.
- **The last list** lives beside Status' `Last`: the stations, the mode, when, and the row with the focus, a station by its MAC or "Read them again". A station's page is the section's own, and goes as the section is left.
- **The list's columns** are worked out for the columns that there are, with the scroll mark or without. IF the widest name does not fit and its column would have fewer than 16, THEN the IP goes from every row and from the heading; then the name takes what is left. This rule is the list's, told which column goes, which one is cut and the least that it keeps, as the site survey has the same one (story 15).
- **The heading, the sentence and the heading row stay in sight** over the rows that scroll.
- **Two groups with no heading in a sheet:** the note of Graphs, and nothing else; a station's first group has the page's heading.
- **The journey waits for what only the end of a reading shows:** the Rust's keys row, as the list of before is under the progress.

## Verification

Never two `cargo` at once; debug builds only; each test run under `timeout`; temporary files in a folder of `/var/tmp`, deleted at the end. The implementer runs the first five; the orchestrator the rest, one at a time, on the charger, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-flows --locked`; `cargo test -p airos-tui --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `python3 tests/compare_journals.py` (from the root) -- nine journeys and every search equal, exit 0
- `AIROS_SIM=rust python3 tests/test_compare_journals.py` (from the root) -- passes
- `python3 tests/compare_journals.py --rust "python3 -m airos_tui"` (from the root) -- equal
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust <the baseline's binary> --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end

**Manual checks:**
- In a terminal, on the simulator: the first acceptance criterion, in both languages, and at 60×18.
