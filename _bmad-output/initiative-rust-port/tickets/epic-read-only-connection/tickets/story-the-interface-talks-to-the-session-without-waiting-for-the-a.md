---
id: 10
type: story
title: "The interface talks to the session without waiting for the antenna"
parent: epic-read-only-connection
covers: [E03-REQ-49, E03-REQ-53, E03-REQ-84, E03-REQ-85, E03-REQ-86, E03-REQ-87, E03-REQ-88, E03-REQ-89, E03-REQ-90, E03-REQ-91, E03-REQ-92, E03-REQ-93, E03-REQ-94, E03-REQ-95, E03-REQ-97, E03-REQ-98, E03-REQ-150]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-3, INV-4, INV-5, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, rust/RULES.md, docs/design.md, airos_tui/cli.py, airos_tui/screens/app.py, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/asking.rs, rust/crates/airos-tui-flows/src/prompt.rs, rust/crates/airos-tui-flows/src/session.rs, rust/crates/airos-tui-io/src/panic.rs, rust/crates/airos-tui-io/src/recent.rs, rust/airos-tui/src/cli.rs, rust/airos-tui/src/lib.rs, rust/airos-tui/src/interrupt.rs, rust/airos-tui/src/log.rs, rust/airos-tui/src/ui/mod.rs, rust/airos-tui/src/ui/terminal.rs, rust/airos-tui/src/ui/widget.rs, rust/airos-tui/src/ui/frame.rs, rust/airos-tui/src/ui/form.rs, rust/airos-tui/src/ui/field.rs, rust/airos-tui/src/ui/valuebox.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/notice.rs, rust/airos-tui/src/ui/progress.rs]
after: [2, 8, 9]
refined: true
hitl: false
risk: high
---

# The interface talks to the session without waiting for the antenna

## Description

The main thread draws story 2's widgets and reads the keys, while a session's thread runs one numbered command at a time on the flows of stories 8 and 9. It draws each question of `Prompt` and gives its answer. Panics, signals and the interface's options end as C14 and C19 say. Story 11 opens it.

## Requirements

The interface's thread (AD-50):

- **E03-REQ-84 — Keys at once:** The interface shall wait at most 50 ms for a key, and draw only when something changed.
- **E03-REQ-84.1 — Every event:** After each wait, the interface shall take every event that arrived before it draws.
- **E03-REQ-84.2 — What changes it:** The interface shall draw when a key, an event, a new size, a question that closes or a counted second changes the screen.
- **E03-REQ-84.3 — With no answer:** WHILE a request waits for its answer, the interface shall draw what a key changes before that request ends.
- **E03-REQ-84.4 — Keys typed before:** WHEN a box opens by itself, the interface shall drop the keys pressed before it was drawn.
- **E03-REQ-84.6 — Never dropped:** Ctrl+C and a new window size shall take effect also when they came before that box.
- **E03-REQ-84.5 (OKR-2, OKR-3) — A first measure:** The plan shall hold the CPU time and the peak memory of 60 s of the loop with Status's readings, on the uConsole.

The session's thread and its commands (AD-50, C19):

- **E03-REQ-85 — Only the session asks:** Only the session's thread, and its command's helper thread, shall send requests to the antenna.
- **E03-REQ-86 — Numbered commands:** Each command shall carry its number and its own `Stop`, which is set when the user leaves its section.
- **E03-REQ-86.1 — One at a time:** The session's thread shall run one command at a time, in the order in which the interface sent them.
- **E03-REQ-86.2 — Its flow:** The session's thread shall run, for each command, the flow that stories 8 and 9 built for it.
- **E03-REQ-86.3 — Its end:** Each command shall give one `Ended`, as its last event, with C19's outcome.
- **E03-REQ-86.4 — Left before it starts:** IF a command was left before it started, THEN the session's thread shall give its `Ended` and send nothing.
- **E03-REQ-86.5 — No session:** IF `Connect` ends with no session, THEN the session's thread shall end after that `Ended`.
- **E03-REQ-87 — Nothing cut:** The program shall let a request already sent end before it starts the next command.
- **E03-REQ-88 — Dropped events:** The interface shall drop the events of a command that it left, but for its `Snapshot` and its `Ended`.
- **E03-REQ-88.1 — Its box:** WHEN the user leaves a command, the interface shall close its question or its progress.
- **E03-REQ-88.2 — A late question:** IF a command that was left asks something, THEN its flow shall get that question cancelled.
- **E03-REQ-88.3 — A late end:** The interface shall show nothing of a left command's `Ended`, but for a panic or an `Error::Bug`.
- **E03-REQ-88.7 — Its last `Snapshot`:** The interface shall take the `Snapshot` of a command that it left, as what it holds of the session.
- **E03-REQ-88.4 — Stopped, not left:** WHEN Esc stops a progress, or a section stops its tool, the interface shall go on taking that command's events.
- **E03-REQ-88.5 — Stopping:** WHILE a stopped command has not ended, the interface shall show "Stopping…" in its progress, with no key that stops it.
- **E03-REQ-88.6 — Its results:** WHEN a stopped command gives `Data`, the interface shall take it as that of any other command.

