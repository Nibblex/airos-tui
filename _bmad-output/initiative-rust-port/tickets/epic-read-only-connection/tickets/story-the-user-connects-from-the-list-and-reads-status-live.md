---
id: 11
type: story
title: "The user connects from the list and reads Status live"
parent: epic-read-only-connection
covers: [E03-REQ-46, E03-REQ-58, E03-REQ-78, E03-REQ-79, E03-REQ-96, E03-REQ-97, E03-REQ-99, E03-REQ-100, E03-REQ-108, E03-REQ-109, E03-REQ-110, E03-REQ-111, E03-REQ-112, E03-REQ-113, E03-REQ-114, E03-REQ-115, E03-REQ-116, E03-REQ-117, E03-REQ-118, E03-REQ-119, E03-REQ-120, E03-REQ-122, E03-REQ-137, E03-REQ-138, E03-REQ-139, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-149, E03-REQ-150]
invariants: [INV-1, INV-3, INV-4, INV-5, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, airos_tui/cli.py, airos_tui/screens/app.py, airos_tui/device/status.py, tests/compare_journals.py, docs/design.md, .github/workflows/release-rust.yml, .github/workflows/tests.yml, rust/RULES.md, rust/airos-tui/src/app/open.rs, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/app/state/came.rs, rust/airos-tui/src/app/state/mod.rs, rust/airos-tui/src/cli.rs, rust/airos-tui/src/lib.rs, rust/airos-tui/src/ui/bar.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/meter.rs, rust/airos-tui/src/ui/panel.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/connect.rs, rust/crates/airos-tui-flows/src/sections.rs, rust/crates/airos-tui-io/src/recent.rs, rust/units/device-status/src/port/rows.rs, rust/units/device-tools/src/port/align.rs, tests/_apart.py, tests/test_compare_journals.py]
after: [9, 10]
refined: true
hitl: false
risk: high
---

# The user connects from the list and reads Status live

## Description

`airos-tui` opens its screens: from the recent devices or an address the user logs in, sees the notices, reads Status live, and disconnects to the list or leaves. `compare_journals.py` learns C21's journeys and proves these steps against the Python, in CI too. Stories 12 to 16 add their screens and their cases to both.

## Requirements

It opens (C14):

- **E03-REQ-96 — The interface opens:** IF run with neither `--discover` nor `--active-scan`, THEN `airos-tui` shall open the interface, in place of E02-REQ-47's text.
- **E03-REQ-96.1 — Its help:** `--help` shall list C14's options of the interface, but `--wait`, each with the Python's text.
- **E03-REQ-96.2 — What it is:** `--help` shall describe the program with the Notes' text, which promises no change of an antenna.
- **E03-REQ-96.3 — The password:** `--help` shall end with the Python's "The password is asked on screen or taken from AIROS_PASSWORD."
- **E03-REQ-96.4 — Its usage:** Its usage line shall start with `airos-tui` alone, and have DEVICE and every option that `--help` lists.
- **E03-REQ-97 — The interface's command line:** `airos-tui` shall take C14's interface options, environment and exit codes.
- **E03-REQ-97.7 — One protocol:** The program shall give every connection of the run the `--http` or the `--https` of its command line.

The list before connecting:

- **E03-REQ-99 — The list:** Before connecting, the program shall show the list of EXPERIENCE.md#connect and send nothing until the user chooses.
- **E03-REQ-99.1 — Its groups:** The list shall show "Recent devices" while there is one, and then "Other ways".
- **E03-REQ-99.2 — Other ways:** "Other ways" shall have "Another address…", then "Forget these devices" with recent devices only, then "Program: colors and help".
- **E03-REQ-99.3 — No search yet:** Until story 12, the list shall show no row that searches.
- **E03-REQ-99.4 — A recent device:** Each recent device shall have a row with its address and its user, in the order of `recent.json`.
- **E03-REQ-99.5 — Its help line:** With the focus on a recent device, the help line shall say EXPERIENCE.md#connect's two sentences, with the user that Enter gives.
- **E03-REQ-99.6 — 99.6 — With no form:** IF Enter gives no user, or `AIROS_PASSWORD` skips the form, THEN that help line shall have the second sentence alone.
- **E03-REQ-99.7 — Read again:** WHEN the list comes back, the program shall read `recent.json` again.
- **E03-REQ-99.8 — 99.8 — Its row:** WHEN a connection with no session, the address box or "Program" goes back to the list, its row shall have the focus.
- **E03-REQ-99.14 — No row of its own:** IF that row is not there, or `DEVICE` started the connection, THEN the first row shall have the focus.
- **E03-REQ-99.9 — The bar there:** With no antenna, the bar shall show "airos-tui" with its version at the left and "not connected" at the right.
- **E03-REQ-99.10 — An address:** Enter on "Another address…" shall open a box with one field, with the Python's title and text.
- **E03-REQ-99.11 — What it starts with:** That field shall start with the last address tried, else the newest recent device's, else `192.168.1.20`.
- **E03-REQ-99.12 — Empty:** Until story 12, an address that is empty or blank shall go back to the list with nothing sent.
- **E03-REQ-99.13 — Its spaces:** The program shall connect to the typed address without the spaces around it, as the Python.
- **E03-REQ-100 — A device given:** WHEN `DEVICE` is given, the program shall skip the list and connect at once.
- **E03-REQ-100.1 — And then:** IF that connection ends with no session, THEN the program shall show the list.

Forgetting:

