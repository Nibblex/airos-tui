---
title: "device-graphs, device-airview and device-tools pass gate with the live screens' data"
type: feature
ticket: '5'
created: '2026-12-23'
status: done
baseline_revision: '55589b83971d2c6b15cfb6faf9b41cba521896ea'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-graphs-device-airview-and-device-tools-pass-gate-with.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/graphs.py, airos_tui/device/airview.py, airos_tui/device/tools.py]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-19, E03-REQ-22, E03-REQ-23, E03-REQ-24, E03-REQ-25, E03-REQ-26, E03-REQ-27, INV-2, INV-3, INV-7, INV-9, OKR-3

**Problem:** The data of the graphs, of airView and of the web's tools is only in Python, and stories 9 and 13 to 15 build on it. Gate cannot see two thirds of `graphs.py` and `airview.py`: four classes and the six functions that take one.

**Approach:** Bridge the three modules with those six functions kept out, record them from seeded domains, port and gate them. Live tests give the four classes and the six functions the same answers as the Python, and compare state and drawn text after each step, in both languages.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate. INV-3 — no traffic: no unit opens a socket, file or process (E03-REQ-26). INV-7 — no `unsafe`, clippy clean. INV-9 — texts compared in English and Spanish. Every value of a domain or a test is made up, but for the two fixtures of E03-REQ-24.1. The three recordings use `--messages` and a scratch `XDG_DATA_HOME`.

**Never:** a change in `airos_tui/`, in another unit's folder or in `airos-tui-testing`; a check of gate loosened, or `// recorded-literal:`; anything out of the recordings but the four classes and the six functions; a port over 500 (`graphs`), 1,367 (`airview`) or 1,106 (`tools`) lines without asking the maintainer (E03-REQ-16, E03-REQ-08); a new known difference without the maintainer's yes; the client's requests (3.7), the loop that reads (3.9), the screens (3.13 to 3.15); a call to these units from `airos-tui`; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-15.8 | arguments changed | `align_text` with a stronger, a weaker and no signal; `merge_found` with a device already there, by MAC and by address | the Python's text, and `best` and `found` as it leaves them, in order | recording |
| E03-REQ-23, E03-REQ-24 | `ChartData`, `LinkGraphs` | counters that wrap at 32 and at 31 bits, fall from exactly 2147483647, start again from a small value and from over 2^32; a clock past its end, going back, stopped; a station that comes, goes and returns, two with one MAC; access point and station; the radio as `ath0`, `wlan0`, after another interface, none | the Python's points of every series, stations in order, lines | `tests/graphs.rs` |
| E03-REQ-23, E03-REQ-24 | `AirviewData` | the same read three times; labels with a gap, and with two steps equally common; a grid that changes; grids of -3, 0, 1, 2 and 3 points; `latestPower`, `totalSamples` and labels shorter and longer than the grid; totals at 0; no histogram; powers for each top of the scale (-100, -60, -20, 20); 8, 3 and no frames, drawn none, one and several times between reads | the Python's levels, waterfall, frames, labels, step, scale and three charts | `tests/airview.rs` |
| E03-REQ-23, E03-REQ-24, E03-REQ-25 | `AirviewSession` | a status and a read that fail, alone and together; the management radio on and off again; airView off; an empty status; a read not usable; nothing new; a failure just after nothing new, and just after the radio goes off; no noise row, radio on and off | the Python's message, error, interval and status after each step, and its text in each view | `tests/airview.rs` |
| E03-REQ-25.1 | wanting the status | steps under 1 s apart, 1 s and later; a first step with a status and with none; after one that failed | both ask in the same steps | `tests/airview.rs` |
| E03-REQ-22.2 | too many points | a usable read with 10^13, and with 10^19 | an error from both; the test goes on | `tests/airview.rs` |
| E03-REQ-24.1, E03-REQ-24.2 | real and long | the repository's status and airView capture; 130 statuses, 30 new reads | the same state and text; the oldest points and rows gone | both live tests |
| E03-REQ-24.3 | another kind | each field that `feed`, `calculate` and the views read, and each item of its lists at every depth: `null`, a bool, a text that is a number and one that is not, a whole number, one with decimals, a list, an object | an error from both (any class and text; the state left is not compared), or the same state and text | both live tests |
| E03-REQ-23.2 | sizes | airView at 10, 24, 71, 72, 80, 81, 100 and 210 columns by 4, 12 and 60 rows; graphs of 1, 30, 40, 120 and 200 columns, with `average` and without | the Python's text, line by line | both live tests |
| E03-REQ-23.3 | Spanish | every text of the three modules; the waveform's legend in one line (from 81 columns; 72 in English) and in two | the Python's Spanish | `tests/spanish.rs` of each unit |
| E03-REQ-23.4, E03-REQ-26.4 | local time | UTC, Buenos Aires, Madrid, Kolkata, Kathmandu, Lord Howe; hours around both changes of a year; 1, 5, 6, 15 and 16 rows, of a minute and of an hour | the Python's times, on the same rows | `tests/airview.rs` |
| E03-REQ-23.1 | the lines that the recording misses | the live cases of both languages | all run, or the test lists the line with its reason | a test in `graphs.rs` and in `airview.rs` |
| E03-REQ-19.3 | public constants | by name and in order; the functions of `CHART_ROWS` on numbers | the Python's | a live test in each unit |
| E03-REQ-27 | no `python3` | each live test binary with an empty `PATH` | no live test passes | a test in each binary |
| E03-REQ-26 | no I/O | `src/port.rs`, `src/port/` | nothing opens anything | review and the `grep` below: no test can show an absence |

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-23, in `/var/tmp/airos-tui-e03s5/trial` (a clone of `55589b8`, with the three crates bridged and not ported) or here. **[read]**: read. **[story]**: from the story's Notes, whose trial is gone.

