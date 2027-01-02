---
id: 15
type: story
title: "Tools run the web's tools and the search from this computer"
parent: epic-read-only-connection
covers: [E03-REQ-63, E03-REQ-67, E03-REQ-78, E03-REQ-121, E03-REQ-130, E03-REQ-131, E03-REQ-132, E03-REQ-133, E03-REQ-134, E03-REQ-135, E03-REQ-136, E03-REQ-137, E03-REQ-140, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-150]
invariants: [INV-1, INV-3, INV-4, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, airos_tui/screens/tools.py, airos_tui/screens/nettools.py, airos_tui/screens/discovery.py, airos_tui/device/tools.py, tests/compare_journals.py, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-connection-list-searches-the-network.md, docs/design.md, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/app/state/came.rs, rust/airos-tui/src/app/state/keys.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/connect/places.rs, rust/airos-tui/src/sections/found.rs, rust/airos-tui/src/sections/searching.rs, rust/airos-tui/src/sections/stations.rs, rust/airos-tui/src/ui/form/mod.rs, rust/airos-tui/src/ui/list/columns.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/probes.rs, rust/crates/airos-tui-flows/src/prompt.rs, rust/crates/airos-tui-flows/src/scans.rs, rust/crates/airos-tui-flows/src/settings.rs, rust/crates/airos-tui-flows/src/speed.rs, rust/crates/airos-tui-flows/src/switch.rs]
after: [14]
refined: true
hitl: false
risk: medium
---

# Tools run the web's tools and the search from this computer

## Description

Tools runs the site survey, Device Discovery, ping, traceroute and the speed test in place, with story 9's flows, and the search from this computer, with story 12's. From what either search finds, the user goes on to another antenna without leaving the program.

## Requirements

Which tools there are:

- **E03-REQ-121 — airOS 8 only:** The program shall show Stations, Graphs, airView and every tool but the search from this computer only on airOS 8.
- **E03-REQ-121.11 — Its place:** On both airOS, the panel shall have "Tools" in a group of its own, before the one of "Program".
- **E03-REQ-121.12 — airOS 6's help:** On airOS 6, the help of Tools shall have the Python's three sentences of its web, the third under the names of its three tools.
- **E03-REQ-130 — Tools:** Tools shall list the tools of EXPERIENCE.md#tools, and on airOS 6 only the search from this computer.
- **E03-REQ-130.1 — Its rows:** On airOS 8 its rows shall be "Site survey", "Device Discovery", "Network Ping", "Traceroute", "Speed Test" and "Discovery from your PC", in this order.
- **E03-REQ-130.2 — Their help line:** The help line of each row shall be the Python's entry of that tool in its Tools menu.
- **E03-REQ-130.3 — Its sentence:** Over the rows shall be the Python's "The tools of the web, and the discovery from your PC."
- **E03-REQ-130.4 — Beside the panel:** WHILE the panel has the focus on "Tools", its place shall show that list, with no row that has the focus.
- **E03-REQ-130.5 — Opening one:** WHEN the user presses Enter on a row, that tool shall open in the list's place, under "Tools · {tool}".
- **E03-REQ-130.6 — Going back:** WHEN the user goes back from a tool, Tools shall show its list, with the focus on that tool's row.
- **E03-REQ-130.7 — From the panel:** WHEN Tools is entered from the panel, it shall show its list, with the focus on the first row.
- **E03-REQ-130.8 — Nothing by itself:** Tools shall send nothing, to the antenna or to the network, until the user opens a tool (INV-8).

The scans, which the site survey and Device Discovery make:

- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-137.19 — Under way:** WHILE a scan runs, the program shall show its Python text and its seconds in a progress, which Esc stops.
- **E03-REQ-137.20 — Its focus:** WHEN a scan ends, the focus shall be on the first row of its list.
- **E03-REQ-137.21 — Cut short:** IF a scan fails or is stopped, THEN the list shall be its flow's, or the one of before where that has nothing.
- **E03-REQ-137.22 — No list at all:** IF there is no list then, THEN the program shall go back to the list of Tools.
- **E03-REQ-137.23 — Why:** IF a scan fails, THEN a notice shall say its error, once.
- **E03-REQ-137.24 — Back to its row:** WHEN the data of a row go back to their list, that row shall have the focus.
- **E03-REQ-137.25 — Opened again:** WHEN the user opens the site survey or Device Discovery, it shall scan again, with no list of before.
- **E03-REQ-137.26 — What it cannot show:** IF a unit refuses what a tool read, THEN the program shall say it once, as E03-REQ-93, and Tools go on.

The site survey:

- **E03-REQ-131 — The site survey:** The site survey shall scan on entering and list the access points as EXPERIENCE.md#site-survey says.
- **E03-REQ-131.1 — The panel:** WHEN the site survey opens, the panel shall be hidden until Tab shows it or the focus goes back to it.
- **E03-REQ-131.13 — As it was:** "Scan again" shall leave the panel as it is, in sight or hidden.
- **E03-REQ-131.2 — Its columns:** Its columns shall be `SSID`, "Signal/noise", "Frequency", "Mode", "Encryption" and `MAC`, with a heading row.
- **E03-REQ-131.3 — Its values:** Each row shall have the values of the Python's row, its "(hidden)", its `?` and its `-` too, in the Python's order.
- **E03-REQ-131.4 — What it can use:** On a station, `+` shall mark each access point that the Python's `survey_selectable` takes, with the `ux-epic`'s sentence over the list.
- **E03-REQ-131.5 — On an access point:** On an access point, the list shall have no mark, under the Python's "{count} access point(s).".
- **E03-REQ-131.6 — From what:** The antenna's configuration shall say whether it is a station, and the status that the scan read, its channel width, as in the Python.
- **E03-REQ-131.7 — Its help line:** The help line shall have every value of the row with the focus whole, with `·` between them.
- **E03-REQ-131.8 — Its last row:** The last row shall be the Python's "Scan again", which makes the same requests as entering.
- **E03-REQ-131.9 — None:** IF a whole scan finds no access point, THEN the Python's "No scan results." shall take the place of the list, over "Scan again".
- **E03-REQ-131.10 — Its data:** WHEN the user chooses an access point, a page shall show the Python's seven lines of it, under its SSID, or its MAC if hidden.
- **E03-REQ-131.11 — To read:** That page shall have "Back" alone, and nothing that says that it can be chosen.
- **E03-REQ-131.12 — Why it has no mark:** On a station, the page of one with no `+` shall add the Python's "Selectable SSIDs must be visible, …".