- **E03-REQ-108 — Forgetting asked:** WHEN the user chooses to forget the recent devices, the program shall ask first, with the focus on "Keep them".
- **E03-REQ-108.1 — Its text:** That question shall have the Python's text, with the number of devices and the file's path, and "Forget them" and "Keep them".
- **E03-REQ-108.2 — 108.2 — Forgotten:** WHEN the user chooses "Forget them", the program shall remove `recent.json`, and no other file.
- **E03-REQ-108.3 — Kept:** Any other answer shall leave `recent.json` and the list as they were.
- **E03-REQ-108.4 — Not removed:** IF `recent.json` cannot be removed, THEN the program shall show the system's error in a notice and keep the list as it was.
- **E03-REQ-108.5 — And the list:** After that, the list shall have no recent device and the focus on "Another address…".

Connecting:

- **E03-REQ-109 — One login form:** The program shall ask the user and the password in one form, as EXPERIENCE.md#connecting says.
- **E03-REQ-109.1 — Whose user:** The program shall connect with the user of `-u`, else the recent device's, else none.
- **E03-REQ-109.2 — The one suggested:** With no user, the form shall start with that of the session before, else `ubnt`.
- **E03-REQ-109.3 — For that address alone:** The user and the password typed for an address shall never be used for another one.
- **E03-REQ-110 — HTTP asked once:** The program shall ask the unencrypted warning once for each address while the user tries passwords there.
- **E03-REQ-110.1 — Its box:** That question shall have the warning's border, with the Python's whole text in its order.
- **E03-REQ-110.2 — Another connection:** WHEN the user connects again from the list, the program shall ask it again.
- **E03-REQ-111 — A wrong password:** IF the login is refused, THEN the program shall probe again and show the form, with the reason beside an empty password.
- **E03-REQ-112 — Other errors:** IF connecting fails otherwise, THEN the program shall show "Connection error" and go back to the list, keeping the address.
- **E03-REQ-113 — Esc in the form:** WHEN the user presses Esc in the login form, the program shall go back to the list.
- **E03-REQ-114 — AIROS_PASSWORD:** The program shall take `AIROS_PASSWORD` as the first try's password, and skip the form when the user is known.
- **E03-REQ-114.1 — Empty:** An empty `AIROS_PASSWORD` shall be a password, as in the Python.
- **E03-REQ-114.2 — With no user:** With `AIROS_PASSWORD` and no user known, the form shall ask the user, with the password's field already filled.
- **E03-REQ-114.3 — 114.3 — Until refused:** The program shall use `AIROS_PASSWORD` in each new connection until an antenna refuses it, and not another one typed in its place.
- **E03-REQ-114.4 — Used again:** WHEN a session ends, the program shall use `AIROS_PASSWORD` again, also after a refusal.
- **E03-REQ-115 — Back to the list:** IF the status or the configuration fails after the login, THEN the program shall show its notice and go back to the list.

Just connected, and the panel:

- **E03-REQ-116 — Status first:** WHEN the user has seen the notices, the program shall open Status.
- **E03-REQ-116.1 — Already drawn:** WHEN the login is done, the program shall draw the panel and the antenna's bar, under what comes over them.
- **E03-REQ-116.2 — 116.2 — First reading:** Until the session has its first `Snapshot`, Status shall show the Notes' headings and labels with `…` in place of each value.
- **E03-REQ-116.3 — Its focus:** Status shall open with the focus in it.
- **E03-REQ-116.4 — No session after all:** IF connecting ends with no session, THEN the panel and the antenna's bar shall go as the list comes back.
- **E03-REQ-46 — No daily check:** The Rust program shall not send `POST /api/fw/update-check` before E08.
- **E03-REQ-120 — The panel:** The panel shall show only the sections of this version that the antenna has.
- **E03-REQ-120.1 — This story's:** The panel shall have "Status" and, in a group of its own, "Program", on airOS 8 and on airOS 6.
- **E03-REQ-120.2 — Status beside it:** WHILE the panel has the focus on "Status", its place shall show the last status read, muted, with its age in its first heading.
- **E03-REQ-120.3 — 120.3 — An age:** An age shall count from when its status was asked, in whole seconds.
- **E03-REQ-120.6 — Its words:** It shall be "{seconds} s ago" up to 59 s, and "{minutes} min ago" from 60 s.
- **E03-REQ-120.4 — Program beside it:** WHILE the panel has the focus on "Program", its place shall show the `ux-epic`'s sentence of it.
- **E03-REQ-120.5 — Nothing asked:** Moving in the panel shall send no request (INV-1).

Status:

- **E03-REQ-58 — Status's first reading:** Status shall take the status read while connecting as its first reading, and read again 1 s after it was asked.
- **E03-REQ-58.3 — An old one:** WHEN Status opens with a status asked 3 s before or more, it shall show it muted, with its age, until the next answer.
- **E03-REQ-122 — Status:** Status shall show every row of the Python's Status, once, in the groups of EXPERIENCE.md#status.
- **E03-REQ-122.1 — One link:** On airOS 8 with one station, the first group shall be "Link with {name}", with EXPERIENCE.md#status's rows.
- **E03-REQ-122.2 — 122.2 — Its signals:** The signals, their meters and `{name}` shall be those that `align_link` gives.
- **E03-REQ-122.3 — Its latency:** "Latency" shall be the station's `tx_latency` in ms, as `device-stations` shows it, with no row if there is none.
- **E03-REQ-122.4 — 122.4 — Several links:** On airOS 8 with two stations or more, the first group shall be "Link", with the `ux-epic`'s sentence of how many.
- **E03-REQ-122.5 — 122.5 — airOS 6:** On airOS 6 with a `count` of 1 or more, or with none and a signal, that group shall be "Link", with EXPERIENCE.md#status's rows.
- **E03-REQ-122.6 — No link:** With no link, the first group shall be "Link", with the Python's "No link: …" sentence.
- **E03-REQ-122.7 — 122.7 — Its radio off:** IF its wireless interface is off, THEN Status shall show none of these groups, as "── Wireless ──" says that it is off.
- **E03-REQ-122.8 — The other groups:** After the link shall come "── Wireless ──", "Device", Ethernet, GPS, the other end's and the IP addresses, each when the Python shows it.
- **E03-REQ-122.9 — 122.9 — Its colors:** Each meter shall be in `{colors.ink}`, and no value in `{colors.ok}` or `{colors.warn}`.
- **E03-REQ-122.10 — Two in a row:** Two rows of a group shall share a line where the content has 70 columns and each fits its half.
- **E03-REQ-122.11 — A row that does not fit:** A row that shares no line shall show its whole value, on more lines if it needs them.
- **E03-REQ-122.12 — Scrolling:** ↑↓, PgUp, PgDn, Home and End shall scroll Status, with the `ux-epic`'s marks of the lines before and after.
- **E03-REQ-122.13 — In place:** WHEN a reading arrives, Status shall change its values and keep its scroll.
- **E03-REQ-122.14 — 122.14 — A status that it cannot show:** IF a unit refuses a status, THEN Status shall end its readings and say it once, as E03-REQ-93 does.
- **E03-REQ-122.15 — After it:** Status shall never show that status, but the last one that it could show, else `…`.
- **E03-REQ-122.16 — Entered again:** WHEN Status is entered again after that, it shall start with a request.
- **E03-REQ-122.17 — Connected devices:** "── Connected devices ──" shall come after the link's group, or first without it, each time the Python shows it.
- **E03-REQ-122.18 — A meter:** A meter shall be filled by its side's `percent`, and take what is left of its row, up to 40 columns.
- **E03-REQ-122.19 — The warnings:** The Python's rows that start with `⚠` shall be in `{colors.warn}`.

Its states:

- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-137.1 — 137.1 — The signal in the bar:** WHILE Status reads, the bar shall show the local signal of the last answer, or "{count} stations" with two links or more.
- **E03-REQ-137.2 — No signal there:** With no link, with old data, or with Status not open, the bar shall show no signal.
- **E03-REQ-138 — No answer:** WHILE a live section gets no answer, it shall keep its last data, muted, with the seconds since it.
- **E03-REQ-138.1 — 138.1 — From when:** Status shall show that state from 3 s after the last answer, or as soon as a read fails.
- **E03-REQ-138.2 — Its line:** Its first line shall say "No answer for {seconds} s. Still trying." in `{colors.bad}`, over the data.
- **E03-REQ-138.3 — 138.3 — Its seconds:** Those seconds shall be whole, 1 at least, from the last answer of any kind since Status was entered, or from entering it.
- **E03-REQ-138.4 — 138.4 — An answer that is an error:** IF the last answer was an error, THEN that line shall say its text until 3 s pass with no other.
- **E03-REQ-138.5 — Its data:** The rows and the meters shall be in `{colors.muted}`, with their age in the first heading.
- **E03-REQ-138.6 — 138.6 — Back by itself:** WHEN a status arrives, that line and the muted colors shall go, with the focus and the scroll as they were.
- **E03-REQ-139 — A password over a section:** WHEN the antenna refuses the session, the section shall show the password box over itself, as EXPERIENCE.md#asked-again-for-the-password says.
- **E03-REQ-139.1 — Not trying:** WHILE that box is open, Status shall not say that it is still trying.
- **E03-REQ-139.4 — Its time does not count:** WHEN that box closes with a password, those seconds shall start again.
- **E03-REQ-139.2 — Not given:** IF the user gives no password or the antenna refuses it, THEN "Access denied" shall take that line's place, over the muted data.
- **E03-REQ-139.3 — Until entered again:** From then on, Status shall send nothing until the user enters it again.

Program, disconnecting and leaving:

- **E03-REQ-119 — Program:** The program shall offer the colors, the panel, the help and its version in "Program", as EXPERIENCE.md#program says.
- **E03-REQ-119.1 — 119.1 — From the list:** "Program" opened from the list shall have no row of the panel.
- **E03-REQ-119.4 — Back from it:** Esc in "Program" shall go back to where it was opened from.
- **E03-REQ-119.2 — Its rows:** Each row shall say the value that is in use, also after `c` or Tab changed it.
- **E03-REQ-119.3 — Its version:** Enter on the version shall change nothing.
- **E03-REQ-117 — Disconnecting:** WHEN the user confirms Esc in the panel, the program shall disconnect and show the list with that antenna first.
- **E03-REQ-117.1 — The question:** Esc in the panel shall ask "Disconnect from {name}?", with "Disconnect" and "Stay", the focus on "Stay".
- **E03-REQ-117.2 — Staying:** Any other answer than "Disconnect" shall leave the session, the panel and its focus as they were.
- **E03-REQ-117.3 — 117.3 — Its row:** That list shall have its focus on that antenna, or on the first row if `recent.json` does not have it.
- **E03-REQ-118 — Leaving:** WHEN the user presses Esc in the list, the program shall end with status 0.
- **E03-REQ-118.1 — Esc alone:** ← in the list shall do nothing.

