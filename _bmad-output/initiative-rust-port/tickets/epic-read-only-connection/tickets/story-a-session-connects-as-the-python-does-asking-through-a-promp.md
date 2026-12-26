---
id: 8
type: story
title: "A Session connects as the Python does, asking through a Prompt"
parent: epic-read-only-connection
covers: [E03-REQ-01, E03-REQ-03, E03-REQ-40, E03-REQ-41, E03-REQ-42, E03-REQ-43, E03-REQ-44, E03-REQ-45, E03-REQ-46, E03-REQ-47, E03-REQ-48, E03-REQ-49, E03-REQ-50, E03-REQ-51, E03-REQ-52, E03-REQ-53, E03-REQ-54, E03-REQ-55, E03-REQ-56, E03-REQ-62, E03-REQ-63, E03-REQ-150]
invariants: [INV-1, INV-3, INV-4, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, rust/RULES.md, airos_tui/cli.py, airos_tui/screens/app.py, airos_tui/screens/apply.py, airos_tui/screens/system.py, airos_tui/screens/firmware.py, airos_tui/screens/nettools.py, airos_tui/device/client.py, rust/crates/airos-tui-io/src/airos/mod.rs, rust/crates/airos-tui-io/src/airos/login.rs, rust/crates/airos-tui-io/src/error.rs, rust/crates/airos-tui-io/src/recent.rs, rust/crates/airos-tui-io/src/clock.rs, rust/crates/airos-tui-io/src/panic.rs, rust/airos-tui/src/ui/form.rs, rust/airos-tui/tests/modules.rs, tests/test_actions.py, docs/design.md]
after: [6, 7]
refined: true
hitl: false
risk: high
---

# A Session connects as the Python does, asking through a Prompt

## Description

`airos-tui-flows` starts: its `Session` connects with the Python's requests, tells the antenna's notices and asks through `Prompt`, which sends each question to the interface as an event. A session that the antenna refuses asks for the password again. Stories 9 to 15 run on it.

## Requirements

The crate (AD-47):

- **E03-REQ-01 — Rules of order:** `rust/airos-tui/tests/modules.rs` shall check `airos-tui`, `airos-tui-io` and `airos-tui-flows` for module circles, files over 600 lines and `ui/`'s imports.
- **E03-REQ-01.3 — Not missed:** IF `modules.rs` did not read the root of `airos-tui-flows`, THEN it shall fail.
- **E03-REQ-03 — Long functions:** Clippy shall deny any function of more than 100 lines in `airos-tui`, `airos-tui-io` and `airos-tui-flows`.

Connecting's order (C16, INV-1):

- **E03-REQ-40 — Connecting's order:** `Session::connect` shall send C16's requests in C16's order (INV-1).
- **E03-REQ-40.1 — Nothing to ask:** IF both the user and the password are given, THEN `connect` shall log in with no form.
- **E03-REQ-40.2 — One form:** IF either is not given, THEN `connect` shall ask for both in one form, with EXPERIENCE.md#connecting's title, labels, verbs and help.
- **E03-REQ-40.3 — What it starts with:** That form shall start with what was given and, with no user given, with the user that its caller suggests.
- **E03-REQ-40.4 — No user:** The form shall refuse an empty user with "User is required".
- **E03-REQ-40.5 — Another try:** WHEN the antenna refuses the login, `connect` shall start again from the probe, with a new client.
- **E03-REQ-40.6 — What it asks then:** That try's form shall start with the user of before and no password, the login's error beside it.
- **E03-REQ-40.7 — Remembered:** `connect` shall put the antenna first in `recent.json` between its first status and its second.
- **E03-REQ-40.8 — What the interface gets:** `connect` shall give `Connected` after `recent.json`, and a `Snapshot` after the limits, before any notice.
- **E03-REQ-40.9 — A newer status:** IF a test made `connect` read the status again, THEN `connect` shall give another `Snapshot` after the last notice.
- **E03-REQ-40.10 — The status's time:** The `Session` shall keep, with its last status, the `Clock`'s time when it asked for it.
- **E03-REQ-40.11 — Its progress:** `connect` shall show EXPERIENCE.md's progress, which can be stopped, before the probe, before the login and before the second status.
- **E03-REQ-40.12 — Stopped:** WHEN the user stops that progress, `connect` shall ask and send nothing after the client's call under way.
- **E03-REQ-40.13 — Stopped while logging in:** IF the user stops it during the login, THEN `connect` shall leave `recent.json` as it was and give no `Connected`.
- **E03-REQ-40.14 — No session:** IF the user cancelled, stopped it or was told why, THEN `connect` shall end with C16's `NotConnected`.

