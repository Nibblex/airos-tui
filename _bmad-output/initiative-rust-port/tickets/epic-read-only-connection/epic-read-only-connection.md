---
type: epic
title: "Read-only connection"
parent: initiative-rust-port
covers: [E03, CAP-3, CAP-4, CAP-5]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md]
after: []
refined: true
risk: high
---

# Read-only connection

## Description

The base of the new interface (ratatui on crossterm, AD-15), the connection screen with recent devices and login, the Session in `airos-tui-flows`, the antenna's own Device Discovery, and every screen that only reads: status, stations, graphs, alignment, airView, site survey and the network tools ([PRD, E03](../../prd-rust-port/prd-rust-port.md#e03-read-only-connection)). It gates `device-templates`, `device-netmode`, `device-services`, `device-wireless`, `device-firmware`, `device-system`, `device-status`, `device-stations`, `device-graphs`, `device-airview` and `device-tools` ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)).

## Outcome

The maintainer checks a link and aims an antenna from the uConsole without changing anything (UJ-1), in 15 MB or less and at half the Python's CPU on airView or less (OKR-2, OKR-3 Passable).

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-2 — Memory | Peak resident memory (VmHWM) of the program's process in the session | 34 MB (31 MB once connected) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py` on the uConsole, at each release from E03 on | 2, 10, 16 |
| OKR-3 — Live CPU | Mean CPU of the program's process over each 60 s airView window (waveform, then waterfall), as a share of the Python version's; each window must meet the band | Waveform 14.7 %, waterfall 14.8 % of one core | ≤ 50 % of the Python's (about 7.4 % of one core) | ≤ 20 % of the Python's (about 2.9 %) | ≤ 10 % of the Python's (about 1.5 %) | `bench.py` on the uConsole, at each release from E03 on; the graphs (0.6 % today) are reported, not graded | 2, 5, 9, 10, 14, 16 |

Counter-metrics owned here: the live screens read at each web's rate (status every 1 s with its last 120 points; airView every 800 ms, or 400 ms when nothing was new, with its last 24 reads); the time to the connection screen, median of 20 runs, is no slower than the Python's 600 ms; and nothing of 2.1.1 in this epic's scope is left out.

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6.
- **INV-2 — Done at the gate:** IF `rust-anything gate` has not passed on a unit, THEN the builder shall not mark that unit done.
- **INV-3 — No traffic to real devices:** IF the maintainer has not authorized it for the current task, THEN the agent shall not send traffic to a real device or network.
- **INV-4 — No secrets in files:**
  - Contributors and agents shall keep passwords, keys and other secrets out of the code, fixtures, documents and logs.
  - The Rust version shall create its backups, `debug.log` and `recent.json` readable only by their user.
- **INV-5 — Same data folder:** The Rust version shall read and write the files of `~/.local/share/airos-tui/` (or `$XDG_DATA_HOME/airos-tui/`) in the Python version's formats.
- **INV-6 — Nothing else to install:** The `airos-tui` executable shall run with no Python interpreter, `dialog` or `whiptail` on the host.
- **INV-7 — What the compiler checks:**
  - The released Rust code shall contain no `unsafe`.
  - The released Rust code shall pass `cargo clippy -- -D warnings`.
- **INV-8 — Nothing leaves the user's networks unasked:** IF the user has not asked for a firmware check, download or release notes, THEN the Rust version shall send nothing beyond the user's networks.
- **INV-9 — Two languages:** The Rust version shall show every user-facing text in the language the user chose, English or Spanish.

## Requirements

The ground of E03's code (AD-47, AD-48, AD-56; C11, C15):

- **E03-REQ-01 — Rules of order:** `rust/airos-tui/tests/modules.rs` shall check `airos-tui`, `airos-tui-io` and `airos-tui-flows` for module circles, files over 600 lines and `ui/`'s imports.
- **E03-REQ-02 — Modules in subfolders:** `modules.rs` shall name each module by its file's path, with `mod.rs` as its folder's module and `super::` as its parent.
- **E03-REQ-03 — Long functions:** Clippy shall deny any function of more than 100 lines in `airos-tui`, `airos-tui-io` and `airos-tui-flows`.
- **E03-REQ-04 — The simulator's rules:** `airos-tui-sim` shall keep the rules of E01-REQ-64 and E01-REQ-65, with its three functions of more than 100 lines.
- **E03-REQ-05 — A file at the limit:** IF a story brings a file of `src/` past 600 lines, THEN that story shall divide the file by what it does.
- **E03-REQ-06 — No client in `ui/`:** The modules of `airos-tui/src/ui/` shall use neither `airos_tui_io::airos`, `airos_tui_io::http` nor `DeviceLimits`.
- **E03-REQ-07 — Where a helper goes:** The builder shall put each helper of Python in the first place of AD-48's order that serves.
- **E03-REQ-08 — No place left:** IF none of AD-48's four places serves, THEN the builder shall stop and ask the maintainer to sign a `[[size]]` decision.
- **E03-REQ-09 — Helpers compared:** Each helper of Python ported to Rust shall have a test in its unit that compares it with CPython.
- **E03-REQ-10 — Public names:** Each of the eleven modules shall list in `__all__` its public names and those that C15 gives it.
- **E03-REQ-11 — Seam checked:** `tests/test_layers.py` shall check the eleven `unit_seam` lines of E03's `contract.yaml`, uncommented in the commit that adds the `__all__`.
- **E03-REQ-12 — Clock in the searches:** `discover` and `listen_neighbors` shall take a `Clock`, as `active::scan` does.
- **E03-REQ-13 — A search's progress:** `active::scan` shall report the addresses asked, of how many, and whether it is the second round.
- **E03-REQ-14 — One stop per search:** Each search that the interface starts shall end on its own `Stop`, never on `stop_at_ctrl_c`.

