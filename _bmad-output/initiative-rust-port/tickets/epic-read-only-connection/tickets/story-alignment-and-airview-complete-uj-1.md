---
id: 14
type: story
title: "Alignment and airView complete UJ-1"
parent: epic-read-only-connection
covers: [E03-REQ-78, E03-REQ-121, E03-REQ-125, E03-REQ-126, E03-REQ-127, E03-REQ-128, E03-REQ-129, E03-REQ-137, E03-REQ-138, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-149, E03-REQ-150, E03-REQ-151]
okrs: [OKR-3]
invariants: [INV-1, INV-3, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, airos_tui/screens/tools.py, airos_tui/screens/airview.py, airos_tui/device/tools.py, airos_tui/device/airview.py, tests/compare_journals.py, tests/tls_front.py, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-stations-and-graphs-show-the-link-s-other-ends.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, airos_tui/device/system.py, docs/design.md, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/graphs.rs, rust/airos-tui/src/sections/live.rs, rust/airos-tui/src/sections/status/mod.rs, rust/airos-tui/src/ui/meter.rs, rust/airos-tui/src/ui/sheet.rs, rust/airos-tui/src/ui/tabs.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/live.rs, rust/crates/airos-tui-flows/src/sections.rs]
after: [13]
refined: true
hitl: false
risk: high
---

# Alignment and airView complete UJ-1

## Description

The user aims the dish with both big figures, their meters and how far each is below its best, and watches the spectrum in airView's four tabs. UJ-1 then runs whole against the Python on airOS 8, and its connection, Status and Alignment on airOS 6, also over HTTPS.

## Requirements

Which sections there are:

- **E03-REQ-121 — airOS 8 only:** The program shall show Stations, Graphs, airView and every tool but the search from this computer only on airOS 8.
- **E03-REQ-121.4 — Their place:** On airOS 8 the panel's first group shall be "Status", the stations' section, "Graphs", "Alignment" and "airView", in this order.
- **E03-REQ-121.5 — airOS 6's:** On airOS 6 that group shall be "Status" and "Alignment".
- **E03-REQ-121.6 — Its board:** The panel shall have "airView" only where the Python's `airview_offered` says so of the antenna's board.
- **E03-REQ-121.9 — From when:** Its row shall be there as the panel is first drawn, from the board that the login gave.
- **E03-REQ-121.10 — A login with no board:** IF the login gave none, THEN that row shall come once the board is read, before Status opens.
- **E03-REQ-121.7 — The Java one:** On airOS 6 the help of Status shall have the Python's sentence of airView, after those of E03-REQ-121.3.
- **E03-REQ-121.8 — Beside the panel:** WHILE the panel has the focus on one of the two, its place shall show its entry of the Python's Tools menu.

Alignment, reading:

- **E03-REQ-126 — Alignment:** Alignment shall show each side's figure, meter, best signal and distance to it, as EXPERIENCE.md#alignment says.
- **E03-REQ-126.1 — When it reads:** On airOS 8, Alignment shall read one status for its stations, then one at once, and then one 1 s after each one ends (INV-1).
- **E03-REQ-126.2 — On airOS 6:** On airOS 6, Alignment shall read one status as it is entered, and then one 1 s after each one ends (INV-1).
- **E03-REQ-126.3 — Not a signal:** On airOS 8, the figures and the best signals shall take nothing of that first status, as in the Python.
- **E03-REQ-126.4 — Nobody at first:** IF that first status fails, THEN Alignment shall say it as E03-REQ-138.8 and ask for it again as Graphs does (E03-REQ-124.2).
- **E03-REQ-126.5 — The panel:** WHEN Alignment or airView is entered, the panel shall be hidden until Tab shows it or the focus goes back to it.
- **E03-REQ-126.22 — Back:** In Alignment, Esc and ← shall go back to the panel.

Alignment, what it shows:

