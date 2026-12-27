---
id: 9
type: story
title: "Live readings and the web's tools run at the web's rates"
parent: epic-read-only-connection
covers: [E03-REQ-57, E03-REQ-58, E03-REQ-59, E03-REQ-60, E03-REQ-61, E03-REQ-62, E03-REQ-64, E03-REQ-65, E03-REQ-66, E03-REQ-67, E03-REQ-150]
okrs: [OKR-3]
invariants: [INV-1, INV-3, INV-4, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/RULES.md, airos_tui/screens/ui.py, airos_tui/screens/tools.py, airos_tui/screens/nettools.py, airos_tui/screens/airview.py, airos_tui/screens/stations.py, airos_tui/device/airview.py, airos_tui/device/graphs.py, airos_tui/device/tools.py, rust/crates/airos-tui-flows/src/live.rs, rust/crates/airos-tui-flows/src/asking.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/session.rs, rust/crates/airos-tui-flows/src/settings.rs, rust/crates/airos-tui-io/src/airos/tools.rs, rust/crates/airos-tui-io/src/clock.rs, docs/design.md]
after: [5, 8]
refined: true
hitl: false
risk: medium
---

# Live readings and the web's tools run at the web's rates

## Description

One loop runs every reading that repeats, at AD-52's rates and with its ends, on story 8's `Session` and story 5's classes. The web's tools run as flows with the Python's requests. Stories 11, 13, 14 and 15 open their sections on them.

## Requirements

The loop (AD-52, C18, INV-1):

- **E03-REQ-57 — One loop:** `airos-tui-flows::live` shall run every repeated reading of E03 at the rate and with the end of AD-52's table.
- **E03-REQ-57.1 — From its start:** Status and Graphs shall start each read 1 s after the last one started, or at once if that is late.
- **E03-REQ-57.2 — From its end:** Alignment, the site survey, ping, traceroute and the speed test shall start each read AD-52's seconds after the last one ended.
- **E03-REQ-57.3 — What it gives:** The loop shall give each read, but the survey's, as C18's `Reading` or `Failure`, with the `Clock`'s time when it was asked.
- **E03-REQ-57.4 — What goes on:** IF a read fails where AD-52 says that it goes on, THEN the loop shall give a `Failure` that does not end it.
- **E03-REQ-57.5 — What ends:** IF a read fails where AD-52 says that it ends, THEN the loop shall give a `Failure` that ends it.
- **E03-REQ-57.6 — A slip:** IF a step fails with an `Error::Bug`, THEN its command shall end with that error, whatever its section.
- **E03-REQ-57.7 — Done:** WHEN a step says that it is done, the loop shall give `Over` at once and start no other read.
- **E03-REQ-57.8 — Stopped:** WHEN its command's `Stop` is set, the loop shall start no other read.
- **E03-REQ-57.9 — The read under way:** IF the `Stop` is set during a read, THEN the loop shall give what that read gets, and end.
- **E03-REQ-57.10 — The last status:** WHEN a live command or a tool ends, also with an error, the `Session` shall hold the last status read and its time.
- **E03-REQ-57.11 — Told:** IF that status is a newer one, THEN the command shall give a `Snapshot` at its end.

What each live section reads:

- **E03-REQ-58 — Status's first reading:** Status shall take the status read while connecting as its first reading, and read again 1 s after it was asked.
- **E03-REQ-58.1 — Opened again:** WHEN Status opens later, it shall take the `Session`'s last status in the same way, whichever section read it.
- **E03-REQ-58.2 — Late:** IF that status was asked more than 1 s before, THEN Status shall give it and read again at once.
- **E03-REQ-57.12 — Graphs:** Each reading of Graphs shall give the status and `LinkGraphs` fed with every status read since it opened.
- **E03-REQ-57.13 — Alignment:** Each reading of Alignment shall give the status, `align_link`'s signals of the station that it was given, and each side's best.
- **E03-REQ-57.14 — The best stays:** Alignment shall keep each side's best signal through failed reads and readings with no link.
- **E03-REQ-57.15 — airView:** airView shall read the status when its `AirviewSession` wants it, and then the spectrum, and wait the interval that it gives.
- **E03-REQ-57.16 — A lost status:** IF that status fails, THEN airView shall read the spectrum all the same, with the last status that it had.
- **E03-REQ-57.17 — A lost spectrum:** IF the spectrum fails or has another shape, and `AirviewSession` has no message, THEN airView shall give a `Failure` with the Python's text.
- **E03-REQ-57.18 — Its message:** WHILE `AirviewSession` has a message, such as that of an airView turned off meanwhile, airView shall go on and give it as a `Reading`.
- **E03-REQ-57.38 — Its time:** A reading of airView shall have the time of its spectrum, and that of its status beside it.
- **E03-REQ-57.19 (OKR-3) — A second measure:** The plan shall hold the CPU time of 60 s of airView's loop in both programs, measured on the uConsole.