Device Discovery:

- **E03-REQ-132 — Device Discovery:** Device Discovery shall scan on entering and list the devices as EXPERIENCE.md#device-discovery says.
- **E03-REQ-132.1 — Its rows:** Each row shall be the Python's `found_line`, in the Python's order, with `→` before this session's antenna.
- **E03-REQ-132.2 — Its sentence:** Over them shall be the Python's "{count} device(s) found by the antenna on its networks. …", with `→`'s legend where a row has it.
- **E03-REQ-132.3 — Its last row:** The last row shall be the Python's "Scan", which makes the same requests as entering.
- **E03-REQ-132.4 — None:** IF a scan that did not fail finds no device, THEN the Python's "No devices found." shall take the place of the list, over "Scan".
- **E03-REQ-132.5 — Its data:** WHEN the user chooses a device, a page shall show `format_found`'s rows, under the name that the Python gives it.
- **E03-REQ-132.6 — Connecting:** That page shall have "Connect", with the focus, and "Back", for each device that the Python offers to connect to.
- **E03-REQ-132.7 — Not that one:** For any other device, that page shall have "Back" alone.
- **E03-REQ-132.8 — This antenna:** The page of this session's antenna shall add the Python's "You are connected to this device.".

The forms of ping, traceroute and the speed test:

- **E03-REQ-133 — The tools' forms:** Ping, traceroute and the speed test shall take their settings in one form, with the Python's defaults and checks.
- **E03-REQ-133.1 — Their fields:** Each form shall have the fields of the table below, in its order, under the Python's text of that tool's menu.
- **E03-REQ-133.2 — Their buttons:** Each form shall have "Start", with the focus as it opens, and "Back".
- **E03-REQ-133.3 — What is wrong:** IF a field breaks the Python's check, THEN the form shall say the Python's reason beside it.
- **E03-REQ-133.4 — Nothing starts:** IF a field has a reason as "Start" is pressed, THEN the focus shall go to the first such field, and the tool not start.
- **E03-REQ-133.5 — What is sent:** The program shall send each value as the Python does, without the spaces around it, but for the password's.
- **E03-REQ-133.6 — Going back:** In a form, "Back" and Esc shall go back to the list of Tools, as the keys row says, with nothing sent.

"Destination IP", in ping's and the speed test's:

- **E03-REQ-134 — The destination's list:** WHEN the user opens "Destination IP", or starts with it empty, the program shall ask for `ipscan.cgi` and offer its addresses.
- **E03-REQ-134.1 — Each time:** The program shall ask for `ipscan.cgi` once each time that the list opens, and at no other moment.
- **E03-REQ-134.2 — Meanwhile:** WHILE the antenna answers, a progress shall say the Python's "Scanning, please wait...", which Esc stops with the form as it was.
- **E03-REQ-134.3 — Its rows:** That list shall have "specify manually" and then the antenna's addresses, in its order, under "Select Destination IP".
- **E03-REQ-134.4 — Its focus:** The list shall open on the field's address where it has it, else on "specify manually".
- **E03-REQ-134.5 — By hand:** WHEN the user chooses "specify manually", the field shall be a text that they can change, with the cursor after it.
- **E03-REQ-134.6 — No addresses:** IF `ipscan.cgi` fails or gives no address, THEN the field shall be that text at once, with no list.
- **E03-REQ-134.7 — A list again:** WHEN the focus leaves that text, the field shall be one that opens its list again, with what was written.
- **E03-REQ-134.10 — Before the others:** WHEN "Start" is pressed with "Destination IP" empty, its list shall open before the other fields are checked.
- **E03-REQ-134.11 — Chosen from the field:** WHEN an address is chosen in a list that the field opened, the field shall hold it, with the focus, and nothing start.
- **E03-REQ-134.8 — "Start" goes on:** WHEN an address is chosen in the list that "Start" opened, "Start" shall go on by itself.
- **E03-REQ-134.9 — Or does not:** WHEN that list is left with Esc, or with "specify manually", nothing shall start.

Running, and the results:

- **E03-REQ-135 — Results stay:** WHEN a tool ends or is stopped, its results shall stay in place, with the Python's summary.
- **E03-REQ-135.1 — In place:** WHILE ping or traceroute runs, the form's place shall have the Python's "Pinging {ip}…" or "Tracing the way to {host}…" over its table.
- **E03-REQ-135.2 — Its table:** Each table shall have the rows, values and last lines of `ping_text` and `trace_text`, but for the hosts that those cut.
- **E03-REQ-135.3 — As it grows:** WHILE a table grows past its place, its last lines shall be the ones in sight.
- **E03-REQ-135.4 — Its keys:** WHILE one of the three runs, Esc shall be its one key, which stops it.
- **E03-REQ-135.5 — It is over:** WHEN ping or traceroute is over, the Python's "Results · {destination}" shall take the place of that first line.
- **E03-REQ-135.6 — Its error:** IF a ping or a hop fails, THEN "Error: {error}" shall go under the results so far.
- **E03-REQ-135.7 — The speed test's start:** Until its first read of the figures ends, the speed test shall show the Python's "Initializing…", as the Python.
- **E03-REQ-135.8 — Its figures:** From then on, it shall show `speedtest_text` of its last reading, without the Python's "Any key stops it.".
- **E03-REQ-135.9 — Its end:** WHEN a speed test that started is over, the text of the Python's last box shall stay.
- **E03-REQ-135.10 — It did not start:** IF it does not start, THEN the Python's "Error: …" shall take the place of "Initializing…".
- **E03-REQ-135.11 — A lost read:** IF a read of its figures fails and the test goes on, THEN those of before, or zeros, shall stay, with no error.
- **E03-REQ-135.12 — The buttons:** As soon as a tool is over or did not start, "Start", with the focus, and "Back" shall be under what stays.
- **E03-REQ-135.13 — Again:** That "Start" shall run the tool again with the same settings, and ask for none.
- **E03-REQ-135.16 — Nothing of before:** WHEN a tool starts, nothing of its last results shall stay in sight.
- **E03-REQ-135.14 — To its settings:** That "Back", and Esc, shall go back to the form, with those settings.
- **E03-REQ-135.15 — A tall one:** Results taller than their place shall scroll, with the system's marks.