Texts and drawing:

- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-79 — The console font:** A test shall check that every drawn symbol is in the console font, or in its fallback table (AD-15).
- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-141.1 — A heading:** A group that the Python heads with `── {text} ──` shall have the system's heading with the catalog's words.
- **E03-REQ-141.2 — Its help:** `?` shall show each screen's sentence, the Python's introduction of it if it has one, and its keys.
- **E03-REQ-141.3 — The list's help:** The help of the list shall start with the Python's "Devices you connected to lately (…):" while there is one.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-142.1 — The Notes' ones:** `airos-tui-catalog` shall hold the new texts of the Notes, and none that this story leaves unused.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

The journeys (C21, AD-58):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-144.1 — What happens meanwhile:** A step shall be able to change the simulator, through its control API, before its keys.
- **E03-REQ-144.2 — 144.2 — What does not come:** IF a step's text, or a program's end, does not come in its time, THEN the script shall show its screen and exit with 2.
- **E03-REQ-144.3 — 144.3 — Nothing left:** The script shall leave no tmux server, program or simulator behind, also when a case fails or Ctrl+C ends it.
- **E03-REQ-144.4 — One at a time:** The script shall run one journey at a time, as their seconds are compared.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-147.1 — The Python twice:** With the Python in the Rust program's place, each journey shall be equal with the Python's keys and no named difference.
- **E03-REQ-147.2 — Seen to fail:** `tests/test_compare_journals.py` shall see each rule of E03-REQ-145 to E03-REQ-147 refuse a journal with a fault planted.
- **E03-REQ-147.3 — Status open:** Each journey shall keep Status open for 3 s, in a step that is not live.
- **E03-REQ-147.4 — Its rate:** The script shall refuse `status_every_second` where the mean time between those reads is not 1 s, within 20 %.
- **E03-REQ-147.5 — In their order:** `password_again_request` shall be the first request after `password_again_login`, taken out before `status_every_second`.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-148.1 — This story's cases:** The script shall have the six journeys of the table below.
- **E03-REQ-148.2 — In CI:** `tests.yml`'s `rust` job and `release-rust.yml` shall install tmux and dialog before the comparison.
- **E03-REQ-148.3 — Missing tools:** IF there is no tmux or no dialog, THEN the script shall name it and exit with 2.
- **E03-REQ-149 — The end compared:** Each journey shall end by leaving both programs.

What it writes:

- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.
- **E03-REQ-150.2 — 150.2 — No longer true:** `docs/design.md` and the doc comments of `rust/airos-tui` shall not say any more that the program only searches.

