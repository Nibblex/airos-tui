---
id: 13
type: story
title: "Stations and Graphs show the link's other ends"
parent: epic-read-only-connection
covers: [E03-REQ-78, E03-REQ-121, E03-REQ-123, E03-REQ-124, E03-REQ-125, E03-REQ-137, E03-REQ-138, E03-REQ-140, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-150]
invariants: [INV-1, INV-3, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live.md, airos_tui/screens/stations.py, airos_tui/device/stations.py, airos_tui/device/graphs.py, tests/compare_journals.py, docs/design.md, airos_tui/device/status.py, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/app/state/came.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/live.rs, rust/airos-tui/src/sections/status/mod.rs, rust/airos-tui/src/ui/list/mod.rs, rust/airos-tui/src/ui/sheet.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/sections.rs]
after: [12]
refined: true
hitl: false
risk: medium
---

# Stations and Graphs show the link's other ends

## Description

Stations lists the stations of an access point, or the access point of a station, with each one's data. Graphs draws the capacity, the throughput and the latency of both ends, live. Their journey proves both against the Python. It owns the choice of a station, which story 14's Alignment uses.

## Requirements

Which sections there are:

- **E03-REQ-121 — airOS 8 only:** The program shall show Stations, Graphs, airView and every tool but the search from this computer only on airOS 8.
- **E03-REQ-121.1 — Their place:** On airOS 8 the panel's first group shall be "Status", the stations' section and "Graphs", in this order.
- **E03-REQ-121.2 — Its name:** The stations' section shall be "Stations" where the Python's `_is_ap` says so of the status read on connecting, else "Access point".
- **E03-REQ-121.3 — airOS 6:** On airOS 6 the help of Status shall have the Python's sentences of where its stations and its graphs are.

Stations, reading:

- **E03-REQ-123 — Stations:** Stations shall read the status twice, a second apart, and show the list and each station as EXPERIENCE.md#stations says.
- **E03-REQ-123.1 — When:** Entering it, and "Read them again", shall send the second status 1 s after the first one answered, and nothing else (INV-1).
- **E03-REQ-123.2 — Meanwhile:** WHILE it reads, the Python's "Reading the stations…" shall be over the last list, if there is one.
- **E03-REQ-123.3 — Esc stops it:** WHEN the user presses Esc while it reads, the program shall send no other status.
- **E03-REQ-123.4 — The last one stays:** IF a reading ends with no list, THEN the last list shall stay, with its age and its focus.
- **E03-REQ-123.5 — With none:** IF there is no last list then, the focus shall go back to the panel.
- **E03-REQ-123.6 — Another session:** Each session shall start with no list, also with the same antenna.

Stations, the list:

- **E03-REQ-123.7 — Its rows:** The list shall have a row for each of `station_rows`, in its order, with each value as the Python's `stations_menu` writes it, without its spaces.
- **E03-REQ-123.8 — Its columns:** Its heading row shall have "Name", `MAC`, "Signal", "Capacity ↓" and `IP`.
- **E03-REQ-123.20 — Capacity's side:** The capacities shall end at the same column, as in picture E5.
- **E03-REQ-123.9 — Its sentence:** Over the list shall be the Python's sentence for what the last reading found, its `mode` too.
- **E03-REQ-123.10 — Its last row:** The last row shall be "Read them again", with no row that kicks or reconnects.
- **E03-REQ-123.11 — Its focus:** WHEN a reading gives a list, the focus shall be on the row that had it in this session, a station by its MAC.
- **E03-REQ-123.12 — With none:** IF no row had it, or that station is not there, THEN the focus shall be on the first row.
- **E03-REQ-123.13 — Its heading:** The heading shall be the section's name and the age of the second status, in E03-REQ-120.6's words.
- **E03-REQ-123.14 — Beside the panel:** WHILE the panel has the focus, its place shall show the last list and its age, with no row focused.
- **E03-REQ-123.15 — Not read yet:** With no list, that place shall show the sentence of E03-REQ-123.9 for the last status of the session.