- **E03-REQ-126.6 — Its heading:** Its first heading shall be "Link with {name}", with the name of the last status, or "Link" where that is empty.
- **E03-REQ-126.7 — Its sides:** It shall have the Python's "Local signal" and, where `align_link` gives that side, its "Remote signal".
- **E03-REQ-126.8 — A figure:** Each side's figure shall be its signal followed by "dBm", or "-" with no signal.
- **E03-REQ-126.9 — Big figures:** WHILE the content has 25 rows and each side the columns of its figure, both shall be side by side, 4 columns apart, with big figures.
- **E03-REQ-126.23 — Those rows:** The line of E03-REQ-138.8 shall count among those 25 rows, so that no figure changes its size as it comes.
- **E03-REQ-126.24 — Their names:** Side by side, the name of each side shall be a heading of the system's, as in system picture 10.
- **E03-REQ-126.10 — Small figures:** Else, each side shall have its name, its figure and its meter in one row, as Status, with the remote side under the local one.
- **E03-REQ-126.11 — Its digits:** Each big digit, and its minus, shall have the shape of the table below, at `{typography.figure}`'s size.
- **E03-REQ-126.25 — With no digits:** Where a big figure would be, "-" and `…` shall take one row, and leave the other nine empty.
- **E03-REQ-126.12 — A meter:** Each side's meter shall be filled by its `percent`, or empty with no signal, and end at its side's last column.
- **E03-REQ-126.13 — Its best:** Under the meter shall be the Python's "best {signal}" and, with a signal, "{n} dB below the best".
- **E03-REQ-126.14 — Since when:** A side's best signal shall be its highest one since Alignment was entered, as `align_text` keeps it.
- **E03-REQ-126.15 — Its chains:** Each side shall then have the Python's line of its chains, where the Python has it.
- **E03-REQ-126.16 — Its warnings:** After the sides shall come the Python's warnings of each one, with `!`, in `{colors.warn}`.
- **E03-REQ-126.17 — Its last line:** The last line shall be the Python's, with the noise floor and the CINR, where the Python has it.
- **E03-REQ-126.18 — No link:** IF the last status has no link, THEN the Python's "No link: …" shall take the place of all that, under "Link".
- **E03-REQ-126.19 — Back again:** WHEN the link comes back, its sides shall have the best signals that they had.
- **E03-REQ-126.20 — Whole:** Every line that does not fit shall go on in the next one, with nothing cut.
- **E03-REQ-126.21 — Scrolling:** Where it does not fit, Alignment shall scroll as Status, and keep its scroll as it reads.

```
 0    1    2    3    4    5    6    7    8    9    minus
███    █  ███  ███  █ █  ███  ███  ███  ███  ███
█ █    █    █    █  █ █  █    █      █  █ █  █ █
█ █    █  ███  ███  ███  ███  ███    █  ███  ███   ██
█ █    █  █      █    █    █  █ █    █  █ █    █
███    █  ███  ███    █  ███  ███    █  ███  ███
```

Its colors:

- **E03-REQ-127 — Alignment's colors:** Alignment shall draw a side in `{colors.ok}` while it is 2 dB or less below its best, and in `{colors.warn}` from 3 dB.
- **E03-REQ-127.1 — What has it:** The figure, its meter and the line of its best signal shall have that color, each side its own.
- **E03-REQ-127.2 — With no signal:** A side with no signal shall be in `{colors.ink}`.
- **E03-REQ-127.3 — The rest:** The chains, the last line and the sentence of no link shall be in `{colors.ink}`.

Which station:

- **E03-REQ-125 — A station first:** IF two stations or more are connected, THEN Graphs and Alignment shall ask which one first.
- **E03-REQ-125.6 — Alignment's question:** Alignment shall ask the Python's "The link to align:", under "Antenna alignment", with every station that has a MAC, each as the Python's row.
- **E03-REQ-125.7 — As Graphs:** What E03-REQ-125.2 to E03-REQ-125.5 say of Graphs shall hold in Alignment.
- **E03-REQ-125.8 — The only one:** Where that first status is an access point's with one station that has a MAC, Alignment shall align that one, by its MAC.
- **E03-REQ-125.9 — The first one:** Where nobody was chosen by its MAC, Alignment shall align the first station of each status, as the Python.

airView, its tabs:

- **E03-REQ-128 — airView's tabs:** airView shall show the Python's four views as tabs that change with no request.
- **E03-REQ-128.1 — Their names:** The tabs shall be "Waveform View", "Waterfall View", "Minute Peak" and "Hour Average", in this order.
- **E03-REQ-128.2 — The first one:** WHEN airView is entered, "Waveform View" shall be in sight.
- **E03-REQ-128.3 — One reading:** Every view shall have all that airView read since it was entered, whichever tab was in sight.
- **E03-REQ-128.4 — A view:** Each view shall have the lines that the Python's `airview_text` gives for its columns and its rows.
- **E03-REQ-128.5 — Its room:** A view shall take the content's whole width, and every row that the tabs and the line of E03-REQ-138.8 leave.
- **E03-REQ-128.6 — A narrow one:** IF its title or its legend does not fit, THEN it shall go on in the next line, which the chart gives up.
- **E03-REQ-128.10 — Its chart:** The chart of a view shall have 4 rows at least, with its axis under them.
- **E03-REQ-128.7 — The power right now:** The waveform's `•` marks shall go to the next frame of `instantPower` with each reading, also a new spectrum's, and with nothing else.
- **E03-REQ-128.8 — Its color:** Each view shall be in `{colors.ink}`.
- **E03-REQ-128.9 (OKR-3) — Its cost:** The plan shall hold the CPU time of 60 s of each view, in an optimized build on the uConsole.

