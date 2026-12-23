---
id: 5
type: story
title: "device-graphs, device-airview and device-tools pass gate with the live screens' data"
parent: epic-read-only-connection
covers: [E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-19, E03-REQ-22, E03-REQ-23, E03-REQ-24, E03-REQ-25, E03-REQ-26, E03-REQ-27]
okrs: [OKR-3]
invariants: [INV-2, INV-3, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/graphs.py, airos_tui/device/airview.py, airos_tui/device/tools.py]
after: [3]
refined: true
hitl: false
risk: high
---

# device-graphs, device-airview and device-tools pass gate with the live screens' data

## Description

The data of the graphs, of airView and of the web's tools pass gate, on story 3's `device-system` and `device-firmware`. Gate never sees two thirds of `graphs.py` and of `airview.py`: four classes and the six functions that take one. Live tests prove those against the Python. Story 9's live loop reads into these classes.

## Requirements

The three units:

- **E03-REQ-15 — Gated units:** Each of `device-graphs`, `device-airview` and `device-tools` shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E03-REQ-15.7 — Every line:** The recordings of the three units shall run every line of the exports that cross, but those that the plan explains.
- **E03-REQ-15.8 — Arguments changed:** The recording of `device-tools` shall hold what `align_text` leaves in `best` and `merge_found` in `found`.
- **E03-REQ-15.9 — Texts compared:** The builder shall record the three units with `--messages` (AD-5).
- **E03-REQ-16 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E03-REQ-26 — No I/O in a unit:** The Rust port of each of the three units shall open no socket, file or process.
- **E03-REQ-26.4 — The local time given:** `noise_lines` shall take the local time from its caller, never reading the computer's time zone.
- **E03-REQ-26.5 — A scratch Data folder:** The builder shall record the three units with `XDG_DATA_HOME` in a scratch folder (AD-8).

The live screens' classes:

- **E03-REQ-22 — The live screens' classes:** `ChartData`, `LinkGraphs`, `AirviewData` and `AirviewSession` shall be ported with no I/O, with the functions that take them.
- **E03-REQ-22.1 — Those and no other:** The builder shall keep out of the recordings only those four classes and the six functions that take one.
- **E03-REQ-22.2 — More points than memory:** IF an answer announces more points than memory holds, THEN `AirviewData` shall give an error without ending the process.
- **E03-REQ-22.3 (OKR-3) — A first measure:** The plan shall hold the time of one airView read and of drawing each view, in both programs.
- **E03-REQ-25 — airView asks nothing:** `AirviewSession` shall say whether it wants the status and give its interval, and send no request.
- **E03-REQ-25.1 — When it wants the status:** `AirviewSession` shall want the status in the same steps as the Python.

Their live tests:

- **E03-REQ-23 — Classes compared:** Each of the four classes shall have a test that compares its state and drawn text with the Python's after each step.
- **E03-REQ-23.1 — Every line of them:** The live tests shall run every Python line that only the classes and those six functions reach, but those that the plan explains.
- **E03-REQ-23.2 — Many sizes:** The live tests shall draw the graphs and each airView view at every size that Verification lists.
- **E03-REQ-23.3 — Both languages:** The live tests shall compare the drawn text in English and in Spanish (INV-9).
- **E03-REQ-23.4 — Time zones:** The live test of `noise_lines` shall use zones of whole, half and quarter hours, across both changes of a year's clock.
- **E03-REQ-24 — Hard sequences:** Those tests shall give both programs the same random answers, with failures, repeated data and missing fields.
- **E03-REQ-24.1 — Real answers:** Those sequences shall also start from the repository's real status and real airView capture.
- **E03-REQ-24.2 — Long sequences:** Those sequences shall give the graphs more than 120 points, and airView more than 24 new reads.
- **E03-REQ-24.3 — Another kind:** IF a field holds a value of another kind, THEN the port shall fail exactly where the Python raises.
- **E03-REQ-24.4 — Made up:** The recordings and the tests shall hold only made-up data, or the repository's anonymized fixtures.
- **E03-REQ-27 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.

What else gate does not see:

- **E03-REQ-19 — What the bridge drops:** The plan shall list every name of the three modules that `bridge` left out.
- **E03-REQ-19.3 — Constants compared:** A live test shall compare each public constant of the three modules with the port's.

The helpers of Python (AD-48):