Only HTTP, and a first setup:

- **E03-REQ-41 — HTTP decided first:** IF only HTTP answers and nobody asked for HTTP, THEN `connect` shall ask a decision before any password.
- **E03-REQ-41.1 — Its focus:** That decision shall start on "Do not connect".
- **E03-REQ-41.2 — Not over HTTP:** IF the answer is not "Connect over HTTP", THEN `connect` shall send nothing more.
- **E03-REQ-41.3 — Asked once:** While the user tries passwords, `connect` shall ask that decision once.
- **E03-REQ-42 — A first setup:** IF the antenna waits for its first setup or keeps its factory password, THEN `connect` shall say so and end.
- **E03-REQ-42.1 — No password for it:** `connect` shall say it before it asks for a user or a password.

What fails:

- **E03-REQ-43 — Status or configuration:** IF the status or the configuration fails after the login, THEN `connect` shall end with that error.
- **E03-REQ-43.1 — Before that:** IF the probe, the login or its first status fails otherwise, THEN `connect` shall tell "Connection error" with the error's text.
- **E03-REQ-43.2 — A refused first status:** `connect` shall take a `Rejected` first status as a refused login.
- **E03-REQ-43.3 — A slip of the program:** IF a step of `connect` but test mode and the notices fails with an `Error::Bug`, THEN `connect` shall end with it.
- **E03-REQ-44 — Other reads:** IF the limits, test mode or the warnings fail after the login, THEN `connect` shall go on as C16's `reading_fails` says.
- **E03-REQ-44.1 — No password there:** IF one of `connect`'s reads after `recent.json` gets `Refused`, THEN `connect` shall not ask for the password.
- **E03-REQ-44.2 — A test with no status:** IF a test goes on and its status fails, THEN `connect` shall tell that error in place of the test.
- **E03-REQ-44.3 — A slip there:** IF test mode or a notice fails with an `Error::Bug`, THEN `connect` shall tell "Unexpected error" and go on with the next one.
- **E03-REQ-44.4 — Its report:** `connect` shall write that error to `last-error.txt`.

The notices:

- **E03-REQ-45 — Notices:** `connect` shall tell C16's notices in C16's order, each with "Got it" alone.
- **E03-REQ-45.1 — Their texts:** Each notice shall have the Python's title and text, but for the sentences that EXPERIENCE.md#just-connected replaces.
- **E03-REQ-45.2 — The backup first:** `connect` shall tell the backup's notice before it asks for `/api/warnings`, as the Python.
- **E03-REQ-45.3 — Nothing sent:** `connect` shall send no request because of a notice's answer.
- **E03-REQ-45.4 — One at a time:** `connect` shall go on after a notice only once it was seen.
- **E03-REQ-45.5 — Protected keys:** The notice of repeated keys shall say how many values a protected key has, never which.
- **E03-REQ-46 — No daily check:** The Rust program shall not send `POST /api/fw/update-check` before E08.

`Prompt` (AD-51, C17), and what crosses to the interface (C18, C19):