- **Bridge** **[run]**: `rust-anything bridge . airos_tui/device/X.py --out rust/units/device-X --name airos-tui-device-X --end-state scaffold`, with `--keep "NAME: takes an AirviewData: live test"` (or the class that it takes) for `chart_lines`, `freq_axis`, `waveform_lines`, `waterfall_lines`, `noise_lines` and `airview_text`. It leaves out the four classes by itself. Then `"messages": true` and `"domain": {"generator": "python3 rust/units/device-X/domain.py"}` in `rust-anything.json`.
- **Exports, and what `bridge` left out** (E03-REQ-19) **[run: the modules' names less `rust-anything.json`'s]**:
  - `graphs`, 3 exports. Left, live test: `ChartData`, `LinkGraphs`, `chart_lines`; `GRAPH_POINTS`, `SERIES`, `CHART_ROWS`. Left, ported inside: `_BLOCKS`, `_overwrap`, `_mean`.
  - `airview`, 9 exports. Left, live test: `AirviewData`, `AirviewSession` and the five functions; `AIRVIEW_READ`, `AIRVIEW_IDLE`, `AIRVIEW_STATUS_EVERY`, `AIRVIEW_RUNNING`, `AIRVIEW_VIEWS`, `WATERFALL_ROWS`, `CDF_LEVELS`, `CDF_FLOOR`, `WAVEFORM_BOTTOM`, `NOISE_SERIES`, `NOISE_NAMES`, `PROB_GLYPHS`, `PROB_TICKS`, `INSTANT_GLYPH`, `POWER_STEPS`, `POWER_GLYPHS`. Left, ported inside: `_REQUIRED`, `_num`, `_js_div`, `_smooth`, `_spans`, `_peak`, `_power_glyph`, `_freq_index`, `_margin`, `_noise_tick`, `_legend`.
  - `tools`, 24 exports. Left, live test: `SIGNAL_OVERSATURATION_LIMIT`, `CHAIN_DIFF_LIMIT`, `RSSI_MAX`, `ANTENNA_DISCOVERY_SCANS`, `PING_COUNT`, `PING_SIZE`, `PING_SIZE_RANGE`, `TRACE_MAX_HOPS`, `SPEEDTEST_PORT`, `SPEEDTEST_DURATION`, `SPEEDTEST_DURATIONS`, `SPEEDTEST_DIRECTIONS`. Left, ported inside: `_bits`, `_chains`, `_side`, `_bar`, `_dbm`, `_IPV4_TEXT`, `_whole_number`.