The password asked over a reading (AD-49):

- **E03-REQ-59 — No reading meanwhile:** WHILE the password question is open, the live loop shall start no reading.
- **E03-REQ-59.1 — It goes on:** WHEN the antenna takes the new password, the loop shall give the reading of the request sent once more, and go on.
- **E03-REQ-59.2 — Its time:** That reading's time, from which its rate counts, shall be that of the request sent once more, not of the refused one.
- **E03-REQ-60 — A cancel stops:** IF the user cancels that question in a live section, THEN its loop shall end and send nothing until it is entered again.
- **E03-REQ-60.1 — Its error:** That loop shall end with a `Failure` that has the refusal and says that it ends.
- **E03-REQ-60.2 — Refused again:** IF the antenna refuses the new password, THEN the loop shall end in the same way.
- **E03-REQ-60.3 — Any other error:** IF the client gives any other error there, a `Rejected` included, THEN the section or the tool shall take it as any other failed request.
- **E03-REQ-60.4 — The tools:** IF that question is cancelled or refused again in a tool, THEN the tool shall end with the refusal and ask for nothing more.

The site survey:

- **E03-REQ-57.20 — Its requests:** The site survey shall read the status, start the scan, and read it again until it ends.
- **E03-REQ-57.21 — Its first ones:** IF that status or the start of the scan fails, THEN the survey shall end with a `Failure`.
- **E03-REQ-57.22 — Three in a row:** IF three reads in a row fail after that, THEN the survey shall end with the third's error and no list, also past its time.
- **E03-REQ-57.23 — Its time:** IF a read ends 60 s or more after the scan started, THEN the survey shall be over.
- **E03-REQ-57.24 — Its list:** At its end, the survey shall give the access points of its last good read, in the Python's order.
- **E03-REQ-57.25 — Stopped:** WHEN the user stops the survey, it shall give the access points that it has.
- **E03-REQ-57.26 — Its progress:** The survey and Device Discovery shall show the Python's text as a progress that can be stopped.
- **E03-REQ-57.39 — No event for each read:** The survey shall give no event for a read, but its list or the `Failure` that ends it.

Device Discovery:

- **E03-REQ-61 — Discovery's pauses:** Device Discovery shall sleep its fixed pauses on the `Clock`, with its command's `Stop`.
- **E03-REQ-61.1 — Its scans:** Device Discovery shall ask for `ANTENNA_DISCOVERY_SCANS`'s three scans in order, each after its pause, and merge what they find.
- **E03-REQ-61.2 — One that fails:** IF a scan fails, THEN Device Discovery shall go on with the next one.
- **E03-REQ-61.3 — None works:** IF the three fail, THEN Device Discovery shall give an empty list and end with the first one's error.
- **E03-REQ-61.4 — Its list:** Device Discovery shall give the Python's list, and say of each device whether it is this session's antenna.
- **E03-REQ-61.5 — Stopped:** WHEN the user stops it, Device Discovery shall start no other scan and give what answered.

Ping and traceroute:

- **E03-REQ-57.27 — Its pings:** Ping shall send as many pings as the `Session`'s settings say, one at a time, with their address and size.
- **E03-REQ-57.28 — No reply:** IF a ping has no reply, THEN ping shall count it and go on.
- **E03-REQ-57.29 — Its hops:** Traceroute shall ask for each hop from the first, up to the last one of the way or the 30th.
- **E03-REQ-57.30 — Its target:** WHEN a hop replies with its target's address, traceroute shall ask for the next ones with that address.
- **E03-REQ-57.31 — Its error:** IF a hop's answer has an `error` that is not empty, THEN traceroute shall end with a `Failure` that has its text.
- **E03-REQ-57.32 — The table:** Each reading of ping and of traceroute shall give every result so far.