airView, off:

- **E03-REQ-129 — airView stopped:** IF airView is off, its management radio is on, or it is not running as it is entered, THEN the section shall say so and stop reading.
- **E03-REQ-129.1 — As it is entered:** airView shall read one status and, where `airview_running` says so of it, go on at once with E03-REQ-57.15's reads (INV-1).
- **E03-REQ-129.2 — What it says:** Where it does not run, the Python's `airview_off_text` of that status shall take the view's place, in `{colors.ink}`.
- **E03-REQ-129.3 — Until entered again:** After that message, airView shall send nothing until the user enters it again.
- **E03-REQ-129.4 — Nobody at first:** IF that first status fails, THEN airView shall say it as E03-REQ-138.8 and ask for it again as Graphs does (E03-REQ-124.2).
- **E03-REQ-129.5 — Turned off meanwhile:** WHILE a reading has the message of E03-REQ-57.18, it shall take the view's place, until a reading has none.
- **E03-REQ-129.6 — Its tabs:** Over each message of airView, its tabs shall stay in sight and change as E03-REQ-128 says.

States:

- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-137.13 — Alignment's first reading:** Until its first reading, Alignment shall show `…` in place of each figure: two on airOS 8, one on airOS 6.
- **E03-REQ-137.14 — airView's:** Until its first spectrum, airView shall show the Python's "Waiting for its first data…" in the view's place.
- **E03-REQ-137.15 — The bar:** In both sections the bar shall show the signal that E03-REQ-137.1 and E03-REQ-137.2 say, of the last status of its readings.
- **E03-REQ-137.16 — A status that is lost:** IF airView's last status failed, THEN the bar shall show no signal, though the spectrum still comes.
- **E03-REQ-137.17 — What it cannot show:** IF a unit that draws one of the two refuses what it read, THEN that section shall end its readings and say it once, as E03-REQ-93.
- **E03-REQ-137.18 — Another's alone:** A status that only Status's rows, or only the bar's link in airView, cannot take shall end no reading.
- **E03-REQ-138 — No answer:** WHILE a live section gets no answer, it shall keep its last data, muted, with the seconds since it.
- **E03-REQ-138.8 — These two:** Alignment and airView shall do what E03-REQ-138.1 to E03-REQ-139.4 say of Status, with figures, meters, warnings and views muted.
- **E03-REQ-138.9 — airView's age:** In airView, the age shall end the first line of what is muted, title or message, and count from when its spectrum was asked.
- **E03-REQ-138.11 — Every answer:** The answer to each request of the two, a status before a spectrum too, shall count as the last answer.
- **E03-REQ-138.10 — After the password:** WHEN the readings go on after a password, both shall keep their station, their best signals, their tab and what they had read.

Texts and drawing:

- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-141.6 — Alignment's help:** `?` shall show its entry of the Python's menu, the `ux-epic`'s sentence of its colors, and its keys.
- **E03-REQ-141.7 — airView's help:** `?` shall show its entry of the Python's menu, the Python's entry of each of its four views, and its keys.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-142.4 — This story's:** This story shall add "Alignment", "{n} dB below the best" and the sentence of its colors to `airos-tui-catalog`, and nothing else.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

The journeys (C21, AD-58):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-144.5 — A recent device:** A journey shall be able to start with a `recent.json`, the same one for both programs.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-146.2 — A whole read:** The script shall cut a live step of airView right after the next spectrum, never between a status and its spectrum.
- **E03-REQ-146.3 — A still spectrum:** In that step, the simulator shall give the same spectrum each time, asked through its control API.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-148.7 — This story's cases:** The script shall have the journeys of the table below, the second one in the place of story 11's.
- **E03-REQ-149 — The end compared:** Each journey shall end by leaving both programs.
- **E03-REQ-151 — airOS 6 over HTTPS:** The program shall connect to an airOS 6 over HTTPS where rustls can, with no notice.
- **E03-REQ-151.1 — As 6.3.26:** In its journey, the TLS front shall take only TLS 1.2 with `ECDHE-RSA-AES256-GCM-SHA384`, as airOS 6.3.26's web.