The eleven units (AD-36, AD-37, AD-57; C15):

- **E03-REQ-15 — Gated units:** Each of the eleven units shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E03-REQ-16 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E03-REQ-17 — Configurations recorded:** Each recording of a unit that takes `Config` shall hold its configurations from a `domain`, never from `--from-tests`.
- **E03-REQ-19 — What the bridge drops:** The plan of each unit's story shall list every name that `bridge` left out.
- **E03-REQ-20 — Configurations given back:** Each function kept out of the recording because it gives, copies or changes a `Config` shall have a test that compares it with the Python.
- **E03-REQ-21 — Firmware's I/O:** `device-firmware`'s eight functions of C15's `stays_in_python` shall stay in Python.
- **E03-REQ-22 — The live screens' classes:** `ChartData`, `LinkGraphs`, `AirviewData` and `AirviewSession` shall be ported with no I/O, with the functions that take them.
- **E03-REQ-23 — Classes compared:** Each of those four classes shall have a test that compares its state and drawn text with the Python's after each step.
- **E03-REQ-24 — Hard sequences:** Those tests shall give both programs the same random answers, with failures, repeated data and missing fields.
- **E03-REQ-25 — airView asks nothing:** `AirviewSession` shall say whether it wants the status and give its interval, and send no request.
- **E03-REQ-26 — No I/O in a unit:** The Rust port of each unit shall open no socket, file or process.
- **E03-REQ-27 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.

The client (AD-46, AD-49, AD-61; C8, C9, C10, C20):

- **E03-REQ-28 — Files by pages:** `airos-tui-io/src/airos/` shall replace `airos.rs`, with one `impl AirOS` block in each file of AD-46's table.
- **E03-REQ-29 — E03's methods:** `AirOS` shall have the methods that C9's `built_in_E03` lists.
- **E03-REQ-30 — The Python's requests:** Each method of `AirOS` shall send the requests that the Python's method sends, in its order (INV-1).
- **E03-REQ-31 — Methods compared:** Each new method of `AirOS` shall have a test that compares what it gives with the Python's, on the same simulator.
- **E03-REQ-32 — One request at a time:** `request`, and neither `raw` nor `login`, shall take the client's turn lock.
- **E03-REQ-33 — A lost session:** WHEN the web session was lost, `request` shall log in again once, inside its turn, as the Python's `_req`.
- **E03-REQ-34 — Which refusal:** `Error::Auth` shall carry `Refused` for a login's refusal and `Rejected` for a request refused after a good login.
- **E03-REQ-35 — A shared client:** From `connect` on, every method of `AirOS` shall take `&self`.
- **E03-REQ-36 — Locks after a panic:** Each lock of the client shall recover from a panic of the thread that held it.
- **E03-REQ-37 — The largest answer:** IF a body passes 16 MiB, THEN `AirOS` shall stop reading and give `BadAnswer`.
- **E03-REQ-38 — The active search's limit:** The active search shall keep cutting a body at 65,536 bytes and going on.
- **E03-REQ-39 — Forgetting:** `recent::forget_devices` shall remove `recent.json`, as the Python's `forget_devices` does.

The session's flows (AD-49, AD-51, AD-52; C16, C17, C18):