Stations, one station:

- **E03-REQ-123.16 — Its data:** WHEN the user chooses a station, the list's place shall have every row of the Python's `station_text`, in its groups and its order.
- **E03-REQ-123.21 — Its throughput:** That page shall count the bytes between the two status of one reading, over the time between both answers, as the Python.
- **E03-REQ-123.17 — Its heading:** Its first heading shall be the section's name, the station's name, else its MAC, and the list's age.
- **E03-REQ-123.18 — Nothing sent:** Opening that page and leaving it shall send no request.
- **E03-REQ-123.19 — Back:** Esc and ← shall go back to the list, with the focus on that station.

Graphs:

- **E03-REQ-124 — Graphs:** Graphs shall show five sparklines for each end, from the last 120 points, as EXPERIENCE.md#graphs says.
- **E03-REQ-124.1 — When it reads:** Graphs shall read one status for its stations, and then one at once and each second from it, as the Python (INV-1).
- **E03-REQ-124.18 — Not a point:** That first status shall not count for the graphs, as in the Python.
- **E03-REQ-124.2 — Nobody at first:** IF that first status fails, THEN Graphs shall say it as E03-REQ-138.7 and ask for it again each second.
- **E03-REQ-124.3 — The panel:** WHEN Graphs is entered, the panel shall be hidden until Tab shows it or the focus goes back to it.
- **E03-REQ-124.4 — Its groups:** Graphs shall have "── This device ──" and, with a station, "── The other end: {name} ──", each with the Python's five rows.
- **E03-REQ-124.5 — Whose name:** That name shall be the one of the first status, else the station's MAC.
- **E03-REQ-124.6 — With none:** With no station in the first status, Graphs shall have the first group alone until it is entered again.
- **E03-REQ-124.7 — One that goes:** IF the station leaves, THEN its group shall stay, with the points that the Python gives it.
- **E03-REQ-124.8 — A row:** Each row shall have the sparkline and the last value that the Python's `chart_lines` gives for its columns, with its scale.
- **E03-REQ-124.19 — The average:** This device's capacity shall be the average one where the first status' `mode` is `ap-ptmp`, and nowhere else.
- **E03-REQ-124.9 — Its columns:** A sparkline shall have 40 columns where the content has 69, else 30.
- **E03-REQ-124.10 — On one line:** Each row shall take one line, whole: its label in 14 columns, its sparkline, and its value 2 columns after it.
- **E03-REQ-124.20 — Its color:** A sparkline shall be in `{colors.ink}`.
- **E03-REQ-124.11 — Its note:** Under the groups shall be the Python's note of the points and the scale.
- **E03-REQ-124.12 — First reading:** Until its first status for the graphs, Graphs shall show the group of this device alone, with blank sparklines and the Python's zeros.
- **E03-REQ-124.13 — Its points:** WHEN Graphs is entered again, it shall start with no points.
- **E03-REQ-124.14 — A read that fails:** A read that fails shall add no point.
- **E03-REQ-124.15 — A status it cannot draw:** IF a unit refuses a status or its graphs, THEN Graphs shall end its readings and say it once, as E03-REQ-93.
- **E03-REQ-124.16 — Scrolling:** Where it does not fit, Graphs shall scroll as Status, and keep its scroll as it reads.
- **E03-REQ-124.17 — Beside the panel:** WHILE the panel has the focus, its place shall show the Python's "Graphs: capacity, throughput and latency, live".

Which station:

- **E03-REQ-125 — A station first:** IF two stations or more are connected, THEN Graphs and Alignment shall ask which one first.
- **E03-REQ-125.1 — Its question:** Graphs shall ask the Python's "Which station, as the other end?", with every station that has a MAC, each as the Python's row.
- **E03-REQ-125.5 — Who counts:** Only a station with a MAC, in the status that Graphs just read, shall count for that question.
- **E03-REQ-125.2 — Meanwhile:** WHILE it asks, Graphs shall send nothing and not say that nobody answers.
- **E03-REQ-125.3 — Its answer:** The station chosen shall hold until Graphs is left; each entering asks again.
- **E03-REQ-125.4 — Esc:** WHEN the user presses Esc there, the focus shall go back to the panel, with nothing more sent.

States:

- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-137.8 — The bar in Graphs:** From its first status for the graphs, the bar shall show the signal that E03-REQ-137.1 and E03-REQ-137.2 say.
- **E03-REQ-137.9 — The bar in Stations:** WHILE the stations' section is open, the bar shall show no signal.
- **E03-REQ-137.10 — A reading of Stations that fails:** IF a status of the stations' section fails, THEN a notice shall say its error, also for a password that is not given.
- **E03-REQ-137.11 — A status it cannot show:** IF a unit refuses a status of the stations' section, THEN the program shall say it once, as E03-REQ-93.
- **E03-REQ-137.12 — Status's alone:** A status that only Status's unit refuses shall end no reading of the other two sections.
- **E03-REQ-138 — No answer:** WHILE a live section gets no answer, it shall keep its last data, muted, with the seconds since it.
- **E03-REQ-138.7 — Graphs too:** Graphs shall do what E03-REQ-138.1 to E03-REQ-139.4 say of Status, its sparklines muted with their values.

Texts and drawing:

- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-140 — Narrow lists:** Each list with columns shall drop and cut its columns in the order of EXPERIENCE.md#lists-in-a-narrow-window.
- **E03-REQ-140.3 — The IP first:** IF a name does not fit and its column would have room for fewer than 16, THEN the `IP` column shall go, with its heading.
- **E03-REQ-140.4 — Then the name:** A name that still does not fit shall be cut with `…`, and the other columns shown whole.
- **E03-REQ-140.5 — Whole:** WHILE a row that lost its IP or was cut has the focus, the help line shall have its five values whole.
- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-141.4 — Their help:** `?` shall show Graphs' sentence and its note, or the stations' sentence of E03-REQ-123.9.
- **E03-REQ-141.5 — Their keys:** After it, `?` shall show the keys of that section.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-142.3 — This story's:** This story shall add "Capacity ↓" to `airos-tui-catalog`, and nothing else.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

The journey (C21, AD-58):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-146.1 — Something live:** IF a live step has fewer than three requests in either journal, THEN the script shall exit with 2.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-148.6 — This story's case:** The script shall have the journey of the table below.

What it writes:

- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.
- **E03-REQ-150.4 — Its places:** `docs/design.md` and the doc comments of `rust/airos-tui` shall name the new sections and the first live step.