What it writes:

- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.
- **E03-REQ-150.5 — Its places:** `docs/design.md` and the doc comments of `rust/airos-tui` shall name the new sections, and airOS 6 over HTTPS among what the journeys compare.

| Journey | Its steps | Its named differences |
| --- | --- | --- |
| UJ-1 | With another antenna in `recent.json`: the list with that one's address, another address, HTTP taken, the password, Status for 3 s, Alignment live for 3 s, airView live for 10 s, leaving | `daily_check`, `status_every_second` |
| airOS 6, over HTTP | The connection, Status for 3 s, Alignment live for 3 s, leaving | `status_every_second` |
| airOS 6, over HTTPS | The same through the TLS front, with the user and the address alone as arguments of both programs | `status_every_second` |

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-7` (what the compiler checks: no `unsafe`), `INV-9` (two languages).
- Must not change: the Python program and its catalog; both simulators; the units and their recordings; what Status, the stations' section and Graphs read and show, but for the help of Status on airOS 6; the other eight journeys of today.
- Replaced: E03-REQ-121.1's group and E03-REQ-121.3's help, of story 13; story 11's airOS 6 journey.
- Out, Tools: story 15.
- Out, an airOS 6 whose TLS rustls does not open: the client says it (AD-39). What the documents promise of airOS 6 over HTTPS, and `emu6`: story 16.

## Verification

"The program" is `airos-tui`'s interface with its real sections, on the Rust simulator or on a web of written answers, with keys of the test and a `TestBackend`. The simulator has one station and a signal that does not change, so any other is a written answer. "A clock" is of the test. "Three sizes" are 98×30, 80×22 and 60×18, in both languages and both sets of colors.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-121 to E03-REQ-121.6, E03-REQ-121.9, E03-REQ-121.10 | The panel as the first progress after the login is in sight, and as Status opens, on airOS 8 with the boards of `airview_offered`'s cases: a Gen2 with its 2.4 GHz radio left out, one with none left out, a Gen3, and one that the login does not give and is read later; as an access point and as a station; to airOS 6 with that same Gen2 board | The five sections in order, and "Program", both times; the same without "airView" for the second and the third; for the last one, "airView" only as Status opens; no request more than today's; "Status", "Alignment" and "Program" on airOS 6 | `cargo test`, beside the Python's function |
| E03-REQ-121.7, E03-REQ-121.8 | `?` in Status on airOS 6 and on airOS 8; ↑↓ over every section for 5 s | The three sentences, airView's the last one; none of them; "Align the antenna: the signal of the link, live" and "airView: the spectrum the device hears, live"; no request | `cargo test` |
| E03-REQ-126 to E03-REQ-126.3, INV-1 | Alignment on a web that takes 0 s, 0.3 s and 1.5 s to answer: on airOS 8 with one station, and with two answered 5 s later, and on airOS 6; a first signal of -50 dBm and then -60 dBm; a read that takes 12 s to fail; left while a request is under way | A status, another one at once or as it is answered, and then one 1 s after each one ends, the failed one too; on airOS 6, no second one at once; "best -60 dBm" and "0 dB below the best" on airOS 8, and "best -50 dBm" and "10 dB below the best" on airOS 6; nothing after it is left | `cargo test`, beside the Python's `align_antenna` whole, with its first status |
| E03-REQ-126.4, E03-REQ-129.4 | Nobody answers the first status, nor the next two, and then one with one station, and with two; a 500 as the first one; a first one that takes 12 s to fail; in Alignment and in airView | `…`, or "Waiting for its first data…", under the line of E03-REQ-138.8; a status 1 s after the last one was asked, or at once when that is late, and the next request at once after the first answer, or after the question, asked once; the 500's text | `cargo test` |
| E03-REQ-126.5, E03-REQ-126.22, E03-REQ-121.8 | Each section entered with the panel in sight, 5 readings, Tab twice, Esc; Alignment again, and ←; at three sizes | Hidden, shown, hidden, shown with the focus; what is drawn takes what is left each time; its sentence beside the panel then, and nothing of its readings; at 60×18, the content alone, and Tab as today | `cargo test` (`TestBackend`) |
| E03-REQ-126.6 to E03-REQ-126.8, E03-REQ-126.12, E03-REQ-126.15 to E03-REQ-126.17 | The statuses of `device-tools`' tests of `align_text`, and 200 random ones: no name, a hidden SSID, no `remote`, one chain, chains 5 and 6 dB apart, -25 and -24 dBm on each side, no noise, a CINR of 3, no CINR, an RSSI of 0, 18, 36 and 60, no RSSI, a signal of 0 and none | Every text of the Python's `align_text`, once, on its side, with the warnings before the last line; "Link" for no name; "-" and an empty meter for no signal; meters of 0, half, whole and whole | `cargo test`, beside the Python's functions |
| E03-REQ-126.9 to E03-REQ-126.12, E03-REQ-126.23 to E03-REQ-126.25 | -58 and -60 dBm in windows of 98×30, 98×29, 98×28, 86×29, 85×29, 80×22 and 60×18, and at 98×30 with the panel in sight; -100 dBm on one side at 98×30 and at 130×30; airOS 6 at 98×30 and at 80×30; a side with no signal, both before the first reading, and both with nobody answering, at 98×29; the ten digits | Big and side by side in the first two, at 86×29, for -100 dBm at 130×30 and for airOS 6 both times; else each side in one row, one under the other; the names as headings only where big; each meter ends at the last column of its side, and has more than 40 at 98×30 and at 80×22; "-" and `…` in one row, with the meters where they were; the same size of figures with nobody answering; the shapes of the table, and picture 10's figures | `cargo test` (`TestBackend`) |
| E03-REQ-126.13, E03-REQ-126.14, E03-REQ-126.18, E03-REQ-126.19 | Readings of -60, -57, -59, -60, no signal, -62, no link, -58 and -55 dBm on one side, with the other one at -70 dBm; left and entered again with -65 dBm | "best -60 dBm" and 0, then 0, 2 and 3 dB below -57 dBm; "best -57 dBm" alone with "-"; 5; the sentence under "Link", with no figure; 1; 0 below -55 dBm; the other side at 0 all the time; 0 below -65 dBm | `cargo test`, beside the Python's `align_text` |
| E03-REQ-127 to E03-REQ-127.3 | One side 0, 2, 3 and 30 dB below its best and with no signal, with the other one at 0; both warnings on a side at 0; in both sizes of figures and both sets of colors | Green, green, yellow, yellow and ink in its figure, its meter and its line; the other one green; the warnings yellow, each with `!` and no `⚠`; nothing else in either color | `cargo test` (`TestBackend`) |
| E03-REQ-126.20, E03-REQ-126.21 | A name of 32 and of 64 columns and one in characters of two columns; both warnings on both sides, with their chains; at three sizes; ↓, End and three more readings at 60×18 | Each text whole, on more lines or by scrolling; the same first line as it reads; no mark at 98×30 without warnings | `cargo test` (`TestBackend`) |
| E03-REQ-125, E03-REQ-125.6, E03-REQ-125.7 | 2, 3 and 41 stations, one with no name and one with no signal; one with no MAC at -80 dBm, before another one at -60 dBm, and before two others; the second one chosen, which then changes its place, leaves and comes back; Esc; left and entered again; on a clock, 20 s with the question open | The Python's title, text and rows, 41 of them, none for the one with no MAC; no question for one with a MAC beside one without, and -60 dBm; that station's signals, "No link: …", and its signals; the panel with the focus and no request; the question again; no request and no "No answer" in those 20 s | `cargo test` |
| E03-REQ-125.8, E03-REQ-125.9 | An access point with one station that leaves as another one comes; one whose only station has no MAC; one with none, to which one comes, and then a different one; a station whose access point changes; the first of them again, where the status of the connection said that it was a station, and the reverse | "No link: …" for the first, both times; for the others, the one that is there, with its name in the heading and the best signals since Alignment was entered | `cargo test`, beside the Python's `align_antenna` |
| E03-REQ-128 to E03-REQ-128.3, INV-1 | airView for 30 reads on a clock; the same with → three times, → once more, ← four times, at moments of the test, each also while a request is under way; left in the third tab and entered again | The same requests at the same times in both; the view beside, and nothing at each end; the waterfall with its last 24 reads, though it was never in sight; the first tab, with no reads of before | `cargo test` |
| E03-REQ-128.4, E03-REQ-128.5 | The spectra of `device-airview`'s tests, each view at three sizes, at 98×30 with the panel in sight and at 200×60; noise rows of none, 1, 6 and 60 minutes and hours, in two time zones | Line by line, the Python's `airview_text` for those columns and rows, with a chart of fewer rows where the title or the legend goes on; the axis on the last row for the waveform; "Gathering data… " as the Python for none | `cargo test`, beside the Python's functions |
| E03-REQ-128.1, E03-REQ-128.6, E03-REQ-128.10 | The four tabs at 98×30, 80×22 and 60×18, in both languages; the legends at 60×18, and at 80×22 in Spanish | The four in a row in English in the first two, and in Spanish in the first one; else one, with "(1 of 4)"; each legend whole, and 4 rows of chart or more, with its axis | `cargo test` (`TestBackend`) |
| E03-REQ-128.7 | Five readings of three frames: the same spectrum twice, and then a new one each time; then one of two frames; between two of them, a window that changes its size, `c`, `?` and back, and → and ← | The frames 1, 2, 3, 1, 2 and then 2, as the Python; the same marks after each of those | `cargo test`, beside the Python's screen |
| E03-REQ-128.8, E03-REQ-78 | Each view in both sets of colors, and on Linux's text console | `{colors.ink}`; `#` for `▓`, and the other glyphs as they are | `cargo test` (`TestBackend`) |
| E03-REQ-128.9 (OKR-3) | 60 s of each view and of Alignment on the Rust simulator, in an optimized build, on the uConsole, on battery | The figures in the plan, with no threshold here: story 16 grades OKR-3 | Review |
| E03-REQ-129 to E03-REQ-129.3, E03-REQ-129.6 | `services.airview` of 0, 1, 2, 3, "2", none and a word, with the management radio on and off, as airView is entered; 60 s on a clock; ←→; Esc and entered again once it runs | The views for 2 and "2"; for the others, one request, the Python's text, in ink and with no age after those 60 s, with the time of the radio, no other request, no "No answer" and no signal in the bar; the tabs change over the text; the views, once it runs | `cargo test`, beside the Python's `airview_off_text` |
| E03-REQ-129.1, INV-1 | airView entered while it runs, on a web that takes 0 s and 0.6 s to answer; left while its first status is under way, and while its second one is | A status, and then at once a status and a spectrum; the reads of E03-REQ-57.15 from there; no other request in the last two | `cargo test`, beside the Python's `airview_tool` whole, its menu answered at once |
| E03-REQ-129.5, E03-REQ-129.6 | airView turned off and on again while it is open, and its management radio on and off, in each tab; with → meanwhile | The Python's message in the view's place from the next status on, with nothing of the chart; before it, at most the view once more, or, with the radio, the line of the error; the view of that tab again, with its reads of before | `cargo test`, on the simulator |
| E03-REQ-137.13, E03-REQ-137.14, E03-REQ-138.11 | Each section on a web that takes 1.5 s to answer, on airOS 8 and airOS 6: as it is entered, after each answer, and for 10 readings | Two `…`, one, with "Link" and no meter nor best signal, still after the first of the two status of airOS 8; "Waiting for its first data…" under the tabs, until the first spectrum; never a line of E03-REQ-138.8 | `cargo test` (`TestBackend`) |
| E03-REQ-137.15, E03-REQ-137.16 | Each section with one station and two statuses of other signals, with none, with two, with its radio off, and with no answer; the question open; airOS 6; airView with a spectrum alone, as no status was due, and then with a status that fails and a spectrum that comes, and the next status that answers | What Status says in each one: "-58 dBm" and then "-61 dBm", nothing, "2 stations", nothing and nothing; nothing before the first reading; "-58 dBm" still, no signal, and "-58 dBm" | `cargo test` |
| E03-REQ-137.17, E03-REQ-137.18 | In Alignment, a status whose `wireless` is a list; in airView, a spectrum with a whole number that no float holds; each as the first one and after 10 readings; that status in airView, and in both one whose `totalram` and `freeram` are words | "Unexpected error" once, `last-error.txt`, no request after it; the last data muted, or what E03-REQ-137.13 and E03-REQ-137.14 say; entered again, it reads; for the last two, the readings go on, with no signal in the bar for the list | `cargo test` |
| E03-REQ-138, E03-REQ-138.8 to E03-REQ-138.10 | In both sections, the inputs of story 11's cases of E03-REQ-138 to E03-REQ-139.4, after 10 readings and as it is entered; in airView, also a spectrum of another shape, and the message of an airView turned off meanwhile; with a chosen station, a side in yellow with its warnings, and the third tab | What they say of Status: the line, its seconds, the password over it and "Access denied"; figures, meters, warnings and views muted, with no green nor yellow; the next read at the section's own rate; the age in Alignment's heading, and in the view's title or the message, from when its spectrum was asked, also in a step with no status; plain again with the next answer; after the password, the same station, best signals, tab and waterfall, and no question | `cargo test` |
| E03-REQ-78, E03-REQ-137, E03-REQ-141 to E03-REQ-143, INV-9 | Each state of both sections, the question and `?` in each, at three sizes, with the released catalog; Alignment on Linux's text console | Each text whole, or scrolled; in `?`, each sentence and each key of the section, ←→ too; the Python's msgid where it has one; the three new entries, "Alinear" and "a 3 dB de la mejor" among them; the figures in `█` | `cargo test` (`TestBackend`) |
| E03-REQ-144 to E03-REQ-151.1 | `compare_journals.py`, with its eleven journeys and the searches of today; the Python in the Rust program's place | "equal" for each, exit 0, both times; the address of `recent.json` on both screens of UJ-1's first step; no box of an unencrypted connection over HTTPS | CLI, CI |
| E03-REQ-146.2, E03-REQ-151.1 | Journals written by hand of a live step of airView whose last line is a status, and one whose last line is a spectrum, to which the next reads come; one to which none comes; clients of TLS 1.3 alone, and of TLS 1.2 with another cipher, to that journey's front | Cut after the next spectrum, both times; "no more requests came"; both refused | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-146, E03-REQ-146.3 | In the Rust program's place, a copy of the Python that does not send Alignment's first status, and one that asks for the status with each spectrum | A difference in Alignment's step; one in airView's | CLI, once, in the plan |
| E03-REQ-150, E03-REQ-150.5 | `docs/design.md`, `rust/airos-tui`'s doc comments; `airos_tui/`, `airos_simulator/`, `rust/units/` and `rust/crates/airos-tui-sim/` in the story's commit | The differences of the Notes, and no other of this story; no sentence that says the opposite; nothing changed in the four folders | Review |