| Journey | Its steps | Its named differences |
| --- | --- | --- |
| A wrong password, then the right one | An address, HTTP taken, a wrong password, the right one, Status, leaving | `daily_check`, `status_every_second` |
| Only HTTP | An address, HTTP refused, the same address, HTTP taken, the password, Status, leaving | `daily_check`, `status_every_second` |
| A lost session, with another password | Connecting, Status, the panel; the simulator changes its password and forgets its sessions; Status; the new password (Rust); leaving | `daily_check`, `status_every_second`, `password_again_login`, `password_again_request` |
| A lost session | Connecting, Status, the panel; the simulator forgets its sessions; Status; leaving | `daily_check`, `status_every_second` |
| airOS 6 | Connecting over HTTP, Status, leaving | `status_every_second` |
| A closed port | `DEVICE` with a port that nobody has, "Connection error", another address, Status, leaving | `daily_check`, `status_every_second` |

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-5` (same data folder), `INV-7` (what the compiler checks: no `unsafe`), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (two languages).
- Must not change: the Python program and its catalog; what `--discover` and `--active-scan` print, send and exit with; the requests, their order and the rates of the flows of stories 8 and 9; the rules of the channel, the questions, the panics and the signals of story 10; the units and their recordings.
- Out, every search, the group "Found on your network", a found device's data and `--target`'s and `--ports`'s use: story 12. Their help is here, so it is true from that story on, before any release.
- Out, Stations, Graphs, Alignment, airView and Tools, the choice of a station, their places in the panel and the help that names what airOS 6 has in its web: stories 13 to 15.
- Out, connecting to another antenna from Tools, but for what `Owner` must give (story 15); the airOS 6 journey with Alignment and through the TLS front, and UJ-1 whole (story 14).
- Out, the buttons of the notices, the state of the changes in the bar and `--wait` (E04), first setup and the daily check (E08).
- Out, `bench.py`'s steps, README.md, the notes of the 0.x and the measures: story 16.

## Verification

"The program" is `airos-tui`'s interface with its real sections and its real session's thread, on the Rust simulator or on a web of written answers, with keys of the test and a `TestBackend`, or in a pseudo-terminal where the row says so. "A clock" is a `Clock` of the test. "Three sizes" are 98×30, 80×22 and 60×18, in both languages and both sets of colors.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-96, E03-REQ-97 | In a pseudo-terminal: `airos-tui`; with `--json`, `--timeout 5`, `--listen 5` and `--wait 20`; with `--lang es`; with `--debug`; `-- --discover`; and with SIGHUP, SIGTERM and Ctrl+C, in the list and in Status, and with no terminal | The list, in the language asked for; `debug.log`, and its line as the program ends; `-- --discover` connects to an antenna of that name; Esc in the list, exit 0; the signals, 129, 143 and 0; no terminal, 1 | `cargo test` |
| E03-REQ-96.1 to E03-REQ-96.4 | `--help` in both languages, beside the Python's | DEVICE, `-u`, `--http`, `--https`, `--target` and `--ports` with the Python's whole texts, in the usage line too; no `--wait`; the Notes' description; the password's sentence last | `cargo test` |
| E03-REQ-97.7 | `--http`, `--https` and none, each with DEVICE and then with a recent device, on a web with HTTP alone | HTTP and no question, twice; a TLS try alone and "Connection error", twice; the question, twice | `cargo test` |
| E03-REQ-99 to E03-REQ-99.4, E03-REQ-99.9 | `recent.json` with 0, 1, 10 and 11 devices, one with no user, and one that is no JSON; 5 s with no key, and ↑↓ over every row, at three sizes, in a namespace | The rows and groups; the focus on the first row, "Another address…" with no device; no row that searches; the bar; no connection made and no datagram sent | `cargo test`, `/proc/net/snmp` |
| E03-REQ-99.5, E03-REQ-99.6, E03-REQ-109.1 | A recent device with a user and one with none, with `-u` and without, with `AIROS_PASSWORD` and without; Enter on each | The help line names the user that the form then has; the second sentence alone with no user, or where no form comes | `cargo test` |
| E03-REQ-99.7, E03-REQ-99.8, E03-REQ-99.14 | The second of three devices, cancelled in its form; the same with "Another address…" and with "Program"; another program changes `recent.json` meanwhile, and takes that device out | The focus on the row that was chosen, wherever it is now; the other program's device in the list; the first row for the one that is gone | `cargo test` |
| E03-REQ-99.10, E03-REQ-99.11, E03-REQ-112 | The box as it opens: with nothing remembered, with devices, after a try that failed at another address, after a `DEVICE` that failed, and after forgetting | The Python's texts; `192.168.1.20`; the newest one; the address that failed, twice; `192.168.1.20`, or the last one tried | `cargo test` |
| E03-REQ-99.12, E03-REQ-99.13 | An empty address, one of spaces, a no-break space, and ` 127.0.0.170 ` | The list, with no connection made, for the first three; the last one connects, with no space in its form's title | `cargo test` |
| E03-REQ-100, E03-REQ-100.1, E03-REQ-99.14 | DEVICE with `recent.json` full: one that answers, one that does not, and one that is no address | No list before the progress; its form; the notice, and then the list with the focus on its first row | `cargo test` |
| E03-REQ-108 to E03-REQ-108.3, E03-REQ-108.5 | "Forget these devices" with one device and with three, and a `settings.json` beside them: Enter at once, Esc, and "Forget them" | "Keep them" has the focus; the file untouched for the first two; no file, no group and the focus on "Another address…" for the last one; `settings.json` as it was; the Python's text with the number and the path | `cargo test` |
| E03-REQ-108.4 | The same in a Data folder that cannot be written; and with the file already gone | The notice "Error" with the system's text, and the devices still there; the list without them, with no notice | `cargo test` |
| E03-REQ-109, E03-REQ-109.2, E03-REQ-109.3, E03-REQ-113 | An address typed: at first, after a session of `admin`, and after another address where `other` and a password were typed and nobody answered the login; Esc in the form | One form, with `ubnt`, with `admin` and with `ubnt`, no password in it, the focus on the user; the list, with nothing sent after the probe's requests | `cargo test` |
| E03-REQ-110 to E03-REQ-110.2 | A web with HTTP alone: taken, two wrong passwords, Esc, the same device again; at three sizes | One question for the three tries, and another for the next connection; the warning's border; "Do not connect" with the focus; the text whole, in its order | `cargo test` |
| E03-REQ-111, E03-REQ-112 | A wrong password; a port that nobody has; a login that gets no answer; a web that waits for its first setup | The probe again, and the form with the reason and no password; "Connection error" and its text; the same; the `ux-epic`'s notice; and then the list | `cargo test` |
| E03-REQ-114 to E03-REQ-114.2 | `AIROS_PASSWORD` right, wrong, empty and missing, each with `-u`, with a recent device and with a typed address | With the user known, no form until a refusal; with a typed address, the form with its password's field filled, which Enter sends; empty, sent as it is; missing, the form | `cargo test` |
| E03-REQ-114.3, E03-REQ-114.4 | `AIROS_PASSWORD` right for A and wrong for B: an antenna with no answer, then A; disconnect, then B, Esc in its form, then A; disconnect from A, then A. And a typed address whose form gets another password in place of it, refused, and then A | Sent to A; sent to B, and not sent again to A, which asks for it; sent to A after that session. And sent to A, as nobody refused it | `cargo test` |
| E03-REQ-115, E03-REQ-116.4 | The status, and the configuration, that fail after the login; Esc in "Reading…" | The panel as it reads; the notice, and none for Esc; the list with that antenna first, no panel, and "not connected" in the bar | `cargo test` |
| E03-REQ-116 to E03-REQ-116.3 | An antenna whose second status waits 1 s, with two notices, and one that waits 3 s; one with no notice; at three sizes | The panel, the bar and `…` under "Reading…"; the notices over the panel; then Status with the focus, with no key pressed in between: its values plain, or muted with their age until its next answer | `cargo test` |
| E03-REQ-46, INV-8 | Connecting to an airOS 8 with "Check for Updates" on | No `POST /api/fw/update-check` in the journal | Journeys |
| E03-REQ-120, E03-REQ-120.1, E03-REQ-120.5 | Connected to airOS 8 and to airOS 6; ↑↓ ten times in the panel, for 5 s | "Status", an empty row and "Program", and nothing else; no request while the panel has the focus | `cargo test` |
| E03-REQ-120.2 to E03-REQ-120.4, E03-REQ-120.6 | Esc from Status, then 59.9 s, 60 s and 125 s on a clock; Esc after 30 s with no answer; the focus on "Program" and back | The same rows, muted, with "59 s ago", "1 min ago" and "2 min ago", and no signal in the bar; "30 s ago" at once; the sentence; the rows again | `cargo test` |
| E03-REQ-58, E03-REQ-58.3 | On a clock: Status opens 0.4 s, 2.9 s and 3 s after its status was asked; and 60 s after, behind a notice, with an answer that takes 2 s; then 10 s open | The values at once, plain for the first two, and the next request at 1 s or at once; the values muted with their age, one request at once, and its answer in plain colors; then a request each second, and no other | `cargo test` |
| E03-REQ-122, E03-REQ-122.8, E03-REQ-122.17 | Each status of the unit's recordings and of the simulator, and 200 random ones with fields missing, on both webs, with the NTP client on and off, a Location and a GPS board: both sides with the same `full_version`, `ntp`, `cfg` and `board` | The rows of the Python's `format_status`, labels and values, each once, but for the ones that E03-REQ-122.1, 122.4 and 122.6 add; the groups in their order | Live test |
| E03-REQ-122 | The program connected to an antenna with its NTP client on, its coordinates in its configuration alone and a GPS board | "NTP", "Distance (coord.)", GPS and the full firmware version | `cargo test` |
| E03-REQ-122.1 to E03-REQ-122.3, E03-REQ-122.9, E03-REQ-122.18, E03-REQ-122.19 | airOS 8 with one station: as an access point and as a station; with a `tx_latency` of 0 and with none, with no remote signal, with `rssi` 0, 18, 36 and 40, and with coordinates that do not match; at three sizes | The group with its rows, and both warnings in `{colors.warn}`; `align_link`'s name and signals, "-" for none; meters of 40 columns or what is left, at none, half, whole and whole, in `{colors.ink}`; "0 ms", and no "Latency" | `cargo test` (`TestBackend`) |
| E03-REQ-122.4 to E03-REQ-122.7, E03-REQ-122.17 | airOS 8 with 0, 2 and 41 stations, and off with 2 still listed; airOS 6 with `count` 0, 1, 2 and none, with a signal and without, with a `sta`, and off | "No link: …"; the number and up to 40 devices; those devices and no group of the link; airOS 6's rows with one meter, or "No link: …"; its `sta` after them | `cargo test` (`TestBackend`) |
| E03-REQ-122.10, E03-REQ-122.11 | At 98×30, 98×30 with the panel hidden, 80×22 and 60×18: a value as wide as its half and one column wider, in ASCII and in characters of two columns; a name of 80 columns; a warning | Two in a row only where the content has 70 columns and both fit; every value whole; the warning on lines of its own | `cargo test` (`TestBackend`) |
| E03-REQ-122.12, E03-REQ-122.13 | At 60×18: each key; three readings while it is scrolled, one with fewer rows than the scroll; at a size where all fits | The marks with their numbers; the same first line, or the last page; no mark | `cargo test` |
| E03-REQ-122.14 to E03-REQ-122.16 | A status whose `wireless` is a list: after a good one, and as the one read while connecting; then good ones | "Unexpected error" once, `last-error.txt`, no request after it; the last good rows, muted, with their age, or `…`, also beside the panel; entered again, a request at once and its rows | `cargo test` |
| E03-REQ-137.1, E03-REQ-137.2 | Status open with one station and two readings of other signals; with no, two and three stations; with its radio off and one still listed; on airOS 6 with `count` 1 and 2; left for the panel; with no answer; and under "Access denied" | "-58 dBm" and then "-61 dBm"; nothing, "2 stations" and "3 stations"; nothing; the local signal and "2 stations"; and nothing in the last three | `cargo test` |
| E03-REQ-138 to E03-REQ-138.3, E03-REQ-138.5, E03-REQ-138.6 | On a clock, the next answer 2.9 s, 3 s and 12 s after the last one; a web that refuses the connection, and one that answers again; the same as Status is entered 5 min after its last reading | Nothing said at 2.9 s; the line at 3 s, its number each second, or at once for the refusal, with 1 at least; the data muted with their age; plain again, with the same focus and scroll; the count from the entry, the age from the data | `cargo test` |
| E03-REQ-138.4 | A read answered with a 500, with no JSON, and with 403 after a good login; and then one that nobody answers | The Python's text of each in that line, and the next read 1 s after; the seconds since that answer from 3 s on, and no longer its text | `cargo test` |
| E03-REQ-137, E03-REQ-139 to E03-REQ-139.4 | The session lost and the password changed, 10 s on a clock with the box open; then the right one, with an answer that takes 2 s; a wrong one; Esc; and Status entered again | The box over Status, with no request and no "Still trying"; the reading goes on, with nothing said of those 10 s; "Access denied" in a notice and in the line, over the muted data, and no request for 60 s; it asks again | `cargo test` |
| E03-REQ-119 to E03-REQ-119.4 | "Program" from the list and from the panel, at three sizes: Enter on each row, `c` and Tab in it, and Esc | Three rows and four; the colors changed and kept in `settings.json`; the panel as Tab leaves it; the help; nothing for the version; the list, and the panel | `cargo test` |
| E03-REQ-117 to E03-REQ-117.3 | Esc in the panel, on "Status" and on "Program": Enter at once, Esc, "Disconnect"; with a status that waits 2 s; `recent.json` with that antenna third as another program left it, with one connected as `http://127.0.0.170:80/`, and in a Data folder that cannot be written | The question with the bar's name; nothing changed and nothing sent; "Disconnecting…", and the list with that antenna first and with the focus; the first row for the last one | `cargo test` |
| E03-REQ-118, E03-REQ-118.1 | In a pseudo-terminal: ← and then Esc in the list, at first and after a session | Nothing for ←; exit 0; the terminal as it was | `cargo test` |
| E03-REQ-78, E03-REQ-79 | The list, the address, the forgetting, Program, Status in each of its states, and the question of disconnecting, at three sizes | Every text whole, scrolled or cut with `…` and whole in the help line; every symbol in the console's font or in the fallback table | `cargo test` (`TestBackend`) |
| E03-REQ-141 to E03-REQ-143, INV-9 | Each text of this story's screens and of `?` on each one, with the released catalog; the catalog | The Python's msgid where it has one; the Spanish of the `ux-epic`'s table and of the Notes; no entry that nothing uses among those of E02-REQ-47 and the old `--help` | `cargo test` |
| E03-REQ-144 to E03-REQ-149 | `compare_journals.py`, with the six journeys and the searches of today | "equal" for each, exit 0; both programs ended with 0; no process and no socket of tmux left | CLI, CI |
| E03-REQ-144.2, E03-REQ-144.3, E03-REQ-148.3 | A program of the test that shows nothing, and one that does not end; Ctrl+C in the middle of a journey; a PATH with no tmux, and one with no dialog | That screen, and exit 2, twice; nothing left; the tool's name, and exit 2 | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-145 to E03-REQ-147, E03-REQ-147.2, E03-REQ-147.4, E03-REQ-147.5 | Journals written by hand: equal; two requests in another order; one more, one fewer; in a live step another first request, and a mean 19 % and 21 % longer; a named difference that is missing, one too many, and one that is not named; Status's reads 0.5 s and 1.3 s apart; a new login with nothing after it | Equal for the first and for 19 %; a difference told for each other one, with its step | `tests/run.py` |
| E03-REQ-147.1, E03-REQ-147.3 | `--rust "python3 -m airos_tui"`, and a copy of it that sends one more status on entering Status | Equal; exit 1, with that request | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-148.2 | Both workflows on a push to `rust-port` | The journeys run on both architectures, and on the static binaries | CI |
| E03-REQ-150, E03-REQ-150.2 | `docs/design.md`, `rust/airos-tui/src/lib.rs`; `airos_tui/`, `airos_simulator/` and `rust/units/` in the story's commit | The differences of the Notes, and no other of this story; no sentence that says the opposite; nothing changed in the three folders | Review |
| INV-4 | `AIROS_PASSWORD` and a typed password, both made up, through a filled form, a refusal, a panic and `--debug` | In no file, no standard error, no `Debug` text and no cell of the screen | `cargo test` |