The speed test:

- **E03-REQ-57.33 — Its start:** The speed test shall send `remote` and then `start`, each with the Python's fields in the Python's order.
- **E03-REQ-57.34 — Its numbers:** Each speed test shall take a random ticket from 0 to 999 and a random id of its own.
- **E03-REQ-57.35 — Not started:** IF `remote` or `start` fails or gives another `status` than 0, THEN the speed test shall end with the Python's error and no stop.
- **E03-REQ-57.36 — Its figures:** Each reading shall give its ticket's last figures, the shortest ping so far and the time since `start` answered, up to the time asked for.
- **E03-REQ-57.37 — Its end:** The speed test shall be over when the antenna gives state 10 or the time asked for, never by the `Clock`.
- **E03-REQ-57.40 — Its summary:** WHEN a speed test that started ends or is stopped, its flow shall give, as `Data`, the figures of the Python's last box.
- **E03-REQ-64 — The speed test's stop:** WHEN the user stops the speed test, its flow shall send its stop, as the Python does.
- **E03-REQ-64.1 — No need:** IF the speed test is over, THEN its flow shall send no stop.
- **E03-REQ-64.2 — Before it starts:** IF the user stops it before `start` goes out, THEN its flow shall send nothing more.
- **E03-REQ-64.3 — While it starts:** IF the user stops it while `start` is answered, THEN its flow shall send the stop only if `start` gave `status` 0.
- **E03-REQ-64.4 — A stop that fails:** IF that stop fails, THEN its flow shall end with no error and no question.
- **E03-REQ-64.5 — Refused:** IF the antenna refused the session and has no other password, THEN its flow shall send no stop, also when the user stops it.
- **E03-REQ-65 — The pings' thread:** The speed test's pings shall run on a helper thread that takes the turn lock and ends with its command's `Stop`.
- **E03-REQ-65.1 — Its pings:** That thread shall start before `remote` and send three pings of 56 bytes to the other antenna, also if the test does not start.
- **E03-REQ-65.2 — Its end:** The speed test's command shall end only once that thread has ended.
- **E03-REQ-65.3 — No other ping:** WHEN the `Stop` is set or the session is refused, that thread shall ask the client for no other ping.
- **E03-REQ-66 — No question from a helper:** IF a helper thread gets an error, THEN it shall end without asking anything.
- **E03-REQ-66.1 — The test goes on:** IF that thread ends with an error, THEN the speed test shall go on with the pings that it had.
- **E03-REQ-66.2 — A panic:** IF that thread panics, THEN its command shall panic too, once the test is over (AD-50).