- **E03-REQ-07 — Where a helper goes:** The builder shall put each helper of Python in the first place of AD-48's order that serves.
- **E03-REQ-08 — No place left:** IF none of AD-48's four places serves, THEN the builder shall stop and ask the maintainer to sign a `[[size]]` decision.
- **E03-REQ-09 — Helpers compared:** Each helper of Python that this story ports shall have a test in its unit that compares it with CPython.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: `graphs.py`, `airview.py`, `tools.py` and the rest of the Python program; the port and the recording of each unit already gated.
- Out: the loop that reads (story 9); the client's requests (story 7); the Graphs, Alignment, airView and Tools screens (stories 13 to 15); a call to these units from `airos-tui`.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-15 | `rust/audit.jsonl` | The three gates passed, on the last code | Review |
| E03-REQ-15.7 | The lines that `record` says it ran | All of `tools.py`; in the other two, all those of the exports that cross, or the rest explained one by one in the plan | Review |
| E03-REQ-15.8 | `align_text` with a stronger, a weaker and no signal; `merge_found` with a device already there, by its MAC and by its address | The Python's text, and its argument as the Python leaves it, in its order | Gate |
| E03-REQ-15.9 | `rust-anything.json` or the recording of each unit | It compares the texts of the errors | Review |
| E03-REQ-16 | The `size` lines | At most 3 times the module's lines plus 50 | Gate |
| E03-REQ-22.1 | `js_only` in each `rust-anything.json` | The four classes, `chart_lines`, `freq_axis`, `waveform_lines`, `waterfall_lines`, `noise_lines` and `airview_text`; none in `device-tools` | Review |
| E03-REQ-23, E03-REQ-24 | `ChartData` and `LinkGraphs`: a counter that wraps at 32 bits and at 31, that falls from exactly 2147483647, and that starts again from a small value and from over 2^32; the device's clock past its end, going back and stopped; a station that comes, goes and returns, and two with one MAC; access point and station; the radio as `ath0`, as `wlan0`, after another interface, and none | The Python's points of every series, its stations in their order, and its lines | Live test |
| E03-REQ-23, E03-REQ-24 | `AirviewData`: the same read three times; frequencies with a gap, and with two steps equally common; a grid that changes between two reads; grids of -3, 0, 1, 2 and 3 points; `latestPower`, `totalSamples` and the labels shorter and longer than the grid; totals at 0; no histogram; powers that give each top of the scale, -100, -60, -20 and 20; reads with 8, 3 and no frames, the waveform drawn none, one and several times between them | The Python's levels, waterfall, frames, labels, step and scale, and its three charts | Live test |
| E03-REQ-23, E03-REQ-24, E03-REQ-25 | `AirviewSession`: a status and a read that fail, alone and together; the management radio on and off again; airView turned off; an empty status; a read that is not usable; nothing new; a read that fails just after nothing new, and just after the radio goes off; no noise row, with the radio on and off | The Python's message, error, interval and status after each step, and its text in each view | Live test |
| E03-REQ-25.1 | Steps less than 1 s apart, 1 s apart and later; a first step with a status given and with none | Both want the status in the same steps, also after one that failed | Live test |
| E03-REQ-22.2 | `stFreqGridNumPts` of 10^13, and of 10^19, in a read that is otherwise usable | An error from both, a `MemoryError` with 10^13; the test goes on | Live test |
| E03-REQ-22.3 | One read of the real capture, and each of the four views at 100 × 30, on the same machine | The figures of both programs, with no threshold here: story 16 grades OKR-3 | Review |
| E03-REQ-23.1 | The Python lines that the live tests run, measured once | All those that only the ten reach, or the rest explained one by one in the plan | Review |
| E03-REQ-23.2 | airView at 10, 24, 71, 72, 80, 81, 100 and 210 columns, and 4, 12 and 60 rows; graphs of 1, 30, 40, 120 and 200 columns, each with `average` and without | The Python's text, line by line | Live test |
| E03-REQ-23.3 | Every text of the three modules, with the Spanish catalog installed, in a test binary of its own | The Python's text in Spanish, the waveform's legend in one line (from 81 columns; 72 in English) and in two | Live test |
| E03-REQ-23.4, E03-REQ-26.4 | UTC, Buenos Aires, Madrid, Kolkata, Kathmandu and Lord Howe; hours before and after both changes; 1, 5, 6, 15 and 16 rows, of a minute and of an hour | The Python's times, on the same rows | Live test |
| E03-REQ-24.1 | tests/fixtures/real/airos8.7.25-litebeam5ac-ap-ptp.status.json and airos8.7.14-nanostation5ac-airviewdata.json.gz | The same state and text from both | Live test |
| E03-REQ-24.2 | 130 statuses; 30 new reads | The oldest points and rows gone, as in the Python | Live test |
| E03-REQ-24.3 | Each field that `feed`, `calculate` and the views read, and each item of its lists at every depth, with `null`, a bool, a text that is a number and one that is not, a whole number, one with decimals, a list and an object | An error from both, or the same state and text from both | Live test |
| E03-REQ-24.4 | The `domain` scripts, and the values that the live tests write | Every value is made up, but the two fixtures of E03-REQ-24.1 | Review |
| E03-REQ-19 | The modules' names beside each `rust-anything.json` | Exports plus the plan's list make each whole module | Review |
| E03-REQ-19.3 | The constants, `CHART_ROWS`, `NOISE_SERIES` and `SPEEDTEST_DIRECTIONS` among them | Equal to the Python's, in its order where it has one; the functions in `CHART_ROWS` write the same | Live test |
| E03-REQ-26 | `src/port.rs` and `src/port/` of the three units | Nothing opens a socket, a file or a process | Review |
| E03-REQ-26.5 | The real Data folder before and after recording | Untouched | CLI |
| E03-REQ-27 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E03-REQ-07 to E03-REQ-09 | The plan's list of new helpers, the sum of floats among them | Each has its place in AD-48's order and its test against CPython | Review |
| Must not change | `git diff` of the story's commit | Nothing in `airos_tui/`, nor in the folder of another unit | CLI |