Verify: in a terminal, `airos-tui` on the simulator goes from its address to Status with a wrong password in between, disconnects to the list with that antenna first, and leaves with 0; `python3 tests/compare_journals.py` finds its six journeys equal, but for C21's named differences; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-46, E03-REQ-58, E03-REQ-78, E03-REQ-79, E03-REQ-96 to E03-REQ-100, E03-REQ-108 to E03-REQ-122, E03-REQ-137 to E03-REQ-150), Notes
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Foundation, Connect, Writing an address, Forgetting the recent devices, Connecting, Just connected, Asked again for the password, Status, Program, Disconnecting and leaving, State patterns
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections Component and visual deltas, Microcopy and accessibility
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, pictures E3, E4 and E12
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections What each section reads, and when, Component Patterns, State Patterns, Interaction Primitives, Responsive & Platform
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, sections Layout & Spacing, Components
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, pictures 1, 2, 9 and 13
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-49, AD-50, AD-52, AD-54, AD-55, AD-58, Differences with the Python
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections session (C16), prompt (C17), interface_channel (C19), data_folder (C20), journeys (C21), command_line (C14, amended)
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-28 (the maintainer) — The rows that search are not shown until story 12. The address box has today's text already, and an empty address goes back to the list until then (E03-REQ-99.3, E03-REQ-99.12). No release comes between both stories.
- Decision: 2026-12-28 (the maintainer) — Beside the panel, Status shows the last status with its age (E03-REQ-120.2), as the UX system's table says. The `ux-epic` said a sentence.
- Decision: 2026-12-28 (the maintainer) — `AIROS_PASSWORD` goes on in each connection until an antenna refuses it, and is used again after each session (E03-REQ-114.3, E03-REQ-114.4). With a typed address and no `-u`, the form comes first: the Python goes on with the user of a recent device that failed before.
- Decision: 2026-12-28 (the maintainer) — A live section says that nobody answers from 3 s, or as soon as a read fails, and an answer that is an error says its own text (E03-REQ-138.1, E03-REQ-138.4). A request takes up to 12 s to fail.
- Decision: 2026-12-28 (the maintainer) — `--help` says what this version does, with a new text, and gives `--target` and `--ports` the Python's texts, which name the searches of the screens.
- Decision: 2026-12-28 (the maintainer) — Six journeys, three more than the entry's: a session that comes back by itself, airOS 6 over HTTP, and a closed port. Story 14 makes airOS 6's longer.
- The new texts, for `airos-tui-catalog`, beside the `ux-epic`'s table:

| Where | English | Spanish |
| --- | --- | --- |
| The bar, with no antenna | not connected | sin conexión |
| The bar, with several stations | {count} stations | {count} estaciones |
| `--help` | Finds Ubiquiti airMAX antennas (airOS 8 and 6), connects to them and shows their status. This version changes nothing in them. | Encuentra antenas Ubiquiti airMAX (airOS 8 y 6), se conecta a ellas y muestra su estado. Esta versión no cambia nada en ellas. |

- The differences with the Python that go in `docs/design.md` (E03-REQ-150), beside those that stories 8 to 10 wrote:
  1. Disconnecting goes back to the list, with that antenna first. The Python's "Exit" ends the program.
  2. Status opens by itself after connecting. The Python opens its menu.
  3. Status starts with the link: both signals with their meters, and the latency, which the Python's lacks. The rows that it gathers leave their groups, and the device's go after the wireless ones.
  4. When a read of Status fails, or takes 3 s, its last data stay, muted, with a line that says why, and it goes on trying. The Python shows the error in a box.
  5. `AIROS_PASSWORD` after a session and with a typed address, as the decision above says. In the Python a session is the last one, but for the switch from Tools.
  6. What was typed for an address stays there. After a connection error the Python goes on with that user and that password for the next one, and asks for neither.
  7. A `recent.json` that cannot be removed is told in a notice, and the list stays. The Python ends with a traceback.
  8. After forgetting the devices, the address box starts with `192.168.1.20`, or with the last address tried. The Python still offers the newest one that was forgotten.
  9. With no recent device the program starts in the list, with its other ways. The Python starts in the address box.