Another antenna (C16's `Switch`):

- **E03-REQ-67 — Another antenna:** WHEN the user connects to another antenna from Tools, the flow shall give `Switch` only if `reachable` reaches its web.
- **E03-REQ-67.1 — Its command:** C19 shall have a command that takes the address to connect to, apart from the search that found it.
- **E03-REQ-67.2 — Its ports:** That command shall try the address's own port, or 443 and then 80 if it has none.
- **E03-REQ-67.3 — Not reached:** IF this computer does not reach it, THEN the command shall tell the Python's notice and end with the session as it was.
- **E03-REQ-67.4 — Nothing asked:** That command shall send no request to either antenna.
- **E03-REQ-67.5 — Left:** IF its `Stop` is set meanwhile, THEN that command shall give no `Switch` and tell nothing.

Its time, and what it writes:

- **E03-REQ-62 — No real seconds:** The live loop and the flows shall take a `Clock`, so that their tests wait for no real second.
- **E03-REQ-150 — Differences written:** This story shall write in `docs/design.md` each difference with the Python that it brings.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: the Python program and its catalog; what `airos-tui` prints and sends; what the methods of `AirOS` send and give; story 8's `connect`, `Prompt` and password asked again; the units and their recordings; `airos-tui-testing`.
- Out, the session's thread, `Ended`, `catch_unwind` and the dispatch, which calls these flows for `Enter`, `Run` and `SwitchTo`: story 10.
- Out, what a section asks or says before its loop: the first status and the station of Graphs (story 13) and of Alignment (story 14), and an airView that is off as it is entered (story 14). The loops here take the station, and airView's status, from them.
- Out, Stations and its two reads (story 13); the tools' forms, `ipscan.cgi` and the search from this computer (story 15); how each screen draws its data (stories 11, 13, 14 and 15).

## Verification

"Both" means the Python's screen with its own `UI.watch`, on a screen and a clock of the test, and the flow here, on the same answers, which take the same time on that clock. "The log" is the requests of each, in order, each with the time when it started. For Graphs, Alignment and airView, it starts at the loop's first read: the status that the Python reads before it is of other stories. "Each section" is Status, Graphs, Alignment and airView; "each tool", the survey, Device Discovery, ping, traceroute and the speed test.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-57, E03-REQ-57.1, E03-REQ-57.4 | Graphs: reads of 0.3, 0.3, 2.5, 0.3 and 0.3 s; the fourth gets no answer | Both logs start at 0, 1, 2, 4.5 and 5.5 s; a `Failure` that goes on | Live test |
| E03-REQ-57.1 | Status with the same reads, on airOS 8 and 6 | The same times, from its first read | `cargo test` |
| E03-REQ-57.2, E03-REQ-57.4 | Alignment, airOS 8 and 6: reads of 0.3 and 2.5 s; the first one fails, and two in a row fail | The same log in both: 1 s after each end | Live test |
| E03-REQ-57.3 | A reading and a failure of each section and tool, with reads of 0.3 s | Each has the time when its read started, not when it ended | `cargo test` |
| E03-REQ-57.6 | In each section and tool, an answer nested past 1,000 levels; in Graphs, a `host` that is a list | The command ends with that `Error::Bug` at once; no `Failure`, no other request | `cargo test` |
| E03-REQ-57.8, E03-REQ-57.9 | In each section and tool: the `Stop` set during the pause, during a read that answers, and during one that fails | No other read; no wait; what the one under way got, as the section or the tool gives it | `cargo test` |
| E03-REQ-57.10, E03-REQ-57.11 | Graphs, Alignment, airView and the survey, stopped after three reads whose last one fails; a survey that ends by itself; Graphs that ends by a cancel, and by a `Bug`; ping; Status stopped before it reads | The `Session` has the last status that answered, with its time, and one `Snapshot` of it; for the last two, no `Snapshot` | `cargo test` |
| E03-REQ-58, E03-REQ-58.1, E03-REQ-58.2 | Status opened 0.4 s after the last status was asked; 3 s after; and after Alignment read others | That status first, with its time and no request, then a read at 1 s of that time; at once; the last of Alignment's | `cargo test` |
| E03-REQ-57.12 | Graphs: a random sequence of statuses with two stations, one that goes and comes back, and failed reads | After each reading, the Python's `chart_lines` of this device and of each station | Live test |
| E03-REQ-57.13, E03-REQ-57.14 | Alignment: signals that rise and fall; no link, and a failure, each with a signal below the best after it; with the station given gone and another one there; with none given; airOS 6 | After each reading, the Python's `align_text` | Live test |
| E03-REQ-57.15 | airView: a new spectrum, the same one three times, a new one; statuses due and not due; reads of 0.15 and 1.2 s | The same log in both: the status first; 0.8 s after a new one and after its first repeat, 0.4 s after the next ones | Live test |
| E03-REQ-57.15, E03-REQ-57.38 | airView's readings, with a status in the step and with none | The four views as the Python's; the time of the spectrum; the status, with its own time, only in the first | Live test |
| E03-REQ-57.16, E03-REQ-57.17 | airView: the status fails; the spectrum fails; both; a spectrum of another shape; each after a pause of 0.8 s and of 0.4 s; a step less than 1 s after a failed status | The Python's log and "No answer" text; a `Failure` that goes on; the last views stay | Live test |
| E03-REQ-57.18 | airView is turned off and on again, and the management radio on and off, while it reads. Off: a status fails; the spectrum fails before the message shows, and after it. The radio on after a failed spectrum | The Python's log; a `Failure` only where the Python shows no message, and else its message as a `Reading`; then its views again | Live test |
| E03-REQ-57.19 | 60 s of airView's loop on the Rust simulator, in an optimized build and in the Python, on the uConsole | The figures of both, with no threshold here: story 16 grades OKR-3 | Review |
| E03-REQ-59, E03-REQ-59.1, E03-REQ-59.2 | In each section, a session refused at the third read; the password given 30 s later | No request in those 30 s; the login and that read once more; its time after the 30 s; the next read by its rate from then, and airView's next status 1 s after the one sent again | `cargo test` |
| E03-REQ-59.1 | airView refused at its status, and at its spectrum | The one refused goes once more, and the step goes on; the status is not read twice | `cargo test` |
| E03-REQ-60, E03-REQ-60.1, E03-REQ-60.2 | In each section: the question cancelled; a wrong password; then the section entered again | A `Failure` with `Refused` that ends; no request after it, in 60 s; the question again at its next read | `cargo test` |
| E03-REQ-60.3 | In each section and tool: a right password whose login gets no answer; one whose read is then rejected | What any other failed request gives there; where it goes on, the next read at its time, with no question | `cargo test` |
| E03-REQ-60.4, E03-REQ-64.5 | Each tool refused at each of its requests: the question cancelled, a wrong password, and the `Stop` set while it is open | It ends with `Refused`; no other scan, hop, `status` or `stop`, and no other ping asked for | `cargo test` |
| E03-REQ-57.2, E03-REQ-57.7, E03-REQ-57.20 | The survey: a scan that ends at its first read, and at its third | The same log in both; the list with no pause after the last read | Live test |
| E03-REQ-57.21, E03-REQ-57.22 | The survey: its status fails; its first read fails; two reads fail, one answers and three fail; the third in a row ends past the 60 s, and the second one does | The same log in both; one `Failure` that ends, with the Python's text, and no list; for the last one, the list | Live test |
| E03-REQ-57.23 | A scan that never ends, after a status of 1 s, with reads of 0.1 s; and one with a read that ends exactly 60 s after it started | The same log in both; the list; no other read in the second | Live test |
| E03-REQ-57.24 | Access points with equal signals, with none and with 0; none found; the last read lost and then the time over | The Python's list, in its order; an empty one; that of the last good read | Live test |
| E03-REQ-57.25, E03-REQ-61.5 | The survey stopped during its status, its first read, its second read and a pause; Device Discovery stopped in each scan and in its pause | Nothing sent after the request under way; the list of what answered, its answer included | `cargo test` |
| E03-REQ-57.26, E03-REQ-57.39 | The survey, with a lost read, and Device Discovery | "Scanning for access points (it takes about half a minute)…" and "Scanning, please wait...", stoppable, before any request; no other event until the list | `cargo test` |
| E03-REQ-61, E03-REQ-61.1, E03-REQ-61.2 | Device Discovery: three scans of 0.5, 1 and 5 s; each one alone fails; the same device twice with other data | The same log in both, each with its duration, the third 1 s after the second ended; the newest data | Live test |
| E03-REQ-61.3 | The three scans fail, each with its own text | An empty list, then the first one's error | Live test |
| E03-REQ-61.4 | Devices out of order; this antenna by its address, by the MAC of its second interface, in small letters in the status, and by one of the device's other addresses; a device with no MAC beside an interface with none; one at an `ipaddr` of the status, with another MAC | The Python's order, and its mark of each one | Live test |
| E03-REQ-57.27, E03-REQ-57.7 | Ping of 1 and of 3, with sizes 56 and 1,000, to two addresses | The same log in both, with each address and size; `Over` with no pause after the last one | Live test |
| E03-REQ-57.28, E03-REQ-57.32 | Ping: a reply, no reply, another error of the antenna, a reply | After each reading, the Python's `ping_text` | Live test |
| E03-REQ-57.5 | Ping and traceroute whose second request gets no answer | The same log in both; the first result stays; a `Failure` that ends | Live test |
| E03-REQ-57.29, E03-REQ-57.30, E03-REQ-57.32 | Traceroute with names and without: a way of four hops, where one does not reply and gives another address, one gives a second `target_ip`, and one has the target's address with no `last_hop`; one whose last hop does not reply, and one with `last_hop` 1; one that never ends | The same log in both, each with its target and hop; 30 hops at most; after each reading, the Python's `trace_text` | Live test |
| E03-REQ-57.31 | Traceroute whose first hop, and whose third, has an `error`; with `error` empty and null | The same log in both; a `Failure` that ends, with that text, and no row of that hop; it goes on | Live test |
| E03-REQ-57.33, E03-REQ-57.34 | The speed test in its three directions, on port 8080, with a password with `&` and `ñ`; ten tests in a row | The Python's requests but for the ticket and the id; tickets from 0 to 999 and ids of 32 hexadecimal digits, not all equal; one ticket in each test | Live test |
| E03-REQ-57.35 | `remote`, and `start`: no answer, a 400, `status` 1 with a `message` and with none, no `status`; `status` 0 as a text | The same log in both; a `Failure` that ends, with the Python's error, no stop and the three pings; it goes on | Live test |
| E03-REQ-57.36, E03-REQ-57.4 | A `status` that fails, that has another ticket, that has its ticket as a text, that is good, and that is good past the time asked for | The same log in both; the last figures of its ticket; the Python's `speedtest_text` after each reading | Live test |
| E03-REQ-57.37, E03-REQ-64.1 | State 10, also with the `Stop` set during that `status`; the time asked for, with state 9, as a number and as a text; state 9 before it; state 10 of another ticket; no answer for 200 s in a test of 10 s | The same log in both: over with no stop in the first two; going on, until it is stopped, in the others | Live test |
| E03-REQ-64 | The speed test stopped in a pause and during a `status` | The same log in both: its `stop`, with its ticket, once and last | Live test |
| E03-REQ-57.40 | A test that ends by itself, one that is stopped, with a stop of 0.2 s, and one that is not started | The Python's "Finished" box: its figures, its shortest ping until then and its time, the stop's included; none for the last | Live test |
| E03-REQ-64.2, E03-REQ-64.3 | Stopped during `remote`; during a `start` that gives `status` 0, that gives 1 and that gets no answer | Nothing after `remote`; `stop` with no `status` before; nothing; nothing | `cargo test` |
| E03-REQ-64.4 | The stop gets no answer, a 500, and a login refused | The command ends as if it were taken; no question | `cargo test` |
| E03-REQ-65, E03-REQ-65.1 | The speed test on a web that serves each connection in its own thread, where a ping waits 0.5 s; with `remote` refused | Three pings of 56 bytes to the other antenna, wherever they fall among the test's requests; never two requests at once | `cargo test` |
| E03-REQ-65.2, E03-REQ-65.3 | The `Stop` set during the first ping; a test over while the second one waits | No other ping; the command ends after the third, with `Over` and its summary given before | `cargo test` |
| E03-REQ-57.36 | Pings of 3, 1.5 and 2 ms; one with no reply; 3, 0 and 2 ms; all with 0 ms | The Python's "Ping:" line: 1.50 ms; without that one; 2.00 ms; "N/A" | Live test |
| E03-REQ-66, E03-REQ-66.1 | The second ping gets no answer; its login is refused, with every `status` answering well | No other ping, no question from it; the test ends well, with the first ping's time | `cargo test` |
| E03-REQ-66.2 | A helper of the test that panics | The command panics with it, after the test's `Over` | `cargo test` |
| E03-REQ-67, E03-REQ-67.1, E03-REQ-67.2 | An address with a web on 443, on 80 alone, `http://` with no port and a web on 443, and a URL with its own port, in a namespace | `Switch` with the address as it was given; the ports tried, in the Python's order | `cargo test` |
| E03-REQ-67.3, E03-REQ-67.4 | An address with no web; a URL whose port has none, on a host with one on 443; `http://[`; an empty one; a port out of range | The Python's notice, "Connect", in both languages; the session goes on; neither antenna got a request | Live test |
| E03-REQ-67.5 | The `Stop` set while that command looks for the web, which is there, and which is not | No `Switch`, no notice | `cargo test` |
| E03-REQ-62 | Every test of this story | None sleeps on `SystemClock`, but for what waits for a helper thread or for `reachable` | Review |
| INV-4 | A made-up password of the other antenna, in each event of a speed test that ends well, that is refused and that fails | It is in no event, no `Debug` text and no file | `cargo test` |
| INV-9 | Every text that this story shows, with the released catalog | Its Spanish, as the Python has it | `cargo test` |
| E03-REQ-150 | `docs/design.md`, Where the Rust program differs from the Python one | It has the six differences of the Notes, and no other of this story | Review |
| Must not change | `compare_programs.py`, `compare_journals.py`, `compare_random.py` and the two namespace suites with the Rust program; `git diff` of the story's commit | Exit 0; nothing in `airos_tui/`, `rust/units/` or `airos-tui-testing` | CLI, CI |

Verify: `cargo test -p airos-tui-flows` passes, where each section and each tool sends the Python's requests at the Python's times and ends where it ends; a stopped speed test sends its stop; a cancelled password stops the readings; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-54 to E03-REQ-67, E03-REQ-85, E03-REQ-87, E03-REQ-88, E03-REQ-125, E03-REQ-129, E03-REQ-150), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-47, AD-49, AD-50, AD-51, AD-52, AD-53, AD-57
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections session (C16), prompt (C17), live_readings (C18), interface_channel (C19)
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Asked again for the password, Graphs, Alignment, airView, Site survey, Device Discovery, Ping, traceroute and speed test, Connecting to another antenna, State patterns
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections States and edge cases, System impact and deferred
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-26 (the maintainer) — An airView that is turned off, or whose management radio is turned on, while it is open goes on reading, as the Python: its message takes the chart's place, and the views come back by themselves. One that is off as it is entered says so and stops. EXPERIENCE.md's airView and E03-REQ-129 said that the message always stops it.
- Decision: 2026-12-26 (the maintainer) — A speed test that is stopped while it starts sends its stop only if `start` went out and was taken. The Python takes no key there.
- Decision: 2026-12-26 (the maintainer) — Connecting to another antenna is a command of its own, which E03-REQ-67.1 adds to C19. The search ends as it gives its list. Story 15's search from this computer uses it too.
- Decision: 2026-12-26 (the maintainer) — A password that is not given, or is refused again, ends a tool as it ends a live section. The speed test then sends no stop, and the antenna goes on with it until its time: a stop would be one more refused login (E03-REQ-60.4, E03-REQ-64.5).
- Decision: 2026-12-26 (the maintainer) — Medium risk.
- Decision: 2026-12-26 (the maintainer) — The differences with the Python that go in `docs/design.md` (E03-REQ-150). The first three were accepted on 2026-12-20 (AD-52 and the `ux-epic`'s table), and the fourth for the live sections (AD-49):
  1. Status reads the status every second while it is open, from the last one read. The Python reads it once.
  2. airView's four views share one reading, which goes on as the view changes. The Python reads only while a view is open.
  3. The site survey and Device Discovery can be stopped, and what answered stays. In the Python only Ctrl+C stops them, and ends the program.
  4. A password that is not given, or is refused again, ends the live section or the tool that asked for it; the speed test then sends no stop. The Python goes on in the live sections, the site survey, Device Discovery and the speed test, with a refused login at each request.
  5. The speed test can be stopped while it starts, and the pings that it had left are not sent.
  6. An airView that is left while it reads the status asks for no spectrum (E03-REQ-57.8). The Python looks at its keys after both, and still asks for it. The build found it, and the maintainer accepted it the same day.
- Tried with the Python on 2026-12-26, its screens with their own `UI.watch`, on a clock and a screen of the test and with no network: AD-52's rates and ends hold, airView's status each second included. What its table does not say, the clauses do: the survey ends if its first read fails (E03-REQ-57.21), its 60 s are looked at after each read (E03-REQ-57.23), and the speed test's time is the antenna's (E03-REQ-57.37). airView waits 0.8 s, not 0.4 s, after the first repeat of its first spectrum, as `AirviewData` keeps no stamp of the first one.
- A validator planted 94 faults in copies of the Python and 50 in a model of the clauses. The rows have an input for each one that passed; they were tried one by one, not the whole table against code that does not exist.
- The time that a password question is open counts for the survey's 60 s.
- E03-REQ-57.9 lets the results of a stopped ping have the one under way, as the Python's do. The interface drops the events of a section that it left (E03-REQ-88), not those of a tool that it stopped.
- `airview_text` changes the `AirviewSession` that it draws, so the interface needs one of its own: the plan says how a reading carries it, and what that costs (E03-REQ-57.19).
- C18's `Data` has only `Status` today. The bar takes the status of any reading that has one, with its own time.
- The Python's rates are in `UI.watch`: a harness that gives it another clock and another screen leaves that function as it is. `AirviewSession` takes its clock when its module is read, so that one is given apart.
- `asking` and `session` already import `live`, and `modules.rs` refuses a circle: the loop in `live` takes its step and where its events go, and the sections and tools are in modules of their own.
- A ping that waits for the client's turn as the `Stop` is set still goes out, as in the Python: `AirOS` does not look at it (E03-REQ-65.3).