A question drawn (AD-51, C17):

- **E03-REQ-49.2 — Each call:** The interface shall draw `choose` as a list, `fill` as a form, `decide` as a confirmation, `tell` as a notice and `progress` as a progress.
- **E03-REQ-49.3 — Whole:** Each question shall show every text that its flow gave it: title, text, warnings, labels, helps, reasons and verbs.
- **E03-REQ-49.4 — Where:** The interface shall draw a question in a box over the content, but for a form of several fields, which takes the content's place.
- **E03-REQ-49.5 — One field:** WHEN a form has one field, the interface shall draw a value box, where Enter in a text, a password or a number accepts.
- **E03-REQ-49.6 — Its focus:** Each question shall start with the focus on the row, field or button that its flow named.
- **E03-REQ-49.7 — Kinds of field:** A form shall take C17's five kinds of field, each starting with its flow's value.
- **E03-REQ-49.8 — A list or a yes:** WHEN the user presses Enter on a field of a list, or of yes or no, the form shall open its list of values.
- **E03-REQ-49.9 — At each key:** The form shall check a field at each key with the check, and the range, that its flow gave it.
- **E03-REQ-49.10 — A reason to start with:** A field's starting reason shall stay beside it until its text changes.
- **E03-REQ-49.21 — It stops nothing:** That reason shall not stop "Accept".
- **E03-REQ-49.11 — What does not apply:** The form shall not show a field that does not apply to the other values.
- **E03-REQ-49.22 — Kept:** WHEN that field applies again, the form shall show it with what it held.
- **E03-REQ-49.12 — Enter in the last field:** IF the flow says that Enter accepts, THEN Enter in the last field in sight shall accept the form, unless it opens a list.
- **E03-REQ-49.13 — Sent back:** WHEN a flow sends the same form back, the interface shall show it with what was typed.
- **E03-REQ-49.14 — Its errors:** That form shall show each error beside the first field that it names, with the focus on the first of those fields.
- **E03-REQ-49.23 — With no field:** IF a problem names no field in sight, THEN the form shall show it above its buttons.
- **E03-REQ-49.24 — The focus goes to it:** WHEN a question opens, the interface shall move the focus to it, also from the panel.
- **E03-REQ-49 — A form's warnings:** IF a form's check gives a warning, THEN the interface shall ask "Use this value anyway?" before `fill` gives the values.
- **E03-REQ-49.15 — Its box:** That question shall be a confirmation titled "Attention", with the warnings, "Use it" and "Change it", and the focus on "Change it".
- **E03-REQ-49.16 — Back to the form:** IF the user answers "Change it" or presses Esc, THEN the interface shall show the form with what was typed.
- **E03-REQ-49.17 — Its warnings' color:** WHILE a decision has warnings, its box shall be DESIGN.md's `{components.box-warning}`.
- **E03-REQ-49.18 — Closed by its flow:** IF a flow no longer waits for a question, THEN the interface shall close it.
- **E03-REQ-49.19 — How long a progress stays:** A progress shall stay until its command gives a `Reading`, a `Failure`, `Data` or `Ended`.
- **E03-REQ-49.25 — The progress behind:** WHEN a question closes before that, the interface shall show its command's last progress again.
- **E03-REQ-49.20 — Its seconds:** A progress shall count its seconds from when the interface got its text.
- **E03-REQ-53 — The interface gone:** IF the interface is gone, THEN `Prompt` shall cancel every question and stop every progress.
- **E03-REQ-53.2 — Esc:** WHEN the user presses Esc in a question, its flow shall get C17's cancelled answer.

Disconnecting and leaving:

- **E03-REQ-89 — Disconnecting:** WHEN the user disconnects, the session's thread shall end its command, write `recent.json` and give `Ended`.
- **E03-REQ-89.1 — Meanwhile:** WHILE a session ends, the interface shall show the progress "Disconnecting…".
- **E03-REQ-89.2 — Nothing sent:** `Disconnect` shall send no request of its own, as the Python's exit (INV-1).
- **E03-REQ-89.3 — Its outcome:** The `Ended` of `Disconnect` shall be `NotConnected`.
- **E03-REQ-89.4 — The thread's end:** The session's thread shall end after the `Ended` of `Disconnect`.
- **E03-REQ-90 — One writer:** A new connection, a search before connecting and the user's leaving shall wait for the last session's `Ended`.
- **E03-REQ-90.1 — While connecting:** IF the user leaves the program while it connects, THEN the program shall wait for `Connect`'s `Ended`.
- **E03-REQ-90.4 — Connected all the same:** IF a `Connect` that the user stopped or left ends with `Stay`, THEN the interface shall disconnect that session.
- **E03-REQ-90.2 — Another antenna:** WHEN a command ends with `Switch`, the interface shall disconnect before it connects to that address.
- **E03-REQ-90.3 — Ctrl+C again:** IF Ctrl+C is pressed while the program waits for that `Ended` to leave, THEN the program shall end at once with 0.

Panics and slips of the program (AD-53):

- **E03-REQ-91 — A panic in a command:** IF a command panics, THEN the program shall keep the session as it was before that command and say that it failed.
- **E03-REQ-91.1 — How it says it:** That shall be a notice titled "Unexpected error", with the text of a panic that `airos-tui` already has.
- **E03-REQ-91.2 — In `Connect`:** IF `Connect` panics, THEN the interface shall show that notice and have no session.
- **E03-REQ-91.3 — The thread gone:** IF the session's thread ends with no `Ended`, THEN the interface shall show that notice and have no session.
- **E03-REQ-91.4 — In the interface:** IF a key, an event or a drawing panics, THEN the interface shall show that notice over what it held, an open question included.
- **E03-REQ-92 — A second panic:** IF a second panic follows with no drawing between both, THEN the program shall leave the screen, explain on standard error and exit with 1.
- **E03-REQ-92.1 — What counts:** A drawing that panics shall not count as a drawing between both.
- **E03-REQ-93 — Bugs:** The program shall show an `Error::Bug` as a panic, and write its text to `last-error.txt`.
- **E03-REQ-93.1 — Not written:** IF `last-error.txt` cannot be written, THEN each of these notices shall say "-" in its place, as the Python.
- **E03-REQ-93.2 — Other errors:** IF a command ends with another error, THEN a notice shall show it, titled "Access denied" for an `Auth` and "Error" for any other.
- **E03-REQ-93.3 — Refused in a live section:** IF a `Failure` that ends has a `Refused`, THEN a notice titled "Access denied" shall show it.

Signals, Ctrl+C and the terminal (AD-56, C14):

- **E03-REQ-94 — Signals:** WHEN SIGHUP, SIGTERM or an outside SIGINT arrives, the program shall end at once with C14's code and leave `recent.json` as it is.
- **E03-REQ-94.1 — The terminal:** Each of those ends shall leave the terminal as it was before the interface opened.
- **E03-REQ-94.2 — The debug log:** WHEN the program ends with `--debug` on, it shall say where `debug.log` is only once it has left the screen.
- **E03-REQ-94.3 — Ignored:** IF a signal was ignored as the program started, THEN the program shall leave it ignored.
- **E03-REQ-94.4 — A second one:** IF another SIGHUP or SIGTERM arrives while the program ends for the first, THEN that signal shall end it at once.
- **E03-REQ-94.5 — Searches as they are:** With `--discover` or `--active-scan`, each signal shall do what it does today.
- **E03-REQ-94.6 — The terminal gone:** IF its terminal goes away and SIGHUP is ignored, THEN the program shall end with 1 within 5 s.
- **E03-REQ-95 — Ctrl+C:** WHILE the screen is on, the program shall take Ctrl+C as a key that leaves it.
- **E03-REQ-95.1 — From anywhere:** Ctrl+C shall leave the program also from a box, a field, a progress, the help and a window that is too small.

The command line (C14):