Verify: `sh rust/unit.sh <unit> build diff gate` passes on the three units; the four classes and the six functions that take one match the Python in live tests; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-07 to E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-19, E03-REQ-22 to E03-REQ-27), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Codebase grounding (The eleven units), AD-48, AD-52, AD-57
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections unit_seam (C15), live_readings (C18)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, section AD-37
- ux — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Graphs, airView
- port rules — rust/RULES.md, Helpers of Python, Messages, What gate does not see

## Notes

- Decision: 2026-12-23 (the maintainer) — Extra check for this high-risk story: a fault planted in each method of the four classes and in each of the six functions. All together pass `diff`; each one alone fails a live test.
- Decision: 2026-12-23 (the maintainer) — An error of the four classes for a field of another kind is any error, not the Python's class and text (E03-REQ-24.3). The Python closes that screen with "Unexpected error", its class and its text, and the data is lost; the Rust shows "The program failed", and only `last-error.txt` has the text (AD-53). The state left behind is not compared either.
- Decision: 2026-12-23 (the maintainer) — Two known differences are accepted, and are in `docs/design.md`: a field of another kind in a status or in an airView read is an error of the port's own words; and a number too large for a float, for 128 bits or, among the frequencies, for 2^53 is not always answered as Python does. No antenna gives one.
- Decision: 2026-12-23 (the maintainer) — Python's `float(v)` stays written in the units that need it until `core-config` changes for another reason (`deferred-work.md`).
- `core-config` does not change in this story, as the maintainer decided for stories 3 and 4: every unit would be gated again. What only one of these units needs goes in a module of that unit.
- Tried on a throwaway copy, with a first domain. `bridge` leaves out the four classes by itself, but not the six functions: each needs a `--keep`. The recordings ran 43 of the 126 lines of `graphs.py`, 127 of the 382 of `airview.py` and the 315 of `tools.py`. Gate accepts the 43: it only lists the rest.
- `bridge` gives `align_text` and `merge_found` their argument by `&mut`, and `diff` compares how they leave it. They are the first exports of the port that change one.
- `d3_ticks` gives ints when the power of ten that it starts from is 1 or more, and floats when it is less, even if its step ends whole (`d3_ticks(0, 9)`). `diff` tells them apart: a port that gives only floats failed 147 of 200 cases. `js_str` writes both the same, so no screen shows it.
- `sum()` of floats is compensated from Python 3.12 on, as 3.15's, which the port follows. A plain loop gives another tenth of a millisecond in the mean of about 1 of 600 random groups of latencies with decimals.
- jiff finds the computer's time zone in a file, so the unit cannot ask it: whoever calls `noise_lines` gives it. `airos-tui-io` has jiff already.
- On one status with one field changed, `feed` raised in 84 of 2,230 tries, all of them in a field that it reads. None of 246 usable reads of airView raised; one with an infinite frequency does, which `$num` can give the test.
- On the uConsole, the Python takes 125 ms for one read of the real capture (648 frequencies by 64 powers), and 9 to 23 ms to draw a view.
- Every function that these ports need from `core-config`, `device-system`, `device-firmware`, `device-discovery` and `device-limits` is already public there.
- The airView capture is compressed, and no unit reads gzip: the Python side of the test can give it to both.