- **E03-REQ-40 — Connecting's order:** `Session::connect` shall send C16's requests in C16's order (INV-1).
- **E03-REQ-41 — HTTP decided first:** IF only HTTP answers and nobody asked for HTTP, THEN `connect` shall ask a decision before any password.
- **E03-REQ-42 — A first setup:** IF the antenna waits for its first setup or keeps its factory password, THEN `connect` shall say so and end.
- **E03-REQ-43 — Status or configuration:** IF the status or the configuration fails after the login, THEN `connect` shall end with that error.
- **E03-REQ-44 — Other reads:** IF the limits, test mode or the warnings fail after the login, THEN `connect` shall go on as C16's `reading_fails` says.
- **E03-REQ-45 — Notices:** `connect` shall tell C16's notices in C16's order, each with "Got it" alone.
- **E03-REQ-46 — No daily check:** The Rust program shall not send `POST /api/fw/update-check` before E08.
- **E03-REQ-47 — Prompt's calls:** `Prompt` shall have C17's five calls, each with the answers that C17 gives it.
- **E03-REQ-48 — A form's errors:** `fill` shall give no value while an error of its check of all fields remains.
- **E03-REQ-49 — A form's warnings:** IF a form's check gives a warning, THEN the interface shall ask "Use this value anyway?" before `fill` gives the values.
- **E03-REQ-50 — Field checks:** `airos-tui-flows::fields` shall check an address, a netmask and a number with the words of `_ask_ip`, `_ask_mask` and `_ask_int`.
- **E03-REQ-51 — Checks compared:** A live test shall drive `_ask_ip`, `_ask_mask` and `_ask_int` with a scripted UI and compare each error and each value.
- **E03-REQ-52 — A reading in a decision:** WHILE a decision with a reading is open, `decide` shall call that reading every second on the session's thread.
- **E03-REQ-53 — The interface gone:** IF the interface is gone, THEN `Prompt` shall cancel every question and stop every progress.
- **E03-REQ-54 — The password asked again:** WHEN a command gets `Refused` after connecting, the flow shall ask "Password of {user} on {target}:" through `Prompt`.
- **E03-REQ-55 — The new password:** WHEN the user gives it, the flow shall log in with connecting's login requests and send the refused request once more.
- **E03-REQ-56 — Refused again:** IF the user cancels, or the antenna refuses again, THEN the command shall end with the error.
- **E03-REQ-57 — One loop:** `airos-tui-flows::live` shall run every repeated reading of E03 at the rate and with the end of AD-52's table.
- **E03-REQ-58 — Status's first reading:** Status shall take the status read while connecting as its first reading, and read again 1 s after it was asked.
- **E03-REQ-59 — No reading meanwhile:** WHILE the password question is open, the live loop shall start no reading.
- **E03-REQ-60 — A cancel stops:** IF the user cancels that question in a live section, THEN its loop shall end and send nothing until it is entered again.
- **E03-REQ-61 — Discovery's pauses:** Device Discovery shall sleep its fixed pauses on the `Clock`, with its command's `Stop`.
- **E03-REQ-62 — No real seconds:** The live loop and the flows shall take a `Clock`, so that their tests wait for no real second.
- **E03-REQ-63 — A tool's settings:** The `Session` shall keep what each tool was given while it lasts, and a password only when the user asks (INV-4).
- **E03-REQ-64 — The speed test's stop:** WHEN the user stops the speed test, its flow shall send its stop, as the Python does.
- **E03-REQ-65 — The pings' thread:** The speed test's pings shall run on a helper thread that takes the turn lock and ends with its command's `Stop`.
- **E03-REQ-66 — No question from a helper:** IF a helper thread gets an error, THEN it shall end without asking anything.
- **E03-REQ-67 — Another antenna:** WHEN the user connects to another antenna from Tools, the flow shall give `Switch` only if `reachable` reaches its web.

The interface's ground (AD-53, AD-54, AD-55; C20):

- **E03-REQ-68 — Its own terminal:** The program shall never call `ratatui::init`, `ratatui::run` or `ratatui::restore`.
- **E03-REQ-69 — The terminal left:** WHEN the program ends or panics, a guard's `Drop` shall leave raw mode and the alternate screen.
- **E03-REQ-70 — One panic hook:** The program shall have one panic hook, `airos-tui-io::panic`'s, which writes `last-error.txt` and nothing on the screen.
- **E03-REQ-71 — Nothing printed:** WHILE the screen is on, the program shall write nothing on standard output or standard error.
- **E03-REQ-72 — The tokens:** `ui/theme.rs` shall hold DESIGN.md's tokens for both sets of colors, in 256 and in 16 colors.
- **E03-REQ-73 — Colors in one place:** No module but `ui/theme.rs` shall name a color.
- **E03-REQ-74 — Glyphs in one place:** Every symbol that a screen draws, and every drawn text, shall pass through `ui/glyphs.rs` and its fallback.
- **E03-REQ-75 — The fallback:** The fallback shall be on when `TERM` starts with `linux`, or tmux's `#{client_termname}` does.
- **E03-REQ-76 — 16 colors:** The program shall use the 16 colors with the fallback, or when `available_color_count()` gives fewer than 256.
- **E03-REQ-77 — The antenna's text:** The program shall drop NUL, draw a tab as a space, and draw any other control character as `?`.
- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-79 — The console font:** A test shall check that every drawn symbol is in the console font, or in its fallback table (AD-15).
- **E03-REQ-80 — Colors remembered:** WHEN the user changes the colors, the program shall write `settings.json` as C20 says (INV-4, INV-5).
- **E03-REQ-81 — No settings:** IF `settings.json` is missing, unreadable or holds another `colors`, THEN the program shall use the dark colors, with no message.
- **E03-REQ-82 — Names kept:** The program shall keep the names of `settings.json` that it does not know.
- **E03-REQ-83 — Not written:** IF `settings.json` cannot be written, THEN the colors shall change for this run only, with no message.

The channel and the command line (AD-50, AD-53, AD-56; C14, C19):