- Decision: 2026-12-28 (the maintainer) — The nine differences and the three new texts are accepted, and the story stays whole: its journeys are its proof against the Python.
- What Status shows before its first `Snapshot` (E03-REQ-116.2) is what both webs have: "Link" with "Distance"; "── Wireless ──" with "Mode", `SSID` and "Frequency"; "Device" with "Name", "Model", `Firmware` and "Running for".
- The sentence of several stations names "Stations", which comes with story 13, before any release.
- High risk: it is the first story that connects to an antenna from the screens, and every later journey runs on its comparison. Extra check: a fault planted in each rule of `AIROS_PASSWORD`, of the list, of Status's groups and states and of the comparison, each one alone fails a test.
- Tried with the Python on 2026-12-28, in tmux inside `unshare -rn`, on the Rust simulator: its six journeys took about a minute in all. A refused login probes and asks for HTTP again. A lost session is `GET /status.cgi` 403, `POST /api/auth`, `GET /status.cgi`; with another password, the login gets 403 and "Access denied". airOS 6 sends no daily check.
- The simulator has to change its password before it forgets its sessions: Status reads each second, and would log in with the old one in between.
- The control API's `sessions` takes `{"clear": true}`; `{}` clears nothing.
- What the code lacks for this:
  - `App::new` shows its owner's start and sends nothing: `DEVICE` has no way to connect at once.
  - A `Connect` that ends with no session does not reach the section that sent it, and does not say whether the login was refused.
  - The panel comes only as `Connect` ends with a session, with the focus in it, and no section is entered.
  - Esc in the panel does nothing. The questions of disconnecting and of forgetting are the interface's, not a flow's, and `Act` has no way to ask one, nor to change the colors, the panel or the help.
  - A section gets what its command gives, never the `Snapshot`. `format_status` takes also the full version of the login, whether the NTP client is on, and the board.
  - The bar's signal is always none.
  - `ask_http`'s box is a plain one: a `Decision` has the warning's border only with `warnings`, which go after its text, each with its mark. C17's `Decision` gets whether it is a warning.
  - The session keeps every status that answered, also one that a unit refuses, and `read_status` gives it first: without E03-REQ-122.16 Status would never read again.
- What changes in the contract with this: C17's `Decision` (above); C19's `Snapshot`, with the full version of the login and its airOS; C21's steps, with what is done to the simulator before the keys and how long a step that is not live stays open.
- `Reading` has the time when it was asked, not when it arrived: E03-REQ-138.3 counts from the arrival, or an antenna that takes 2 s would look as if it did not answer.
- The password and Status are one step: the Rust program opens Status by itself, so what it reads there would fall on either side of a cut.
- No journey has a live step yet, as the Python reads Status once: E03-REQ-146 is proved with journals written by hand, and with story 14's Alignment.
- A request that is not repeated after the new password looks in the journal as Status's next read. `airos-tui-flows`'s `the_password_is_asked_again` proves the repeat.
- tmux runs as root in the namespace, and `-L` puts its socket in `/tmp/tmux-0`: give it a `TMUX_TMPDIR` in the case's folder. `_apart.result_of` has no time limit, and `_apart.verdict` starts every case at once.
- `compare_journals.py` runs with the Python in the Rust program's place in `tests/test_compare_journals.py`, so the journeys need the keys of the program that runs, not of the place that it takes (E03-REQ-147.1).
- Of the jobs that run `tests/run.py`, only `suites-rust-sim` has tmux and dialog.
- `AGENTS.md` says what `compare_journals.py` needs; it gets tmux and dialog.
- `ui::text::wrap` does not indent what follows a bullet. No help of this story has one; story 12's hints are the first.