- **E03-REQ-47 — Prompt's calls:** `Prompt` shall have C17's five calls, each with the answers that C17 gives it.
- **E03-REQ-47.1 — Through events:** `airos-tui-flows` shall have the `Prompt` that sends each question as an event and waits for its answer.
- **E03-REQ-47.2 — Commands and events:** `airos-tui-flows` shall define C19's commands and events, each with its command's number, and C18's three events.
- **E03-REQ-47.3 — What a form takes:** `fill` shall take the verbs of its buttons, where its focus starts, and whether Enter in its last field accepts.
- **E03-REQ-47.4 — A reason to start with:** A field shall take a text to show beside it at first, which does not stop `fill`.
- **E03-REQ-47.5 — No secret shown:** No command, question, answer or `Session` shall write a password through `Debug` (INV-4).
- **E03-REQ-48 — A form's errors:** `fill` shall give no value while an error of its check of all fields remains.
- **E03-REQ-48.1 — Sent back:** WHEN that check gives errors, `fill` shall send them to the interface and wait for other values.
- **E03-REQ-48.2 — Each field first:** `fill` shall give no value while a field's own check gives an error.
- **E03-REQ-49 — A form's warnings:** IF a form's check gives a warning, THEN the interface shall ask "Use this value anyway?" before `fill` gives the values.
- **E03-REQ-49.1 — Its half here:** `fill` shall send the warnings to the interface and give the values only after its yes.
- **E03-REQ-52 — A reading in a decision:** WHILE a decision with a reading is open, `decide` shall call that reading every second on the session's thread.
- **E03-REQ-52.1 — When:** `decide` shall start the first reading 1 s after it opens, and each other one 1 s after the last started; if late, at once.
- **E03-REQ-52.2 — Its events:** `decide` shall send each reading, or its failure, which does not end it, as an event of C18 with the time when it was asked.
- **E03-REQ-52.3 — Its time limit:** WHEN a decision's time limit passes with no answer, `decide` shall give `TimedOut`.
- **E03-REQ-53 — The interface gone:** IF the interface is gone, THEN `Prompt` shall cancel every question and stop every progress.
- **E03-REQ-53.1 — The command left:** WHEN its command's `Stop` is set, `Prompt` shall do the same.

A field's checks:

- **E03-REQ-50 — Field checks:** `airos-tui-flows::fields` shall check an address, a netmask and a number with the words of `_ask_ip`, `_ask_mask` and `_ask_int`.
- **E03-REQ-50.1 — Their values:** `fields` shall turn a right text into the value that the Python's function gives.
- **E03-REQ-50.2 — Too many digits:** IF a number has more than 4,300 digits, THEN its check shall give the same reason as for any other wrong one.
- **E03-REQ-51 — Checks compared:** A live test shall drive `_ask_ip`, `_ask_mask` and `_ask_int` with a scripted UI and compare each error and each value.

The password asked again (AD-49):

- **E03-REQ-54 — The password asked again:** WHEN a command gets `Refused` after connecting, the flow shall ask "Password of {user} on {target}:" through `Prompt`.
- **E03-REQ-54.1 — Which antenna:** `{target}` shall be the antenna's address as `recent.json` has it.
- **E03-REQ-54.2 — Its box:** That question shall be a form of one empty password field, with the title "Could not log in" and no other text.
- **E03-REQ-54.3 — Only then:** IF a command gets any other error, THEN the flow shall end with it and ask nothing.
- **E03-REQ-55 — The new password:** WHEN the user gives it, the flow shall log in with connecting's login requests and send the refused request once more.
- **E03-REQ-56 — Refused again:** IF the user cancels, or the antenna refuses again, THEN the command shall end with the error.
- **E03-REQ-56.1 — The next command:** WHEN a later command gets `Refused`, the flow shall ask again.

What the `Session` keeps, and its time:

- **E03-REQ-62 — No real seconds:** The live loop and the flows shall take a `Clock`, so that their tests wait for no real second.
- **E03-REQ-63 — A tool's settings:** The `Session` shall keep what each tool was given while it lasts, and a password only when the user asks (INV-4).
- **E03-REQ-63.1 — At first:** Each tool shall start with the Python's defaults.
- **E03-REQ-63.2 — Forgotten:** WHEN the user leaves the speed test without "Remember credentials", the `Session` shall forget its user and its password.