- **E03-REQ-84 — Keys at once:** The interface shall wait at most 50 ms for a key, and draw only when something changed.
- **E03-REQ-85 — Only the session asks:** Only the session's thread, and its command's helper thread, shall send requests to the antenna.
- **E03-REQ-86 — Numbered commands:** Each command shall carry its number and its own `Stop`, which is set when the user leaves its section.
- **E03-REQ-87 — Nothing cut:** The program shall let a request already sent end before it starts the next command.
- **E03-REQ-88 — Dropped events:** The interface shall drop the events of a command that it left, but for its `Snapshot` and its `Ended`.
- **E03-REQ-89 — Disconnecting:** WHEN the user disconnects, the session's thread shall end its command, write `recent.json` and give `Ended`.
- **E03-REQ-90 — One writer:** A new connection, a search before connecting and the user's leaving shall wait for the last session's `Ended`.
- **E03-REQ-91 — A panic in a command:** IF a command panics, THEN the program shall keep the session as it was before that command and say that it failed.
- **E03-REQ-92 — A second panic:** IF a second panic follows with no drawing between both, THEN the program shall leave the screen, explain on standard error and exit with 1.
- **E03-REQ-93 — Bugs:** The program shall show an `Error::Bug` as a panic, and write its text to `last-error.txt`.
- **E03-REQ-94 — Signals:** WHEN SIGHUP, SIGTERM or an outside SIGINT arrives, the program shall end at once with C14's code and leave `recent.json` as it is.
- **E03-REQ-95 — Ctrl+C:** WHILE the screen is on, the program shall take Ctrl+C as a key that leaves it.
- **E03-REQ-96 — The interface opens:** IF run with neither `--discover` nor `--active-scan`, THEN `airos-tui` shall open the interface, in place of E02-REQ-47's text.
- **E03-REQ-97 — The interface's command line:** `airos-tui` shall take C14's interface options, environment and exit codes.
- **E03-REQ-98 — Accepted and ignored:** `airos-tui` shall accept and ignore `--timeout`, `--listen`, `--json` and `--wait`, as the Python does.

Connecting, as the `ux-epic` says ([EXPERIENCE.md](ux-epic-read-only-connection/EXPERIENCE.md)):

- **E03-REQ-99 — The list:** Before connecting, the program shall show the list of EXPERIENCE.md#connect and send nothing until the user chooses.
- **E03-REQ-100 — A device given:** WHEN `DEVICE` is given, the program shall skip the list and connect at once.
- **E03-REQ-101 — Searches in place:** The list shall run its searches on a thread of their own, with their progress in place of the found group.
- **E03-REQ-102 — Esc stops a search:** WHEN the user presses Esc during a search, the program shall stop it and keep what answered.
- **E03-REQ-103 — Nothing else meanwhile:** WHILE a search runs, the list shall start no other request.
- **E03-REQ-104 — Second-level searches:** The list shall offer the search at an address and the active search only after a first search.
- **E03-REQ-105 — No IPv4:** IF this computer has no IPv4 address outside 127.0.0.0/8, THEN a search shall say `NO_IPV4` and blame nothing else.
- **E03-REQ-106 — A found device:** WHEN the user chooses a found device, the program shall show its data as EXPERIENCE.md#a-found-device says.
- **E03-REQ-107 — No first setup:** IF a found device waits for its first setup or keeps its factory password, THEN the program shall offer no "Connect" for it.
- **E03-REQ-108 — Forgetting asked:** WHEN the user chooses to forget the recent devices, the program shall ask first, with the focus on "Keep them".
- **E03-REQ-109 — One login form:** The program shall ask the user and the password in one form, as EXPERIENCE.md#connecting says.
- **E03-REQ-110 — HTTP asked once:** The program shall ask the unencrypted warning once for each address while the user tries passwords there.
- **E03-REQ-111 — A wrong password:** IF the login is refused, THEN the program shall probe again and show the form, with the reason beside an empty password.
- **E03-REQ-112 — Other errors:** IF connecting fails otherwise, THEN the program shall show "Connection error" and go back to the list, keeping the address.
- **E03-REQ-113 — Esc in the form:** WHEN the user presses Esc in the login form, the program shall go back to the list.
- **E03-REQ-114 — AIROS_PASSWORD:** The program shall take `AIROS_PASSWORD` as the first try's password, and skip the form when the user is known.
- **E03-REQ-115 — Back to the list:** IF the status or the configuration fails after the login, THEN the program shall show its notice and go back to the list.
- **E03-REQ-116 — Status first:** WHEN the user has seen the notices, the program shall open Status.
- **E03-REQ-117 — Disconnecting:** WHEN the user confirms Esc in the panel, the program shall disconnect and show the list with that antenna first.
- **E03-REQ-118 — Leaving:** WHEN the user presses Esc in the list, the program shall end with status 0.
- **E03-REQ-119 — Program:** The program shall offer the colors, the panel, the help and its version in "Program", as EXPERIENCE.md#program says.

The sections, as the `ux-epic` says:

- **E03-REQ-120 — The panel:** The panel shall show only the sections of this version that the antenna has.
- **E03-REQ-121 — airOS 8 only:** The program shall show Stations, Graphs, airView and every tool but the search from this computer only on airOS 8.
- **E03-REQ-122 — Status:** Status shall show every row of the Python's Status, once, in the groups of EXPERIENCE.md#status.
- **E03-REQ-123 — Stations:** Stations shall read the status twice, a second apart, and show the list and each station as EXPERIENCE.md#stations says.
- **E03-REQ-124 — Graphs:** Graphs shall show five sparklines for each end, from the last 120 points, as EXPERIENCE.md#graphs says.
- **E03-REQ-125 — A station first:** IF two stations or more are connected, THEN Graphs and Alignment shall ask which one first.
- **E03-REQ-126 — Alignment:** Alignment shall show each side's figure, meter, best signal and distance to it, as EXPERIENCE.md#alignment says.
- **E03-REQ-127 — Alignment's colors:** Alignment shall draw a side in `{colors.ok}` while it is 2 dB or less below its best, and in `{colors.warn}` from 3 dB.
- **E03-REQ-128 — airView's tabs:** airView shall show the Python's four views as tabs that change with no request.
- **E03-REQ-129 — airView stopped:** IF airView is off, its management radio is on, or it is not running as it is entered, THEN the section shall say so and stop reading.
- **E03-REQ-130 — Tools:** Tools shall list the tools of EXPERIENCE.md#tools, and on airOS 6 only the search from this computer.
- **E03-REQ-131 — The site survey:** The site survey shall scan on entering and list the access points as EXPERIENCE.md#site-survey says.
- **E03-REQ-132 — Device Discovery:** Device Discovery shall scan on entering and list the devices as EXPERIENCE.md#device-discovery says.
- **E03-REQ-133 — The tools' forms:** Ping, traceroute and the speed test shall take their settings in one form, with the Python's defaults and checks.
- **E03-REQ-134 — The destination's list:** WHEN the user opens "Destination IP", or starts with it empty, the program shall ask for `ipscan.cgi` and offer its addresses.
- **E03-REQ-135 — Results stay:** WHEN a tool ends or is stopped, its results shall stay in place, with the Python's summary.
- **E03-REQ-136 — The search from Tools:** WHEN the user enters the discovery from this computer, the program shall search at once, as EXPERIENCE.md#discovery-from-your-pc says.
- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-138 — No answer:** WHILE a live section gets no answer, it shall keep its last data, muted, with the seconds since it.
- **E03-REQ-139 — A password over a section:** WHEN the antenna refuses the session, the section shall show the password box over itself, as EXPERIENCE.md#asked-again-for-the-password says.
- **E03-REQ-140 — Narrow lists:** Each list with columns shall drop and cut its columns in the order of EXPERIENCE.md#lists-in-a-narrow-window.

Texts (INV-9):

- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

Journeys and differences (AD-58; C12, C21):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-149 — The end compared:** Each journey shall end by leaving both programs.
- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.

The 0.x (AD-59, AD-60; C22):

- **E03-REQ-151 — airOS 6 over HTTPS:** The program shall connect to an airOS 6 over HTTPS where rustls can, with no notice.
- **E03-REQ-152 — Only what was tried:** The documents shall promise airOS 6 over HTTPS only for 6.3.26.
- **E03-REQ-153 — emu6 by protocol:** `emu6.py`'s `start` shall take the web's protocol, and over HTTP leave out the `$SERVER["socket"]` blocks.
- **E03-REQ-154 — emu6 with the Rust:** `tests/test_emu6.py` shall run the Rust program over HTTP and HTTPS, connecting, reading Status and leaving.
- **E03-REQ-155 — Simulators compared:** `bench.py`'s story shall first measure the Python version with both simulators.
- **E03-REQ-156 — Which simulator grades:** IF no figure differs by more than 10 %, THEN `bench.py` shall grade both programs with the Rust simulator.
- **E03-REQ-157 — Steps:** `bench.py` shall drive C22's steps in each program, waiting for their markers.
- **E03-REQ-158 (OKR-2) — Memory measured:** `bench.py` shall measure Memory on the released aarch64 binary, on the uConsole.
- **E03-REQ-159 (OKR-3) — Live CPU measured:** `bench.py` shall measure the Live CPU of each airView window, as a share of the Python's, on the uConsole.
- **E03-REQ-160 — Rates and start:** `bench.py` shall report each live screen's mean time between reads and the median time to the connection screen.
- **E03-REQ-161 — The 0.x:** WHEN the maintainer pushes its tag, the release workflow shall draft E03's 0.x with the measures in its notes.
- **E03-REQ-162 — In the field:** WHEN the maintainer authorizes it, the maintainer shall walk UJ-1 with the 0.x on a real antenna (INV-3).