- **Lines**: the recordings ran 43 of 126 (`graphs`), 127 of 382 (`airview`) and 315 of 315 (`tools`) **[story]**. Inside functions, 94 of 110 and 280 of 345 are reached by the classes and the six functions alone **[run: the code objects' `co_lines`]**. `recorded-from.json` has the exact list for the tests.
- **To reuse** **[read]**: `core-config`'s `int`, `dict`, `fmt_countdown`, `WEB_IPV4_RE`, `web_ipv6_ok`, `js::{js_round, js_to_fixed, js_str}`, `py::{kind, Kind, truthy, py_str, py_type, py_float, py_strip, finite, saturated, Pattern}`; `core-i18n`'s `tr`, `n_`; for `airview`, `device-system`'s `device::{provmode_state, management_radio_up}` and `text::item`; for `tools`, `device-limits`' `SYSTEM_PORTS`, `device-discovery`'s `plans::ip_key` (`IpKey` is `Ord`) and `device-firmware`'s `port::web_fw_version`, which takes any value; `airos-tui-testing`. Models: `device-netmode` and `device-wireless`, their `tests/*.rs` (`watched`, `CALLS`) and `spanish.rs`.
- **The caller today** **[read: `screens/airview.py:39-75`, `screens/stations.py:126-165`]**: `status()` and `airview_data()` always give a `dict`, or raise `AirOSError` (`client.py:603, 723`).
- **Python's times on the uConsole** (E03-REQ-22.3) **[run, median of 15]**: a read of the real capture, 111 ms; at 100 × 30, waveform 11.0, waterfall 14.9, minute noise 15.2, hour noise 7.4 ms.
- **Literals**: gate reads the dependencies' code too, and fails with three recorded values that the module does not write in one line. `python3 /var/tmp/airos-tui-e03s5/literals.py rust/units/device-X` repeats that rule. Such a value leaves the domain, never the port.
- **CI** **[read: `tests.yml:208-218`]** takes every `rust/units/*`, on Python 3.15.3.

**Helpers of Python (AD-48):**

| Helper | Place | Compared by |
|---|---|---|
| `sum()` of ints, floats and bools | 2: `device-graphs`' `src/port/sum.rs` | `graphs.rs`, seeded, by bits |
| `bisect_right` with its bounds, on lists out of order | 2: `device-airview` | `airview.rs` |
| `now // 60 * 60` of floats, by `fmod` | 2: `device-airview` | `airview.rs` |
| a slice assignment longer than its place (`cells[a:b] = text`) | 2: `device-airview` | `airview.rs`, small grids |
| `d[key]`'s `KeyError` | 2: three lines in `device-tools`, which does not depend on `device-system` | recording |
| `{:<15}`, `{:>9}`, `{:<40.40}` | 1: Rust's, which count and cut by `char` too | recording |
| `round()`, `bin(n).count("1")`, `//` by a positive int, `math.log` | 1: `round_ties_even`, `unsigned_abs().count_ones()`, `div_euclid`, `ln` | recording |
| `float(v)` | 2, in `device-graphs`' `sum.rs` and `device-tools`' `value.rs`, and its ints in `device-airview`'s `num.rs`. Its place is 3, but `core-config` does not change in this story: left so by the maintainer on 2026-12-23, and deferred | `graphs.rs`, the recording, `airview.rs` |
| an int divided once (`quotient`), and the keys that are one to a dict (`same_key`) | 2: `device-graphs` | `graphs.rs` |
| ints and floats together (`Num`): `+`, `-`, `*`, `/`, their order, `math.floor` and `math.ceil` | 2: `device-airview`; `/` is Python's up to 2^53 (`docs/design.md`) | `airview.rs`, the recording of `d3_ticks` |
| `str.upper`, `str.lower` | 1: `to_uppercase`, `to_lowercase` | `tools.rs`, every code point |

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/device-graphs/` -- bridge, domain, recording, port, `tests/graphs.rs`, `tests/spanish.rs` -- the smallest first: it proves the shape of a sequence compared step by step, the kinds of E03-REQ-24.3 and the count of lines
- [x] `rust/units/device-airview/` data -- bridge, domain, recording, exports, `AirviewData` and its live test -- E03-REQ-22, 22.2, 23, 24
- [x] `rust/units/device-airview/` views and session -- the five functions, `AirviewSession`, local time, sizes, `tests/spanish.rs`, and the times of E03-REQ-22.3 as an `#[ignore]` test that prints both programs' -- E03-REQ-23.2 to 23.4, 25
- [x] `rust/units/device-tools/` -- bridge, domain, recording, port (`src/port/` divided by tool), `tests/tools.rs`, `tests/spanish.rs` -- E03-REQ-15.7, 15.8
- [x] `docs/design.md`, Where the Rust program differs from the Python one -- the maintainer's decision of 2026-12-23: a field of another kind in a status or in an airView read is an error of the port's own words
- [x] (orchestrator) the extra check of the story's Notes, in a scratch clone: 26 faults behind one environment variable, in each method of `ChartData` (4), `LinkGraphs` (2), `AirviewData` (9) and `AirviewSession` (1), their four constructors and the six functions. `diff` passes with all on; a live test fails with each one alone
- [x] (orchestrator) the three gates in the tree, the checks below, and the Data folder compared before and after each recording

**Acceptance Criteria:**
- E03-REQ-15: WHEN the story ends, `rust/audit.jsonl` shall hold a passing gate of each unit on its last code.
- E03-REQ-15.7: The recordings shall run every line of the exports that cross, but those that this plan explains.
- E03-REQ-15.9: Each `rust-anything.json` shall have `"messages": true`.
- E03-REQ-22.1: `js_only` shall name the four classes and the six functions and no other, and be empty in `device-tools`.
- E03-REQ-22.3 (OKR-3): WHEN the story ends, this plan shall hold the time of one read and of each view at 100 × 30, in both programs on the uConsole, with the Rust in release.
- E03-REQ-26.5: The files, sizes and times of `~/.local/share/airos-tui` shall be the same before and after each recording.

## Implementation Notes

- **Time of one read and of each view at 100 × 30** (E03-REQ-22.3), on the uConsole, median of 15, the Rust in release, on 2026-12-23 and on the battery. `the_time_of_a_read_and_of_each_view` prints it. A read is a whole `step` of the real capture (648 frequencies by 64 powers), already decoded from its JSON in both:

  | | Python | Rust |
  |---|---|---|
  | one read | 113.4 ms | 3.10 ms |
  | waveform | 11.2 ms | 0.32 ms |
  | waterfall | 13.4 ms | 0.28 ms |
  | noise per minute | 14.8 ms | 0.28 ms |
  | noise per hour | 7.3 ms | 0.13 ms |

- **Recordings:** 1,203 cases (`graphs`), 2,011 (`airview`) and 4,812 (`tools`; 4,810 before the review), which run 43 of 126 lines, 128 of 382 and 315 of 315. The live tests run every other line of `graphs.py`, and of `airview.py` all but one, which `tests/airview.rs` lists: `return float(ys[0]) if ys else 0.0`, of `_freq_index`. It is for less than two labels, and `labels` gives none, which `freq_axis` does not draw, or two at least.
- **Size of the ports**, without comments nor empty lines: 466 of 500, 895 of 1,367 and 893 of 1,106.
- **Gate's `literals`**, by the plan's script: 2 found in each unit (3 fail). `Infinity` or `-Infinity`, which `core-config`'s `pyconv.rs` writes, and a message that the Python writes in two pieces. With 3 in `device-tools`, port 50841 went from the domain's numbers to its texts.
- **Two reservations, not one**, for a read's levels and for its row of the waterfall: both before anything is written.
- **`ChartData` takes no number of points**: it is always `GRAPH_POINTS`. Only `tests/test_graphs.py` gives the Python another.
- **`stPowrNum` has a cost in the Python** that the port does not have: it goes over as many powers as the read says (2.8 s with 10^6 and 3 frequencies), with the same answer. So the kinds of that field have 40,000 in the place of the number of 30 digits, with which the Python never ends.
- **The management radio's seconds past 64 bits** are out of the kinds: they are the nearest number (`docs/design.md`, A value past 64 bits).
- **Two differences,** with a test of the port alone since the review, accepted by the maintainer on 2026-12-23 and listed in `docs/design.md`: an int past 1.8 × 10^308 anywhere in a read is an error in the port, where the Python raises only when it computes with it; and in the graphs an int past 128 bits is its nearest float (run: the last bit of 1 in 4 of 100,000 capacities that large).

**Orchestrator, the planted faults (2026-12-23, on battery with the maintainer's yes):** in a scratch clone, all behind one environment variable. With none on, `diff` and every test pass. With the 26 on at once, `diff` still passes (1,203 of 1,203; 2,011 of 2,011), and with each one alone a live test fails. R, C, S and K are the live tests of random cases, the real capture or status, the scripted ones (`ChartData`'s counters, the dialogs) and the fields of another kind; M, the station's MACs; Z, the zones; E, the Spanish.

| Fault in | What it does | Fail |
|---|---|---|
| `ChartData()` | its counters start at 0, not at none | S M R |
| `add_bytes` | goes on when no time went by | S M R |
| `add_capacity` | the average leaves out a capacity of 0 | S R |
| `add_latency` | leaves out a latency of 0 | S C K R |
| `tick` | the first point one status sooner | S M C K R |
| `LinkGraphs()` | its clock starts at 0, not at none | M R |
| `feed` | takes the uptime's milliseconds with no second of margin | C R |
| `_add` | a station's bytes are not crossed | M C K R |
| `chart_lines` | the average has a scale of its own | S C K R E |
| `AirviewData()` | starts at the second frame | S C K R |
| `timestamp` | `true` adds nothing | S, after the new case below |
| `is_updated` | a smaller sum is not new | S K R |
| `add_data` | the first read sets its sum too | S R |
| `calculate` | 25 rows of the waterfall | C |
| `instant_frame` | loses the count of frames when their number changes | R |
| `noise_rows` | keeps the rows of zeros | S C K R |
| `freq_delta` | on a tie, the smaller step | S K R Z |
| `labels` | leaves out the last one after a jump just there | K R |
| `waveform_top` | a bottom on the limit takes the next scale | K R |
| `AirviewSession()` | starts with the short interval | S K R Z |
| `step` | with nothing new, the message over the views stays | S R |
| `freq_axis` | two labels may touch | R |
| `waveform_lines` | loses what falls on the last row | S C K R E |
| `waterfall_lines` | each row by its own columns, not the newest one's | K R |
| `noise_lines` | with 6 rows, a label in each | Z R |
| `airview_text` | the legend in one line one column later | C R E |

The first time no test failed with `timestamp`'s: `a_dialog_says_and_waits_as_pythons_after_each_step` has now a dialog whose reads add a text, and then `true`, to the same samples.

**Orchestrator, in the tree (2026-12-23, on battery with the maintainer's yes):** the three gates passed, 19 of 19 checks each. Held-out: 143 fresh and 150 perturbed inputs (`graphs`), 329 and 100 (`airview`), 742 and 550 (`tools`). `literals` notes 0, 1 and 1. Also each unit's fmt, both clippys and tests with `AIROS_WHOLE_PROOF=1`, the I/O `grep`, `test_graphs`, `test_airview`, `test_tools` and `test_layers`, `cargo test --workspace --locked` (294 tests) and `map --check`. The Data folder's names, sizes and times are the same before and after.

**After the review's patches (2026-12-23, with the charger):**

- **The three gated again on the last code:** 19 of 19 checks each. Held-out: 157 fresh and 150 perturbed inputs (`graphs`), 343 and 100 (`airview`), 772 and 550 (`tools`). `literals` notes 0, 1 and 1, as before. `tools` has 894 lines of port and 4,812 cases, recorded again; `graphs` has 12 tests, `airview` 17, and one more that only measures, and `tools` 9, with those of the files that rust-anything writes.
- **Also on the last code:** each unit's fmt, both clippys and tests with `AIROS_WHOLE_PROOF=1`, the I/O `grep`, the four Python suites, `cargo test --workspace --locked` (294 tests), `map --check`, and `python3 -u tests/run.py --e2e`: 2,803 OK, 0 FAIL, 0 skipped. The Data folder stayed the same.
- **Not run again:** the 26 planted faults, which the same live tests, with more cases, had caught on the code before the patches; and the times of E03-REQ-22.3, as no patch changes what a read or a view computes.

Pushed to `rust-port` on 2026-12-23, with the maintainer's yes: `eea530b`. CI's run 51455940347 is green in its five jobs, and the release's run 51455940374 builds and proves both targets, with no draft, as there was no tag.

## Plan Change Log

## Review Triage Log

Four lenses, 27 findings: 7 of quick (Q), 2 of verification gaps (V), 5 of edge cases (E) and 13 of adversarial (A). 0 high; no loopback. No value that an antenna gives is answered otherwise than in Python.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | The ticks of ints past 2^53 are not Python's | low | run: the finding's example is wrong, Python gives the port's …992. But `ceil(a / step)` differs in 11 % of 200,000 ints from 2^53 to 2^63, and in none below. A frequency is under 10^6 there | **Accepted by the maintainer (2026-12-23):** `docs/design.md` |
| E2 | airView's ints past 128 bits are their nearest float, which `design.md` said only of the graphs | low | run: with 10^40 and 12,500 more, Python draws ten labels, the port none | the same |
| E4 | A capacity past 1.8 × 10^305 is an infinite point, where Python raises | low | run: `OverflowError` in Python's `tick` with 2 × 10^305 | the same |
| Q2, A10 | `float(v)` is written twice, and its ints a third time | low | read: `sum.rs`, `value.rs`, `num.rs`. AD-48's place is `core-config`, which the maintainer holds still in this story, and no other unit serves the three: E03-REQ-08's question | **Decided by the maintainer (2026-12-23):** left so. deferred: with `core-config`'s next change |
| Q3 | The plan's table of helpers lacks four | low | read | rejected, as it is the plan's; the table has them now |
| Q4 | A message that the Python writes in two pieces is whole | low | read: `airview.py`, `airview_text`; RULES.md, Messages | patch |
| Q5 | `device-tools`' `port.rs` has two helpers | low | read: RULES.md, Unit crate code. No other unit has one | patch: in `value.rs` |
| Q6, A5 | No test holds what `device-tools` and airView do past 64 bits, and `design.md` does not name them | medium | run: none of the 4,810 cases has such a number | patch: a test of the port alone in each, and `design.md` |
| Q7 | The whole battery is not in the notes | false | It had not run yet: it runs once, on the last code | rejected |
| V1 | No recorded case accepts a duration of 99 s nor port 1 | medium | filed by the lens | patch: both in every seed; recorded again |
| V2 | Ten lists asked for one by one would pass the test of too many points | medium | filed by the lens | patch: a case of the port with lists of a quarter of the memory |
| E1, A3 | A size that the kernel grants may still end the process, and the comments promise an error | low | read: `room`. The limit is the kernel's, as the maintainer approved with the plan; Python has the same | patch: the comments. No limit, which would be a new difference |
| E3, A4 | With `vm.overcommit_memory` at 1, the test of too many points would fill the memory | low | read: 80 TB fit in the 47 bits of an x86-64. It is 0 here | patch: the test fails at once there. The 10^13 is of the frozen matrix |
| E5 | The Design Notes say one reservation, and there are two | false | The Implementation Notes say it; the rest of a read is as large as what came | rejected, as it is the plan's |
| A1 | Each NaN MAC has a chart of its own | low | run: `json.loads` gives one object, and Python one chart after three statuses. The test made a new NaN each time | patch: an arm less, and the test's NaN |
| A2 | With a height of 0 two views are not Python's | low | run: one raises, the other draws every row. `airview_text`, their only caller in both programs, gives 4 at least | patch: the comments say 1 or more; no guard |
| A6 | A text of over 4,300 digits and an int that no float holds are not tried in `device-tools` | low | run: the recording has none | patch: six live cases |
| A7 | The accepted differences have no test, and their words are loose | low | read: `Read::new` leaves out what is no list; `thousand` is a float from 1.7 × 10^35 on | patch: a test in each unit, and `design.md` |
| A8 | A huge `stPowrNum` is never tried on the port | low | read: `changed` puts 40,000 there | patch: 10^30 gives the state of 40,000. `design.md` does not name it: the answer is the Python's, which takes for ever |
| A9 | No case draws a view of a model with no read, and a comment is wrong | low | run: Python raises for the waveform, and gives blank rows and `None` for the others | patch |
| A11 | What the live tests share is now written four times | low | read: `deferred-work.md` names two of the four files | deferred: the entry for story 6 |
| A12 | `-0.0` is not among the kinds | low | read: both `kinds()` | patch: no difference came |
| A13 | Some literals reach `tr()` by a variable, which `catalog.rs` does not see | low | read: `catalog.rs`, `literal` | patch: in `n_()` |

The patches are the implementer's, but for `docs/design.md`, the plan and `deferred-work.md`.

## Design Notes

- **`sum()` on 3.15.3** **[run: this rule against `sum()`, 300,000 random lists, no difference]**: ints and bools add up exactly while the total fits 64 bits. The first float is added plainly. From there each int or float is added with Neumaier's compensation, which goes in at the end if it is finite. A bool after a float puts the compensation in and ends it: the rest is plain. A plain loop gives another tenth of a millisecond in 421 of 300,000 random groups. Python 3.10 differs: `left_out`.
- **`AirviewSession` asks nothing:** `wants_status(now)`; then `give_status(now, answer or none)`; then `give_read(read or the error's text)`, which may fail (E03-REQ-22.2). The caller takes `now` once, before both requests, as `step` does. A failed read leaves the interval, and `blocked` or `error`, as they were.
- **More points than memory:** one `try_reserve_exact` for all that a read needs, before anything is written, so that the kernel refuses the whole and not the tenth list. The limit is the kernel's: a size between the free memory and the computer's total may still be granted. `stPowrNum` has no such cost: past the histogram the share left is NaN and gives no more levels, so the loop may end there, with the same answer.
- **Local time:** `noise_lines` and `airview_text` take a function from a UNIX second to its hour and minute. The test gives it with jiff, a `[dev-dependencies]` of `device-airview` alone, with the features that `airos-tui-io` uses **[run: it resolves offline]**; the Python side sets `TZ` and calls `time.tzset()`.
- **Ints and floats:** `d3_ticks` gives ints when its first power of ten is 1 or more, and `diff` tells them apart, so the export gives JSON values, not `Vec<f64>` **[story]**. The views only see `js_str`, which writes both the same.
- **A station's MAC is a key of any kind:** to Python 1, 1.0 and `True` are one key, and `"1"` another; a list or an object raises.
- **What the tests compare:** the public attributes of each class. The private ones (`_samples`, `_last`, `_status_at`, `_frame`) show in the next steps, so no code is there for the tests alone.
- **`watched` is copied, not shared:** story 6 moves it to `airos-tui-testing` with the rest (`deferred-work.md`). Moving it here would have ten units gated again, and this story changes no other unit.

## Verification

**Commands** (long ones with the charger, or with the maintainer's yes):
- recordings: `XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-X record`
- `sh rust/unit.sh device-graphs build diff gate`, then `device-airview`, then `device-tools` -- `Gate passed.`
- each unit: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` with and without `--features python-module`, `AIROS_WHOLE_PROOF=1 cargo test --locked` -- pass
- `cargo test --release --locked -- --ignored --nocapture` in `device-airview` -- both programs' times
- `git status --short airos_tui rust` -- only the three new folders and `rust/audit.jsonl`
- `grep -rnE 'TcpStream|UdpSocket|ToSocketAddrs|std::fs|File::|Command|jiff' rust/units/device-{graphs,airview,tools}/src/port*` -- nothing
- in `rust/`: `cargo test --workspace --locked`; from the root, `rust-anything map --check` -- pass
- `python3 tests/test_graphs.py`, `tests/test_airview.py`, `tests/test_tools.py`, `tests/test_layers.py` -- pass, unchanged
- `python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green

**Who runs what:** the implementer does every task but the orchestrator's, in the working tree, with no gate, no battery and no commit. IF something does not behave as this plan says, THEN it stops there and reports it.