Verify: in a terminal, `airos-tui` on the simulator shows both big figures in Alignment, green and "0 dB below the best", and airView's four views with ←→ as the seconds pass; `python3 tests/compare_journals.py` finds its eleven journeys equal, but for C21's named differences; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-78, E03-REQ-121, E03-REQ-125 to E03-REQ-129, E03-REQ-137, E03-REQ-138, E03-REQ-141 to E03-REQ-151), Notes
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Foundation, Alignment, airView, State patterns, Key flows
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections Component and visual deltas, Microcopy and accessibility, System impact and deferred
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections What each section reads, and when, Component Patterns, State Patterns, Responsive & Platform
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, sections Colors, Typography, Components
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, pictures 10, 11 and 12
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-50, AD-52, AD-57, AD-58, AD-59, Differences with the Python
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections live_readings (C18), interface_channel (C19), journeys (C21)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, section control (C3)
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-stations-and-graphs-show-the-link-s-other-ends.md, E03-REQ-121.1 to E03-REQ-125.5, E03-REQ-137.8 to E03-REQ-138.7
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, E03-REQ-57.15 to E03-REQ-57.19, E03-REQ-57.38
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live.md, E03-REQ-137.1 to E03-REQ-139.4
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-31 (the maintainer) — airView's tabs have today's short names, "Minute Peak" and "Hour Average" (E03-REQ-128.1). With "Ambient Noise Level: " before them, as EXPERIENCE.md said, the four need 107 columns in English and 132 in Spanish, and a window of 98 would always show one. "Ambient Noise Level" is in the title of both views, as today.
- Decision: 2026-12-31 (the maintainer) — What each view is goes in `?` (E03-REQ-141.7), with no help line under the chart, which EXPERIENCE.md had: the title over the chart says nearly the same, and the chart gets three rows more.
- Decision: 2026-12-31 (the maintainer) — Where the big figures do not fit, one side goes under the other (E03-REQ-126.10), with each line whole at 60×18.
- Decision: 2026-12-31 (the maintainer) — On airOS 6 the help of Status says that airView is a Java application of its web (E03-REQ-121.7).
- What follows from decisions of before, and the design does not say in so many words:
  - The first status of both sections that fails is told in place, and read again each second, as in Graphs (2026-12-29).
  - A station with no MAC does not count for Alignment's question, as in Graphs. The Python offers it, and then aligns the first one.
  - An antenna that answers each request in time is never told as silent, though airView needs two or three answers for its first spectrum.
  - What says that airView does not run is `services.airview` alone, as in the Python: with its management radio on, an antenna says 3 there.
  - The help of airView leaves out the Python's introduction, as it says that any key goes back to a menu.
  - The age of airView's muted data goes in the title of its view, as it has no heading.