What they keep:

- **E03-REQ-63 — A tool's settings:** The `Session` shall keep what each tool was given while it lasts, and a password only when the user asks (INV-4).
- **E03-REQ-63.3 — What was written:** WHEN a form is started or left, the tool shall keep the value of each field that has no reason beside it.
- **E03-REQ-63.4 — Forgotten:** WHEN the user leaves the speed test, its user and password shall be forgotten, unless its form says yes to "Remember credentials for this session".
- **E03-REQ-63.5 — What leaving is:** Going back to the list of Tools, or to the panel, shall leave the speed test, but not going from its results to its form.
- **E03-REQ-63.6 — What it shows:** The password's field shall show a `•` for each character that it holds, also of a password that it keeps.
- **E03-REQ-63.7 — Nowhere else:** That password shall be in no file, no notice, no help and no other field (INV-4).

The search from this computer:

- **E03-REQ-136 — The search from Tools:** WHEN the user enters the discovery from this computer, the program shall search at once, as EXPERIENCE.md#discovery-from-your-pc says.
- **E03-REQ-136.1 — Where:** It shall search where the connection list's "Search again" would, or, with no search before, at `--target` or this computer's networks.
- **E03-REQ-136.2 — One group:** The connection list and this tool shall have the same devices found, age, places and ports, whichever of the two searched.
- **E03-REQ-136.3 — Its rows:** It shall have that group, and then "Search again", "Search at an address: …" and "Active search: …", also before a search ends.
- **E03-REQ-136.12 — How they stand:** Those three rows shall have an empty row before them, and no heading.
- **E03-REQ-136.13 — Its keys:** WHILE a search runs there, only Esc, Tab, `?`, `c` and Ctrl+C shall do something.
- **E03-REQ-136.4 — Nothing else:** It shall have no recent device, and no other row of the connection list.
- **E03-REQ-136.5 — As the list:** Each search, box, form, notice and page shall be as in the connection list (E03-REQ-101.4 to E03-REQ-107.2, but for E03-REQ-103.1 and E03-REQ-106.5; E03-REQ-137.3 to E03-REQ-137.7).
- **E03-REQ-136.6 — Which is this one:** In this tool, `→` shall mark each device that the Python's `_connected` takes for this session's antenna.
- **E03-REQ-136.7 — Its legend:** The help line of the group shall then have the Python's "→ = the device you are connected to.", where the Python has it.
- **E03-REQ-136.8 — Its page:** The page of that device shall add the Python's "You are connected to this device.", and have "Back" alone.
- **E03-REQ-136.9 — The session goes on:** WHILE this tool is open, the session shall stay connected and send nothing.
- **E03-REQ-136.10 — Going back:** WHEN no search runs, Esc and ← shall go back to the list of Tools.
- **E03-REQ-136.11 — Left behind:** WHEN the focus goes to the panel, the session ends or the program is left, a search that runs shall stop, as with Esc.

Another antenna:

- **E03-REQ-67 — Another antenna:** WHEN the user connects to another antenna from Tools, the flow shall give `Switch` only if `reachable` reaches its web.
- **E03-REQ-67.6 — Meanwhile:** WHILE this computer tries that web, a progress shall say the Python's "Connecting to {target}…", which Esc stops.
- **E03-REQ-67.7 — It goes on here:** IF it is not reached, or Esc stopped it, THEN the tool shall show its list, with the focus on that device's row.
- **E03-REQ-67.8 — What address:** "Connect" shall take the IP of a device of Device Discovery, and E03-REQ-106.4's address of one that this computer found.
- **E03-REQ-67.9 — It changes:** WHEN it is reached, the session shall end as when disconnecting, and connecting start there with the user of `-u`, else this session's.

Narrow lists:

- **E03-REQ-140 — Narrow lists:** Each list with columns shall drop and cut its columns in the order of EXPERIENCE.md#lists-in-a-narrow-window.
- **E03-REQ-140.6 — The site survey's:** IF its SSID would have fewer than 16 columns, and needs more, THEN the list shall lose its encryption, and then its mode.
- **E03-REQ-140.7 — Its SSID:** Where an SSID does not fit then, it shall be cut with `…`.
- **E03-REQ-140.8 — The antenna's devices:** IF a row of Device Discovery does not fit, THEN it alone shall lose its version, then its mode, and then have its name cut.
- **E03-REQ-140.9 — The tables:** IF a row of ping or traceroute does not fit, THEN its host shall be cut with `…`, down to 8 columns.
- **E03-REQ-140.11 — One width:** The hosts of a table shall have one width, and each value after them start in the same column.
- **E03-REQ-140.10 — Narrower:** IF it does not fit then either, THEN the row shall go on in the next line, with no value cut.

Texts and drawing:

- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-141.8 — The help:** In each tool, `?` shall show its entry of the Python's menu, the Python's text of its screen, and its keys.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-142.5 — This story's:** This story shall add the seven texts of the Notes to `airos-tui-catalog`, and nothing else.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