- **E03-REQ-97 — The interface's command line:** `airos-tui` shall take C14's interface options, environment and exit codes.
- **E03-REQ-97.1 — The antenna and the target:** With no search asked for, `DEVICE` shall be the antenna to connect to, and `--target` where the interface's searches look.
- **E03-REQ-97.2 — The user:** `airos-tui` shall take `-u USER`, `-uUSER`, `-u=USER`, `--user USER` and `--user=USER`, as the Python does.
- **E03-REQ-97.3 — Both protocols:** IF given `--http` and `--https` before any `--help` or `--version`, THEN `airos-tui` shall say the Python's error and exit with 2.
- **E03-REQ-97.4 — With a search:** With `--discover` or `--active-scan`, `airos-tui` shall ignore `--user`, `--http`, `--https` and `--wait`, as the Python does.
- **E03-REQ-97.5 — No terminal:** IF the keys have no terminal, or the standard output is none, THEN the interface shall say so on standard error and end with 1.
- **E03-REQ-97.6 — Not open yet:** Until story 11, `airos-tui` with no search shall say E02-REQ-47's text and exit with 2.
- **E03-REQ-98 — Accepted and ignored:** `airos-tui` shall accept and ignore `--timeout`, `--listen`, `--json` and `--wait`, as the Python does.
- **E03-REQ-98.1 — Checked all the same:** IF the value of one of them is one that the Python refuses, THEN `airos-tui` shall say the Python's error and exit with 2.

What it writes:

- **E03-REQ-150 — Differences written:** This story shall write in `docs/design.md` each difference with the Python that it brings.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-5` (same data folder), `INV-7` (what the compiler checks: no `unsafe`), `INV-9` (two languages).
- Must not change: the Python program and its catalog; what `--discover` and `--active-scan` print, send and exit with; what `airos-tui` with neither says; the requests, rates and events of the flows of stories 8 and 9; the units and their recordings; `airos-tui-testing`.
- Out, opening the interface from the command line (E03-REQ-96), the list before connecting, `AIROS_PASSWORD`, Esc in the panel and its question, Status and its states, and the interface's options in `--help`: story 11.
- Out, how a section draws a `Reading`, a `Failure`, `Over` or `Data`, and what the bar takes of them: stories 11 and 13 to 15. Here they reach a section of the tests.
- Out, Stations' flow and the station that Graphs asks for (story 13), the one of Alignment and an airView that is off as it is entered (story 14), the tools' forms with `ipscan.cgi`, the search from this computer, and forgetting the speed test's credentials as it is left (story 15). C19's commands for Stations and for that search come with their flows.
- Out, the search before connecting (story 12). Here a search of the tests waits for the last session's `Ended`.
- Out, the filtered list, a decision's reading and its time limit on the screen, and what `--wait` does (E04); C16's `Ended` with a title and a text, which no flow of E03 gives (E04).
- Out, what a new `Connect` takes: its user, its password and its address (stories 11 and 15).

## Verification

"The loop" is the interface's own, with keys of the test and a `TestBackend`, or in a pseudo-terminal where the row says so. "The script" is a session's thread of the test, which gives the events that the row names. "The session" is the real thread, on the Rust simulator or on a web of written answers. The session's thread takes what runs a command, so a row can give it a command of the test. A limit of 5 s tells an end at once from a request of 12 s. No row opens the interface from `airos-tui`'s command line.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-84, E03-REQ-84.2 | The loop for 2 s with no key and no event; then a key that changes nothing, a key that does, an event, a new size; on a `Clock` of the test, 3 s of a progress and of a section that counts its seconds | No drawing in the first 2 s, and no wait asked for of more than 50 ms; one drawing for each change; one for each second | `cargo test` |
| E03-REQ-84.1 | The script gives 200 readings at once | One drawing, with the last one | `cargo test` |
| E03-REQ-84.3, E03-REQ-86, E03-REQ-87 | The session on a web that takes 3 s to answer Status's second read: Esc at once, and then another section entered | The panel drawn, and the new section, before that answer; the web got it whole, with its connection not closed; the next command's first request goes after it | `cargo test` |
| E03-REQ-84.4, E03-REQ-84.6 | Enter, a letter and Esc typed while the script waits, then a question of each kind, each in the same wait as those keys; the same keys after it is drawn; Ctrl+C, and a new size, in the place of those keys | The first ones answer nothing and write nothing; the later ones do; the program leaves; the box in the new size | `cargo test` |
| E03-REQ-84.5 | 60 s of the loop with Status's readings of the Rust simulator, in an optimized build, on the uConsole | Its CPU time and its VmHWM, with no threshold here: story 16 grades OKR-2 and OKR-3 | Review |
| E03-REQ-85 | The sources of `airos-tui`, but for its searches; a planted copy | None names the client `AirOS`, `airos_tui_io::http` or `airos_tui_flows::session`, whose flows only the session's thread runs; the planted one is refused | `cargo test` (`modules.rs`) |
| E03-REQ-86.1, E03-REQ-86.3, E03-REQ-87 | Three commands sent at once to the session, where the first one waits for its answer | Their events never mixed, in order of number; one `Ended` for each, after its other events | `cargo test` |
| E03-REQ-86.2 | Each command of C19 that has a flow, on airOS 8, and on airOS 6 where it has it | The requests and events that the tests of stories 8 and 9 have for that flow, and its outcome: `Stay`, `Switch` or `Failed` | `cargo test` |
| E03-REQ-86.4 | Three sections entered and left while the web holds the first one's answer | The second and the third send nothing; an `Ended` for each | `cargo test` |
| E03-REQ-86.5, E03-REQ-91.2 | `Connect` cancelled, stopped, refused by a web that does not answer, whose configuration fails, and that panics | Its `Ended` last, and the thread over; another `Connect` then works on a new one | `cargo test` |
| E03-REQ-88, E03-REQ-88.1 | A command left with a question open, with a progress, and between two readings; then the script gives each kind of event for it | Its box closed at once; nothing drawn for them; its `Ended` lets the next one go on | `cargo test` |
| E03-REQ-88.2, E03-REQ-93.3 | The session: a section left while its refused login is answered; the same section, not left, with Esc in the question, and with a wrong password | The password is not asked on the screen, and no notice; its flow ends as with a cancel; no other request; "Access denied", once, for the last two | `cargo test` |
| E03-REQ-88.3 | A left command that ends with `Failed` of no answer, `Failed` of an `Auth`, `Switch`, `Failed` of a `Bug`, and `Panicked` | Nothing for the first three; the notice for the last two | `cargo test` |
| E03-REQ-88.4 to E03-REQ-88.6, E03-REQ-49.19 | The session's site survey, stopped with Esc while a read waits, and one that ends by itself; Esc again; a ping that its section stops; `Connect` stopped in its probe | "Stopping…" and no Esc in the keys row, until the end; the second Esc does nothing; the survey's list reaches the section, with no progress over it; the ping's last results; `NotConnected` |
| E03-REQ-88.7 | The session: Alignment left after a reading and while another one waits, on a `Clock` of the test | What the interface holds has the status of the last answer, with its time; nothing is drawn for it | `cargo test` | `cargo test` |
| E03-REQ-49.2 to E03-REQ-49.6, E03-REQ-49.24 | With the focus in the panel, each call, with each of its texts, and the focus on the second row, field or button; a form of one field and one of two; at 98×30, 80×22 and 60×18, in both languages | Every text whole, or scrolled; the box, or the content's place; the focus where it was asked, and a letter written there; the password asked again shows its label, "Password of {user} on {target}:" | `cargo test` (`TestBackend`) |
| E03-REQ-49.7, E03-REQ-49.8 | A form with a text, a password with a value, a number, a list and a yes or no; a form whose one field is a list | Each value given back as C17's; Enter opens the list, "Yes" and "No" for the last kind; Esc in that list leaves the field as it was, and the form open; `c` changes the colors in the last two kinds, and is a letter in the others | `cargo test` |
| E03-REQ-49.9 | A number from 1 to 10 and an address, a wrong key and a right one in each | The words of `airos-tui-flows::fields` beside each, at that key; "Accept" gives nothing until both are right | `cargo test` |
| E03-REQ-49.10, E03-REQ-49.21 | The login's form with a reason, accepted as it is; and with a letter typed first | The values; the reason gone at that letter | `cargo test` |
| E03-REQ-49.11, E03-REQ-49.12, E03-REQ-49.22 | A field that applies only with the yes of another one, last in the form: yes, a value, no, yes again; Enter in the last field, with and without that word of the flow, also when it is one of yes or no | Hidden and back with its value; with an error in it and hidden, "Accept" gives the values; Enter accepts from the last one in sight, goes to the buttons, or opens its list | `cargo test` |
| E03-REQ-49.13, E03-REQ-49.14, E03-REQ-49.23 | The real `Prompt`: a check of all the fields that gives two errors, of the third field and of the second; one that names no field, and one that names a field not shown; then none | The same form, its text, passwords included, as typed; each error in its place, the last two above the buttons; the focus on the second field; then the values | `cargo test` |
| E03-REQ-49, E03-REQ-49.15, E03-REQ-49.16 | The real `Prompt`: a check with two warnings; "Change it", another value, then "Use it"; and Esc in that box | The warnings and "Use this value anyway?", in both languages; the form as it was typed; `fill` gives the last values, once | `cargo test` |
| E03-REQ-49.17 | A decision with a warning, and with none | The warning's border and text; the plain box | `cargo test` (`TestBackend`) |
| E03-REQ-49.18, E03-REQ-84.2 | A decision of 10 s with no answer, on a `Clock` of the test, whose flow says nothing for 2 s more; a flow that panics while its decision reads | The box goes, with no key and no event; what comes next is drawn | `cargo test` |
| E03-REQ-49.19, E03-REQ-49.20, E03-REQ-49.25 | "Connecting…", a decision, its answer; then 3 s with no event; then "Logging in…"; then a reading | "Connecting…" again, with its seconds since it came; the next text from 0; the section | `cargo test` |
| E03-REQ-53, E03-REQ-53.2 | Esc in each kind of question, on the real `Prompt`; the loop that ends with each one open | None, none, `Cancelled`, seen; the command stopped | `cargo test` |
| E03-REQ-89 to E03-REQ-89.4, INV-5 | The session: disconnected with nothing under way, with a read that waits 2 s, with a question open and with a speed test going on; `recent.json` changed meanwhile by another program | "Disconnecting…" at once; no request after the one under way, but the speed test's stop and a ping that already waited for its turn; that antenna first in `recent.json`, 0600, with the other program's kept; `NotConnected`, and the thread over | `cargo test` |
| E03-REQ-90, E03-REQ-90.1, E03-REQ-90.2, E03-REQ-90.4 | A `Connect`, a search and Ctrl+C, each while the last session ends with a read of 2 s under way; Ctrl+C in a login; a `Switch`; `Stay` in the same wait as Esc in the progress of `Connect`, and as Ctrl+C | Nothing of the new one before that `Ended`; `recent.json` written in the Python's order: the old antenna, then the new one; one session's thread at a time, and none left | `cargo test` |
| E03-REQ-90.3 | In a pseudo-terminal, Ctrl+C twice, with a read that never ends | Exit 0 within 5 s of the second one; the terminal as it was; `recent.json` whole | `cargo test` |
| E03-REQ-91, E03-REQ-91.1, E03-REQ-93.1 | A command of the test that reads the status and panics; the next one; the same with a Data folder that cannot be written | The notice, in both languages, with the path of `last-error.txt`, or "-"; the `Session` with the status of before; the next one works, with its client's turn free | `cargo test` |
| E03-REQ-91.3 | The script's thread ends with no `Ended`: in a command, and with none under way | The notice; no session; leaving does not wait | `cargo test` |
| E03-REQ-91.4, E03-REQ-92, E03-REQ-92.1 | In a pseudo-terminal, a section of the test that panics: at one key; at one event; at one drawing, with a question open; at two keys with a drawing between both; at each drawing | The notice, and then the section with the same focus, and that question, which still answers; for the last one, exit 1, the terminal as it was, and the text with the file's path on standard error; `last-error.txt`, 0600, in each | `cargo test` |
| E03-REQ-93, E03-REQ-93.1 | A command that ends with an `Error::Bug`, with a Data folder that can be written and with one that cannot | The same notice; its text in the file, once; "-" | `cargo test` |
| E03-REQ-93.2 | A command that ends with no answer, with `Refused` and with `Rejected` | "Error" and "Access denied", with the Python's text, in both languages | `cargo test` |
| E03-REQ-94 to E03-REQ-94.2 | In a pseudo-terminal, SIGHUP, SIGTERM and SIGINT: in a section, in a question, with a read that never ends, while disconnecting, and while it draws with no pause; with `--debug` on | 129, 143 and 0, within 5 s; the terminal as it was, with nothing drawn after it was left; `recent.json` untouched; the log's place on the main screen, after the alternate one | `cargo test` |
| E03-REQ-94.3 | The same three, each ignored as the program starts | The interface goes on; the other two still end it | `cargo test` |
| E03-REQ-94.4 | SIGTERM with the terminal's output held (`tcflow`'s `TCOOFF`), then another one | It ends by the second one, within 5 s | `cargo test` |
| E03-REQ-94.5, must not change | `compare_programs.py`, `compare_journals.py`, `compare_random.py` and the two namespace suites with the Rust program; `git diff` of the story's commit | Exit 0; nothing in `airos_tui/`, `rust/units/` or `airos-tui-testing` | CLI, CI |
| E03-REQ-94.6 | The pseudo-terminal closed with SIGHUP ignored: with no session, and with a read that never ends | Exit 1 within 5 s; no process left | `cargo test` |
| E03-REQ-95, E03-REQ-95.1 | Ctrl+C in a section, in each kind of question, in a form's list, in a progress that cannot be stopped, in the help and at 50×10 | The program leaves, with 0; a letter `c` in the same places does what it did | `cargo test` |
| E03-REQ-97, E03-REQ-97.1, E03-REQ-97.2, E03-REQ-97.4 | Lines with DEVICE, `--target`, both and an empty one, with a search and without; the five ways of `-u`, one with no value, one empty; the interface's options with a search | What each line asks for, as the Python's `args`; with a search, `--target` wins over DEVICE and the rest changes nothing | `cargo test`; `compare_random.py`, whose lines get those options |
| E03-REQ-97.3 | `--http --https`, `--https --http`, `--http --http`, and the first one with `--help` and `--version` before, between and after, with a search and without, in both languages | "argument --https: not allowed with argument --http", exit 2; the other way round; accepted; the help or the version unless it comes after both, as the Python | `cargo test`; `compare_programs.py` |
| E03-REQ-97.5 | The interface started with its standard output in a file, with no terminal at all, and with its standard input in a pipe and a terminal | "The screens need a terminal.", in both languages, exit 1 and nothing in the file, for the first two; it opens | `cargo test` |
| E03-REQ-97.6, E03-REQ-98 | `airos-tui`, `airos-tui 192.168.1.20 -u ubnt --http`, and with `--json`, `--timeout 5`, `--listen 5` and `--wait 20` | E02-REQ-47's text, exit 2, nothing sent | `cargo test` |
| E03-REQ-98.1 | `--wait` with `0`, `120`, `1_0`, ` 7 `, `121`, `-1`, `5.0`, `x` and empty; `--timeout x`; each with no value | The first four are taken; "from 0 to 120 seconds" and the others' errors, exit 2, as the Python | `cargo test`; `compare_programs.py` |
| INV-4 | A made-up password typed in each question, with a panic, a `Bug` and a signal while it is open, and `--debug` on | It is in no file, no standard error and no `Debug` text | `cargo test` |
| INV-9 | Every text that this story shows, with the released catalog | Its Spanish: the Python's where it has the text, and the Notes' for the new ones | `cargo test` |
| E03-REQ-150 | `docs/design.md`, Where the Rust program differs from the Python one | It has the differences of the Notes, and no other of this story | Review |

Verify: `cargo test -p airos-tui -p airos-tui-flows` passes, where a program of the tests runs the loop in a pseudo-terminal on the simulator: a section is left while its request waits, a question is cancelled, a panic on either thread leaves a usable screen, and SIGTERM ends it with 143 and the terminal as it was; `airos-tui --http --https` exits with 2; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-47 to E03-REQ-56, E03-REQ-68 to E03-REQ-71, E03-REQ-84 to E03-REQ-98, E03-REQ-139, E03-REQ-150), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-47, AD-49, AD-50, AD-51, AD-53, AD-54, AD-56, and the diagram Threads
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections session (C16), prompt (C17), live_readings (C18), interface_channel (C19), command_line (C14, amended)
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, section Components
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections Component Patterns, Forms, What each widget gives back, State Patterns, Interaction Primitives
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Connecting, Asked again for the password, Disconnecting and leaving
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-27 (the maintainer) — `after` gets 9, which is done: this story runs its flows (E03-REQ-86.2).
- Decision: 2026-12-27 (the maintainer) — `covers` gets E03-REQ-150, as this story brings the differences below.
- Decision: 2026-12-27 (the maintainer) — Ctrl+C again, while the program waits for the session to end, leaves at once (E03-REQ-90.3). A login under way can take several requests of 12 s each. The Python's Ctrl+C cuts the request and ends at once.
- Decision: 2026-12-27 (the maintainer) — A stopped command says "Stopping…" until it ends (E03-REQ-88.5), also while connecting: the list comes back at its end, 12 s later at most for each request under way.
- Decision: 2026-12-27 (the maintainer) — The `Snapshot` that a left command gives as it ends is taken (E03-REQ-88, E03-REQ-88.7). The epic, AD-50 and C19 dropped it, and a live section gives it only as it ends, almost always because it was left: what the interface holds would stay behind. The three have that exception now.
- Decision: 2026-12-27 (the maintainer) — What a left command could not read is not shown, as its section is no longer there; a panic or a `Bug` is (E03-REQ-88.3).
- Decision: 2026-12-27 (the maintainer) — A field of yes or no opens a list with "Yes" and "No", as any field with a list (E03-REQ-49.8). The UX system has no other look for it.
- Decision: 2026-12-27 (the maintainer) — `--wait` is checked and ignored until E04 uses it (E03-REQ-98.1).
- Decision: 2026-12-27 (the maintainer) — The new texts, for `airos-tui-catalog`:

| English | Spanish |
|---|---|
| Stopping… | Deteniendo… |
| Use it · Change it | Usarlo · Cambiarlo |
| The screens need a terminal. | Las pantallas necesitan una terminal. |

- "Disconnecting…" is the `ux-epic`'s. "Attention", "Use this value anyway?", "Yes", "No", "Access denied", "Error" and "Unexpected error" are the Python's.
- Decision: 2026-12-27 (the maintainer) — High risk, as every screen of the program runs on this. Extra check: a fault planted in each rule of the channel, in each question's answer, in each signal and in each end, each one alone fails a test.
- Decision: 2026-12-27 (the maintainer) — The differences with the Python that go in `docs/design.md` (E03-REQ-150):
  1. The screens never wait for the antenna. A section can be left while its request is under way: the request ends, and what it gets is not shown. The Python's screen waits for it.
  2. Ctrl+C waits for the request under way and writes `recent.json` again; a second one does not. The Python's cuts the request, and leaves the file as it wrote it on connecting.
  3. A panic of the program leaves the screen working, and a second one with nothing drawn between both ends it with 1. The Python shows a slip in a box, but one that is raised out of a menu's action ends the program with a traceback.
  4. With no terminal, the program says so and ends with 1. The Python ends with 0 and says nothing.
- Tried with the Python on 2026-12-27, in a pseudo-terminal, on its screen with no antenna: SIGHUP gives 129, SIGTERM 143, SIGINT 0 and the key Ctrl+C 0. With SIGHUP or SIGINT ignored as it starts, it goes on.
- Tried on 2026-12-27: crossterm 0.29's `poll` never returns once its terminal is gone, and takes a whole core. A program that waits only there does not end by itself (E03-REQ-94.6): with SIGHUP ignored, nothing else tells it.
- The guard that leaves the screen does nothing when a signal ends the process (`ui/terminal.rs`): that end has to leave the screen by itself, and `log::close()` writes on standard error, so it goes after.
- `signal-hook`'s safe calls can give a signal its default action back for a second one (E03-REQ-94.4): `flag::register_conditional_default`.
- `ui/`'s widgets lack what C17 gives: `Check` and `CheckAll` are plain function pointers, which hold no range; a field is a text or a password; a value box has no label nor help, and a list in a box no text.
- `Reply` does not say whether its flow still waits (E03-REQ-49.18).
- `Section::Stations` and `Tool::Search` have no flow yet. The compiler finds what a story forgets only if each one comes with its flow (INV-7).
- `cli.rs` joins DEVICE and `--target` in one value, which only a search can use (E03-REQ-97.1).
- `panic`'s hook does not say whether it wrote `last-error.txt` (E03-REQ-93.1).
- In raw mode, Ctrl+S holds no output: only `tcflow` does (E03-REQ-94.4).
- A validator tried 65 faults on the first draft by reading, with no code to run: 19 passed every row. The rows have an input for 18; the other one is of what a new `Connect` takes.
- Decision: 2026-12-27 (the maintainer) — The interface's options go in `--help` with the opening of the interface (story 11), and the speed test's credentials are forgotten as its section is left (story 15).
- For story 11: the help takes the interface's options with the Python's texts, but `--wait`, as it opens the interface. And `connect`'s "Unencrypted connection" gives no warning in its decision, so its box is a plain one, and the `ux-epic` says a warning one.
- C19 and C16 have what they lacked: `NotConnected` is also `Disconnect`'s outcome (E03-REQ-89.3), and Stations and the search from this computer come with their flows.