- The differences with the Python that go in `docs/design.md` (E03-REQ-150):
  1. Alignment and airView are sections of the panel. In the Python they are in Tools.
  2. Alignment says how far each signal is below its best, in words and in color, with figures of ten rows where they fit.
  3. A read of Alignment that fails, the first one too, leaves its figures in sight, muted, and goes on. The Python has the error in their place, and a first one that fails goes back to its menu.
  4. Alignment does not offer a station with no MAC.
  5. airView starts in its first view, with no menu before it. Its views are tabs (written with story 9), and take the whole width of the window; the Python's stop at 100 columns.
  6. A first status of airView that fails is told in place, and read again each second. The Python shows a box and goes back to its menu.
  7. On airOS 6, airView is not there, and the help of Status says where it is. The Python has it in its menu, with a box that says it.
  8. airView's wait starts as its read ends, as its web's. The Python's starts once it has worked them out, 0.12 s later on the uConsole when the data are new.
- What changes in the `ux-epic` with this: airView, for the names of its tabs and its help; Alignment, for the small figures and what the big ones need; Foundation, for the help of Status on airOS 6; the table of differences.
- What changes in the contract with this: C19, for what `Connected` says of airView, what both sections read first and how airView gives that it does not run; C21, for the end of a live step of airView, its still spectrum, `recent.json` and the TLS front.
- High risk: it is the last part of UJ-1, which E03's 0.x is measured by. The check beyond its criteria: the maintainer looks at Alignment from two meters on the uConsole, and at both sections on Linux's text console, on the simulator. It answers the epic's open question before the 0.x; another size of the figures would be a change of `{typography.figure}` alone.
- Tried with the Python on 2026-12-31, in tmux inside `unshare -rn`, on the Rust simulator:
  - Alignment sends two `GET /status.cgi` 0.01 s apart, and then one each 1.01 s; on airOS 6, one each 1.01 s, with no second one at once.
  - airView sends one status before its menu, and in each view a status and a spectrum at once. With new data in each read, both go every 1.11 s: its wait of 0.8 s, 0.12 s of the Python's sums, and the simulator's to make them. A program that is faster gets the same data twice in the simulator's second, and then waits 0.4 s: another rate, which E03-REQ-146 would call a difference.
  - With a spectrum that does not change (`airview_period` of 3600), the Python asks for it every 0.43 s and for the status every 1.3 s, from the third read on: only the waits count, and 20 % is enough. Hence E03-REQ-146.3. The 0.8 s after new data are what story 9's live test compares, on a clock (E03-REQ-57.15).
  - A live step that is cut after a status leaves its spectrum for the next step, in one program and not in the other: E03-REQ-146.2.
  - airView's live step lasts 10 s, as the Python has its menu after the first status: by those times, a menu of 1 s would take the mean of the status 13 % away in 5 s, and half of that in 10 s.
  - airOS 6 through the TLS front connects from the address alone, with no box, with the requests of HTTP.