| Journey | Its steps | Its named differences |
| --- | --- | --- |
| Stations and Graphs | On an access point with one station: the connection, Status, Stations, the station's data and back, "Read them again", Graphs live for 5 s, leaving | `daily_check`, `status_every_second` |

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-7` (what the compiler checks: no `unsafe`), `INV-9` (two languages).
- Must not change: the Python program and its catalog; both simulators; the units and their recordings; what Status reads and shows, but for its help on airOS 6; the eight journeys of today.
- Replaced, of story 11: E03-REQ-120.1's panel on airOS 8.
- Out, kicking the stations and reconnecting: E04.
- Out, Alignment, which uses this choice of a station, and airView: story 14.

## Verification

"The program" is `airos-tui`'s interface with its real sections, on the Rust simulator or on a web of written answers, with keys of the test and a `TestBackend`. The simulator has one station, so two or more are always written answers. "A clock" is of the test. "Three sizes" are 98×30, 80×22 and 60×18, in both languages and both sets of colors.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-121 to E03-REQ-121.2 | Connected to airOS 8 with each `mode` of the fixtures, with `master`, with an unknown one and with none; and to airOS 6 as an access point and as a station | "Status", "Stations" for `ap-…` and `master`, else "Access point", "Graphs", an empty row and "Program"; on airOS 6 "Status" and "Program" alone | `cargo test` |
| E03-REQ-121.3 | `?` in Status, on airOS 6 and on airOS 8 | The two sentences of the Python; neither of them | `cargo test` |
| E03-REQ-120.5, E03-REQ-123.15, E03-REQ-124.17 | ↑↓ over every section for 5 s, on an access point with 0, 1 and 3 stations and on a station with and without a link; Status open while the stations go from 1 to 3, and then ↓ | The sentence of what is inside, with its number, never one that kicks or reconnects; "3 station(s) connected. …"; Graphs' one; no request | `cargo test` |
| E03-REQ-123.1, INV-1 | Entering Stations, and "Read them again", on a web that takes 0 s and 0.6 s to answer; the password asked again in the first request and in the second one, given 10 s later | Two `GET /status.cgi` each time, the second one 1 s after the first answer, and nothing in the next 5 s; the list all the same, with the refused request sent once more and that second between both | `cargo test` |
| E03-REQ-123.2 to E03-REQ-123.5, E03-REQ-137.10, E03-REQ-137.11 | Esc during the first request, during the second between both and during the last one; a 500, no answer, no JSON, a `wireless` that is a list, a password refused and Esc in its box, in the first request and in the second one; each of them as the first reading and after a list of 30 s, with the focus on its third row | No other status after that Esc, and no notice; one notice for each of the others, with the Python's error, "Unexpected error" for the list, and "Access denied" for both of the password; the panel with the focus; or the last list, with the age and the focus of before | `cargo test` |
| E03-REQ-123.6 | A list, a session that ends, and then another antenna; and the same one | The sentence, and nothing of the list, both times | `cargo test` |
| E03-REQ-123.7 to E03-REQ-123.10, E03-REQ-123.20 | Each fixture with stations, 41 stations, a `mode` that changes between two readings, and 200 random statuses: with no name, no signal, no capacity, no IP, `0.0.0.0`, and a station that is no object | The Python's rows, value by value with no spaces around, and in its order; the capacities at the right of their column; its four sentences; "Read them again" the last one, always | `cargo test`, beside the Python's functions |
| E03-REQ-123.11, E03-REQ-123.12 | Entering with 3 stations and with none; the second station with the focus, left and entered again, with the same stations, in another order and without it; "Read them again" with 3, and then with 1 and with none | The first station; "Read them again"; that station, twice, and then the first one; "Read them again", the three times | `cargo test` |
| E03-REQ-123.13, E03-REQ-123.14, E03-REQ-123.17 | On a clock: 0, 59 and 60 s after the second status was asked, in the list, in a station's page and beside the panel; a second status that takes 2 s; a station with no name | "0 s ago", "59 s ago" and "1 min ago" in the three; "2 s ago" as it arrives; no row focused beside the panel; its MAC in the heading | `cargo test` (`TestBackend`) |
| E03-REQ-123.16 to E03-REQ-123.19, E03-REQ-123.21 | Each station of E03-REQ-123.7, with counters that grow between both reads, that go back and that are missing; a second status that takes 2 s; "Read them again" 30 s later, with counters that grew meanwhile; at three sizes; Esc and ← on the third of five; `station_text` of the same rows | Every row of the Python once, in its groups, the ones that fit two in a line; the bytes over 3 s, the ones of that reading alone, or "-"; no request; the list with the focus on the third one | `cargo test` (`TestBackend`), beside the Python's functions |
| E03-REQ-124.1, INV-1 | Graphs on a web that takes 0 s, 0.3 s and 1.5 s to answer, with one station and with two, answered 5 s later; left while a request is under way | A status, another one at once, or as it is answered, and then one each second from that one's start, or at once when late; nothing after it is left | `cargo test` |
| E03-REQ-124.2, E03-REQ-124.12, E03-REQ-124.14 | Nobody answers the first status, nor the next two, and then one station, and then two; a 500 as the first one; a read that fails after 10 points | This device alone, with blank sparklines, "0 bps" and "0 ms", under the line of E03-REQ-138; a status each second, and another one at once after the first answer, or after the question, asked once; the 500's text; the same 10 points and the next one after them | `cargo test` |
| E03-REQ-124.3 | Graphs entered with the panel in sight, Tab twice, Esc; then Status entered; at three sizes; entered at 60×18, in a window that then grows to 98×30 | Hidden, shown, hidden, shown with the focus; shown beside Status; at 60×18, the content alone, and Tab as today; hidden as it grows | `cargo test` (`TestBackend`) |
| E03-REQ-124.4 to E03-REQ-124.8, E03-REQ-124.19 | 130 statuses of an `ap-ptmp`, an `ap-ptp`, an `ap`, a station, and an `ap-ptmp` that changes to `ap-ptp`: counters that wrap, a station that changes its name, that leaves at the 60th one and comes back; one with no name; none at first and one at the 5th status | The lines of the Python's `chart_lines` at 40 columns and at 30, with its `average` only for this device and where the first `mode` is `ap-ptmp`; the first name, or the MAC; its group all the time; one group alone, and both once entered again | `cargo test`, beside the Python's functions |
| E03-REQ-124.9, E03-REQ-124.10, E03-REQ-124.20 | A content of 59, 68, 69 and 96 columns, with "100.0 kbps" and "9999 Mbps" as values, with the scroll mark and without | 30, 30, 40 and 40 columns; label, sparkline and value whole on one line; the sparkline in `{colors.ink}` | `cargo test` (`TestBackend`) |
| E03-REQ-124.11, E03-REQ-124.16 | Graphs with both groups at three sizes; ↓, End and three more readings at 60×18 | The note whole, or reached with End; the same first line as it reads; no mark at 98×30 | `cargo test` (`TestBackend`) |
| E03-REQ-124.13, E03-REQ-124.18 | 10 points, left for the panel and entered again, on a web that counts its requests | No points, and the first one with the fourth status since it was entered, as the Python | `cargo test` |
| E03-REQ-124.15, E03-REQ-137.12 | A status whose `wireless` is a list, as the first one and after 10 points; one with a capacity of 2 × 10^305 kbps after 10 points; one whose `totalram` and `freeram` are words, in Graphs and in Stations | "Unexpected error" once, `last-error.txt`, no request after it; the last points muted, or the blank ones; entered again, it reads; for the last one, the graphs go on and the list is there | `cargo test` |
| E03-REQ-125 to E03-REQ-125.5 | 0, 1, 2 and 41 stations, one with no name; one with no MAC beside another one, and before two others; connected with one station, and two as Graphs is entered; the second one chosen; Esc; left and entered again; on a clock, 20 s with the question open | No question for 0, for 1 and for one with a MAC beside one without; the Python's rows, with `?` for no name, 41 of them, none for the one with no MAC; the question; that station's group; the panel with the focus and no request; the question again; no request and no "No answer" in those 20 s | `cargo test` |
| E03-REQ-137.8, E03-REQ-137.9 | Graphs with one station and two readings of other signals, with none, with two, with its radio off and with no answer; the question open; the stations' section as it reads, with its list, and in a station's page | What Status says in each one: "-58 dBm" and then "-61 dBm", nothing, "2 stations", nothing and nothing; nothing before the first reading; no signal in any of the last three | `cargo test` |
| E03-REQ-138, E03-REQ-138.7 | In Graphs, the inputs of story 11's cases of E03-REQ-138 to E03-REQ-139.4, after 10 points and as it is entered | What they say of Status: the line, its seconds, the age in the first heading, the password over it and "Access denied"; sparklines and values muted, and plain again with the next answer; after the password, the same points and station, and no question | `cargo test` |
| E03-REQ-140 to E03-REQ-140.5 | Names of 15, 16, 17, 25 and 64 columns, and in characters of two columns, with IPs of 11 and 15 columns, together and alone, at three sizes, with the panel and without; 30 stations | Whole with the five columns where they fit; the name cut at 16 columns or more with the IP there; else with no `IP` column in any row nor in the heading; the MAC, the signal and the capacity always whole; the five values first in the help line of each row that lost something | `cargo test` (`TestBackend`) |
| E03-REQ-78, E03-REQ-137, E03-REQ-141 to E03-REQ-143, INV-9 | Each state of both sections, the question, the progress and `?` in each, at three sizes, with the released catalog; Graphs on Linux's text console | Each text whole, scrolled, or cut with `…` and whole in the help line; in `?`, the sentence, the note of Graphs and each key of the section; the Python's msgid where it has one; "Capacidad ↓" the only new entry; the sparklines in the console's four steps | `cargo test` (`TestBackend`) |
| E03-REQ-144 to E03-REQ-148.6 | `compare_journals.py`, with its nine journeys and the searches of today; the Python in the Rust program's place | "equal" for each, exit 0, both times | CLI, CI |
| E03-REQ-146.1 | Journals written by hand of a live step: with none, one, two and three requests in either one | Exit 2 with the name of the step for the first three; equal for the last one | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-150, E03-REQ-150.4 | `docs/design.md`, `rust/airos-tui`'s doc comments; `airos_tui/`, `airos_simulator/`, `rust/units/` and `rust/crates/airos-tui-sim/` in the story's commit | The differences of the Notes, and no other of this story; no sentence that says the opposite; nothing changed in the four folders | Review |

Verify: in a terminal, `airos-tui` on the simulator shows its station in Stations, opens its data, and Graphs draws both ends as the seconds pass; `python3 tests/compare_journals.py` finds its nine journeys equal, but for C21's named differences; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-78, E03-REQ-121, E03-REQ-123 to E03-REQ-125, E03-REQ-137, E03-REQ-138, E03-REQ-140 to E03-REQ-148, E03-REQ-150), Notes
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Foundation, Stations, Graphs, Lists in a narrow window, State patterns
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections Component and visual deltas, Microcopy and accessibility, System impact and deferred
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, pictures E5, E6 and E7
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections What each section reads, and when, Component Patterns, State Patterns, Responsive & Platform
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, sections Layout & Spacing, Components
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-50, AD-52, AD-54, AD-57, AD-58, Differences with the Python
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections live_readings (C18), interface_channel (C19), journeys (C21)
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live.md, E03-REQ-120.5, E03-REQ-120.6, E03-REQ-137.1 to E03-REQ-139.4
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-29 (the maintainer) — Beside the panel and with no list yet, Stations says the sentence that it has inside, with the number of the session's last status (E03-REQ-123.15). The Python's entry of the menu promises to kick and to reconnect, which come with E04.
- Decision: 2026-12-29 (the maintainer) — In the stations' section the bar shows no signal (E03-REQ-137.9): its list is not of now, and says its age. Picture E5 has "3 stations" there.
- Decision: 2026-12-29 (the maintainer) — On airOS 6 the help of Status says where the stations and the graphs are (E03-REQ-121.3).
- Decision: 2026-12-29 (the maintainer) — Graphs offers every station (E03-REQ-125.1). The Python offers the first 40.
- Decision: 2026-12-29 (the maintainer) — Esc stops "Reading the stations…". With a list from before, it stays; with none, the focus goes back to the panel (E03-REQ-123.3 to E03-REQ-123.5).
- Decision: 2026-12-29 (the maintainer) — A first status of Graphs that fails is told in place, and read again each second (E03-REQ-124.2). The Python shows a box and goes back to its menu.
- Decision: 2026-12-29 (the maintainer) — A sparkline has 40 columns from 69 columns of content on (E03-REQ-124.9): a space, 14 of the label, 40, 2, 10 of "100.0 kbps" and 2 of the scroll mark. EXPERIENCE.md said 66.
- Decision: 2026-12-29 (the maintainer) — A name may be cut down to 16 columns with the `IP` column there, as picture E5 cuts one at 18; with less room for it, that column goes (E03-REQ-140.3). EXPERIENCE.md's table said that the IP goes first.
- Decision: 2026-12-29 (the maintainer) — The differences with the Python that go in `docs/design.md` (E03-REQ-150):
  1. On airOS 6, Stations and Graphs are not there, and the help of Status says where they are. The Python has both in its menu, with a box that says it.
  2. "Reading the stations…" can be stopped with Esc. In the Python only Ctrl+C stops it, and ends the program.
  3. A reading of the stations that fails leaves the last list. The Python goes back to its menu.
  4. The last list stays beside the panel, with its age. The Python forgets it as its screen closes.
  5. Graphs offers every station as the other end.
  6. A read of Graphs that fails, the first one too, leaves its graphs in sight, muted, and goes on. The Python has the error in their place, and a first one that fails goes back to its menu.
  7. In a narrow window the list of the stations loses its `IP` column, and then has its names cut, and a sparkline has 30 columns, each with 4 points. The Python cuts each name at 20 columns, and dialog cuts a row at its end; its sparklines have 40.
- What changes in the `ux-epic` with this: Foundation, for the help of Status on airOS 6 and the sentence of Stations; Stations, for the bar and Esc; Graphs, for the 69 columns; Lists in a narrow window, for the 16 columns; the table of differences. Pictures E5 and E6 keep their bar, and EXPERIENCE.md wins over them.
- What changes in the contract with this: C19, for what `Connected` says, Stations' failures and what Graphs reads before its question; C21, for the least requests of a live step.
- Medium risk: it asks the antenna for its status alone, at the Python's rate, and changes nothing in it.
- Tried with the Python on 2026-12-29, in tmux inside `unshare -rn`, on the Rust simulator as an access point: Stations sends two `GET /status.cgi` 1.01 s apart, and so does "Read them again"; a station's data and the way back send nothing; Graphs sends two at once and then one each second.
- With one that did not send Graphs' first status, the live step's mean would differ by 16 %, which E03-REQ-146 lets pass: the case of E03-REQ-124.1 is what sees it.
- A live step with one request in both journals, or with none, is equal today, as there is no mean to compare: E03-REQ-146.1.
- What the code lacks for this:
  - `channel::Section` has no `Stations`, and `live::Data` nothing for its list. `Connected`, from which the panel is drawn, does not say the airOS nor whether it is an access point; the status that says it is already read by then.
  - `tests/watched.rs` of `airos-tui-flows` compares the loop of Graphs alone with the Python's: `stations_menu` and `graphs_screen` whole, with their first status, are what sees E03-REQ-123.1, E03-REQ-123.21, E03-REQ-124.1 and E03-REQ-124.18.
  - `read_graphs` has the loop alone: no first status, no question, and no word of the station chosen, of its name or of the mode, which the interface needs to draw. A unit may refuse the graphs only as they are drawn, in the interface.
  - A section goes back to the panel only with a key (`Act::Back`): none can as its command ends (E03-REQ-123.5, E03-REQ-125.4).
  - No section can ask for a hidden panel as it is entered: the window has `hide_panel`, and the section only `sees` it.
  - `List` cuts its last column alone, and has no way to lose one or to cut the first; its rows with columns have no row of one cell; and it has no text of its own over the rows.
  - `Sheet` has no value with a sparkline, which starts in a column of its own, before `{spacing.label}`.
  - `look` runs Status's unit too, and refuses what it refuses: the bar's signal in Graphs needs its link alone (E03-REQ-137.12).
  - `age`, `State`'s words over the data and what `Status` does with `Live` are in Status's module: Graphs needs the three.