The journeys (C21, AD-58):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-144.6 — Another address:** A journey shall be able to have the simulator's web at a second address too.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-146.4 — The pings apart:** The script shall compare the pings of a speed test's step as a sequence of their own, in which only the order counts.
- **E03-REQ-146.5 — Its numbers:** The script shall replace each ticket and id of a speed test by its place among those of the whole journal, before it is cut.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-148.8 — This story's cases:** The script shall have the three journeys of the table below.
- **E03-REQ-148.9 — Something sent:** IF a step of theirs that sends has no request, or no datagram, in either journal, THEN the script shall exit with 2.

What it writes:

- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.
- **E03-REQ-150.6 — Its places:** `docs/design.md` and the doc comments of `rust/airos-tui` shall name Tools, and where the searches are now.

| Tool | Its fields, with what each one starts with | The Python's checks |
| --- | --- | --- |
| Network Ping | "Destination IP" (empty), "Packet Count" (5), "Packet Size" (56) | `ping_problem` of `ip`, `count` and `size` |
| Traceroute | "Destination Host" (empty), "Resolve IP Addresses" (No) | `trace_problem` |
| Speed Test | "Destination IP" (empty), "User" (empty), "Password" (empty), "Remote Web Port" (80), "Direction" (Duplex, of "Duplex", "Receive" and "Transmit"), "Duration (seconds)" (30), "Remember credentials for this session" (No) | `ping_problem` of `ip`; `speedtest_problem` of `user`, `password`, `port` and `duration` |