- The views but the first one are not in the journey: the Python's menu between two of them cuts the rate, and which request comes first after it depends on the moment. That a tab sends nothing is the case of E03-REQ-128.
- Alignment's live step lasts 3 s: with no first status on airOS 8, its mean would then differ by 25 % or more, and in 5 s by less than 20 %, which E03-REQ-146 lets pass. One too many on airOS 6 may pass in both: the case of E03-REQ-126.2 is what sees it.
- What the code lacks for this:
  - `read_alignment` takes the MAC from its caller, which gives none: no first status, no question, no station of an access point.
  - `Enter(AirView)` starts `read_airview` with the session's last status, however old it is, and has no way to say that airView does not run. `airview_offered` and `airview_off_text` are ported, in `device-system` and `device-airview`.
  - `Connected`, from which the panel is drawn, says nothing of the board. On airOS 8 the login gives it, before that event, and `board_info` asks for it only where it did not.
  - `Data::Alignment` has the link and the bests, and `Data::AirView` a whole session: `airview_text` changes the one that it draws, and moves its frame each time (E03-REQ-128.7). Its `status` is none both for one that was not due and for one that failed (E03-REQ-137.16).
  - A step of two requests gives one event, at its end, and `Live` counts from the last event (E03-REQ-138.11). `Live` also takes the data of a command that ended as old (E03-REQ-129.2).
  - No widget draws a big figure. `Meter` takes any color, but `Sheet` gives it 40 columns at most and one color to each row.
  - `Live::says` writes on a `Sheet`, which airView does not have, and `Page` has no title with an age.
  - `Journey` has no TLS front, no `recent.json`, and `cut` ends a live step after any request.