- **E03-REQ-150 — Differences written:** This story shall write in `docs/design.md` each difference with the Python that it brings.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-7` (what the compiler checks), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (two languages).
- Must not change: the Python program and its catalog; what `airos-tui` prints and sends; what the methods of `AirOS` send and give; the units and their recordings; `airos-tui-testing`.
- Out: the live loop, the tools' flows and the pings' thread (story 9); the session's thread, the command that it runs, the drawn questions and the notice of a command's error (story 10); the list, `AIROS_PASSWORD` and the screens of connecting (story 11); every write and the buttons of the notices (E04, E08); first setup and the daily check (E08).

## Verification

"Both" means the Python's `connect_screen` and `App.run` with a scripted UI, and `connect` with the test as the interface, each with a simulator or a web of written answers of its own. "The log" is one list, in order, of requests, questions, notices, progress, `Connected`, each `Snapshot` and the changes of `recent.json`.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-01, E03-REQ-01.3, E03-REQ-03 | `modules.rs` with the new crate; and with its root out of the list of what it read | It passes; it fails | `cargo test`, clippy |
| E03-REQ-40, E03-REQ-46 | Both connect to airOS 8 and 6, over HTTP and through the TLS front, with "Check for Updates" on and no check before | The same entries in the simulator's journal, in order, but for the Python's last one, `POST /api/fw/update-check` | Live test |
| E03-REQ-40, E03-REQ-40.7, E03-REQ-40.8, E03-REQ-45.2 | The log of each connection of the rows below | What both have, in the Python's order; `Connected` just after `recent.json`; the first `Snapshot` after the limits' requests and before the first notice, also on airOS 6 with repeated keys | Live test |
| E03-REQ-40.7 | What `recent.json` holds after a connection: the address typed with `http://`, with its port and as a name; another user in the second try | The Python's file | Live test |
| E03-REQ-40.1, E03-REQ-40.2, E03-REQ-40.3, E03-REQ-40.4 | The user and the password: both, each one alone, none; an empty one of each given; a suggested user | No form with both, also with an empty password; else one form with what was given, or the suggested user; its texts; "User is required" for an empty user | `cargo test` |
| E03-REQ-40.5, E03-REQ-40.6, E03-REQ-41.3 | On an antenna with only HTTP: two wrong passwords, another user, then the right ones; airOS 8 and 6 | Each try sends the Python's requests, the probe first; the form as E03-REQ-40.6 says, with the Python's text; one decision | Live test |
| E03-REQ-40.5 | A web over HTTP that sends to its HTTPS: a wrong password, then the right one | One note of it, not two | Live test |
| E03-REQ-43.2 | The first status answered 403 after each login | The form again, with "The device rejected the request (read-only user?)." | Live test |
| E03-REQ-41, E03-REQ-41.1 | Only HTTP answers: with a bare address and a port, with `http://`, and with HTTP asked for; a web over HTTP that sends to its HTTPS | The decision before the form, with the Python's title and text, on "Do not connect"; none; none; none | Live test |
| E03-REQ-41.2, E03-REQ-40.14 | "Do not connect", and Esc | No request after `GET /`, no notice, `NotConnected` | Live test |
| E03-REQ-42, E03-REQ-42.1 | airOS 8 that waits for its first setup, and with its factory password; airOS 6's login page with each mark | EXPERIENCE.md#connecting's sentence; no form; no `POST`; `NotConnected` | `cargo test` |
| E03-REQ-43.1, E03-REQ-40.14 | A closed port; HTTPS alone asked for on a web with HTTP; no address, another scheme, a wrong port; the login with no answer; a login that gives no session cookie; the first status with no answer and with a 500 | "Connection error" with the Python's text; no form after it; `NotConnected` | Live test |
| E03-REQ-43, E03-REQ-44.1 | The second status, and the configuration: no answer, 500, 403 twice, and the session lost with the new login refused | `connect` ends with the Python's error; no notice, no question, no `Snapshot`; the antenna is in `recent.json` | Live test |
| E03-REQ-43.3 | The second status, and the warnings, each answered with JSON nested past 1,000 levels | `connect` ends with that `Error::Bug`; no "Unexpected error", and no notice or request after it | `cargo test` |
| E03-REQ-44, E03-REQ-44.1 | The limits (airOS 6), test mode and the warnings, each with the four failures of E03-REQ-43's row | The Python's requests and notices ("Error", "Access denied" or none); no question; limits where the Python has them, and none where it has none | Live test |
| E03-REQ-44.2 | A test going on whose status fails with a 500 | "Error" with that text; no notice of the test; the `Session` keeps the status of before | Live test |
| E03-REQ-44.3, E03-REQ-44.4 | A test going on with a `wireless` that is a list; a firmware waiting with a `host` that is a list | "Unexpected error" with the text of the Notes; `last-error.txt`, 0600, with the error; the notices and requests that follow, as the Python's | Live test |
| E03-REQ-45, E03-REQ-45.2, E03-REQ-45.3 | One antenna with everything: repeated keys, two notes (its web sends to HTTPS, and firmware 7), a test, a backup, an emergency and a firmware waiting | Six notices in C16's order, both notes in one; `/api/warnings` between the backup's and the emergency's; no other request; the second `Snapshot` after the last one | Live test |
| E03-REQ-45.4 | Each of those notices seen 5 s of the test's `Clock` later | No request and no other notice meanwhile | `cargo test` |
| E03-REQ-45.1, E03-REQ-45.5 | Repeated keys: one, with the values 1, 2, 1; a password's; eight and nine; airOS 6 with its first entry repeated | The Python's title and text; for the password's, a number and no value | Live test |
| E03-REQ-45.1 | A test with time left, with `time_left` 0, with none, with another frequency than the status of before, and on airOS 6; a backup waiting; `emergReasonCode` -1, 0, 1, 2, 3, 4, `"2"`, `"x"` and missing | The Python's title and text with the sentences replaced, or no notice where it has none | Live test |
| E03-REQ-45.1 | A firmware waiting: `uploaded` as 1; of a third party; of the same version; with no version; `WA.v7.1.4` on 30 MHz; a `firmware` that is no object | The Python's title and text with the sentences replaced, or no notice where it has none | Live test |
| E03-REQ-40.8, E03-REQ-40.9, E03-REQ-40.10 | The events of a connection with a test going on and with none, with a `Clock` of the test that moves at each request | In order: `Connected`, a `Snapshot`, the notices, another `Snapshot` only with the test, `Stay`; each `Snapshot` has the last status with the time when it was asked, the configuration and the board | `cargo test` |
| E03-REQ-40, E03-REQ-40.10 | What the `Session` holds after that connection (C16's `holds`) | The status, the configuration in both copies, the limits, the warnings, and no tool's settings changed | `cargo test` |
| E03-REQ-40.8 | A status with a name and a model, with neither, with spaces around the model, with a `host` that is no object, and with a model that is no text | The Python's name, model, firmware and address, as its main menu has them; with no object, the host of its address as its name; with no text, no model | Live test |
| E03-REQ-40.11 | The progress of a connection, and of one with a second try | EXPERIENCE.md#connecting's and #just-connected's texts, in order, each one stoppable | `cargo test` |
| E03-REQ-40.12, E03-REQ-40.13, E03-REQ-53, E03-REQ-53.1 | With `http://`: the user stops, the command's `Stop` is set and the interface goes, each at every event of a connection and while each of its requests is answered | No question, no notice and no request after the client's call under way; `recent.json` untouched and no `Connected` if it was in the login or before; `NotConnected` | `cargo test` |
| E03-REQ-47, E03-REQ-47.1 | Each of the five calls, with each answer that C17 gives it | That answer, and one event for each question | `cargo test` |
| E03-REQ-47.2 | Connecting as command 7, then another command as 8 | Each event has its command's number | `cargo test` |
| E03-REQ-47.3, E03-REQ-47.4 | The login's form, on the first try and on the second, accepted with an empty password | Its verbs, its focus on the password when the user is known, Enter that accepts; the values, with the reason still there | `cargo test` |
| E03-REQ-48, E03-REQ-48.1, E03-REQ-48.2 | A form accepted five times: a field that its own check refuses; then two errors of the check of all, then one, then an error with a warning, then none | Nothing until the fifth; each time, the errors with the fields that they name; no warning asked beside an error | `cargo test` |
| E03-REQ-49, E03-REQ-49.1 | A check with a warning: no, then other values, then yes | Nothing at the no; then the last values | `cargo test` |
| E03-REQ-52, E03-REQ-52.1, E03-REQ-52.2, E03-REQ-62 | With a `Clock` of the test: a decision open 5 s with a reading that takes 0.4 s; 8 s with a first reading of 3 s and the rest at once; one that fails | Readings asked at 1, 2, 3, 4 and 5 s; at 1, 4, 5, 6, 7 and 8 s; on the thread that asked; an event for each, with that time; a failure's says that it is not the last, and the decision stays open; no real second goes by | `cargo test` |
| E03-REQ-52.3, E03-REQ-62 | A decision with a limit of 10 s and no answer, with a reading and with none | `TimedOut` at 10 s of that `Clock` | `cargo test` |
| E03-REQ-53, E03-REQ-53.1 | Each call open when the interface goes, and when the `Stop` is set | None, none, `Cancelled`, seen, stopped; each at once | `cargo test` |
| E03-REQ-50, E03-REQ-50.1, E03-REQ-51 | An address, in both languages: right and wrong with spaces, `0.0.0.0`, `192.168.01.20`, `256.1.1.1`, three and five parts, `::1`, other digits; `""` and `"  "` where empty may be and where not | The Python's error, character by character, or its value | Live test |
| E03-REQ-50, E03-REQ-50.1, E03-REQ-51 | A netmask, in both languages: `24`, `/24`, `024`, `0`, `32`, `33`, `" 33 "`, `255.255.255.0` with spaces, `255.0.255.0`, `0.0.0.255`, empty | The Python's error, character by character, or its value | Live test |
| E03-REQ-50, E03-REQ-50.1, E03-REQ-51 | A number, in both languages: at each end, past each end, right and wrong with spaces, `005`, `+5`, `-5`, `5.0`, other digits, past 64 bits, empty | The Python's error, character by character, or its value | Live test |
| E03-REQ-50.2 | A number and a netmask of 4,301 digits | Their reasons, where the Python has an unexpected error | `cargo test` |
| E03-REQ-54, E03-REQ-54.1, E03-REQ-54.2, E03-REQ-55 | A command of the test with two requests, the second one refused as the password changed: airOS 8 and 6, its address typed with `http://`, on its usual port and on another | The box, its question in both languages with the address of `recent.json`; then the requests of connecting's login and the second request alone; its value | `cargo test` |
| E03-REQ-54.3 | That command with a 403 after a good login, with no answer and with a 500 | The error, and no question | `cargo test` |
| E03-REQ-56, E03-REQ-56.1 | The question cancelled; a wrong password; then the same command again | The error, and no second question; no request after a cancel; the question at the next command | `cargo test` |
| E03-REQ-56 | A right password whose login gets no answer; then the same command again | The error of the connection; the command works, with no question, as the client kept the password | `cargo test` |
| E03-REQ-63, E03-REQ-63.1 | The settings of ping, traceroute and the speed test, before and after they are changed; those of another `Session` | The Python's defaults; what was given; the defaults | Live test |
| E03-REQ-63.2 | The speed test left with "Remember credentials" off and on | No user and no password, with the rest kept; all of it | `cargo test` |
| E03-REQ-47.5, INV-4 | A made-up password in each command, question, answer and `Session`; every file written while connecting and while asking again | It is in no `Debug` text and in no file | `cargo test` |
| INV-9 | Every new text of this story, with the released catalog; the Python's `es.json` | Its Spanish, as the `ux-epic` has it; unchanged | `cargo test` |
| E03-REQ-150 | `docs/design.md`, Where the Rust program differs from the Python one | It has the eight differences of the Notes, and no other of this story | Review |
| Must not change | `compare_programs.py`, `compare_journals.py`, `compare_random.py` and the two namespace suites with the Rust program; `git diff` of the story's commit | Exit 0; nothing in `airos_tui/`, `rust/units/` or `airos-tui-testing` | CLI, CI |

Verify: `cargo test -p airos-tui-flows` passes, where both programs connect to airOS 8 and 6 with the same requests and notices; a wrong password brings the form back with its reason; an antenna with only HTTP gets no password before a yes; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-01, E03-REQ-03, E03-REQ-40 to E03-REQ-56, E03-REQ-62, E03-REQ-63, E03-REQ-109 to E03-REQ-115, E03-REQ-150), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Component and state flows, AD-47, AD-49, AD-50, AD-51, AD-52, AD-53
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections session (C16), prompt (C17), live_readings (C18), interface_channel (C19)
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md#connecting
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md#just-connected
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md#asked-again-for-the-password
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, section Microcopy and accessibility
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-25 (the maintainer) — The `Prompt` that sends each question as an event and waits for its answer is built here, in `airos-tui-flows`, not in story 10. With the trait alone, the tests of E03-REQ-48, E03-REQ-52 and E03-REQ-53 would try only their own script. Story 10 keeps the thread, the commands' numbers and stops, and the drawing.
- Decision: 2026-12-25 (the maintainer) — `/api/warnings` goes after the backup's notice, as in the Python. C16 had it before. Tried with the Python: `/test_mode.cgi`, `/status.cgi`, the test's notice, the backup's notice, `/api/warnings`, the emergency's notice.
- Decision: 2026-12-25 (the maintainer) — `connect`'s own reads never ask for the password again. AD-49's question starts once connected.
- Decision: 2026-12-25 (the maintainer) — The contract gets what it lacked:
  - C16: the Data folder and the suggested user in `connect`'s `in`; the backup's notice before `/api/warnings`; the end `NotConnected` ("back to the list, nothing left to say").
  - C17: what `fill` and a field take (E03-REQ-47.3, E03-REQ-47.4), and when a reading starts (E03-REQ-52.1).
  - C18: `when` is the time when the reading was asked, as AD-52 counts Status's.