| Journey | Its steps | Its named differences |
| --- | --- | --- |
| The tools of the web | The connection and Status; the site survey, "Scan again" and an access point's data; Device Discovery, and "Connect" to its gateway, which this computer does not reach; ping, started with no address, to the first one of `ipscan.cgi`, and again; traceroute to 8.8.8.8, which the simulator answers by itself; leaving | `daily_check`, `status_every_second` |
| The speed test | The connection and Status; "Start" with nothing written, up to the list; the second address, the user and the password, and the test live for 5 s; the test stopped; leaving | `daily_check`, `status_every_second` |
| Another antenna, from Tools | With `--target` and `--ports 80`, on a simulator with its web and its discovery at 127.0.0.21 too: the connection and Status; the search from this computer as it opens, this antenna's data, a search at 127.0.0.21, the active search; Device Discovery, "Connect" to its device at 127.0.0.21, and Status; leaving | `daily_check`, `status_every_second`, both in each connection |

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-4` (no secrets in files), `INV-7` (what the compiler checks: no `unsafe`), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (two languages).
- Must not change: the Python program and its catalog; both simulators; the units and their recordings; what each tool's flow sends, when and with which end (story 9); what each search asks (story 12); what the connection list shows and does, but for what this tool found; the other sections; the eleven journeys of today.
- Out, choosing an access point to connect to (E05); the first setup of a found device (E08).
- Out, CDP and LLDP: the Python's screens do not listen for them.
- Out, `emu6`, the measures and the 0.x: story 16.

## Verification

"The program" is `airos-tui`'s interface with its real sections, on the Rust simulator or on a web of written answers, with keys of the test and a `TestBackend`. "A clock" and "a resolver" are of the test. "Networks" are those of a namespace. "Three sizes" are 98×30, 80×22 and 60×18, in both languages and both sets of colors.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-121, E03-REQ-121.11, E03-REQ-130 to E03-REQ-130.4 | The panel and Tools on airOS 8, as an access point and as a station, with airView and without; on airOS 6; ↑↓ over every row | "Tools" alone between two empty rows, before "Program"; the six rows, and one; the Python's entry of each, "Discovery: the devices the antenna finds, as in the web" for the second; the sentence over the rows; the same list beside the panel, with no focus | `cargo test` (`TestBackend`) |
| E03-REQ-121.12, E03-REQ-141.8 | `?` in Tools on airOS 6 and on airOS 8; in each of the six tools, in its form, as it runs and with its results | The sentence and the Python's three of airOS 6, each once, "Network Ping", "Traceroute" and "Speed Test" before the third; the sentence alone; each tool's entry, its text and the keys that it has then | `cargo test` |
| E03-REQ-130.5 to E03-REQ-130.8, INV-8 | Each tool opened and left with Esc, and each list with ←; Tools left from the third tool, and entered again; at 60×18, Tab twice from a form, from results, from a ping that runs and from each list; the panel on "Tools" for 5 s, Tools for 5 s, and ↑↓ over its rows, in networks | "Tools · {tool}" over each; the focus on its row; the first row, also after Tab, with that ping stopped; no request, no datagram and no connection of Tools by itself | `cargo test`, `/proc/net/snmp` |
| E03-REQ-131, E03-REQ-131.8, E03-REQ-137.19, INV-1 | The site survey opened, "Scan again", left and opened again, on a clock | A status, the read that starts the scan and its reads, each of the three times; the Python's text with 0, 1 and 2 s; "Esc stop" on the keys row | `cargo test`, beside the Python's `_survey_scan` |
| E03-REQ-131.2 to E03-REQ-131.7 | The scan of `device-tools`' tests, as a station with widths of 0, 20 and 80 MHz and with boards with each mode, and as an access point: a hidden SSID, no signal, no noise, an open one, an Ad-Hoc one, one with no airMAX, two with the same signal; a configuration of a station whose status says access point; the width of the status of connecting, and another one in the scan's | The Python's values and order; `+` only where `survey_selectable` says so with the width of the scan's own status, and the new sentence; no `+` and today's on an access point; `*` nowhere; the help line with the six values | `cargo test`, beside the Python's `site_survey` |
| E03-REQ-131.10 to E03-REQ-131.12, E03-REQ-137.24 | Enter on the third access point, hidden, and on one with `+` and one with none, as a station; on one as an access point; Enter and Esc in each page; at three sizes | The seven lines under its MAC or its SSID; the sentence only for one with none, on a station; "Back" alone, and no "Select"; the list with its row; nothing sent | `cargo test` (`TestBackend`) |
| E03-REQ-131.1, E03-REQ-131.13 | The site survey opened with the panel in sight, a scan, Tab twice, Esc, Esc; opened with the panel hidden; Tab and then "Scan again"; the same with Device Discovery and ping; at 98×30 and 80×22; and opened at 60×18 | Hidden, shown, hidden; still hidden in the list of Tools, and shown with the focus; hidden; still in sight; not hidden by the other two; at 60×18, the survey in sight and its scan going on | `cargo test` (`TestBackend`) |
| E03-REQ-131.9, E03-REQ-132.4, E03-REQ-137.20 | A whole scan that finds none: the first one, and one after a list of four; and then one that finds two; in both tools | The Python's sentence over the last row, which has the focus; nothing of the four; the first of the two | `cargo test` |
| E03-REQ-137.21 to E03-REQ-137.23, E03-REQ-137.25 | In the site survey and after a list of four, and as the first scan: a status that fails, a start that fails, three reads in a row that fail, also after one that found one; the session refused at the status and at the third read; Esc before anything is found, and with one found. In Device Discovery, the same two: three scans that fail, one that fails of three, Esc in the first one and in the third one; the password refused in the second one. Opened again with Esc at once | A notice with the error, once, "Access denied" for the refusal, and none for Esc nor for one of three; the four, and the list of Tools, for each that fails; the one found, for Esc alone; what answered; "Access denied" over what the first one found; the list of Tools, not the four | `cargo test` |
| E03-REQ-137.19 | Esc in a scan whose request takes 5 s; Enter, ↑↓, ← and letters as it runs and in the turn in which it ends | "Stopping…" until it is answered, and then the list; no other request, nothing opened | `cargo test` |
| E03-REQ-132 to E03-REQ-132.3, INV-1 | Device Discovery opened, "Scan", and opened again, on the devices of `device-tools`' tests: with no name, no product, no version, no IP; this antenna by its address, by a MAC in lower case, and not there | The three scans with their pauses, each time; the Python's rows and order; `→` and its legend only where it is there, and no mark where it is not | `cargo test`, beside the Python's `antenna_discovery` |
| E03-REQ-132.5 to E03-REQ-132.8 | Enter on this antenna; on devices at 192.168.1.1, at `0.0.0.0`, at 169.254.1.1, and with no IP; each with a name, with none, and with neither a name nor an IP | The Python's rows under its name, its IP, its MAC or `?`; "You are connected to this device." and "Back"; "Connect" with the focus for the second one alone; the row again with the focus | `cargo test`, beside the Python's `antenna_discovery` |
| E03-REQ-133 to E03-REQ-133.2, E03-REQ-133.6 | Each form as it opens; ↑↓ to each field; "Back" and Esc; at three sizes | The fields and the values of the table, the Python's text over them, "Start" with the focus and in sight, "Esc back" on the keys row; the list of Tools with its row; nothing sent | `cargo test` (`TestBackend`) |
| E03-REQ-133.3, E03-REQ-133.4 | The values of `device-tools`' tests of each check, among them an empty one, `abc`, 0, -1, +5, 27, 28, 65507, 65508, `1e3`, Arabic digits, `::1`, `fe80::1%eth0`, 9, 10, 99, 100, 65536, and 22, a port of the system; two wrong ones; "Start" with each | The Python's reason beside each, at each key, or none; the focus on the first wrong one; nothing sent; none on a field that nobody changed until "Start" | `cargo test`, beside the Python's functions |
| E03-REQ-133.5, INV-1 | ` 192.168.1.21 `, `007` as the count, `0080` as the port, ` 8.8.8.8 `, a user and a password with spaces around; names resolved and not; each direction; a count with 30 digits, stopped at the third ping, and then "Back" | The requests of the Python with the same values: trimmed, 7 pings, `0080`, `resolve` as the Python's, the password as it was typed; three pings and the results, and the 30 digits in the form | `cargo test`, beside the Python's tools |
| E03-REQ-134 to E03-REQ-134.4, E03-REQ-134.11 | Enter on the field, twice, and its second address chosen; "Start" with it empty, and with an address; on a web that takes 3 s, with Esc meanwhile; a field that has the third address, one that is not there, and none | One `ipscan.cgi` each time that the list opens, and none for "Start" with an address; that address in the field, with the focus, and no ping; the progress, and then the form with its focus; "specify manually" and the addresses; the focus on the third one, and on "specify manually" for the others | `cargo test` |
| E03-REQ-134.5 to E03-REQ-134.7 | "specify manually" with an address there and with none; `ipscan.cgi` that answers 500, an empty body and one of blank lines, and one that nobody answers; the session refused and the question cancelled; a text, `c` and `?` in it; ↓, and Enter on the field again | The text with its value and the cursor after it; the same at once, with no notice; the same after "Access denied"; letters; the value kept, and asked again | `cargo test` |
| E03-REQ-134.8 to E03-REQ-134.10, E03-REQ-133.4 | "Start" with the field empty: an address chosen, in ping; in the speed test with a user and a password, and with neither; "specify manually"; Esc; with a wrong "Packet Size" | The list first, each time; the tool starts; starts; the focus on "User" with the Python's reason; nothing starts in the last three, and the focus on the field, on "Start" and on "Packet Size" | `cargo test`, beside the Python's `ping_tool` and `speedtest_tool`, but for "specify manually" |
| E03-REQ-135 to E03-REQ-135.2, E03-REQ-135.5 | The replies and the hops of `device-tools`' tests, one at a time, and 200 random ones: no reply, a network error, no name, a hop of `* · * · *`; before the first one; the count reached, the last hop and the 30th | Each value and each last line of the Python's text, and its "No data available."; "Pinging {ip}…" and then "Results · {ip}", and the same of traceroute with the host as it was written | `cargo test`, beside the Python's functions |
| E03-REQ-135.3, E03-REQ-135.15 | 60 pings and 30 hops at three sizes; then PgUp, Home and End; Enter as it is scrolled up | The last reply and the summary in sight as it grows; the first rows, with the marks; the tool again | `cargo test` (`TestBackend`) |
| E03-REQ-135.4 | As each of the three runs: Enter, ←, ↑↓, letters, `c`, `?`, Tab; Esc in the second ping, in a hop that takes 3 s, as the speed test starts and as it goes on; the same keys in the turn in which it ends | Nothing but the colors, the help and the panel; the results so far, with "Stopping…" meanwhile; the speed test's stop where story 9 sends it; nothing started by a key pressed before the results were in sight | `cargo test` |
| E03-REQ-135.6, E03-REQ-137 | A ping and a hop that fail as the first one and as the third one; a hop with an `error` of its own; the session refused, with the question cancelled | The results so far, the Python's "No data available." where it has it, and "Error: …" under them; no notice, but for the refusal, which has "Access denied" once | `cargo test`, beside the Python's `_run_ping` and `_run_traceroute` |
| E03-REQ-135.7 to E03-REQ-135.11 | A speed test of 10 s on a clock, in each direction, with pings and with none; one whose `remote` and one whose `start` gives `status` 1 with a message and with none, and one that fails, also while each ping takes 5 s; a first read that takes 5 s, and one that fails; two reads that fail in the middle; a read refused, and the question cancelled; one that the antenna ends before | "Initializing…"; the Python's text of each reading, its time included, and of its last box; no "Any key"; "Error: …" with the Python's text, both buttons at once and no notice; "Initializing…" for 5 s, and "Started" with zeros; the same figures until the next read; "Finished" with the last figures, and "Access denied" once | `cargo test`, beside the Python's `_run_speedtest`, but for the lost reads |
| E03-REQ-135.12 to E03-REQ-135.14, E03-REQ-135.16 | After each end of each tool: Enter, on a web that takes 3 s; Esc; "Back"; then a field changed and "Start" | The same requests again, with no `ipscan.cgi` nor question, and "No data available." or "Initializing…" meanwhile; the form with the same values, "Start" with the focus; the changed value sent | `cargo test` |
| E03-REQ-63, E03-REQ-63.3 | Each form with each field changed and left with Esc, with "Back" and, at 60×18, with Tab; with one wrong; started; then another section, another tool, and that form again; then another session | Every value as it was written; the last right one for the wrong one; the same after all that; the values of the table in the new session | `cargo test`, beside the Python's `_tool_settings` |
| E03-REQ-63.4, E03-REQ-63.5 | A speed test with a user and a password: back to the form from its results; to the list of Tools; to the panel, with Tab in a small window and from a test that runs; each with "Remember…" at yes and at no; yes, left, and then changed to no and left with Esc | The user and the `•`s; then empty both, or both there; empty both after the last one; the other values always there | `cargo test` |
| E03-REQ-63.6, E03-REQ-63.7, INV-4 | A made-up password of the other antenna, with `--debug`, in a speed test that ends, that does not start, that fails and that is refused, with a panic after it; the whole Data folder, `debug.log`, every drawing and `?` | As many `•` as characters; the password in none of them | `cargo test` |
| E03-REQ-136, E03-REQ-136.1, INV-1, INV-8 | This tool opened first of all with no `--target`, with one, and with a bad one; after a search of the connection list at 127.0.0.161; after one there and an active one at 127.0.0.170; twice in a row | The networks' broadcast, and that place; the notice, and the three rows with that place; 127.0.0.161 in the next two; a search each time | `cargo test` |
| E03-REQ-136.2 | Two devices found in the connection list 5 min before, this tool opened and Esc at once; then a search that finds one, an active one with other ports, and the session left | "5 min ago" in both places; the one, its age, its place and those ports in the connection list, with no `→` | `cargo test` |
| E03-REQ-136.3 to E03-REQ-136.5, E03-REQ-136.10, E03-REQ-136.12, E03-REQ-136.13 | This tool as its first search starts, with Esc before anybody answers, with devices and with none, on airOS 8 and airOS 6; the connection list after that Esc; Enter, ↑↓, ←, letters and Tab as it runs; story 12's rows of E03-REQ-101.5 to E03-REQ-107.2 and E03-REQ-137.3 to E03-REQ-137.7 that do not name the list's own rows; Esc and ← | The progress under "Tools · Discovery from your PC"; the three rows alone after an empty one, with the focus on "Search again"; the row of its first search in the connection list; only the panel for Tab; no recent device, "Another address…", "Forget these devices" nor "Program…"; what story 12 says of each; the list of Tools with its row | `cargo test`, the same cases in both places |
| E03-REQ-136.6 to E03-REQ-136.8 | A device at the session's address, at the address of one of its interfaces with a session by a name, that answered from there, with it among its addresses, and another one; an interface at `0.0.0.0`; the antenna alone; at three sizes | `→` on the first four, never cut, and the legend; "You are connected to this device." after its data, with "Back" alone; "Connect" for the other one; no mark nor legend where it is not there | `cargo test`, beside the Python's `pc_discovery` |
| E03-REQ-136.9, E03-REQ-136.11 | A search of 3 s and the active one of a /24, with the antenna's web beside; then a tool of the web; during each, Ctrl+C, and Tab at 60×18; the antenna's password changed meanwhile | No request to the antenna but the search's own; the tool runs, with the same session; exit 0, 0.5 s after at most; nothing sent after either | `cargo test` |
| E03-REQ-67, E03-REQ-67.6 to E03-REQ-67.8 | "Connect" from both searches: to a web at 443, at 80 alone, and at 8080 for one that this computer found; to a closed one; to one that does not answer, with Esc after 1 s; a name that takes 10 s to resolve | The address, and the URL for 8080; the progress until it is known; the Python's notice, and then the list with its row; that list after "Stopping…", with no notice; the session goes on, and its next tool runs | `cargo test` |
| E03-REQ-67.9, E03-REQ-63.4 | "Connect" to one that is reached, with `-u`, with a session of another user than `-u`'s, with the user of a form and with `AIROS_PASSWORD`; then its login fails; a speed test remembered before it | Nothing more to the first antenna; "Connecting to …" with `-u`'s user, both times, and with the form's; the connection list, with the first antenna among the recent ones and what was found; nothing of the speed test in the new session | `cargo test` |
| E03-REQ-140 to E03-REQ-140.8 | The site survey with SSIDs of 5, 16 and 32 columns and in characters of two columns, and Device Discovery with names of 10 and 60, at three sizes, and at 98×30 with the panel in sight | Every column at 98×30 with the panel hidden; the encryption goes with it in sight and at 80×22, and the mode too at 60×18; only as short SSIDs leave them; `…` at the end of the name alone; the MAC and the IP whole | `cargo test` (`TestBackend`) |
| E03-REQ-140.9 to E03-REQ-140.11 | Ping and traceroute with hosts of 15, 40 and 70 columns in one table, and with IPv6 addresses, at three sizes | The host cut, with `…` each time, and the columns after it in line; each time, IP and response whole, on the next line where 8 columns of host are not enough | `cargo test` (`TestBackend`) |
| E03-REQ-137, E03-REQ-137.26 | In each tool, an answer that its unit refuses; and one each after a list and after a result | "Unexpected error" once, and `last-error.txt`; Tools goes on, and so does the session | `cargo test` |
| E03-REQ-78, E03-REQ-141 to E03-REQ-143, INV-9 | Each state of Tools and of its six tools, at three sizes, with the released catalog, and on Linux's text console | Each text whole, or scrolled; the Python's msgid where it has one; the seven new ones in Spanish; the bar with no signal in all of them | `cargo test` (`TestBackend`) |
| E03-REQ-144 to E03-REQ-148.8 | `compare_journals.py`, with its fourteen journeys and the searches of today; the Python in the Rust program's place | "equal" for each, exit 0, both times | CLI, CI |
| E03-REQ-146.4, E03-REQ-146.5, E03-REQ-148.9 | Journals written by hand of a speed test: the pings among other requests, two pings and three; a read with another ticket, a second test with the first one's ticket, a stop with another one in a step of its own; a ping's step with nothing in one of them | Equal; a difference in each of the next four; exit 2 | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-145, E03-REQ-146 | In the Rust program's place, a copy of the Python that asks for `ipscan.cgi` as it opens ping, one that reads the figures each second, and one that sends no stop | A difference in each step | CLI, once, in the plan |
| E03-REQ-150, E03-REQ-150.6 | `docs/design.md`, `rust/airos-tui`'s doc comments; `airos_tui/`, `airos_simulator/`, `rust/units/` and `rust/crates/airos-tui-sim/` in the story's commit | The differences of the Notes, and no other of this story; no sentence that says the opposite; nothing changed in the four folders | Review |

Verify: in a terminal, `airos-tui` on the simulator pings the first address that the antenna offers, scans its access points, stops a speed test, and finds its own antenna with `→` from Tools; `python3 tests/compare_journals.py` finds its fourteen journeys equal, but for C21's named differences; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-63, E03-REQ-67, E03-REQ-78, E03-REQ-121, E03-REQ-130 to E03-REQ-137, E03-REQ-140 to E03-REQ-148, E03-REQ-150), Boundaries
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Foundation, Tools, Lists in a narrow window, State patterns, Key flows
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections Component and visual deltas, Microcopy and accessibility, System impact and deferred
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, pictures E8, E9, E10 and E11
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections Component Patterns, Forms, State Patterns, Responsive & Platform
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, sections Colors, Components
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-50, AD-51, AD-52, AD-56, AD-58, Differences with the Python
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections prompt (C17), live_readings (C18), interface_channel (C19), journeys (C21)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, section control (C3)
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-live-readings-and-the-web-s-tools-run-at-the-web-s-rates.md, E03-REQ-57.20 to E03-REQ-57.40, E03-REQ-60.4 to E03-REQ-67.5
- story — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-connection-list-searches-the-network.md, E03-REQ-101 to E03-REQ-107.2, E03-REQ-137.3 to E03-REQ-137.7
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2027-01-01 (the maintainer) — The connection list and the search from Tools share what was found, where the last search looked and its ports (E03-REQ-136.1, E03-REQ-136.2). EXPERIENCE.md said "where the last search of this session was". The Python starts at `--target` each time, and forgets what it found.
- Decision: 2027-01-01 (the maintainer) — That search runs on a thread of its own, as the connection list's, and not as a command of the session: Esc goes back in half a second, also with a name that does not resolve. AD-56 and C19 said the opposite.
- Decision: 2027-01-01 (the maintainer) — The site survey hides the panel as it opens (E03-REQ-131.1). At 98 columns with the panel in sight, its six columns would leave 7 to the SSID in English and 10 in Spanish; with it hidden, 26 and 29. Picture E9 shows the panel.
- What follows from decisions of before, and the design does not say in so many words:
  - An SSID keeps 16 columns while the encryption or the mode can go, as the names of the stations (2026-12-29).
  - A scan that is stopped with nothing found, or fails, leaves the list of before, as the searches and the stations do (2026-12-29). A whole one that finds nothing empties it.
  - What is written in a tool's form stays when the form is left with Esc, as each setting of the Python's menu does: picture E10 says "Esc back" there, not "leave it as it was". So "Remember credentials…" can be taken back with Esc.
  - "Back" under the results goes to the form, as closing the Python's box of results goes to its menu, and "Start" there runs it again.
  - "Start" goes on once an address is chosen, as the Python's. An address that is written by hand needs "Start" once more, as the cursor is in a form.
  - The title of the Python's box of results stays as a line over them, so that what is over does not say "Pinging…" (E03-REQ-135.5).
  - While the antenna gives its addresses, and while this computer tries another web, there is a progress, with words of today. The Python's screen stands still meanwhile, up to 12 s and 4 s.
  - Beside the panel, Tools shows its list, as the UX system's table says.
  - "Destination IP" goes before the other fields as "Start" is pressed, as the Python asks for what is missing. With a wrong field too, `ipscan.cgi` is asked and the tool does not start.
  - `-u` goes before this session's user as the next antenna is connected, as in the Python and in the connection list.
  - Picture E10's "Enter opens the list" and its help line are not in the table of new texts: the keys row says "Enter open" there.
- The new texts of this story, with the Spanish of the `ux-epic`'s table (E03-REQ-142.5): "Discovery from your PC", "Signal/noise", "Encryption", "{count} access point(s). + = this station can connect to it (airMAX, visible SSID, a mode and a width it can use).", "Resolve IP Addresses", "Duration (seconds)" and "Remember credentials for this session".
- The differences with the Python that go in `docs/design.md` (E03-REQ-150). That the scans and the speed test can be stopped is there since story 9:
  1. Ping, traceroute and the speed test ask for everything in one form. Their results stay in its place, with "Start" under them, and no box of results. An address written by hand from "Start" needs "Start" once more.
  2. The site survey has a heading row, and `+` where the Python has `*`. Choosing an access point to connect to comes with E05.
  3. A scan that fails or is stopped leaves the list of before, and a whole one that finds nothing empties it. In the Python it is the other way round: the first empties Device Discovery's, and the second leaves the site survey's.
  4. The search from this computer looks where the last one did, also one of the connection list, and both show what either found. The Python's looks at `--target` each time, and forgets it.
  5. On airOS 6, Tools has that search alone, and its help says where the others are. The Python has them in its menu, each with a box that says it.
  6. Trying another antenna's web shows a progress, and Esc stops it. Where it is not reached, the list that found it is back; from the search of this computer, the Python goes back to the menu of Tools.
  7. A read of the speed test's figures that is lost leaves its time and its ping as they were, until the next one.
- What changes in the `ux-epic` with this: Tools, for all that the decisions say; Lists in a narrow window, for the 16 columns of an SSID; State patterns, for a scan that fails; its table of differences. And in the UX system, Responsive & Platform, for the panel of the site survey.
- What changes in the contract with this: AD-56 and C19, for the thread of the search; C21, for the pings, the ticket and the id of a speed test and for the web at a second address. C12 compares a query whole, so C21 says what it takes out of it.
- The plan says which side has the forms: C17's `Prompt`, as AD-51 and C19 have it, with what it lacks, or the section, with what the tool was given in `Run`. C17 or C19 changes in the same commit.
- Medium risk: nothing here changes an antenna. Its worst mistakes would be a password that stays, which E03-REQ-63.4 and E03-REQ-63.7 look for, and a speed test that nobody stops, which loads the link until its time.
- Tried with the Python on 2027-01-01, in tmux inside `unshare -rn`, on the Rust simulator:
  - The site survey sends one status, one `survey.json.cgi` with an empty `update`, and one with `last` each 0.5 s. The simulator's scan takes 1 s from the first one, so the second read always ends it: the count is the same in both programs, and the step need not be live.
  - Device Discovery sends its three `discovery.cgi` at 0, 0.01 and 1.01 s. It finds "Client-North-01" at 127.0.0.21 and a gateway at 127.0.0.254, where nobody listens.
  - Ping sends one `ipscan.cgi`, and then five `pingtest_action.cgi` 0.21 s apart. Traceroute to 8.8.8.8 sends four.
  - The speed test sends its three pings, `remote` and `start` within 0.02 s, mixed: hence E03-REQ-146.4. Then a `status` each 0.51 s, and one `stop` as a key stops it. Its ticket and its id change each time: hence E03-REQ-146.5.
  - The search from Tools sends a datagram each second, three times, at `--target`; it marks the antenna also when it is asked at 127.0.0.21. Entered again, it asks at `--target`, and the Rust program where it looked last: the journey enters it once.
  - "Connect" to 127.0.0.21, with a web there, logs in with the same user and password with no question, as `AIROS_PASSWORD` is there. What `reachable` opens leaves nothing in the journal.
- What the code lacks for this:
  - `hides_panel` is asked only as a section is entered, and `Act::Presses` of Tab shows a panel that is hidden (E03-REQ-131.1).
  - A form that is a question is not the section: with Tab at 60×18 the focus leaves it, the command goes on, and what was written is lost (E03-REQ-130.7, E03-REQ-63.3).
  - No event says that the speed test's `start` was taken: the first read, or its `Failure`, does (E03-REQ-135.7).
  - `Session.tools` has the count as an `i64`.
  - `Act::Searches` ends the session before it searches, and what starts and ends a search is in the connection list's own section.
  - `Searches` marks no antenna, and the page of a found device offers "Connect" for this one.
  - Nothing fills `Session.tools`, nor calls `SpeedTest::leave`.
  - No field asks for its rows as it opens, a form cannot start on its buttons, and one that is left gives none of its values (E03-REQ-63.3).
  - A `Failure` that ends a command is told in a notice only if it is a refusal: the site survey's would be silent (E03-REQ-137.23).
  - Device Discovery gives an empty list and then its error where nothing worked: the list of before must not go with the first one (E03-REQ-137.21).
  - The list of the site survey comes before the `Snapshot` that has the status of that scan (E03-REQ-131.6).
  - `SwitchTo` says nothing while it tries.
  - `compare_journals.py` has the web at one address, and the simulator's control API cannot open another: a relay of the script's does, and both journals then say 127.0.0.20:80, with 127.0.0.21 in `Host`. It also compares a query's values but for two.
  - Some texts are in sight before their step: "Results ·" as ping runs again, and the sentence of Tools beside the panel. Each step waits first for what comes before, as "Pinging…".