The next release (E02's retrospective action 5, its F30 to F33):

- **E03-REQ-163 — Licenses shipped:** Each release shall carry the license texts and notices of the third-party crates and of musl that its binaries link.
- **E03-REQ-164 — Commands with no version:** The release commands of `docs/design.md` shall take the version from a variable, never name a fixed tag.
- **E03-REQ-165 — Commands checked:** IF the release commands of `docs/design.md` name a fixed tag, THEN `tests/test_release.py` shall fail.
- **E03-REQ-166 — The notes' version:** `rust/release-notes.md` shall present the version that its release carries, not the first one.
- **E03-REQ-167 — No red release:** IF `tests.yml` did not pass on the tagged commit, THEN `release-rust.yml` shall draft no release.
- **E03-REQ-168 — Advisories:** IF a crate that the binaries link has a published security advisory, THEN CI shall fail and name that advisory.
- **E03-REQ-169 — An advisory excused:** IF the repository records a reason for an advisory, THEN CI shall pass over that advisory and print the reason.
- **E03-REQ-170 — Each week:** CI shall check the advisories once a week, besides each push.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **1** | The ground of E03's code | E03-REQ-01 to E03-REQ-14 | INV-3, INV-7 | — |
| **2** | The interface's ground draws every screen's parts | E03-REQ-68 to E03-REQ-83, E03-REQ-150 | INV-3, INV-4, INV-5, INV-6, INV-7, INV-9 | OKR-2, OKR-3 |
| **3** | device-templates, device-firmware and device-system pass gate | E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-21, E03-REQ-26, E03-REQ-27 | INV-2, INV-3, INV-4, INV-7 | — |
| **4** | device-wireless and device-netmode pass gate | E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27 | INV-2, INV-3, INV-4, INV-7 | — |
| **5** | device-graphs, device-airview and device-tools pass gate with the live screens' data | E03-REQ-07 to E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-19, E03-REQ-22 to E03-REQ-27 | INV-2, INV-3, INV-7, INV-9 | OKR-3 |
| **6** | device-services, device-status and device-stations pass gate | E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27 | INV-2, INV-3, INV-4, INV-7, INV-9 | — |
| **7** | The client logs in, reads and runs the web's tools as the Python does | E03-REQ-28 to E03-REQ-39, E03-REQ-150 | INV-1, INV-3, INV-4, INV-5, INV-7, INV-9 | — |
| **8** | A Session connects as the Python does, asking through a Prompt | E03-REQ-01, E03-REQ-03, E03-REQ-40 to E03-REQ-56, E03-REQ-62, E03-REQ-63, E03-REQ-150 | INV-1, INV-3, INV-4, INV-7, INV-8, INV-9 | — |
| **9** | Live readings and the web's tools run at the web's rates | E03-REQ-57 to E03-REQ-62, E03-REQ-64 to E03-REQ-67, E03-REQ-150 | INV-1, INV-3, INV-4, INV-7, INV-9 | OKR-3 |
| **10** | The interface talks to the session without waiting for the antenna | E03-REQ-49, E03-REQ-53, E03-REQ-84 to E03-REQ-95, E03-REQ-97, E03-REQ-98, E03-REQ-150 | INV-1, INV-3, INV-4, INV-5, INV-7, INV-9 | OKR-2, OKR-3 |
| **11** | The user connects from the list and reads Status live | E03-REQ-46, E03-REQ-58, E03-REQ-78, E03-REQ-79, E03-REQ-96, E03-REQ-97, E03-REQ-99, E03-REQ-100, E03-REQ-108 to E03-REQ-120, E03-REQ-122, E03-REQ-137 to E03-REQ-139, E03-REQ-141 to E03-REQ-150 | INV-1, INV-3, INV-4, INV-5, INV-7, INV-8, INV-9 | — |
| **12** | The connection list searches the network | E03-REQ-14, E03-REQ-78, E03-REQ-101 to E03-REQ-107, E03-REQ-137, E03-REQ-140 to E03-REQ-148, E03-REQ-150 | INV-1, INV-3, INV-7, INV-8, INV-9 | — |
| **13** | Stations and Graphs show the link's other ends | E03-REQ-78, E03-REQ-121, E03-REQ-123 to E03-REQ-125, E03-REQ-137, E03-REQ-138, E03-REQ-140 to E03-REQ-148, E03-REQ-150 | INV-1, INV-3, INV-7, INV-9 | — |
| **14** | Alignment and airView complete UJ-1 | E03-REQ-78, E03-REQ-121, E03-REQ-125 to E03-REQ-129, E03-REQ-137, E03-REQ-138, E03-REQ-141 to E03-REQ-151 | INV-1, INV-3, INV-7, INV-9 | OKR-3 |
| **15** | Tools run the web's tools and the search from this computer | E03-REQ-63, E03-REQ-67, E03-REQ-78, E03-REQ-121, E03-REQ-130 to E03-REQ-137, E03-REQ-140 to E03-REQ-148, E03-REQ-150 | INV-1, INV-3, INV-4, INV-7, INV-8, INV-9 | — |
| **17** | The release proves what it ships | E03-REQ-163 to E03-REQ-170 | INV-3, INV-4, INV-6 | — |
| **16** | airOS 6 over HTTPS, the measures and E03's 0.x | E03-REQ-148, E03-REQ-150 to E03-REQ-162 | INV-1, INV-3, INV-6, INV-7, INV-8 | OKR-2, OKR-3 |

## Done when

- UJ-1 runs against the simulator as a tmux scenario, and the maintainer then walks it in the field, with the authorization INV-3 asks.
- The journals of UJ-1 run by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Every screen of 2.1.1 in this epic's scope runs against the simulator with matching journals: recent devices, the antenna's Device Discovery, status, stations, graphs, alignment, airView, site survey and the network tools.
- A panic during a user action restores the terminal and says what happened (AD-18).
- Its eleven units pass `rust-anything gate` (INV-2).
- `bench.py` drives the new live screens and reports, on the 0.x's aarch64 binary, Memory (OKR-2, Passable 15 MB or less), Live CPU (OKR-3, Passable 50 % of the Python's or less) for each airView window, the refresh rates and the time to the connection screen, recorded with the 0.x; a result below Passable does not hold this epic (OQ-1 decides at 3.0.0).
- Every screen shows its texts in the chosen language and draws only glyphs of the Linux console font or of its fallback table (INV-9, AD-15).
- Its 0.x pre-release is on GitHub, with the licenses of what it links, from a commit whose tests passed (E02's retrospective action 5).

## Boundaries

- Non-goal: any write to the antenna (E04 onward).
- Non-goal: deciding how the screens look and behave; the UX system settles it (OQ-3).
- Non-goal: kicking stations and reconnecting (E04), and choosing an access point of the site survey (E05); here both are lists to read.
- Touch point: `tests/bench/bench.py` — gets the steps through the new live screens; owner: this epic.
- Touch point: `tests/emu/emu6.py` — runs the Rust version over HTTP and over HTTPS, with no real device (OQ-7 settled: yes; E03's AD-60).
- Touch point: `airos-tui-io` (the `AirOS` client, the error enum, `Clock`, the Data folder), the journal comparison script and the units gated in E02 — consumed; owner: epic-binary-and-discovery.
- Touch point: the Session, the `Prompt` trait, the widgets and this epic's gated units — consumed by E04 to E08.
- Touch point: `.github/workflows/release-rust.yml`, `.github/workflows/tests.yml`, `tests/check_release.py` and `tests/test_release.py` — changed by story 17 (E02's retrospective action 5); owner: epic-binary-and-discovery.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections OKRs, Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E03, Journeys (UJ-1), Deferred decisions and risks (OQ-3, OQ-6, OQ-7)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-11, AD-12, AD-15)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md and its contract.yaml: AD-46 to AD-61, C16 to C22, the build order
- ux — _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md, with its EXPERIENCE.md (behavior) and DESIGN.md (look)
- ux — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md and its EXPERIENCE.md: each screen of this epic, its states, its new texts, and pictures E1 to E12
- benchmark — tests/bench/bench.py
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, F30 to F33 and Action items row 5 (E03-REQ-163 to E03-REQ-170)

## Notes

- Decision: 2026-12-20 (the maintainer) — OQ-3 is settled by the [UX system](../../ux-system-rust-port/ux-system-rust-port.md). It no longer blocks this epic.
- Decision: 2026-12-20 (the maintainer) — Status reads the status every second while open, where the Python reads it once. The comparison of journals needs to know it. It goes in `docs/design.md`, "Where the Rust program differs from the Python one", with the change that brings it.
- From the UX system: of what the antenna says [just after connecting](../../ux-system-rust-port/EXPERIENCE.md#just-connected), this epic shows what is waiting and has no button that writes. Those of a test come with E04; those of a backup, an emergency and a firmware, and the daily check, with E08.
- Decision: 2026-12-20 (the maintainer) — The program remembers the dark or the light colors, in a new file of the Data folder: `settings.json` (E03's AD-55, C20). It goes in the same list of `docs/design.md`.
- Decision: 2026-12-20 — E03's `arch-epic` settled every open question of this epic and every hand-off of E02 (its tables "The epic's open questions, settled here" and "What E02 left to this epic"): the `Prompt` and the widgets (AD-51, AD-54, C17), the Session and `bench.py`'s steps (C16, C22), OQ-6's first half (AD-59), the simulator that grades (AD-60), OQ-7 (yes, measured), the client's files, its lock and `Auth`'s `detail` (AD-46, AD-49), the eleven `__all__` (build step 1), forgetting the recent devices (C20), `reachable` (C9), and the active search's progress and a computer with no IPv4 address (AD-56).
- Decision: 2026-12-20 (the maintainer) — The differences with the Python that E03's `arch-epic` lists (its table "Differences with the Python"): Status every second, `settings.json`, airOS 6 over HTTPS where rustls opens it, answers up to 16 MiB, the password asked again after connecting (a cancel stops a live section), control characters drawn as `?`, a failed read of the status or the configuration after the login that goes back to the list, and airView's tabs. Each goes in `docs/design.md` with the story that brings it.
- Decision: 2026-12-20 (the maintainer) — No file of `src/` in `airos-tui`, `airos-tui-io` or `airos-tui-flows` has more than 600 lines (E03's AD-47).
- Decision: 2026-12-20 — INV-1 follows the PRD 1.6.0: on airOS 8 and on airOS 6, also over HTTPS where rustls opens its TLS (E03's AD-59).
- Decision: 2026-12-20 (the maintainer) — No `prd-epic`: what each screen sends and reads is the Python's, and the PRD, the UX system and this epic's `arch-epic` settle the rest. The requirements come from them.
- Decision: 2026-12-20 (the maintainer) — Sally's `ux-epic` comes before the slice: each screen of this epic, and the alignment's yellow threshold, are settled before the stories.
- Decision: 2026-12-20 (the maintainer) — E03's `ux-epic` settles each screen. The alignment's figure turns yellow from 3 dB below the best, and its meter fills by the RSSI out of 36, as today's bar. Disconnecting goes back to the connection list. The unencrypted warning is asked once per address. Enter in the login's password connects. The differences with the Python that its table lists are accepted; none changes a request.
- Decision: 2026-12-20 (the maintainer) — The stories are built one at a time, in the table's order. Files that each story only adds to (`rust/Cargo.lock`, the catalog's `es.json`, `docs/design.md`'s list of differences, `rust/audit.jsonl`) are not collisions: story 2 goes beside stories 3 to 9 (the `arch-epic`'s step 5a), story 7 beside 3 to 6, and story 9 beside 10 (step 5b).
- Decision: 2026-12-20 (the maintainer) — Story 7, the client, waits only for story 1, whose `modules.rs` accepts the subfolder `airos/`. `client.py` imports only `core` and `device-limits`, and its reads give the web's JSON or text, which story 8's `Session` reads with the units: the `arch-epic`'s step 3 ("its reads parse with the units of step 2") names who reads them, not what the client needs.
- Decision: 2026-12-20 (the maintainer) — The sections go in one line, stories 11 to 16, as they share the panel, the journeys' cases and the catalog. Status is in story 11, as connecting opens it (C16). Stations and Graphs (13) come before Alignment and airView (14), in the `arch-epic`'s step 7 order: story 13 owns the choice of a station, and UJ-1, which the PRD walks through the stations, is whole in story 14, with C21's airOS 6 journey (AD-59 takes no code).
- Decision: 2026-12-20 (the maintainer) — E02's retrospective action 5 (its F30 to F33) is story 17 of this epic, E03-REQ-163 to E03-REQ-170. It waits for story 11, as both change `tests.yml` and `release-rust.yml` (story 11 installs tmux for C21's journeys), and story 16's 0.x waits for it.
- Decision: 2026-12-20 (the maintainer) — An advisory with no fix may be passed over with a reason written in the repository, and CI checks the advisories each week besides each push (E03-REQ-169, E03-REQ-170), so that an advisory with no fix does not hold every 0.x.
- Dropped: E03-REQ-18, "The recording of `device-system` shall use `--pin-clock`" — 2026-12-22 (the maintainer): `plan_date` does not read the clock. It writes the date that it is given, and answers the same with the clock blocked. None of the other ten units needs it either: `noise_lines`, the only function that reads local time, takes a class and has a live test (AD-57). The id is not used again.
- Decision: 2026-12-22 (the maintainer) — E03-REQ-21 and C15 name eight functions of `firmware.py`, not six: `fetch_text`, `fetch_license` and `firmware_size` also ask Ubiquiti, and `_http`, a private one, is no export that `bridge --keep` can take.
- Decision: 2026-12-22 (the maintainer) — `templates.py` gives its data through two functions, as `bridge` refuses a module with none, and `netmode.py` and `advnet.py` use them. So `device-templates` stays a unit with its gate (E03-REQ-15), and no answer of the Python changes.
- Decision: 2026-12-22 (the maintainer) — E03-REQ-20 is for what the recording cannot hold, not for what `bridge` leaves out: `bridge` does not know an imported `Config`, and leaves out none of them by itself. In story 4 they are seven functions, not four: `plan_wireless`, `plan_mgmt_vlan` and `_renumber` copy or change a `Config` too (AD-36).
- Decision: 2026-12-26 (the maintainer) — E03-REQ-129 is for an airView that is off as it is entered. One that is turned off while it is open goes on reading, as the Python, and comes back by itself (AD-52, story 9).
- Decision: 2026-12-27 (the maintainer) — E03-REQ-88 takes the `Snapshot` of a left command too: a live section gives it only as it ends, almost always because it was left, and what the interface holds of the session would stay behind (AD-50, C19, story 10).
- Decision: 2026-12-27 (the maintainer) — Story 10 runs the flows of story 9 too, so it comes after it. The interface's options go in `--help` with story 11, which opens the interface.
- Decision: 2026-12-28 (the maintainer) — Beside the panel, Status shows the last status with its age, as the UX system says (the `ux-epic` said a sentence). A live section says that nobody answers from 3 s after the last answer, or as soon as a read fails, and an answer that is an error says its own text (E03-REQ-138, AD-52).
- Decision: 2026-12-28 (the maintainer) — `AIROS_PASSWORD` is the first try's password of each connection until an antenna refuses it, and again after each session (E03-REQ-114). What was typed for an address is not used for another.
- Decision: 2026-12-28 (the maintainer) — Story 11 shows no row that searches: they come with story 12, before any release. It has six journeys, with airOS 6 over HTTP up to Status; story 14 takes that one on to Alignment, and through the TLS front.
- Decision: 2026-12-29 (the maintainer) — What a search found stays in the list, with its age, after a connection and after a session, until another search replaces it. One stopped before anybody answered leaves the list as it was (E03-REQ-102, story 12).
- Decision: 2026-12-29 (the maintainer) — A first search whose place is refused, as a bad `--target`, counts as the first one for E03-REQ-104: the list then offers the other searches, as the Python.
- Decision: 2026-12-29 (the maintainer) — Stations is not live: the bar shows no signal in it, and its list says its age. Beside the panel, before its first list, it says the sentence that it has inside, as the Python's entry of the menu promises to kick and to reconnect, which are E04's (story 13).
- Decision: 2026-12-29 (the maintainer) — What airOS 6 has in its web only is named in the help of the section that is the nearest there: the stations and the graphs, in Status's (story 13).
- Decision: 2026-12-31 (the maintainer) — airView's tabs have today's short names, so that the four are in sight at 98 columns, and what each view is goes in its help. Below what the big figures need, Alignment has one side under the other. On airOS 6 the help of Status names airView too (story 14).
- Open question: are the big figures readable from two meters at the tower, and the 16 colors on a real text console? The maintainer answers with E03's first binary, before its 0.x (the [ux-epic](ux-epic-read-only-connection/ux-epic-read-only-connection.md#open-questions)); the answer may change the figures' size, which story 14 draws. Answered on 2027-01-01, on the simulator (story 14): all seems to look well, and the figures keep their size.