- Decision: 2026-12-25 (the maintainer) — Two titles that the `ux-epic` does not give are today's: "Please Set Up Your Device" for E03-REQ-42's notice, and "Could not log in" for E03-REQ-54's box.
- Decision: 2026-12-25 (the maintainer) — A stop during the login leaves no trace of the connection, also when the antenna took the password (E03-REQ-40.13): the user left before being told that it worked.
- Decision: 2026-12-25 (the maintainer) — The text of "Unexpected error" is the one that the Rust's catalog already has for a panic, "Something went wrong in this program. The details are in {path}." The Python's adds the error, and that what was prepared is still pending.
- Decision: 2026-12-25 (the maintainer) — The differences with the Python that go in `docs/design.md` (E03-REQ-150):
  1. The user and the password are asked in one form, with a refused login's reason in it. A cancel or an empty user does not end the program.
  2. The unencrypted warning is asked once for each address while the user tries passwords.
  3. Connecting can be stopped.
  4. A failed status or configuration after the login, or a slip of the program outside the notices, goes back to the list, where the Python ends.
  5. After connecting, a refused login asks for the password again.
  6. A number or a netmask of more than 4,300 digits typed in a field is a wrong value, where the Python has an unexpected error.
  7. The text of "Unexpected error".
  8. An antenna whose status has a `host` that is no object is named by its address, and one whose `devmodel` is no text is shown with no model, where the Python ends with an unexpected error. (The model was added in the review of the same day, by the maintainer: the Python ends there only in its main menu, after every read and notice.)
- Decision: 2026-12-25 (the maintainer) — What is only missing until its epic is no difference of 3.0.0, so it does not go there, as the `arch-epic` says of the daily check. So are the first setup (E08), and the notices with "Got it" alone and their last sentences (E04, E08).
- Decision: 2026-12-25 (the maintainer) — High risk, with an extra check: a fault planted in each request's place, in each notice, in each of `Prompt`'s rules and in the password asked again. Each one alone fails a test.
- Tried with the Python on its simulator, 75 connections: a refused login probes again and asks for HTTP again; a rejected first status is "Could not log in", and asks again; a test whose status fails gives "Error" and no word of the test.
- The client's limits fail only when a request gets no answer or the session is lost: a 500 leaves a board with no keys, on airOS 6 too.
- E03-REQ-109 to E03-REQ-115 are the program's: this story builds what they need as a flow, and story 11 shows it. `connect` tells its own "Connection error" and first setup; a failed status or configuration goes up, and the interface shows it.
- A stop waits for the client's call under way, not only for its request, as the client takes no `Stop`: a probe may still try HTTP, and a login ends with its status.
- C17 has no field whose list is asked to the antenna each time it opens, which the ping and the speed test need (EXPERIENCE.md, Ping, traceroute and speed test): story 15 adds it.
- The webs, the TLS front and the simulator of `airos-tui-io`'s `tests/common` serve here too. They cannot go to `airos-tui-testing`, which depends on no unit, and whose change gates again every unit that takes it. The plan says how both crates share one copy.
- `ui/`'s `Check` and `CheckAll` are plain function pointers, which cannot hold a number's range: story 10 changes them for C17's.
